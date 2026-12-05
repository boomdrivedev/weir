# Proposal

## Why

`a-reader-keeps-its-own-position@d51065348f25`, accepted for the whole
system, makes flume's and sluice's deliveries positions: a reader asks
for what lies past its saved position, and the writer keeps no list of
what each reader still owes. `weir-delivery`, the one delivery form the
two tools share
(`flumes-and-sluices-inboxes-share-one-delivery-form-and-one-crate-in-weir@4a7559e71597`),
still keeps a confirmation of each key by each reader, and owes a
delivery until its reader confirms that key. flume's change
`flumes-deliveries-are-each-readers-own-position` and sluice's change
`sluices-inbox-is-each-readers-own-position` wait on weir's form moving
to positions, so the form moves first, here.

## What Changes

- **BREAKING** A delivery takes the next number of its deliverer's
  feed when `record` records it, and its record, `weir-delivery/2`,
  holds that number.
- **BREAKING** A confirmation names the last delivery its reader took,
  by its key, and holds that delivery's number: the reader's position,
  `weir-confirmation/2`. A reader is owed each delivery naming it whose
  number lies past its position. A confirmation at or before the
  position adds nothing and says where the position is.
- **BREAKING** `owed` gives each reader the deliveries naming it past
  its position, in number order, each reader's position and the feed's
  last number. A delivery is done once every reader it names has its
  position at or past it.
- `hand` moves no position. A hand-over of a delivery at or before its
  reader's position adds nothing and says where the position is.
- `past` gives a reader with storage of its own every delivery past the
  position it gives, naming it where it names itself, and the feed's
  last number. It holds no position.
- `let_go` gives the records that stay once the deliverer lets go of
  done deliveries: each reader's position and the feed's last number
  stay.
- A deliverer's records of the earlier majors, `weir-delivery/1` and
  `weir-confirmation/1`, are read and spelled back as written, and every
  call reads them numbered in their order, each reader's position at the
  end of its unbroken run of confirmed deliveries. `upgrade` gives them
  in the current majors.
- The pack's delivery cases are written in the new majors, and new
  cases hold the numbers, positions, the read past a position, the
  let-go and an earlier feed.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `delivery-records`: a delivery holds its number and a confirmation
  holds its reader's position, in new majors, and the earlier majors
  are read, spelled back and upgraded.
- `delivery-calls`: `record` numbers, `confirm` and `hand` move and
  report positions, `owed` reads past positions, and `past`, `let_go`
  and `upgrade` join the calls.
- `delivery-cases`: the cases' records take the new majors, a case may
  call `past` and `let_go`, expect a position, a read past a position
  or the records kept, and the cases hold numbers, positions and an
  earlier feed.

## Impact

- `crates/weir-delivery`: its records, both spellings, every call, the
  store seam's words, its tests and its `Cargo.toml` description.
- `crates/weir-pack/src/delivery.rs` and its tests, and every case
  under `pack/delivery/`.
- flume and sluice take the new form when their changes move their weir
  pin; each tool's records of the earlier majors read through weir. A
  deliverer that drops or moves a record by itself writes `upgrade`'s
  answer first.
