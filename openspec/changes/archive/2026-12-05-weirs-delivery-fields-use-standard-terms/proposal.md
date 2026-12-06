# Proposal

## Why

The user, 2026-12-05, on the review of the change
`weirs-deliveries-are-owed-past-each-readers-position` (batch 79): "A
lot of these field names, like "owed," "hand," "past," and "let go,"
are very jargony. Could you please use actual software terms?"

The design answered with
`weirs-delivery-form-uses-the-terms-of-message-logs`: the delivery form
uses the terms of message logs, and weir-delivery's calls, types,
answers, tests and pack cases use them. flume and sluice take
`weir-delivery`'s calls when their changes move their weir pin, so the
words change before they do.

## What Changes

- **BREAKING** `owed` is `pending`: each reader's pending deliveries,
  every done delivery, each reader's position and the log's last
  number. Its answer is `Pending`, with `PendingReader` and
  `PendingDelivery`.
- **BREAKING** `hand` is `deliver`: it returns the `weir-handover/1`
  record of a delivery given to one reader by a way, and, where the
  reader confirms on receipt, the confirmation with it. Its answer is
  `Delivered`.
- **BREAKING** `past` is `read_after`, giving `ReadAfter`.
- **BREAKING** `let_go` is `prune`.
- **BREAKING** The answer of `confirm` or `deliver` where the delivery
  lies at or before the reader's position is `AlreadyConfirmed`.
- A deliverer's records are its log, in docs and in the specs.
- The pack's delivery cases call `pending`, `deliver`, `read_after` and
  `prune`, expect `[[pending]]` with its `delivered` ways and
  `[read_after]`, and the cases named for an old word take the new one.
- The record formats keep their names and fields.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `delivery-calls`: the calls `pending`, `deliver`, `read_after` and
  `prune`, and a deliverer's log.
- `delivery-records`: a handover record and a log in the scenarios.
- `delivery-cases`: a case's call and its expected answer take the new
  words, and so do the cases named for an old word.

## Impact

- `crates/weir-delivery`: its public calls and answers, its docs, its
  tests and its `Cargo.toml` description.
- `crates/weir-pack/src/delivery.rs`, its tests, and the cases under
  `pack/delivery/`.
- flume and sluice call the new names when their changes move their
  weir pin.
