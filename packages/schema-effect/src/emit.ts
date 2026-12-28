// The TypeScript half of `weir schema gen`: each version's file, from the
// version's document, by Effect's own import of JSON Schema and its own
// printing of Schema source, in LiveStore's events, or, for a
// schema of calls, as plain Effect Schema
// (each-stores-events-have-one-schema-and-one-generator).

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
  /**
   * Whether each event is marked skippable, by the event's name: `true` where
   * a reader that does not know the event may pass over it, and `false` where
   * the event is critical
   * (each-event-is-critical-unless-its-schema-marks-it-skippable).
   */
  readonly skippable: { readonly [event: string]: boolean };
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

/** The one format the TypeScript checks, as each end's check of an event does. */
const DATE_TIME = "date-time";

/**
 * The greatest integer JavaScript holds exactly, 2^53 − 1: the greatest
 * `maximum` an integer gives, so that both ends read each integer alike.
 */
const GREATEST_INTEGER = Number.MAX_SAFE_INTEGER;

/**
 * The TypeScript's check of a date-time, by the name the file gives it: a
 * capital letter starts each other name the file takes, so none is this.
 */
const DATE_TIME_CHECK = "isDateTime";

/**
 * The check's declaration: a date-time as JSON Schema's `format: "date-time"`
 * reads one with its formats checked, RFC 3339's form, a day that its month
 * holds, and a second of 60 at 23:59 in UTC alone, as each end's check of an
 * event reads it.
 */
const DATE_TIME_DECLARATION = [
  '// A date-time as each end\'s check of an event reads `format: "date-time"`.',
  `const ${DATE_TIME_CHECK} = Schema.makeFilter((text: string) => {`,
  "  const found = /^(\\d{4})-(\\d\\d)-(\\d\\d)[Tt](\\d\\d):(\\d\\d):(\\d\\d)(?:\\.\\d+)?(?:[Zz]|([+-])(\\d\\d):(\\d\\d))$/.exec(text);",
  "  if (found === null) return false;",
  "  const part = (group: number): number => Number(found[group] ?? 0);",
  "  const year = part(1), month = part(2), day = part(3), hour = part(4), minute = part(5), second = part(6);",
  "  const leap = year % 4 === 0 && (year % 100 !== 0 || year % 400 === 0);",
  "  const days = [31, leap ? 29 : 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][month - 1] ?? 0;",
  "  if (day < 1 || day > days || hour > 23 || minute > 59 || second > 60 || part(8) > 23 || part(9) > 59) return false;",
  '  const offset = (found[7] === "-" ? -1 : 1) * (part(8) * 60 + part(9));',
  "  return second < 60 || (hour * 60 + minute - offset + 1440) % 1440 === 1439;",
  '}, { expected: "a date-time of RFC 3339" });',
];

/** Writes each version's file from the versions' documents. */
export function emit(documents: ReadonlyArray<VersionDocument>): Files {
  const files: { [file: string]: string } = {};
  for (const document of documents) {
    unchecked(document);
    files[`v${document.version}.ts`] =
      document.form === "calls" ? calls(document) : version(document);
  }
  return files;
}

/**
 * Refuses a version that the TypeScript would read otherwise than each end's
 * check of an event: a format other than `date-time`, or one given to what is
 * no text, and an integer whose `maximum` is missing or past what JavaScript
 * holds exactly. The error names each such place, by its event's or body's
 * name, or its shared definition's, and its JSON Pointer.
 */
function unchecked(document: VersionDocument): void {
  const roots = document.form === "calls" ? document.bodies : document.events;
  const refusals: Array<string> = [];
  for (const name of Object.keys(roots).sort(byName)) {
    refuse(`v${document.version}.${name}`, roots[name], "", refusals);
  }
  for (const name of Object.keys(document.$defs).sort(byName)) {
    const field = `version ${document.version}'s shared definition \`${name}\``;
    refuse(field, document.$defs[name], "", refusals);
  }
  if (refusals.length > 0) {
    throw new Error(refusals.join("\n"));
  }
}

/** Adds the refusal of each place of `schema`, and of each schema beneath it. */
function refuse(field: string, schema: JsonSchema, pointer: string, refusals: Array<string>): void {
  const at = pointer === "" ? field : `${field} at ${pointer}`;
  const kinds: ReadonlyArray<unknown> = Array.isArray(schema.type) ? schema.type : [schema.type];
  if (schema.format !== undefined && schema.format !== DATE_TIME) {
    refusals.push(
      `${at} uses the format \`${String(schema.format)}\`, which the TypeScript does not check: the one format it checks is \`${DATE_TIME}\``,
    );
  } else if (schema.format !== undefined && !kinds.includes("string")) {
    refusals.push(`${at} gives the format \`${DATE_TIME}\` to what is no text`);
  }
  if (kinds.includes("integer")) {
    if (typeof schema.maximum !== "number") {
      refusals.push(
        `${at} is an integer with no maximum: each integer gives \`maximum\` of at most ${GREATEST_INTEGER} (2^53 − 1), the greatest integer JavaScript holds exactly`,
      );
    } else if (schema.maximum > GREATEST_INTEGER) {
      refusals.push(
        `${at} is an integer whose maximum is past ${GREATEST_INTEGER} (2^53 − 1), the greatest integer JavaScript holds exactly`,
      );
    }
  }
  for (const [step, child] of beneath(schema)) {
    refuse(field, child, `${pointer}${step}`, refusals);
  }
}

/** Each schema directly beneath `schema`, by the JSON Pointer from it. */
function beneath(schema: JsonSchema): ReadonlyArray<readonly [string, JsonSchema]> {
  const found: Array<readonly [string, JsonSchema]> = [];
  const object = (value: unknown): value is JsonSchema =>
    typeof value === "object" && value !== null && !Array.isArray(value);
  if (object(schema.properties)) {
    for (const name of Object.keys(schema.properties).sort(byName)) {
      const child = schema.properties[name];
      if (object(child)) found.push([`/properties/${token(name)}`, child]);
    }
  }
  for (const keyword of ["additionalProperties", "items"]) {
    const child = schema[keyword];
    if (object(child)) found.push([`/${keyword}`, child]);
  }
  if (Array.isArray(schema.oneOf)) {
    schema.oneOf.forEach((child: unknown, index) => {
      if (object(child)) found.push([`/oneOf/${index}`, child]);
    });
  }
  return found;
}

/** A name as one token of a JSON Pointer. */
function token(name: string): string {
  return name.replaceAll("~", "~0").replaceAll("/", "~1");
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
  const checked = { dateTime: false };
  const code = SchemaRepresentation.toCodeDocument(
    dateTimes(
      SchemaRepresentation.toRepresentations(asts as [(typeof asts)[0], ...typeof asts]),
      checked,
    ) as SchemaRepresentation.MultiDocument,
  );
  if (Object.keys(code.references.recursives).length > 0) {
    throw new Error(`version ${number} holds a recursive definition`);
  }
  const imports: Array<string> = [];
  const shared: Array<string> = checked.dateTime ? [...DATE_TIME_DECLARATION] : [];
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

/**
 * A copy of `value`, a document of Effect's representations or a part of one,
 * where each text whose format is `date-time` carries the TypeScript's check
 * of a date-time: Effect's import keeps the format as a note alone. The format
 * stands on the text, or, for a text or null, on their union, whose text then
 * carries the check. `checked.dateTime` is set where any text carries it.
 */
function dateTimes(value: unknown, checked: { dateTime: boolean }): unknown {
  if (Array.isArray(value)) {
    return value.map((item) => dateTimes(item, checked));
  }
  if (typeof value !== "object" || value === null) {
    return value;
  }
  const prototype = Object.getPrototypeOf(value);
  if (prototype !== Object.prototype && prototype !== null) {
    return value;
  }
  const node: { [key: string]: unknown } = {};
  for (const [key, member] of Object.entries(value)) {
    node[key] = dateTimes(member, checked);
  }
  const annotations = node.annotations as { readonly format?: unknown } | undefined;
  if (annotations?.format !== DATE_TIME) {
    return node;
  }
  const check = (text: { [key: string]: unknown }) => {
    checked.dateTime = true;
    const filter: SchemaRepresentation.Filter = {
      _tag: "Filter",
      aborted: false,
      annotations: { toCode: () => ({ runtime: DATE_TIME_CHECK }) },
    };
    return { ...text, checks: [...((text.checks as ReadonlyArray<unknown>) ?? []), filter] };
  };
  if (node._tag === "Union" && Array.isArray(node.types)) {
    return {
      ...node,
      types: node.types.map((member: { [key: string]: unknown }) =>
        member._tag === "String" ? check(member) : member,
      ),
    };
  }
  return check(node);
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

/** `v<N>.ts`: the comment, the import, the shared definitions, each event, `events`, `permissions` and `skippable`. */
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
  lines.push("} as const;", "");
  lines.push("export const skippable = {");
  for (const event of Object.keys(document.skippable).sort(byName)) {
    lines.push(`  ${JSON.stringify(event)}: ${JSON.stringify(document.skippable[event])},`);
  }
  lines.push("} as const;");
  return `${lines.join("\n")}\n`;
}
