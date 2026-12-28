// Written by `weir schema gen` from version 1 of the store's schema. Do not edit it by hand.
import { Events, Schema } from "@livestore/livestore";

// A date-time as each end's check of an event reads `format: "date-time"`.
const isDateTime = Schema.makeFilter((text: string) => {
  const found = /^(\d{4})-(\d\d)-(\d\d)[Tt](\d\d):(\d\d):(\d\d)(?:\.\d+)?(?:[Zz]|([+-])(\d\d):(\d\d))$/.exec(text);
  if (found === null) return false;
  const part = (group: number): number => Number(found[group] ?? 0);
  const year = part(1), month = part(2), day = part(3), hour = part(4), minute = part(5), second = part(6);
  const leap = year % 4 === 0 && (year % 100 !== 0 || year % 400 === 0);
  const days = [31, leap ? 29 : 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][month - 1] ?? 0;
  if (day < 1 || day > days || hour > 23 || minute > 59 || second > 60 || part(8) > 23 || part(9) > 59) return false;
  const offset = (found[7] === "-" ? -1 : 1) * (part(8) * 60 + part(9));
  return second < 60 || (hour * 60 + minute - offset + 1440) % 1440 === 1439;
}, { expected: "a date-time of RFC 3339" });
const Note_id = Schema.String.annotate({ "description": "A note's identity." }).check(Schema.isPattern(new globalThis.RegExp("^note-[0-9a-f]{8}$", "u")).annotate({ "expected": "a string matching the RegExp ^note-[0-9a-f]{8}$", "identifier": "note_id" }));
type Note_id = string;
const Body = Schema.Union([Schema.Struct({ "kind": Schema.Literal("plain"), "text": Schema.String.check(Schema.isMinLength(1).annotate({ "expected": "a value with a length of at least 1" })).check(Schema.isMaxCodePoints(2000).annotate({ "expected": "a string with at most 2000 code points" })) }), Schema.Struct({ "caption": Schema.optionalKey(Schema.String), "kind": Schema.Literal("link"), "url": Schema.String.check(Schema.isPattern(new globalThis.RegExp("^https?:\\/\\/", "u")).annotate({ "expected": "a string matching the RegExp ^https?:\\/\\/" })) })], { mode: "oneOf" }).annotate({ "description": "A note's body: plain text, or a link.", "identifier": "body" });
type Body = { readonly "kind": "plain", readonly "text": string } | { readonly "caption"?: string, readonly "kind": "link", readonly "url": string };
const Tag = Schema.Literals(["urgent", "later", "done"]).annotate({ "description": "A tag a note carries.", "identifier": "tag" });
type Tag = "urgent" | "later" | "done";

export const NoteArchived = Events.synced({
  name: "v1.NoteArchived",
  schema: Schema.Struct({ "id": Schema.suspend((): Schema.Codec<Note_id> => Note_id).annotate({ "description": "The note archived." }), "note": Schema.optionalKey(Schema.String.check(Schema.isMaxCodePoints(500).annotate({ "expected": "a string with at most 500 code points" }))), "reason": Schema.Literals(["done", "duplicate", "spam"]) }).annotate({ "description": "A note was archived." }),
});

export const NoteWritten = Events.synced({
  name: "v1.NoteWritten",
  schema: Schema.Struct({ "author": Schema.Struct({ "email": Schema.optionalKey(Schema.String.check(Schema.isPattern(new globalThis.RegExp("^[^@\\s]+@[^@\\s]+$", "u")).annotate({ "expected": "a string matching the RegExp ^[^@\\s]+@[^@\\s]+$" }))), "name": Schema.String.check(Schema.isMinLength(1).annotate({ "expected": "a value with a length of at least 1" })) }), "body": Body, "id": Note_id, "labels": Schema.Record(Schema.String, Schema.String), "pinned": Schema.Boolean, "summary": Schema.optionalKey(Schema.String), "tags": Schema.Array(Tag).check(Schema.isMinLength(1).annotate({ "expected": "a value with a length of at least 1" })).check(Schema.isMaxLength(8).annotate({ "expected": "a value with a length of at most 8" })), "title": Schema.Union([Schema.String.check(Schema.isMaxCodePoints(200).annotate({ "expected": "a string with at most 200 code points" })), Schema.Null]), "weight": Schema.Finite.check(Schema.isGreaterThan(0).annotate({ "expected": "a value greater than 0" })).check(Schema.isLessThan(1).annotate({ "expected": "a value less than 1" })), "words": Schema.Int.check(Schema.isGreaterThanOrEqualTo(0).annotate({ "expected": "a value greater than or equal to 0" })).check(Schema.isLessThanOrEqualTo(1000000).annotate({ "expected": "a value less than or equal to 1000000" })), "written_at": Schema.String.annotate({ "format": "date-time" }).check(isDateTime) }).annotate({ "title": "A note written", "description": "A note was written, or written again." }),
});

export const events = { NoteArchived, NoteWritten } as const;

export const permissions = {
  "v1.NoteArchived": "note.archive",
  "v1.NoteWritten": "note.write",
} as const;

export const skippable = {
  "v1.NoteArchived": true,
  "v1.NoteWritten": false,
} as const;
