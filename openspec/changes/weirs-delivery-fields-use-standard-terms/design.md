# Design

## Context

See proposal.md, Why. `weir-delivery` has seven calls: `record`,
`hand`, `confirm`, `owed`, `past`, `let_go` and `upgrade`. The pack's
delivery cases name a call under `[call.<name>]`, and the answers of
`owed` and `past` under `[[owed]]` and `[past]`.

The claims this design rests on:

- `names-use-the-domains-terms@343c9fac7fc5`, accepted, for the whole
  system: the rule this change keeps.
- `a-reader-keeps-its-own-position@d51065348f25`, accepted: a reader
  asks for the events after its saved position. `read_after` takes its
  name from these words.
- `a-deliverys-records-name-four-formats@be3acbb769d7`, accepted: the
  four formats, `weir-handover` among them, keep their names.
- `a-delivery-is-owed-to-a-reader-while-it-lies-past-the-readers-position@3e1f6cbd223e`,
  proposed by the design: the rule the calls hold. Its words are prose,
  not a call's name, and this change leaves it.
- `weirs-delivery-calls-use-message-queue-terms`, proposed with this
  change: the names below.
- `a-reader-with-storage-reads-its-feed-through-read-after` and
  `a-prune-keeps-each-readers-position-and-the-feeds-last-number`,
  proposed with this change: the claims of `read_after` and `prune`.
  Each takes the place of the withdrawn draft named for `past` or
  `let_go`.
- `a-delivery-is-recorded-once-per-key-and-never-changes` and
  `a-deliverys-number-and-its-readers-position-are-written-in-its-records`:
  new drafts that name `prune` where the drafts before named `let_go`.

## Goals / Non-Goals

**Goals:**

- Each call, answer and case field of the delivery form named with a
  word that message queues use in the same meaning.

**Non-Goals:**

- The record formats and their fields. `weir-handover/1` stays the
  record of a delivery to one reader, and its Rust type stays
  `Handover`.
- The prose of the claims. "Owed" in a claim says what a pending
  delivery is, and names no call or field.
- `record`, `confirm`, `upgrade`, a position, a number, `done` and
  `last`, which are the domain's words already.

## Decisions

### D1. The calls take message-queue terms

| Before | Now | The domain's use |
|---|---|---|
| `owed`, `Owed`, `ReaderOwed`, `OwedDelivery` | `pending`, `Pending`, `PendingReader`, `PendingDelivery` | a message delivered or not, not yet acknowledged, as in Redis's `XPENDING`; flume says an end is pending for a recipient |
| `hand`, `Handed` | `deliver`, `Delivered` | a broker delivers a message to a consumer, which then acknowledges it |
| `past`, `Past` | `read_after`, `ReadAfter` | a consumer reads the events after its saved position |
| `let_go` | `prune` | remove the entries that no reader needs |
| `Confirmed::Passed`, `Handed::Passed` | `AlreadyConfirmed` | an acknowledgement of a message acknowledged before |

The pack's case fields follow: `[call.pending]` and `[[pending]]`,
`[call.deliver]` and `delivered = [<ways>]`, `[call.read_after]` and
`[read_after]`, `[call.prune]`. A case named for an old word takes the
new one: `pending-in-the-order-recorded`,
`delivered-and-still-pending`, `deliver-at-the-position`,
`deliver-confirms-nothing`, `deliver-to-a-reader-not-named`,
`read-after-a-position`, `a-prune-keeps-each-position`,
`a-prune-of-a-delivery-not-done`, `a-number-after-a-prune` and
`an-earlier-feed-loses-nothing-pending`.

- *Kafka's words: `poll`, `commit` and an offset.* Not taken: they also
  rename `confirm` and a position, the accepted claims' words, which
  the note did not name.
- *`fetch` for `past`.* Not taken: the family uses "fetch" for a git
  fetch (`clients-never-fetch-or-start-a-tool@8aa9c57f19b2`).
- *`dispatch` or `send` for `hand`.* Not taken: Boomdrive's cloud names
  an agent "dispatch", and "send" says nothing of the reader's
  acknowledgement that follows a delivery.
- *A `weir-delivered/1` record in place of `weir-handover/1`.* Not
  taken: a new format for each record flume and sluice hold, against
  the accepted four formats, for a name no caller types.

### D2. Boom's drafts take the new names

The drafts that name a renamed call change with it. A claim's name that
holds a renamed call takes a new name: its draft is withdrawn, and the
new claim says the same with the new call.
