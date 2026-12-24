// The emitter's tests, on Node's own runner: the test schema's documents,
// which weir-schema writes and commits here, written into the TypeScript
// committed beside them
// (each-stores-events-have-one-schema-and-one-generator).

import assert from "node:assert/strict";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { test } from "node:test";

import { Schema } from "@livestore/livestore";

import { emit, type JsonSchema, type StoreDocument, type VersionDocument } from "../src/emit.ts";
import * as v1 from "./notes/v1.ts";
import * as v2 from "./notes/v2.ts";

const notes = new URL("./notes/", import.meta.url);

/** The test schema's folder, in weir-schema's fixtures. */
const schema = new URL("../../../crates/weir-schema/tests/fixtures/notes/schema/", import.meta.url);

/** An event's file in the test schema, as JSON. */
function eventFile(version: number, name: string): { readonly [keyword: string]: unknown } {
  return JSON.parse(readFileSync(new URL(`v${version}/${name}.schema.json`, schema), "utf8"));
}

/** The test schema's documents, as weir-schema committed them. */
function documents(): ReadonlyArray<VersionDocument> {
  return JSON.parse(readFileSync(new URL("documents.json", notes), "utf8"));
}

test("writes the committed TypeScript", () => {
  const files = emit(documents());
  assert.deepEqual(Object.keys(files).sort(), ["v1.ts", "v2.ts"]);
  for (const [name, written] of Object.entries(files)) {
    const path = new URL(name, notes);
    // With WEIR_SCHEMA_WRITE=1, the test writes the file instead, as the
    // way to commit it again after a change that moves it; the gate never
    // sets it.
    if (process.env.WEIR_SCHEMA_WRITE) {
      writeFileSync(path, written);
      continue;
    }
    const committed = existsSync(path) ? readFileSync(path, "utf8") : "";
    assert.ok(
      written === committed,
      `${name} differs from what the emitter writes; \`WEIR_SCHEMA_WRITE=1 node --test\` writes it again`,
    );
  }
});

test("writes the type of each shared definition beside its const", () => {
  // v1.NoteArchived's id is a `$ref` with a sibling description. Effect's
  // printer suspends that reference and names the definition as a type, so
  // the file compiles only where that type is declared: the typecheck task
  // compiles the committed file, which the first test holds to the emitter.
  const archived = (documents()[0] as StoreDocument).events.NoteArchived as {
    readonly properties: { readonly id: JsonSchema };
  };
  assert.deepEqual(Object.keys(archived.properties.id).sort(), ["$ref", "description"]);
  const written = emit(documents())["v1.ts"];
  assert.ok(written.includes("Schema.Codec<Note_id>"), "the id is no suspended reference");
  const shared = [...written.matchAll(/^const ([A-Z]\w*) = /gm)].map(([, name]) => name);
  assert.deepEqual(shared, ["Note_id", "Body", "Tag"]);
  for (const name of shared) {
    assert.match(written, new RegExp(`^const ${name} = .*;\\ntype ${name} = .+;$`, "m"), name);
  }
});

test("writes each event as Events.synced", () => {
  assert.equal(v1.NoteWritten.name, "v1.NoteWritten");
  assert.equal(v1.NoteArchived.name, "v1.NoteArchived");
  assert.ok(v1.NoteWritten.schema !== undefined);
  assert.equal(v1.events.NoteWritten, v1.NoteWritten);
  assert.deepEqual(Object.keys(v1.events).sort(), ["NoteArchived", "NoteWritten"]);
});

test("writes the permission map", () => {
  const expected = Object.fromEntries(
    ["NoteArchived", "NoteWritten"].map((name) => [
      `v1.${name}`,
      eventFile(1, name)["x-permission"],
    ]),
  );
  assert.deepEqual({ ...v1.permissions }, expected);
  assert.deepEqual(expected, { "v1.NoteArchived": "note.archive", "v1.NoteWritten": "note.write" });
});

test("writes the map of marks", () => {
  const marks = (version: number, names: ReadonlyArray<string>) =>
    Object.fromEntries(
      names.map((name) => [
        `v${version}.${name}`,
        eventFile(version, name)["x-skippable"] === true,
      ]),
    );
  assert.deepEqual({ ...v1.skippable }, marks(1, ["NoteArchived", "NoteWritten"]));
  assert.deepEqual({ ...v1.skippable }, { "v1.NoteArchived": true, "v1.NoteWritten": false });
  assert.deepEqual({ ...v2.skippable }, marks(2, ["NoteWritten"]));
  assert.deepEqual({ ...v2.skippable }, { "v2.NoteWritten": false });
});

test("begins each file with its comment", () => {
  for (const [name, written] of Object.entries(emit(documents()))) {
    const version = name.slice(1, -".ts".length);
    assert.ok(
      written.startsWith(
        `// Written by \`weir schema gen\` from version ${version} of the store's schema. Do not edit it by hand.\n`,
      ),
      name,
    );
  }
});

test("decodes each example and refuses each refused instance", () => {
  const refused: { readonly [event: string]: ReadonlyArray<unknown> } = JSON.parse(
    readFileSync(new URL("../refused.json", schema), "utf8"),
  );
  const versions = [
    { version: 1, events: v1.events },
    { version: 2, events: v2.events },
  ];
  const decoded: Array<string> = [];
  for (const { version, events } of versions) {
    for (const [name, event] of Object.entries(events)) {
      // Decoded as a closed contract, as each object of a store's schema is
      // closed: an excess property is an error, not dropped.
      const decode = (instance: unknown) =>
        Schema.decodeUnknownSync(event.schema as Schema.Codec<unknown>)(instance, {
          onExcessProperty: "error",
        });
      const examples = eventFile(version, name).examples as ReadonlyArray<unknown>;
      assert.ok(examples.length > 0, `${event.name} gives no example`);
      for (const example of examples) {
        assert.doesNotThrow(
          () => decode(example),
          `${event.name} refuses ${JSON.stringify(example)}`,
        );
      }
      const instances = refused[event.name] ?? [];
      assert.ok(instances.length > 0, `${event.name} has no refused instance`);
      for (const instance of instances) {
        assert.throws(() => decode(instance), `${event.name} accepts ${JSON.stringify(instance)}`);
      }
      decoded.push(event.name);
    }
  }
  assert.deepEqual(decoded.sort(), Object.keys(refused).sort());
});

test("reads each date-time as each end's check reads it", () => {
  // The test schema's table of date-times, which weir-schema's tests hold to
  // the JSON Schema of v1.NoteWritten with its formats checked.
  const table: { readonly taken: ReadonlyArray<string>; readonly refused: ReadonlyArray<string> } =
    JSON.parse(readFileSync(new URL("../date-times.json", schema), "utf8"));
  assert.ok(table.taken.length > 0 && table.refused.length > 0);
  const example = (eventFile(1, "NoteWritten").examples as ReadonlyArray<object>)[0];
  const decode = (text: string) =>
    Schema.decodeUnknownSync(v1.NoteWritten.schema as Schema.Codec<unknown>)(
      { ...example, written_at: text },
      { onExcessProperty: "error" },
    );
  for (const text of table.taken) {
    assert.doesNotThrow(() => decode(text), `v1.NoteWritten refuses the date-time ${text}`);
  }
  for (const text of table.refused) {
    assert.throws(
      () => decode(text),
      `v1.NoteWritten takes ${JSON.stringify(text)} as a date-time`,
    );
  }
});

/** The test schema's documents, with `change` made to the first's v1.NoteWritten. */
function changed(
  change: (written: { [keyword: string]: unknown }) => void,
): Array<VersionDocument> {
  const changed: Array<VersionDocument> = structuredClone([
    ...documents(),
  ]) as Array<VersionDocument>;
  change((changed[0] as StoreDocument).events.NoteWritten as { [keyword: string]: unknown });
  return changed;
}

/** The properties of v1.NoteWritten's schema, to change. */
function properties(written: { [keyword: string]: unknown }): { [name: string]: JsonSchema } {
  return written.properties as { [name: string]: JsonSchema };
}

test("refuses a format it does not check", () => {
  const documents = changed((written) => {
    const author = properties(written).author as { properties: { [name: string]: JsonSchema } };
    author.properties.email = { type: "string", format: "email" };
  });
  assert.throws(
    () => emit(documents),
    (error: Error) =>
      error.message.includes("v1.NoteWritten at /properties/author/properties/email") &&
      error.message.includes("`email`"),
  );
});

test("refuses an integer with no maximum", () => {
  const documents = changed((written) => {
    properties(written).words = { type: "integer", minimum: 0 };
  });
  assert.throws(
    () => emit(documents),
    (error: Error) =>
      error.message.includes("v1.NoteWritten at /properties/words") &&
      error.message.includes("no maximum"),
  );
});

test("refuses an integer past what JavaScript holds", () => {
  const documents = changed((written) => {
    properties(written).words = { type: ["integer", "null"], maximum: 2 ** 53 };
  });
  assert.throws(
    () => emit(documents),
    (error: Error) =>
      error.message.includes("v1.NoteWritten at /properties/words") &&
      error.message.includes("past 9007199254740991"),
  );
});

test("refuses an integer of a shared definition with no maximum, naming it", () => {
  const counted = structuredClone([...documents()]) as Array<VersionDocument>;
  (counted[0] as { $defs: { [name: string]: JsonSchema } }).$defs.count = { type: "integer" };
  assert.throws(
    () => emit(counted),
    (error: Error) =>
      error.message.includes("version 1's shared definition `count`") &&
      error.message.includes("no maximum"),
  );
});
