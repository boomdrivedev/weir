# Proposal

## Why

The user, 2026-12-08, in the design pane: "Seriously annoyed at this
implementation. If I understand it correctly, it seems like storing
these deliveries and overwriting them means we are not properly using
the live store design: hosts no longer track their own deliveries.
Instead the clients keep the sequence number and then ask for new
things after the new sequence".

`weir-delivery` numbers each delivery in a log of its own, and a
deliverer keeps that log as a file, a document or a branch beside its
store. On deneb, a release that could not read the document wrote it
again from 1, and every reader's position was lost. Boom now holds that
each delivery, handover and confirmation is an event of its tool's
store, counted in the store's settled order, and that no tool keeps a
log of deliveries beside its store
(`flumes-and-sluices-inboxes-share-one-delivery-form-and-one-crate-in-weir@752e18fde580`,
`a-deliverys-records-name-four-formats@96a18c0cc247`,
`a-reader-keeps-its-own-position@17a93cd4be84`). flume and sluice take
the crate when their changes move their weir pin, so the crate changes
first.

## What Changes

- **BREAKING** The form's four records are the four events of a
  delivery, each the arguments of one event of its tool's store: a
  delivery, a handover, a confirmation and a known name. A delivery's
  event and a confirmation's event hold no number. The formats are
  `weir-delivery/3`, `weir-handover/1`, `weir-confirmation/3` and
  `weir-known/1`.
- **BREAKING** Every call takes the events its caller reads from its
  store, each with its number in the store's settled order, and counts
  a delivery at that number. No call makes a number. A reader's
  position is the number of the delivery its confirmation names by
  key.
- **BREAKING** `record` returns the delivery's event with no number,
  or the delivery that stands under a held key with its number.
- **BREAKING** `pending` gives no last number. `read_after` gives as
  its last number the number of the last event given after the
  position.
- **BREAKING** `prune` names the done deliveries that a deliverer's
  tables drop, by key and number. The store's log keeps every event,
  and no call is given fewer events after a prune.
- **BREAKING** `upgrade` and the earlier majors (`weir-delivery/1`,
  `weir-delivery/2`, `weir-confirmation/1`, `weir-confirmation/2`) are
  gone. A record of one is refused, naming `format`.
- **BREAKING** The store seam reads the store's events with their
  numbers in its settled order, and adds events that the store
  numbers.
- The pack's delivery cases name no number in their events. A number
  in a case is a place in the store's order, which the run maps to the
  store's own numbers. The pack's tests run the cases through a store
  whose numbers skip, as a tool's store numbers its other events
  between deliveries.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `delivery-calls`: the calls over a store's numbered events, the
  position by a confirmation's key, `record` with no number, `prune`
  naming the done deliveries, the store seam over numbered events, and
  no earlier log.
- `delivery-records`: the four events with no number in a delivery or
  a confirmation, their majors, and no earlier major read.
- `delivery-cases`: a case's events with no number, a number as a
  place in the store's order, `prune`'s answer, and the cases that
  hold A.14 now.

## Impact

- `crates/weir-delivery`: its events, its calls and answers, the store
  seam, its two spellings, its tests and its `Cargo.toml` description.
  `upgrade` and the earlier majors are removed.
- `crates/weir-pack/src/delivery.rs`, its tests, and every case under
  `pack/delivery/`.
- flume and sluice read and commit their deliveries as events of their
  own stores when their changes move their weir pin. Each tool's store
  schema holds the four events with the fields `weir-delivery` gives.
