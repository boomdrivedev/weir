# Spec Delta

## ADDED Requirements

### Requirement: A reader has one position for each writer

Every call SHALL keep a reader's position for each pair of reader and writer, and SHALL hold a delivery against the position of its own writer alone. A delivery's writer SHALL be that of the first event under its key. A delivery that settles before a confirmed one of another writer SHALL stay pending. `read_after` SHALL count one number over the deliveries of all writers.

#### Scenario: Another writer's delivery before a confirmed one
- **WHEN** a delivery of the writer `local` is confirmed by `planner`, and a delivery of the writer `lead` to `planner` then settles before it
- **THEN** `pending` gives `planner` the lead's delivery, lists the local one done and gives the position at the local one; and once `planner` confirms the lead's too, it gives one position for each writer

#### Scenario: A prune while another writer's delivery is pending
- **WHEN** `prune` is called for the key of a confirmed delivery of `local`, while an earlier delivery of `lead` to the same reader is pending
- **THEN** it gives the delivery of `local`; and called for both keys, it is refused naming `keys`, the lead's key and the reader

#### Scenario: A read after a number over two writers
- **WHEN** `read_after` is called after 1, over deliveries numbered 1 and 3 of `lead` and 2 of `local`
- **THEN** it gives the deliveries numbered 2 and 3, each with its writer, and the last number 3

### Requirement: A key that two writers recorded is confirmed alone

Where two writers recorded a key before its confirmation, the confirmation SHALL take that key alone and SHALL move no position. The delivery SHALL then be confirmed for that reader in every call, and `confirm` and `deliver` SHALL say its writer, its number, its key and when. An event of a second writer that settles after the confirmation SHALL move no position back.

#### Scenario: A key that two writers recorded
- **WHEN** `lead` recorded `early` and then `both`, `local` recorded `mine` and then `both`, and `planner` confirms `both`
- **THEN** `pending` gives `planner` `early` and `mine`, lists `both` done and gives no position; and a second `confirm` of `both` adds nothing

#### Scenario: A second writer after the confirmation
- **WHEN** `planner` confirms a key that `local` alone recorded, and a delivery of `lead` under that key then settles after the confirmation
- **THEN** `pending` gives what it gave before

### Requirement: A second writer's record put before a confirmation leaves that key alone confirmed

Where a second writer's record of a confirmed key settles before the confirmation, the key SHALL count as one that two writers recorded. An earlier delivery that was confirmed only through that key SHALL be pending again, and one with a confirmation of its own SHALL stay done.

#### Scenario: A second writer put before the confirmed record
- **WHEN** `local` recorded `own`, `early` and `both`, `planner` confirmed `own` and then `both`, and a delivery of `lead` under `both` then settles before them
- **THEN** `pending` gives `planner` `early` again, lists `both` and `own` done, and gives the position at `own`

## MODIFIED Requirements

### Requirement: pending gives every delivery a reader has not confirmed

`pending` SHALL take the events and a time, and SHALL give each reader every delivery naming it whose number lies after that reader's position among the deliveries of the same writer, in number order, each with its number, its writer and each handover of it to that reader. Every delivery of a writer for whom the reader has no position SHALL be pending for it. It SHALL leave out nothing after a position but a key confirmed alone (`a-reader-keeps-its-own-position`).

#### Scenario: Deliveries in the order recorded
- **WHEN** the events hold three deliveries for `planner`, recorded in the order `c`, `a`, `b` and so numbered 2, 5 and 9 by the store
- **THEN** `pending` gives them to `planner` in the order `c`, `a`, `b`, at 2, 5 and 9

#### Scenario: A delivery one reader has confirmed
- **WHEN** the events hold a delivery numbered 1 for `planner` and `reviewer`, and a confirmation of its key by `planner` alone, so `planner`'s position is at 1
- **THEN** `pending` gives the delivery pending for `reviewer`, not for `planner`, and does not list it done

#### Scenario: A later key passes the earlier
- **WHEN** the events hold deliveries numbered 3 and 5 for `planner`, and `planner`'s confirmation of 5's key
- **THEN** `pending` gives `planner` neither delivery, and lists both done

### Requirement: pending lists the deliveries done

`pending` SHALL list every delivery each of whose readers has confirmed it, by its position among the deliveries of that writer or alone, in number order, and SHALL give it to no reader.

#### Scenario: A delivery done when every reader confirms (S22)
- **WHEN** the records hold a delivery numbered 1 for `planner` and `reviewer`, a handover record to `planner`, and a confirmation of it by each
- **THEN** `pending` gives neither reader that delivery, and lists it done

### Requirement: confirm returns the confirmation to add

`confirm` SHALL take the events, a key, a reader and a time, and SHALL return a `weir-confirmation/3` event to add, holding the key and no number: the reader's position among the deliveries of that delivery's writer moves to its number, but for a key that two writers recorded. Where no `weir-known/1` event names the reader, it SHALL return one beside it, `known_at` the time given. It SHALL confirm an expired delivery as one not expired.

#### Scenario: A reader confirms by its key
- **WHEN** `confirm` is called for `planner` on the delivery numbered 2, which names it, the name not yet known
- **THEN** it returns a `weir-confirmation/3` holding that delivery's key and a `weir-known/1` event for `planner`, and `pending` over the events with them added gives `planner`'s position at 2

#### Scenario: An expired delivery confirmed
- **WHEN** `confirm` is called for `planner` after the delivery's expiry
- **THEN** it returns the confirmation, and `pending` over the events with it added gives the delivery to `planner` no more

### Requirement: A deliverer's store is a seam of two calls

`weir-delivery` SHALL define the store a deliverer implements as two calls: `read`, giving every event the store holds in its settled order, each with its number there and its writer; and `add`, committing the events given after the others, every one or none, each saying why where it failed, which the store numbers after every event it holds. A store SHALL drop no event from what `read` gives. `weir-delivery` SHALL implement no store.

#### Scenario: A store implemented outside the crate
- **WHEN** a test implements the store over a list of its own, numbering each event it adds 10 past the one before
- **THEN** the pack's run takes it as a store, adding to it and reading it back

### Requirement: A position moves forward only

Where the delivery under the key lies at or before the reader's position among the deliveries of its writer, `confirm` SHALL add nothing and say where the position is: its writer, its number, its key and when it moved there (`a-reader-keeps-its-own-position`).

#### Scenario: A confirmation at or before the position (S24)
- **WHEN** `confirm` is called for `planner` on the delivery numbered 1, and `planner`'s position is at 2
- **THEN** it adds nothing and says that `planner`'s position is at 2, with 2's key and when it moved there

### Requirement: pending reads each record once

`pending` SHALL read each record its caller passes once, and SHALL find each reader's position by its reader and writer and a delivery's handover records by its key and reader, so its cost grows with the records and not with their square; and it SHALL give each delivery's handover records to a reader in the order added.

#### Scenario: Handover records of two deliveries interleaved

- **WHEN** `pending` is called over two deliveries, `a` to `planner` and `reviewer` and `b` to `planner`, whose handover records by `notice` and then by `wake` interleave
- **THEN** it gives `planner` `a` then `b`, each with its own two handover records, `notice` then `wake`, and `reviewer` `a` with its one

### Requirement: deliver adds nothing at or before a position, and refuses a reader not named

Where the delivery under the key lies at or before the reader's position among the deliveries of its writer, `deliver` SHALL add nothing and say where the position is. It SHALL refuse a key no delivery is under (`key`), a reader the delivery does not name (`reader`) and a way out of its shape (`by`).

#### Scenario: A delivery at or before the position
- **WHEN** `deliver` is called for `planner` on the delivery numbered 1, and `planner`'s position is at 1
- **THEN** it adds nothing and says that `planner`'s position is at 1

#### Scenario: A delivery to a reader it does not name
- **WHEN** `deliver` is called for `stranger` on a delivery naming `planner` alone
- **THEN** it is refused naming `reader` and `stranger`

### Requirement: prune refuses a delivery not done

`prune` SHALL refuse a key out of its shape or one no delivery is under, naming `keys` and the key, and a key whose delivery is not done, naming `keys`, the key and a reader whose position among the deliveries of its writer lies before it.

#### Scenario: A prune of a delivery a reader has not confirmed
- **WHEN** `prune` is called for the key of a delivery numbered 2 to `planner` and `reviewer`, and `reviewer`'s position is at 1
- **THEN** it is refused naming `keys`, the key and `reviewer`

### Requirement: Every call counts each event at the number its store gives it

Every call SHALL take each event with its number in its store's settled order and its writer, the LiveStore client that committed it, and SHALL count a delivery at that number, whatever numbers lie between. It SHALL make no number. It SHALL refuse events whose numbers do not rise in the order given, or a number of 0, naming `number` (`a-reader-keeps-its-own-position`).

#### Scenario: Numbers that skip
- **WHEN** `pending` is called over deliveries numbered 4 and 9 for `planner`, and `planner`'s confirmation of 4's key numbered 11
- **THEN** it gives `planner`'s position at 4, and the delivery numbered 9 pending for `planner`

#### Scenario: A number given twice
- **WHEN** `pending` is called over two events each numbered 2
- **THEN** it is refused naming `number` and 2

### Requirement: pending gives each reader's position

`pending` SHALL give each reader's position that the events hold, one for each writer whose delivery it confirmed, by that writer, the number of the delivery its confirmation names, that key and when it was confirmed, in the order its confirmation was added.

#### Scenario: A position given
- **WHEN** `pending` is called over deliveries numbered 1 to 3, and `planner`'s confirmations of 1's key at `2026-11-08T10:40:12-05:00` and of 2's key at `2026-11-08T11:00:00-05:00`
- **THEN** it gives `planner`'s position at 2, by 2's key, at `2026-11-08T11:00:00-05:00`
