// The TypeScript half of `weir schema gen`: each version's file, from the
// version's document, by Effect's own import of JSON Schema and its own
// printing of Schema source, in LiveStore's events, or, for a
// schema of calls, as plain Effect Schema
// (a-hosts-calls-have-one-schema-in-weir-that-the-cloud-pins).

import { SchemaRepresentation } from "effect";

/** A JSON Schema, as a version's document holds it. */
export type JsonSchema = { readonly [keyword: string]: unknown };

/** One version's document of a store's schema, as weir-schema writes it. */
export interface StoreDocument {
  /** A store's document names no form. */
  readonly form?: undefined;
  /** The version's number. */
  readonly version: number;
  /** Each event's JSON Schema, by its name in the version. */
  readonly events: { readonly [name: string]: JsonSchema };
  /** The definitions the version's events share, by name. */
  readonly $defs: { readonly [name: string]: JsonSchema };
  /** Each event's permission, by the event's name, `v<N>.<Name>`. */
  readonly permissions: { readonly [event: string]: string };
}

/** One version's document of a schema of calls, as weir-schema writes it. */
export interface CallsDocument {
  /** The form, a schema of calls. */
  readonly form: "calls";
  /** The version's number. */
  readonly version: number;
  /** Each body's JSON Schema, by its name in the version. */
  readonly bodies: { readonly [name: string]: JsonSchema };
  /** The definitions the version's bodies share, by name. */
  readonly $defs: { readonly [name: string]: JsonSchema };
}

/** One version's document, of a store's schema or of a schema of calls. */
export type VersionDocument = StoreDocument | CallsDocument;

/** The files the emitter writes, each by its name, `v<N>.ts`. */
export type Files = { readonly [file: string]: string };

/** The names a store's file's import takes, which no shared definition may take. */
const IMPORTED = ["Events", "Schema"];

/** The name a file of calls' import takes, which no shared definition may take. */
const IMPORTED_BY_CALLS = ["Schema"];

/** Writes each version's file from the versions' documents. */
export function emit(documents: ReadonlyArray<VersionDocument>): Files {
  const files: { [file: string]: string } = {};
  for (const document of documents) {
    files[`v${document.version}.ts`] =
      document.form === "calls" ? calls(document) : version(document);
  }
  return files;
}

/** The roots' Effect Schema code, with the shared definitions and the imports they need. */
interface Written {
  /** Each root's Effect Schema code, in the order of the roots given. */
  readonly roots: ReadonlyArray<string>;
  /** Each import declaration beside the file's own. */
  readonly imports: ReadonlyArray<string>;
  /**
   * Each shared definition, as a line `const <Name> = <its Effect Schema>;`
   * and a line `type <Name> = <its type>;`.
   */
  readonly shared: ReadonlyArray<string>;
}

/**
 * Each root's Effect Schema, by Effect's own import of JSON Schema and its
 * own printing of Schema source. A shared definition named as one of
 * `taken` is refused.
 */
function write(
  number: number,
  names: ReadonlyArray<string>,
  roots: ReadonlyArray<JsonSchema>,
  definitions: { readonly [name: string]: JsonSchema },
  taken: ReadonlyArray<string>,
): Written {
  const schemas = SchemaRepresentation.fromJsonSchemaMultiDocument(
    {
      dialect: "draft-2020-12",
      schemas: roots as [JsonSchema, ...Array<JsonSchema>],
      definitions,
    } as Parameters<typeof SchemaRepresentation.fromJsonSchemaMultiDocument>[0],
    { patterns: "apply" },
  );
  const asts = schemas.map((schema) => schema.ast);
  const code = SchemaRepresentation.toCodeDocument(
    SchemaRepresentation.toRepresentations(asts as [(typeof asts)[0], ...typeof asts]),
  );
  if (Object.keys(code.references.recursives).length > 0) {
    throw new Error(`version ${number} holds a recursive definition`);
  }
  const imports: Array<string> = [];
  const shared: Array<string> = [];
  for (const artifact of code.artifacts) {
    if (artifact._tag === "Import") {
      imports.push(artifact.importDeclaration);
    } else {
      shared.push(`const ${artifact.identifier} = ${artifact.code.runtime};`);
    }
  }
  for (const reference of code.references.nonRecursives) {
    if (taken.includes(reference.$ref) || names.includes(reference.$ref)) {
      throw new Error(
        `version ${number}: a shared definition is named \`${reference.$ref}\` in the TypeScript, a name the file takes already`,
      );
    }
    // The printer names a definition as a type where it suspends a
    // reference, as it does for a `$ref` with sibling keywords, so the
    // definition's type, as the printer gives it, stands beside its const.
    shared.push(
      `const ${reference.$ref} = ${reference.code.runtime};`,
      `type ${reference.$ref} = ${reference.code.Type};`,
    );
  }
  return { roots: code.codes.map((root) => root.runtime), imports, shared };
}

/** `v<N>.ts` of a schema of calls: the comment, the import, the shared definitions and each body. */
function calls(document: CallsDocument): string {
  const names = Object.keys(document.bodies).sort(byName);
  if (names.length === 0) {
    throw new Error(`version ${document.version} holds no body`);
  }
  const written = write(
    document.version,
    names,
    names.map((name) => document.bodies[name]),
    document.$defs,
    IMPORTED_BY_CALLS,
  );
  const lines = [
    `// Written by \`weir schema gen\` from version ${document.version} of the schema of calls. Do not edit it by hand.`,
    `import { Schema } from "effect";`,
    ...written.imports,
    "",
  ];
  if (written.shared.length > 0) {
    lines.push(...written.shared, "");
  }
  names.forEach((name, index) => {
    lines.push(`export const ${name} = ${written.roots[index]};`, "");
  });
  return `${lines.join("\n").trimEnd()}\n`;
}

/** Text in order of its code units, as the documents' keys are written. */
function byName(a: string, b: string): number {
  return a < b ? -1 : a > b ? 1 : 0;
}

/** `v<N>.ts`: the comment, the import, the shared definitions, each event, `events` and `permissions`. */
function version(document: StoreDocument): string {
  const names = Object.keys(document.events).sort(byName);
  if (names.length === 0) {
    throw new Error(`version ${document.version} holds no event`);
  }
  const written = write(
    document.version,
    names,
    names.map((name) => document.events[name]),
    document.$defs,
    IMPORTED,
  );
  const lines = [
    `// Written by \`weir schema gen\` from version ${document.version} of the store's schema. Do not edit it by hand.`,
    `import { Events, Schema } from "@livestore/livestore";`,
    ...written.imports,
  ];
  lines.push("");
  if (written.shared.length > 0) {
    lines.push(...written.shared, "");
  }
  names.forEach((name, index) => {
    const event = `v${document.version}.${name}`;
    lines.push(
      `export const ${name} = Events.synced({`,
      `  name: ${JSON.stringify(event)},`,
      `  schema: ${written.roots[index]},`,
      `});`,
      "",
    );
  });
  lines.push(`export const events = { ${names.join(", ")} } as const;`, "");
  lines.push("export const permissions = {");
  for (const event of Object.keys(document.permissions).sort(byName)) {
    lines.push(`  ${JSON.stringify(event)}: ${JSON.stringify(document.permissions[event])},`);
  }
  lines.push("} as const;");
  return `${lines.join("\n")}\n`;
}
