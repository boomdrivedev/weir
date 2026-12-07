// The emitter's tests of a schema of calls, on Node's own runner: the test
// schema of calls' documents, which weir-schema writes and commits here,
// written into the TypeScript committed beside them
// (a-hosts-calls-have-one-schema-in-weir-that-the-cloud-pins).

import assert from "node:assert/strict";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { test } from "node:test";

import { Schema } from "effect";

import { emit, type VersionDocument } from "../src/emit.ts";
import * as v1 from "./greetings/v1.ts";

const greetings = new URL("./greetings/", import.meta.url);

/** The test schema of calls' folder, in weir-schema's fixtures. */
const schema = new URL(
  "../../../crates/weir-schema/tests/fixtures/greetings/schema/",
  import.meta.url,
);

/** A body's file in the test schema of calls, as JSON. */
function bodyFile(name: string): { readonly [keyword: string]: unknown } {
  return JSON.parse(readFileSync(new URL(`v1/${name}.schema.json`, schema), "utf8"));
}

/** The test schema of calls' documents, as weir-schema committed them. */
function documents(): ReadonlyArray<VersionDocument> {
  return JSON.parse(readFileSync(new URL("documents.json", greetings), "utf8"));
}

test("writes the committed TypeScript of calls", () => {
  const files = emit(documents());
  assert.deepEqual(Object.keys(files).sort(), ["v1.ts"]);
  for (const [name, written] of Object.entries(files)) {
    const path = new URL(name, greetings);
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

test("writes each body as an Effect Schema", () => {
  assert.deepEqual(Object.keys(v1).sort(), ["GreetAnswer", "GreetRequest"]);
  assert.ok(Schema.isSchema(v1.GreetRequest));
  assert.ok(Schema.isSchema(v1.GreetAnswer));
  assert.ok(!("events" in v1));
  assert.ok(!("permissions" in v1));
});

test("begins each file of calls with its comment", () => {
  for (const [name, written] of Object.entries(emit(documents()))) {
    const version = name.slice(1, -".ts".length);
    assert.ok(
      written.startsWith(
        `// Written by \`weir schema gen\` from version ${version} of the schema of calls. Do not edit it by hand.\n`,
      ),
      name,
    );
  }
  const committed = readFileSync(new URL("v1.ts", greetings), "utf8");
  assert.ok(
    committed.startsWith(
      "// Written by `weir schema gen` from version 1 of the schema of calls. Do not edit it by hand.\n",
    ),
  );
});

test("decodes each body's example and refuses each refused instance", () => {
  const refused: { readonly [body: string]: ReadonlyArray<unknown> } = JSON.parse(
    readFileSync(new URL("../refused.json", schema), "utf8"),
  );
  const bodies: { readonly [name: string]: Schema.Top } = v1;
  const decoded: Array<string> = [];
  for (const [name, body] of Object.entries(bodies)) {
    // Decoded as a closed contract, as each body is closed: an excess
    // property is an error, not dropped.
    const decode = (instance: unknown) =>
      Schema.decodeUnknownSync(body as Schema.Codec<unknown>)(instance, {
        onExcessProperty: "error",
      });
    const examples = bodyFile(name).examples as ReadonlyArray<unknown>;
    assert.ok(examples.length > 0, `${name} gives no example`);
    for (const example of examples) {
      assert.doesNotThrow(() => decode(example), `${name} refuses ${JSON.stringify(example)}`);
    }
    const instances = refused[`v1.${name}`] ?? [];
    assert.ok(instances.length > 0, `${name} has no refused instance`);
    for (const instance of instances) {
      assert.throws(() => decode(instance), `${name} accepts ${JSON.stringify(instance)}`);
    }
    decoded.push(`v1.${name}`);
  }
  assert.deepEqual(decoded.sort(), Object.keys(refused).sort());
});
