# Design

## Context

See proposal.md, Why. `weir-delivery` has seven calls: `record`,
`hand`, `confirm`, `owed`, `past`, `let_go` and `upgrade`, over a
deliverer's records, which every call reads once.
The pack's delivery cases name a call under `[call.<name>]`, and the
answers of `owed` and `past` under `[[owed]]` and `[past]`.

The claims this design rests on, each proposed by the design from the
user's note:

- `weirs-delivery-form-uses-the-terms-of-message-logs@9e1cb30197de`:
  the words this change writes, `pending`, `deliver`, `read_after`,
  `prune` and the log, with number and done kept.
- The terms `pending@8971e144b6c9`, `deliver@5f9180088a14` and
  `prune@771e2efb38c4`.
- The claims in those words, which every doc comment and case cites:
  `a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position@5bed5cf38a25`,
  `a-prune-keeps-each-readers-position-and-the-logs-last-number@1ab72cbf8830`,
  `a-reader-with-storage-reads-the-log-after-its-position-through-read-after@c00886b004e7`,
  `an-earlier-logs-positions-end-each-readers-unbroken-run@373004218577`,
  `an-answer-of-what-is-pending-says-whether-the-readers-name-is-known@4608b88358c9`,
  `a-deliverys-number-and-its-readers-position-are-written-in-its-records@b9ed9c8f8fdc`,
  `a-delivery-is-recorded-once-per-key-and-never-changes@bf954ab047a5`,
  `a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown@3c6c09b584ce`
  and `flumes-and-sluices-inboxes-share-one-delivery-form-and-one-crate-in-weir@32149491a4d8`.
  Their prose says "pending", and this change's does too.

`names-use-the-domains-terms@343c9fac7fc5`, accepted, for the whole
system, is the rule the decision keeps. `a-deliverys-records-name-four-formats@be3acbb769d7`,
accepted, keeps the four formats' names, `weir-handover` among them.

## Goals / Non-Goals

**Goals:**

- Each call, answer, type and case field of the delivery form named
  with the decision's words.

**Non-Goals:**

- The record formats, their fields and their majors.
- The words the decision keeps: delivery, deliverer, reader, key,
  number, position, confirm, confirmation, done, `record`, `upgrade`,
  known and expired.

## Decisions

### D1. The calls and answers take the decision's words

| Before | Now |
|---|---|
| `owed`, `Owed`, `ReaderOwed`, `OwedDelivery` | `pending`, `Pending`, `PendingReader`, `PendingDelivery` |
| `hand`, `Handed` | `deliver`, `Delivered` |
| `past`, `Past` | `read_after`, `ReadAfter` |
| `let_go` | `prune` |
| `Confirmed::Passed`, `Handed::Passed` | `Confirmed::AlreadyConfirmed`, `Delivered::AlreadyConfirmed` |
| the private `Feed` | the private `Log` |

`AlreadyConfirmed` is this change's own word, which the decision does
not name: a message queue answers an acknowledgement of a message
acknowledged before as already acknowledged, and the delivery lies at
or before the reader's position.

- *`Passed`, as before.* Not taken: it is the word "past" the user's
  note names.

### D2. A `weir-handover/1` stays a handover record

The term `deliver` replaces the words "hand over" and "hand-over". The
format keeps its name, so its Rust type stays `Handover`, and the docs
and specs call one a handover record: the record `deliver` returns.

### D3. The pack's cases take the decision's words

A case calls `[call.pending]`, `[call.deliver]`, `[call.read_after]` or
`[call.prune]`, and expects `[[pending]]` with `[[pending.delivery]]`
and its `delivered` ways, or `[read_after]`. A case named for an old
word takes the new one: `pending-in-the-order-recorded`,
`delivered-and-still-pending`, `deliver-at-the-position`,
`deliver-confirms-nothing`, `deliver-to-a-reader-not-named`,
`read-after-a-position`, `a-number-after-a-prune`,
`a-prune-keeps-each-position`, `a-prune-of-a-delivery-not-done` and
`an-earlier-log-loses-nothing-pending`.

### D4. A requirement whose scenarios take new names is replaced

OpenSpec's archive keeps every scenario a modified requirement held, by
its name. A requirement whose scenarios take new words is removed and
added under a name of the new words, and its scenarios' tests take the
same names.
