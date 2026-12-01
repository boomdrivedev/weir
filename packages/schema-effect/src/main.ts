// The emitter as weir-schema runs it: the versions' documents as JSON on
// standard input, each version's file as JSON on standard output, by its
// name (design 8). A failure is written on standard error, and the exit is
// 1.

import { readFileSync } from "node:fs";

import { emit, type VersionDocument } from "./emit.ts";

try {
  const documents: ReadonlyArray<VersionDocument> = JSON.parse(readFileSync(0, "utf8"));
  process.stdout.write(JSON.stringify(emit(documents)));
} catch (error) {
  process.stderr.write(`${error instanceof Error ? error.message : String(error)}\n`);
  process.exitCode = 1;
}
