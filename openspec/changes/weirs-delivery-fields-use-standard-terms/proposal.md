# Proposal

## Why

The user, 2026-12-05, on the review of the change
`weirs-deliveries-are-owed-past-each-readers-position` (batch 79): "A
lot of these field names, like "owed," "hand," "past," and "let go,"
are very jargony. Could you please use actual software terms?"

`names-use-the-domains-terms@343c9fac7fc5`, accepted for the whole
system, says a tool names a command, an argument, a field or a table
heading with the terms of its domain. A delivery is a message in a
queue, and message queues have names for each of these acts. flume and
sluice take `weir-delivery`'s calls when their changes move their weir
pin, so the names change before they do.

## What Changes

- **BREAKING** `owed` is `pending`: each reader's pending deliveries,
  every delivery done, each reader's position and the feed's last
  number. Its answer is `Pending`, with `PendingReader` and
  `PendingDelivery`.
- **BREAKING** `hand` is `deliver`: it records the delivery of a
  delivery to one reader by a way, and, where the reader confirms on
  receipt, the confirmation with it. Its answer is `Delivered`.
- **BREAKING** `past` is `read_after`: every delivery numbered after a
  position, and the feed's last number. Its answer is `ReadAfter`.
- **BREAKING** `let_go` is `prune`: the records that stay once a
  deliverer prunes its done deliveries.
- **BREAKING** The answer of `confirm` or `deliver` where the delivery
  lies at or before the reader's position is `AlreadyConfirmed`.
- The pack's delivery cases name the calls `pending`, `deliver`,
  `read_after` and `prune`, expect `[[pending]]`, `delivered` and
  `[read_after]`, and the cases named for the old words take the new.
- The record formats and their fields do not change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `delivery-calls`: the calls `pending`, `deliver`, `read_after` and
  `prune` in place of `owed`, `hand`, `past` and `let_go`.
- `delivery-cases`: a case's call and its expected answer take the new
  names, and so do the cases named for the old words.

## Impact

- `crates/weir-delivery`: its public calls and answers, its docs, its
  tests and its `Cargo.toml` description.
- `crates/weir-pack/src/delivery.rs`, its tests, and the cases under
  `pack/delivery/`.
- flume and sluice call the new names when their changes move their
  weir pin.
