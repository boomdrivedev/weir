// The emitter's tests of a schema of calls, on Node's own runner: the test
// schema of calls' documents, which weir-schema writes and commits here,
// written into the TypeScript committed beside them (call-schema).

import assert from "node:assert/strict";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { test } from "node:test";

import { emit, type VersionDocument } from "../src/emit.ts";

const greetings = new URL("./greetings/", import.meta.url);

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
