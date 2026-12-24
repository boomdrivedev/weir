// Written by `weir schema gen` from version 2 of the store's schema. Do not edit it by hand.
import { Events, Schema } from "@livestore/livestore";

export const NoteWritten = Events.synced({
  name: "v2.NoteWritten",
  schema: Schema.Struct({ "id": Schema.String.check(Schema.isPattern(new globalThis.RegExp("^note-[0-9a-f]{8}$", "u")).annotate({ "expected": "a string matching the RegExp ^note-[0-9a-f]{8}$" })), "links": Schema.Record(Schema.String, Schema.Struct({ "seen": Schema.optionalKey(Schema.Boolean), "url": Schema.String })), "moved_from": Schema.optionalKey(Schema.Union([Schema.Int.check(Schema.isLessThanOrEqualTo(9007199254740991).annotate({ "expected": "a value less than or equal to 9007199254740991" })), Schema.Null])), "priority": Schema.Literals(["low", "high"]), "revision": Schema.Int.check(Schema.isGreaterThanOrEqualTo(1).annotate({ "expected": "a value greater than or equal to 1" })).check(Schema.isLessThanOrEqualTo(9007199254740991).annotate({ "expected": "a value less than or equal to 9007199254740991" })), "scores": Schema.optionalKey(Schema.Array(Schema.Finite.check(Schema.isGreaterThanOrEqualTo(0).annotate({ "expected": "a value greater than or equal to 0" })).check(Schema.isLessThanOrEqualTo(10).annotate({ "expected": "a value less than or equal to 10" }))).check(Schema.isMaxLength(3).annotate({ "expected": "a value with a length of at most 3" }))), "text": Schema.String.check(Schema.isMaxCodePoints(2000).annotate({ "expected": "a string with at most 2000 code points" })) }).annotate({ "description": "A note was written, or written again: version 2, with a revision and its links." }),
});

export const events = { NoteWritten } as const;

export const permissions = {
  "v2.NoteWritten": "note.write",
} as const;

export const skippable = {
  "v2.NoteWritten": false,
} as const;
