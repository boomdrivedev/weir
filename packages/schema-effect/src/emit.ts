// The TypeScript half of `weir schema gen`: each version's file, from the
// version's document, by Effect's own import of JSON Schema and its own
// printing of Schema source, in LiveStore's events (design 7).

import { SchemaRepresentation } from "effect";

/** A JSON Schema, as a version's document holds it. */
export type JsonSchema = { readonly [keyword: string]: unknown };

/** One version's document, as weir-schema writes it. */
export interface VersionDocument {
  /** The version's number. */
  readonly version: number;
  /** Each event's JSON Schema, by its name in the version. */
  readonly events: { readonly [name: string]: JsonSchema };
  /** The definitions the version's events share, by name. */
  readonly $defs: { readonly [name: string]: JsonSchema };
  /** Each event's permission, by the event's name, `v<N>.<Name>`. */
  readonly permissions: { readonly [event: string]: string };
}

/** The files the emitter writes, each by its name, `v<N>.ts`. */
export type Files = { readonly [file: string]: string };

/** The names the file's import takes, which no shared definition may take. */
const IMPORTED = ["Events", "Schema"];

/** Writes each version's file from the versions' documents. */
export function emit(documents: ReadonlyArray<VersionDocument>): Files {
  const files: { [file: string]: string } = {};
  for (const document of documents) {
    files[`v${document.version}.ts`] = version(document);
  }
  return files;
}

/** Text in order of its code units, as the documents' keys are written. */
function byName(a: string, b: string): number {
  return a < b ? -1 : a > b ? 1 : 0;
}

/** `v<N>.ts`: the comment, the import, the shared definitions, each event, `events` and `permissions`. */
function version(document: VersionDocument): string {
  const names = Object.keys(document.events).sort(byName);
  if (names.length === 0) {
    throw new Error(`version ${document.version} holds no event`);
  }
  const roots = names.map((name) => document.events[name]);
  const schemas = SchemaRepresentation.fromJsonSchemaMultiDocument(
    {
      dialect: "draft-2020-12",
      schemas: roots as [JsonSchema, ...Array<JsonSchema>],
      definitions: document.$defs,
    } as Parameters<typeof SchemaRepresentation.fromJsonSchemaMultiDocument>[0],
    { patterns: "apply" },
  );
  const asts = schemas.map((schema) => schema.ast);
  const code = SchemaRepresentation.toCodeDocument(
    SchemaRepresentation.toRepresentations(asts as [(typeof asts)[0], ...typeof asts]),
  );
  if (Object.keys(code.references.recursives).length > 0) {
    throw new Error(`version ${document.version} holds a recursive definition`);
  }
  const lines = [
    `// Written by \`weir schema gen\` from version ${document.version} of the store's schema. Do not edit it by hand.`,
    `import { Events, Schema } from "@livestore/livestore";`,
  ];
  for (const artifact of code.artifacts) {
    if (artifact._tag === "Import") {
      lines.push(artifact.importDeclaration);
    }
  }
  const shared: Array<string> = [];
  for (const artifact of code.artifacts) {
    if (artifact._tag !== "Import") {
      shared.push(`const ${artifact.identifier} = ${artifact.code.runtime};`);
    }
  }
  for (const reference of code.references.nonRecursives) {
    if (IMPORTED.includes(reference.$ref) || names.includes(reference.$ref)) {
      throw new Error(
        `version ${document.version}: a shared definition is named \`${reference.$ref}\` in the TypeScript, a name the file takes already`,
      );
    }
    shared.push(`const ${reference.$ref} = ${reference.code.runtime};`);
  }
  lines.push("");
  if (shared.length > 0) {
    lines.push(...shared, "");
  }
  names.forEach((name, index) => {
    const event = `v${document.version}.${name}`;
    lines.push(
      `export const ${name} = Events.synced({`,
      `  name: ${JSON.stringify(event)},`,
      `  schema: ${code.codes[index].runtime},`,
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
