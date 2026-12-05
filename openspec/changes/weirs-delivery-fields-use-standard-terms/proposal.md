# Proposal

## Why

The user, 2026-12-05, on the review of the change
`weirs-deliveries-are-owed-past-each-readers-position` (batch 79): "A
lot of these field names, like "owed," "hand," "past," and "let go,"
are very jargony. Could you please use actual software terms?"

The design answered with
`weirs-delivery-form-uses-the-terms-of-message-logs@b757403180b1`: the
delivery form uses the terms of message logs, and weir-delivery's
calls, types, fields, tests and pack cases use them. flume and sluice
take `weir-delivery`'s calls when their changes move their weir pin, so
the words change before they do.

## What Changes

- **BREAKING** `owed` is `pending`: each reader's pending deliveries,
  every complete delivery, each reader's position and the log's last
  sequence number. Its answer is `Pending { readers, complete,
  positions, last }`, with `PendingReader` and `PendingDelivery`.
- **BREAKING** `hand` is `dispatch`: it returns the dispatch of a
  delivery to one reader by a way, and, where the reader confirms on
  receipt, the confirmation with it. Its answer is `Dispatched`. A
  `weir-handover/1` record reads as a `Dispatch`.
- **BREAKING** `past` is `read_after`, giving `ReadAfter`.
- **BREAKING** `let_go` is `trim`.
- **BREAKING** A delivery's and a confirmation's `number` is its
  `sequence`, in `weir-delivery/2` and `weir-confirmation/2`, in both
  spellings, and a refusal of it names `sequence`.
- **BREAKING** The answer of `confirm` or `dispatch` where the delivery
  lies at or before the reader's position is `AlreadyConfirmed`.
- The pack's delivery cases call `pending`, `dispatch`, `read_after`
  and `trim`, expect `complete`, `[[pending]]` with its `dispatched`
  ways, `[read_after]` and a `[position]` by its `sequence`, and the
  cases named for an old word take the new one.
- The record formats keep their names and their majors.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `delivery-calls`: the calls `pending`, `dispatch`, `read_after` and
  `trim`, a log and its sequence numbers, and a complete delivery.
- `delivery-records`: the `sequence` field of `weir-delivery/2` and
  `weir-confirmation/2`, and a dispatch's record.
- `delivery-cases`: a case's call, its expected answer and its records
  take the new words, and so do the cases named for an old word.

## Impact

- `crates/weir-delivery`: its public calls, answers, types and record
  fields, its docs, its tests and its `Cargo.toml` description.
- `crates/weir-pack/src/delivery.rs`, its tests, and the cases under
  `pack/delivery/`.
- flume and sluice call the new names, and spell the `sequence` field,
  when their changes move their weir pin. Neither has written a
  `weir-delivery/2` or a `weir-confirmation/2` record.
