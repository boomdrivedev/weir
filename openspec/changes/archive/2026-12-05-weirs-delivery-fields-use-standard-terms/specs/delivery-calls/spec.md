## RENAMED Requirements

- FROM: `### Requirement: owed gives every delivery a reader has not confirmed`
- TO: `### Requirement: pending gives every delivery a reader has not confirmed`

- FROM: `### Requirement: owed marks a delivery past its expiry expired`
- TO: `### Requirement: pending marks a delivery expired at its expiry`

- FROM: `### Requirement: owed lists the deliveries done`
- TO: `### Requirement: pending lists the deliveries done`

- FROM: `### Requirement: A reader confirms on receipt in the call that hands it over`
- TO: `### Requirement: A reader confirms on receipt in the call that delivers to it`

- FROM: `### Requirement: owed gives each reader's position and the feed's last number`
- TO: `### Requirement: pending gives each reader's position and the log's last number`

## MODIFIED Requirements

### Requirement: The calls are functions over the records their caller passes

`record`, `deliver`, `confirm`, `pending`, `read_after`, `prune` and `upgrade` SHALL each answer from the records, the arguments and the times their caller passes, and from nothing else: no clock, file, store or environment. A call SHALL write no record: it returns the records to add, or those that stay. The same records, arguments and times SHALL always give the same answer (`the-delivery-calls-are-functions-over-records-and-times`).

#### Scenario: A call made twice
- **WHEN** `pending` is called twice with the same records and the same time
- **THEN** both answers are equal, and the records passed are unchanged

### Requirement: record returns the delivery to add

`record` SHALL take the records, a key, a message, the readers, a time and a span in seconds, and SHALL return the one `weir-delivery/2` record to add, numbered one past the log's last number, `recorded_at` the time given and `expires_at` that time and the span.

#### Scenario: A delivery recorded for two readers
- **WHEN** `record` is called with no records, the key `place/7f3a/end/2`, readers `planner` and `reviewer`, the time `2026-11-08T10:02:00-05:00` and a span of 604800
- **THEN** it returns one `weir-delivery/2` record numbered 1, naming both readers in that order, recorded at that time and expiring at `2026-11-15T10:02:00-05:00`

#### Scenario: Deliveries numbered in order
- **WHEN** `record` is called with records holding deliveries numbered 1 and 2, under a key neither holds
- **THEN** it returns one `weir-delivery/2` record numbered 3

### Requirement: pending gives every delivery a reader has not confirmed

`pending` SHALL take the records and a time, and SHALL give each reader every delivery naming it whose number lies after that reader's position, in number order, with each handover record of it to that reader. Every delivery naming a reader with no position SHALL be pending for it. It SHALL leave out nothing after a reader's position (`a-reader-keeps-its-own-position`).

#### Scenario: Deliveries in the order recorded
- **WHEN** the records hold three deliveries for `planner`, recorded in the order `c`, `a`, `b` and so numbered 1, 2 and 3
- **THEN** `pending` gives them to `planner` in the order `c`, `a`, `b`

#### Scenario: A delivery one reader has confirmed
- **WHEN** the records hold a delivery numbered 1 for `planner` and `reviewer`, and a confirmation of it by `planner` alone, so `planner`'s position is at 1
- **THEN** `pending` gives the delivery pending for `reviewer`, not for `planner`, and does not list it done

#### Scenario: A later key passes the earlier
- **WHEN** the records hold deliveries numbered 3 and 5 for `planner`, and `planner`'s confirmation of 5's key
- **THEN** `pending` gives `planner` neither delivery, and lists both done

### Requirement: pending marks a delivery expired at its expiry

`pending` SHALL mark a delivery expired for a reader once the time given is at or after its `expires_at`, and not expired before. It SHALL give an expired delivery as it gives one not expired (104, 111; core.49).

#### Scenario: An expired delivery for a misspelt reader (S23)
- **WHEN** `pending` is called after the expiry of a delivery naming `planer`, which no confirmation and no `weir-known/1` record names
- **THEN** it gives `planer` with that delivery marked expired, and its name not known

### Requirement: pending lists the deliveries done

`pending` SHALL list every delivery each of whose readers has its position at or after the delivery's number, in number order, and SHALL give it to no reader.

#### Scenario: A delivery done when every reader confirms (S22)
- **WHEN** the records hold a delivery numbered 1 for `planner` and `reviewer`, a handover record to `planner`, and a confirmation of it by each
- **THEN** `pending` gives neither reader that delivery, and lists it done

### Requirement: confirm returns the confirmation to add

`confirm` SHALL take the records, a key, a reader and a time, and SHALL return a `weir-confirmation/2` record to add, holding the key and the number of the delivery under it: the reader's position moves there. Where no `weir-known/1` record names the reader, it SHALL return one beside it, `known_at` the time given. It SHALL confirm an expired delivery as one not expired.

#### Scenario: A reader confirms by its key
- **WHEN** `confirm` is called for `planner` on the delivery numbered 2, which names it, the name not yet known
- **THEN** it returns a `weir-confirmation/2` holding that delivery's key and the number 2, and a `weir-known/1` record for `planner`

#### Scenario: An expired delivery confirmed
- **WHEN** `confirm` is called for `planner` after the delivery's expiry
- **THEN** it returns the confirmation, and `pending` over the records with it added gives the delivery to `planner` no more

### Requirement: A reader confirms on receipt in the call that delivers to it

Where the reader confirms on receipt, `deliver` SHALL return, after the handover record, what `confirm` returns for that reader in the same answer, so the reader's position moves to that delivery.

#### Scenario: A reader that confirms on receipt
- **WHEN** `deliver` is called for the delivery numbered 1, pending for `reviewer`, a name no reader has confirmed under, by `session-start`, confirming on receipt
- **THEN** it returns a `weir-handover/1`, a `weir-confirmation/2` holding the number 1 and a `weir-known/1` record, in that order

### Requirement: A deliverer's store is a seam of two calls

`weir-delivery` SHALL define the store a deliverer implements as two calls: `read`, giving every record the store holds in the order added, and `add`, holding the records given after the others, every one or none, each saying why where it failed. A store SHALL drop no record but those `prune` leaves out. `weir-delivery` SHALL implement no store.

#### Scenario: A store implemented outside the crate
- **WHEN** a test implements the store over a list of its own
- **THEN** the pack's run takes it as a store, adding to it and reading it back

### Requirement: pending gives each reader's position and the log's last number

`pending` SHALL give each reader's position that the records hold, by its number, the key it was confirmed by and when, in the order its confirmation was added, and the log's last number.

#### Scenario: A position given
- **WHEN** `pending` is called over deliveries numbered 1 to 3, and `planner`'s confirmations of 1 at `2026-11-08T10:40:12-05:00` and of 2 at `2026-11-08T11:00:00-05:00`
- **THEN** it gives `planner`'s position at 2, by 2's key, at `2026-11-08T11:00:00-05:00`, and the last number 3

## REMOVED Requirements

### Requirement: owed says whether a reader's name is known

**Reason**: Its words and its scenarios' names take the words of `weirs-delivery-form-uses-the-terms-of-message-logs`, as "pending says whether a reader's name is known" does, which takes its place.

**Migration**: A caller of `owed`, `hand`, `past` or `let_go` calls `pending`, `deliver`, `read_after` or `prune`.

### Requirement: hand returns a hand-over, which confirms nothing by itself

**Reason**: Its words and its scenarios' names take the words of `weirs-delivery-form-uses-the-terms-of-message-logs`, as "deliver returns a handover record, which confirms nothing by itself" does, which takes its place.

**Migration**: A caller of `owed`, `hand`, `past` or `let_go` calls `pending`, `deliver`, `read_after` or `prune`.

### Requirement: owed reads each record once

**Reason**: Its words and its scenarios' names take the words of `weirs-delivery-form-uses-the-terms-of-message-logs`, as "pending reads each record once" does, which takes its place.

**Migration**: A caller of `owed`, `hand`, `past` or `let_go` calls `pending`, `deliver`, `read_after` or `prune`.

### Requirement: The feed's last number is the highest its records hold

**Reason**: Its words and its scenarios' names take the words of `weirs-delivery-form-uses-the-terms-of-message-logs`, as "The log's last number is the highest its records hold" does, which takes its place.

**Migration**: A caller of `owed`, `hand`, `past` or `let_go` calls `pending`, `deliver`, `read_after` or `prune`.

### Requirement: hand hands nothing at or before a position, or to a reader not named

**Reason**: Its words and its scenarios' names take the words of `weirs-delivery-form-uses-the-terms-of-message-logs`, as "deliver adds nothing at or before a position, and refuses a reader not named" does, which takes its place.

**Migration**: A caller of `owed`, `hand`, `past` or `let_go` calls `pending`, `deliver`, `read_after` or `prune`.

### Requirement: past gives a reader with storage the deliveries past its position

**Reason**: Its words and its scenarios' names take the words of `weirs-delivery-form-uses-the-terms-of-message-logs`, as "read_after gives a reader with storage the deliveries after its position" does, which takes its place.

**Migration**: A caller of `owed`, `hand`, `past` or `let_go` calls `pending`, `deliver`, `read_after` or `prune`.

### Requirement: let_go keeps each position and the feed's last number

**Reason**: Its words and its scenarios' names take the words of `weirs-delivery-form-uses-the-terms-of-message-logs`, as "prune keeps each position and the log's last number" does, which takes its place.

**Migration**: A caller of `owed`, `hand`, `past` or `let_go` calls `pending`, `deliver`, `read_after` or `prune`.

### Requirement: let_go refuses a delivery not done

**Reason**: Its words and its scenarios' names take the words of `weirs-delivery-form-uses-the-terms-of-message-logs`, as "prune refuses a delivery not done" does, which takes its place.

**Migration**: A caller of `owed`, `hand`, `past` or `let_go` calls `pending`, `deliver`, `read_after` or `prune`.

### Requirement: Every call reads the earlier majors numbered in their order

**Reason**: Its words and its scenarios' names take the words of `weirs-delivery-form-uses-the-terms-of-message-logs`, as "Every call reads an earlier log numbered in its order" does, which takes its place.

**Migration**: A caller of `owed`, `hand`, `past` or `let_go` calls `pending`, `deliver`, `read_after` or `prune`.

### Requirement: An earlier reader's position is the end of its unbroken run

**Reason**: Its words and its scenarios' names take the words of `weirs-delivery-form-uses-the-terms-of-message-logs`, as "A reader's position in an earlier log is the end of its unbroken run" does, which takes its place.

**Migration**: A caller of `owed`, `hand`, `past` or `let_go` calls `pending`, `deliver`, `read_after` or `prune`.

### Requirement: upgrade gives the records in the current majors

**Reason**: Its words and its scenarios' names take the words of `weirs-delivery-form-uses-the-terms-of-message-logs`, as "upgrade gives an earlier log in the current majors" does, which takes its place.

**Migration**: A caller of `owed`, `hand`, `past` or `let_go` calls `pending`, `deliver`, `read_after` or `prune`.

## ADDED Requirements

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

`pending` SHALL read each record its caller passes once, and SHALL find each reader's position by its reader and a delivery's handover records by its key and reader, so its cost grows with the records and not with their square; and it SHALL give each delivery's handover records to a reader in the order added.

#### Scenario: Handover records of two deliveries interleaved

- **WHEN** `pending` is called over two deliveries, `a` to `planner` and `reviewer` and `b` to `planner`, whose handover records by `notice` and then by `wake` interleave
- **THEN** it gives `planner` `a` then `b`, each with its own two handover records, `notice` then `wake`, and `reviewer` `a` with its one

### Requirement: The log's last number is the highest its records hold

A deliverer's records SHALL be one log. Its last number SHALL be the highest number a delivery or a confirmation of the records holds, and 0 where they hold none. Every call SHALL refuse records holding two deliveries under one number and two keys, naming `number`.

#### Scenario: A number after a prune
- **WHEN** `record` is called with records holding a delivery numbered 3 and `planner`'s position at 5, the deliveries numbered 4 and 5 pruned
- **THEN** it returns a `weir-delivery/2` record numbered 6

#### Scenario: A number held twice
- **WHEN** `pending` is called with records holding the keys `a` and `b`, each numbered 2
- **THEN** it is refused naming `number` and 2

### Requirement: deliver adds nothing at or before a position, and refuses a reader not named

Where the delivery under the key lies at or before the reader's position, `deliver` SHALL add nothing and say where the position is. It SHALL refuse a key no delivery is under (`key`), a reader the delivery does not name (`reader`) and a way out of its shape (`by`).

#### Scenario: A delivery at or before the position
- **WHEN** `deliver` is called for `planner` on the delivery numbered 1, and `planner`'s position is at 1
- **THEN** it adds nothing and says that `planner`'s position is at 1

#### Scenario: A delivery to a reader it does not name
- **WHEN** `deliver` is called for `stranger` on a delivery naming `planner` alone
- **THEN** it is refused naming `reader` and `stranger`

### Requirement: read_after gives a reader with storage the deliveries after its position

`read_after` SHALL take the records, a number, and a reader or none, and SHALL give every delivery numbered after that number, in number order, naming the reader where one is given, and the log's last number. It SHALL add nothing and hold no position. It SHALL refuse a reader out of its shape (`reader`).

#### Scenario: A read after a position
- **WHEN** `read_after` is called after 1 for `planner`, over deliveries numbered 1 and 3 for `planner` and 2 for `reviewer`
- **THEN** it gives the delivery numbered 3 alone, and the last number 3

#### Scenario: A read after a position for every reader
- **WHEN** `read_after` is called after 1 with no reader, over the same deliveries
- **THEN** it gives the deliveries numbered 2 and 3, in that order, and the last number 3

### Requirement: prune keeps each position and the log's last number

`prune` SHALL take the records and the keys of done deliveries, and SHALL give the records that stay, in the current majors and the order given: every record but each delivery under a key given with its handover records, and each confirmation that a later one of its reader passed. Each reader's position and the log's last number SHALL stay.

#### Scenario: A prune of the log's last delivery
- **WHEN** `prune` is called for the key of the delivery numbered 5, done, to `planner` alone, whose confirmations of 4 and then 5 the records hold
- **THEN** it gives every record but that delivery, its handover records and the confirmation of 4, and `record` over what it gives numbers the next delivery 6

### Requirement: prune refuses a delivery not done

`prune` SHALL refuse a key out of its shape or one no delivery is under, naming `keys` and the key, and a key whose delivery is not done, naming `keys`, the key and a reader whose position lies before it.

#### Scenario: A prune of a delivery a reader has not confirmed
- **WHEN** `prune` is called for the key of a delivery numbered 2 to `planner` and `reviewer`, and `reviewer`'s position is at 1
- **THEN** it is refused naming `keys`, the key and `reviewer`

### Requirement: Every call reads an earlier log numbered in its order

Every call SHALL read the first `weir-delivery/1` record under each key as numbered one past the highest number of the deliveries before it in the records, and a later one under a held key as passed over (`every-record-names-its-format-and-major`).

#### Scenario: An earlier log numbered
- **WHEN** `pending` is called over three `weir-delivery/1` records for `ops`, under the keys `a`, `b` and `c`, and no confirmation
- **THEN** it gives `ops` the three, numbered 1, 2 and 3, and the last number 3

#### Scenario: A delivery recorded after an earlier log
- **WHEN** `record` is called over two `weir-delivery/1` records and a `weir-delivery/2` numbered 3
- **THEN** it returns a `weir-delivery/2` record numbered 4

### Requirement: A reader's position in an earlier log is the end of its unbroken run

Every call SHALL read a reader's `weir-confirmation/1` records as a position at the last delivery of the unbroken run, from the first delivery naming it in number order, that it confirmed, by that delivery's key and the time of its confirmation. A later position from its `weir-confirmation/2` records SHALL stand over it.

#### Scenario: An earlier log loses nothing pending
- **WHEN** `pending` is called over three `weir-delivery/1` records for `ops`, the first and the third confirmed by `weir-confirmation/1` records and the second delivered by `notice`
- **THEN** it gives `ops`'s position at 1, and the second and the third pending for `ops`, the second with its handover record by `notice`

### Requirement: upgrade gives an earlier log in the current majors

`upgrade` SHALL give the records in the current majors, in the order given: each `weir-delivery/1` as a `weir-delivery/2` with the number every call reads it with, and each reader's `weir-confirmation/1` records as one `weir-confirmation/2` of the position they give, in the place of the one it is read from. A record every call passes over SHALL be left out.

#### Scenario: An earlier log upgraded
- **WHEN** `upgrade` is called over the three `weir-delivery/1` records for `ops`, the first and the third confirmed by `weir-confirmation/1` records, and the second delivered by `notice`
- **THEN** it gives the three as `weir-delivery/2` numbered 1 to 3, the handover record as given, and one `weir-confirmation/2` for `ops` at 1 in the place of the first's confirmation, and `pending` over what it gives answers as over the records given
