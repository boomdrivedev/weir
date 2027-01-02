# delivery-calls Specification

## Purpose
`record`, `hand`, `confirm` and `owed`, the calls a deliverer makes over
the records it passes in, with what each returns or refuses, and the
store seam a deliverer implements (100 to 113).

## Requirements

### Requirement: The calls are functions over the records their caller passes

`record`, `deliver`, `confirm`, `pending`, `read_after` and `prune` SHALL each answer from the events, the arguments and the times their caller passes, and from nothing else: no clock, file, store or environment. A call SHALL write no event: it returns the events to add, or names the deliveries to drop. The same events, arguments and times SHALL always give the same answer (`the-delivery-calls-are-functions-over-records-and-times`).

#### Scenario: A call made twice
- **WHEN** `pending` is called twice with the same events and the same time
- **THEN** both answers are equal, and the events passed are unchanged

### Requirement: record returns the delivery to add

`record` SHALL take the events, a key, a message, the readers, a time and a span in seconds, and SHALL return the one `weir-delivery/3` event to add, holding no number, `recorded_at` the time given and `expires_at` that time and the span. Its number SHALL be the one its store gives it.

#### Scenario: A delivery recorded for two readers
- **WHEN** `record` is called with no events, the key `place/7f3a/end/2`, readers `planner` and `reviewer`, the time `2026-11-08T10:02:00-05:00` and a span of 604800
- **THEN** it returns one `weir-delivery/3` event, naming both readers in that order, recorded at that time and expiring at `2026-11-15T10:02:00-05:00`

#### Scenario: Deliveries numbered in order
- **WHEN** `record` is called with events holding deliveries numbered 4 and 9, under a key neither holds, and its store numbers the event it returns 12
- **THEN** `pending` over the three events gives the new delivery at 12, after the other two

### Requirement: record holds a key once

Where the events hold a delivery under the key, `record` SHALL add nothing and return the delivery that stands under it, with its number, whatever the later call carries (101; core.47).

#### Scenario: One key recorded twice (S24)
- **WHEN** `record` is called with events holding a delivery numbered 3 under `place/7f3a/end/2`, the same key and another message
- **THEN** it adds nothing and returns the delivery numbered 3, with its first message

### Requirement: record refuses a delivery out of its shape

`record` SHALL refuse, naming the field: a key, a message or a reader out of C.8's shape; no reader (`readers`); a reader named twice (`readers`, naming the reader); and a span under one second (`span`) (100, 104; core.47).

#### Scenario: A delivery with no reader
- **WHEN** `record` is called with no reader
- **THEN** it is refused naming `readers`

#### Scenario: A reader named twice
- **WHEN** `record` is called with the readers `planner` and `planner`
- **THEN** it is refused naming `readers` and `planner`

#### Scenario: A span of no seconds
- **WHEN** `record` is called with a span of 0
- **THEN** it is refused naming `span`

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

### Requirement: pending marks a delivery expired at its expiry

`pending` SHALL mark a delivery expired for a reader once the time given is at or after its `expires_at`, and not expired before. It SHALL give an expired delivery as it gives one not expired (104, 111; core.49).

#### Scenario: An expired delivery for a misspelt reader (S23)
- **WHEN** `pending` is called after the expiry of a delivery naming `planer`, which no confirmation and no `weir-known/1` record names
- **THEN** it gives `planer` with that delivery marked expired, and its name not known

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

### Requirement: confirm refuses a key or a reader the records do not hold

`confirm` SHALL refuse a key no delivery of the records is under, naming `key`, and a reader the delivery does not name, naming `reader` (102; core.48).

#### Scenario: A confirmation of a key no delivery is under
- **WHEN** `confirm` is called with the key `place/0000/end/1`, which no delivery of the records is under
- **THEN** it is refused naming `key` and `place/0000/end/1`

### Requirement: A reader confirms on receipt in the call that delivers to it

Where the reader confirms on receipt, `deliver` SHALL return, after the handover, what `confirm` returns for that reader in the same answer, so the reader's position moves to that delivery.

#### Scenario: A reader that confirms on receipt
- **WHEN** `deliver` is called for the delivery numbered 1, pending for `reviewer`, a name no reader has confirmed under, by `session-start`, confirming on receipt
- **THEN** it returns a `weir-handover/1`, a `weir-confirmation/3` holding the delivery's key and a `weir-known/1` event, in that order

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

### Requirement: pending says whether a reader's name is known

`pending` SHALL say of each reader whether its name is known, from `weir-known/1` records alone (106, 111; core.50).

#### Scenario: A name stays known after its deliveries are pruned
- **WHEN** the records hold a `weir-known/1` record for `planner` and one delivery pending for it, and no confirmation by it
- **THEN** `pending` gives `planner` with its name known

### Requirement: deliver returns a handover record, which confirms nothing by itself

`deliver` SHALL take the records, a key, a reader, a way, a time and whether the reader confirms on receipt, and SHALL return a `weir-handover/1` record to add. A handover record SHALL move no position, and SHALL leave the delivery pending for its reader.

#### Scenario: A delivery by a notice
- **WHEN** `deliver` is called for a delivery pending for `planner`, by `notice`, not confirming on receipt
- **THEN** it returns one `weir-handover/1` record, and `pending` over the records with it added still gives the delivery pending for `planner`, with that handover record, and `planner`'s position where it was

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

### Requirement: read_after gives a reader with storage the deliveries after its position

`read_after` SHALL take the events, a number, and a reader or none, and SHALL give every delivery numbered after that number, in number order, each with its number, naming the reader where one is given, and the last number: that of the last event given after that number, or that number where none lies after it. It SHALL add nothing and hold no position. It SHALL refuse a reader out of its shape (`reader`).

#### Scenario: A read after a position
- **WHEN** `read_after` is called after 1 for `planner`, over deliveries numbered 1 and 3 for `planner` and 2 for `reviewer`
- **THEN** it gives the delivery numbered 3 alone, and the last number 3

#### Scenario: A read after a position for every reader
- **WHEN** `read_after` is called after 1 with no reader, over the same deliveries
- **THEN** it gives the deliveries numbered 2 and 3, in that order, and the last number 3

#### Scenario: A read after the last event
- **WHEN** `read_after` is called after 3 for `planner`, over the same deliveries
- **THEN** it gives no delivery, and the last number 3

### Requirement: A reader with storage saves the last number with its act

The last number that `read_after` gives SHALL be the position that the reader saves in its own store, in the same transaction as its act on the deliveries, and that it gives to its next `read_after` (`a-reader-keeps-its-own-position`).

#### Scenario: A reader that stops before it saves
- **WHEN** a reader whose saved position is 1 is given the delivery numbered 3, stops before its transaction, and calls `read_after` after 1 again
- **THEN** it is given the delivery numbered 3 again, and the last number 3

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

### Requirement: Every call reads the first delivery under a key

Every call SHALL read the first delivery under each key in the store's order as the delivery under it, and SHALL pass over a later delivery under that key, such as two `record` calls made before either delivery reached the store's order give (`a-delivery-is-recorded-once-per-key-and-never-changes`).

#### Scenario: Two deliveries under one key
- **WHEN** `pending` is called over deliveries numbered 2 and 4, both under `place/7f3a/end/2` for `planner`, the second with another message
- **THEN** it gives `planner` the delivery numbered 2 alone, with its first message

### Requirement: A confirmation moves a position only to a delivery before it

Every call SHALL read a confirmation as moving its reader's position only where its key names a delivery numbered before the confirmation that names its reader, and SHALL pass over any other confirmation, which moves no position.

#### Scenario: A confirmation by a reader the delivery does not name
- **WHEN** `pending` is called over a delivery numbered 1 to `planner` and a confirmation of its key by `reviewer` numbered 2
- **THEN** it gives `reviewer` no position, and the delivery pending for `planner`

### Requirement: pending gives each reader's position

`pending` SHALL give each reader's position that the events hold, one for each writer whose delivery it confirmed, by that writer, the number of the delivery its confirmation names, that key and when it was confirmed, in the order its confirmation was added.

#### Scenario: A position given
- **WHEN** `pending` is called over deliveries numbered 1 to 3, and `planner`'s confirmations of 1's key at `2026-11-08T10:40:12-05:00` and of 2's key at `2026-11-08T11:00:00-05:00`
- **THEN** it gives `planner`'s position at 2, by 2's key, at `2026-11-08T11:00:00-05:00`

### Requirement: prune names the done deliveries a deliverer's tables drop

`prune` SHALL take the events and the keys of done deliveries, and SHALL give each delivery under a key given, by its key and its number, in number order: those its deliverer's tables drop. It SHALL drop no event, and the store's log keeps every event, so each reader's position stays (`a-prune-keeps-each-readers-position-and-the-logs-last-number`).

#### Scenario: A prune of a done delivery
- **WHEN** `prune` is called for the key of the delivery numbered 5, done, to `planner` alone, whose confirmations of 4's key and then 5's the events hold
- **THEN** it gives that delivery's key and the number 5, and `pending` over the same events gives `planner`'s position at 5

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
