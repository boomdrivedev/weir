# Design

## Context

See proposal.md, Why. `weir-delivery` has seven calls: `record`,
`hand`, `confirm`, `owed`, `past`, `let_go` and `upgrade`, over a
deliverer's records, which every call reads once into a private feed. A
`weir-delivery/2` and a `weir-confirmation/2` hold a `number`. The pack's
delivery cases name a call under `[call.<name>]`, and the answers of
`owed` and `past` under `done`, `[[owed]]` and `[past]`.

The claims this design rests on:

- `weirs-delivery-form-uses-the-terms-of-message-logs@b757403180b1`,
  proposed by the design, from the user's note: the words this change
  writes.
- `names-use-the-domains-terms@343c9fac7fc5`, accepted, for the whole
  system: a field or a command uses its domain's term.
- The terms `pending@8971e144b6c9`, `dispatch@4e6af2eaec6b` and
  `trim@c7ba8710c329`, proposed by the design.
- The design's claims in the new words, each proposed:
  `a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position@da8b2a15a0dc`,
  `a-deliverys-sequence-number-and-its-readers-position-are-written-in-its-records@96f892fd4e06`,
  `a-trim-keeps-each-readers-position-and-the-logs-last-sequence-number@085aa74ff98b`,
  `a-reader-with-storage-reads-the-log-after-its-position-through-read-after@23d5916c8bb7`,
  `an-earlier-logs-positions-end-each-readers-unbroken-run@70fc7cb18433`,
  `an-answer-of-what-is-pending-says-whether-the-readers-name-is-known@b9c3b09d5195`
  and `a-delivery-is-recorded-once-per-key-and-never-changes@a24abb9cbee7`.
  Every doc comment and case cites them by these names.
- `a-deliverys-records-name-four-formats@be3acbb769d7`, accepted: the
  four formats, `weir-handover` among them, keep their names.

## Goals / Non-Goals

**Goals:**

- Each call, answer, type, record field and case field of the delivery
  form named with the decision's words.

**Non-Goals:**

- The record formats' names and majors. `weir-delivery/2` and
  `weir-confirmation/2` are this bolt's own, and no tool has written
  one, so their field takes the new word in the same major.
- The words the decision keeps: delivery, deliverer, reader, key,
  position, confirm, confirmation, `record`, `upgrade`, known and
  expired.

## Decisions

### D1. The calls, answers and types take the decision's words

| Before | Now |
|---|---|
| `owed`, `Owed`, `ReaderOwed`, `OwedDelivery` | `pending`, `Pending`, `PendingReader`, `PendingDelivery` |
| `Owed.done` | `Pending.complete` |
| `hand`, `Handed` | `dispatch`, `Dispatched` |
| `Handover`, `Record::Handover`, `HANDOVER`, `handovers` | `Dispatch`, `Record::Dispatch`, `DISPATCH`, `dispatches` |
| `past`, `Past` | `read_after`, `ReadAfter` |
| `let_go` | `trim` |
| `Number`, `Delivery::number`, `Confirmation.number` | `Sequence`, `Delivery::sequence`, `Confirmation.sequence` |
| `Confirmed::Passed`, `Handed::Passed` | `Confirmed::AlreadyConfirmed`, `Dispatched::AlreadyConfirmed` |
| the private `Feed` | the private `Log` |

`AlreadyConfirmed` is this change's own word, which the decision does
not name: a message queue answers an acknowledgement of a message
acknowledged before as already acknowledged, and the delivery lies at
or before the reader's position.

- *`Passed`, as before.* Not taken: it is the word "past" the user's
  note names.

### D2. The records spell `sequence`

A `weir-delivery/2` and a `weir-confirmation/2` spell their sequence
number as `sequence` in recutils and in JSON, directly after `key`, as
`a-deliverys-sequence-number-and-its-readers-position-are-written-in-its-records`
lists the fields. A refusal of it names `sequence`.

- *`Sequence` in recutils, as the decision's outcome says.* Not taken:
  every other field of the four records is lower case in both
  spellings, and the decision's own record claim lists `sequence`. The
  design is told of the difference.

### D3. The pack's cases take the decision's words

A case calls `[call.pending]`, `[call.dispatch]`, `[call.read_after]`
or `[call.trim]`; expects `complete`, `[[pending]]` with
`[[pending.delivery]]` and its `dispatched` ways, `[read_after]`, or a
`[position]` by its `sequence` and key; and spells `sequence` in its
records. A case named for an old word takes the new one:
`pending-in-the-order-recorded`, `dispatched-and-still-pending`,
`dispatch-at-the-position`, `dispatch-confirms-nothing`,
`dispatch-to-a-reader-not-named`, `read-after-a-position`,
`a-delivery-complete-when-every-reader-confirms`,
`a-delivery-not-complete-while-a-reader-has-not-confirmed`,
`a-sequence-number-after-a-trim`, `a-trim-keeps-each-position`,
`a-trim-of-a-delivery-not-complete` and
`an-earlier-log-loses-nothing-pending`.

### D4. A requirement whose scenarios take new names is replaced

OpenSpec's archive keeps every scenario a modified requirement held, by
its name. A requirement whose scenarios take new words is removed and
added under a name of the new words, and its scenarios' tests take the
same names.
