# Design

## Context

See proposal.md, Why. `weir-delivery` holds four records, each of
major 1: a delivery under its key, a hand-over, a confirmation of one
key by one reader, and a known name. `owed` gives a reader each
delivery it has not confirmed by key, and lists a delivery done once
each of its readers confirmed it. `weir-pack` runs the 21 delivery
cases under `pack/delivery/` through weir's crate and a store its
caller hands it.

The claims this design rests on:

- `a-reader-keeps-its-own-position@d51065348f25`, accepted, for the
  whole system: the rule this change builds.
- `weirs-delivery-form-uses-the-terms-of-message-logs@9e1cb30197de`,
  proposed: the words of the form's calls and of its claims.
- `flumes-and-sluices-inboxes-share-one-delivery-form-and-one-crate-in-weir@4a7559e71597`,
  accepted: one form, one crate, each tool's own store. Its new version
  `c0504f1551bb`, proposed, moves the form's rules to positions.
- `a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position@5bed5cf38a25`,
  proposed, superseding `a-delivery-is-owed-until-its-reader-confirms-it@8a27b26c5834`:
  one numbered feed for each deliverer, a reader owed each delivery
  naming it past its position, a position that moves forward only, a
  hand-over that moves nothing.
- `a-delivery-is-recorded-once-per-key-and-never-changes@4a1b43c5fcd9`,
  `a-second-record-under-a-held-key-returns-the-delivery-that-stands@61c22dee15af`,
  `a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown@5b9a772734a2`,
  `an-answer-of-what-is-pending-says-whether-the-readers-name-is-known@4608b88358c9`,
  `the-delivery-calls-are-functions-over-records-and-times@87367cbeafee`,
  `weir-delivery-alone-spells-a-deliverys-records@1bedb1a5bbc4` and
  `a-deliverys-records-name-four-formats@be3acbb769d7`: the form's
  other rules, which stand.
- `every-record-names-its-format-and-major@3f35f0f82cd3` and
  `records-are-recutils-at-rest-and-json-in-flight@6cd01331cb88`: the
  majors and the spellings.
- `no-crate-keeps-state-or-outlives-its-call@8a23b0c8daa1`,
  `weir-judges-no-capture-and-starts-no-agent@33483cf9a8ae`,
  `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`
  and `weirs-test-code-names-no-tool-either`: what the crate never
  does or names.
- `every-pack-case-is-one-folder-under-its-shape-and-cites-what-it-exercises@5445f048e0cd`
  and `every-profile-host-and-adapter-passes-the-pack@d6eb58473840`:
  the pack's cases.
- `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`,
  `a-rule-over-every-input-is-one-property-test@e907c4f925b9`,
  `wrong-input-is-one-table-of-cases-for-each-input` and
  `a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a`: the tests.

flume's change `flumes-deliveries-are-each-readers-own-position` and
sluice's change `sluices-inbox-is-each-readers-own-position` each move
their weir pin to the revision that lands this change. Each asks of
weir: a delivery's number, a reader's position with the time it moved,
a read past a position for a reader with storage of its own, a feed
number that a let-go never gives again, and a read of the records each
tool wrote in the earlier majors that loses nothing owed.

## Goals / Non-Goals

**Goals:**

- One position form, in `weir-delivery`, that flume and sluice call and
  spell through weir alone.
- Every rule of the form held by one call: the number, the position,
  the read past a position, the let-go and the earlier majors' read.
- Each record a tool wrote in the earlier majors read, with nothing
  owed then read as passed.

**Non-Goals:**

- Which readers keep a store of their own. A name is a name to weir,
  and a reader that never confirms has no position. The tool knows its
  readers: flume by its host's configuration
  (`a-reader-with-storage-of-its-own-is-named-by-the-hosts-configuration@3a6d391842f2`,
  proposed), sluice by its own design.
- Where a feed lives and how far it reaches: one feed for a host in
  flume, one for each branch in sluice.
- weir's statement. Its clauses stay as numbered at its last commit
  (`a-part-of-weirs-design-that-no-longer-holds-changes-in-boom-first@69da72ddcee3`),
  and each new delivery case cites the clauses of 100 to 107 that it
  exercises.

## Decisions

### D1. A delivery holds its number and a confirmation holds its reader's position

`record` gives a delivery one past the feed's last number, in
`weir-delivery/2`: `key`, `number`, its readers, `message`,
`recorded_at`, `expires_at`. `confirm` gives `weir-confirmation/2`:
`key`, `number`, `reader`, `at`. The number is the number of the
delivery under the key, and the reader's position is the highest
number of its confirmations. `weir-handover/1` and `weir-known/1` stay.
A `number` is decimal digits from 1 in recutils and an integer in JSON.
The claim is
`a-deliverys-number-and-its-readers-position-are-written-in-its-records@b9ed9c8f8fdc`,
proposed.

- *A fifth record, `weir-position`, for a reader's position.* Not
  taken: `a-deliverys-records-name-four-formats` fixes four, and a
  confirmation already names the reader, the key and the time.
- *A confirmation of a key alone, its number read from the delivery.*
  Not taken: once its delivery is let go of, the key names no number,
  and the reader's position is lost.

### D2. The feed's last number is read from the records

The feed's last number is the highest number a delivery or a
confirmation of the records holds, 0 where none. A delivery is done
only once each reader it names has its position at or past it, and a
let-go keeps each position (D4), so a let-go never lowers the last
number and `record` never gives a number twice. Every call reads the
records through one private reading of the feed: the first delivery
under each key, in number order; each reader's position; each
hand-over by key and reader; each known name; the last number. A feed
holding two deliveries under one number and two keys is refused,
naming `number`: no call can say which one a position passed.

- *A counter that the deliverer keeps and passes in.* Not taken: a
  second owner of the number, beside the records, and the calls stay
  functions over the records
  (`the-delivery-calls-are-functions-over-records-and-times`).

### D3. The answers carry positions

- `owed` gives `Owed { readers, done, positions, last }`. A reader is
  owed each delivery naming it past its position, in number order, and
  the readers come in the order of their first owed delivery. `done`
  is in number order. `positions` holds each reader's position, its
  `weir-confirmation/2`, in the order added.
- `confirm` gives `Confirmed::Add` or `Confirmed::Passed`, the
  `weir-confirmation/2` of the position that lies at or past the
  delivery. `hand` gives `Handed::Add` or `Handed::Passed` alike. A
  hand-over adds a `weir-handover/1` and moves nothing; with
  `confirms`, what `confirm` gives follows it in the same answer.
- `past(records, after, reader)` gives `Past { deliveries, last }`:
  each delivery numbered past `after`, in number order, naming `reader`
  where one is given, and the last number. It adds nothing.

`past` is weir's, so flume's `flume inbox --after` and sluice's
`sluice outcomes --after` read one rule. A tool with a reader of its
own store calls it with that reader's saved position, and the reader
saves `last` with its act. The claim is
`a-reader-with-storage-reads-the-log-after-its-position-through-read-after@c00886b004e7`,
proposed.

- *Each tool reads past a position by its own code.* Not taken: two
  owners of one rule, against the shared form's decision.

### D4. The let-go is weir's call, and it keeps each position

`let_go(records, keys)` gives the records that stay, in the current
majors and in the order given: every record but each delivery under a
key given with its hand-overs, and each confirmation that a later one
of its reader passed. It refuses a key out of its shape or under no
delivery, and a key whose delivery is not done, naming `keys`, the key
and, for one not done, a reader whose position lies before it. The
store seam's words change with it: a store drops no record but those
`let_go` leaves out. The claim is
`a-prune-keeps-each-readers-position-and-the-logs-last-number@1ab72cbf8830`,
proposed.

- *A tool drops every record under a done key, as flume's let-go does
  at weir `fb6e9003`.* Not taken: the confirmation under that key can
  be its reader's position, and the reader then reads from the start
  of the feed again.
- *A tool keeps every confirmation.* Not taken: the records grow with
  each confirm, and nothing but the newest of a reader is read.

### D5. The earlier majors are read as written, and every call numbers them

`weir-delivery/1` and `weir-confirmation/1` read in both spellings
into `Record::Earlier`, and spell back as written. Every call reads
the records as `upgrade` gives them: the first `weir-delivery/1` under
each key numbered one past the highest number of the deliveries before
it, and each reader's `weir-confirmation/1` records as one position,
at the last delivery of the unbroken run, from the first delivery
naming it in number order, that it confirmed, at the time of that
confirmation. A later `weir-confirmation/2` of the reader stands over
it. `upgrade` gives the records in the current majors, each position
in the place of the confirmation it is read from, and leaves out each
record every call passes over: a later `weir-delivery/1` under a held
key, and each `weir-confirmation/1` that gives no position.
`let_go`'s answer is in the current majors too. The claim is
`an-earlier-logs-positions-end-each-readers-unbroken-run@373004218577`,
proposed.

An earlier delivery's number comes from its place, so a deliverer that
drops or moves a record of an earlier major by itself writes
`upgrade`'s answer first.

- *The text reads upgrade the records, and the model holds only the
  current majors.* Not taken: `json::read` reads one line, as flume
  reads each record of its document, and one line cannot number itself,
  so a reader would refuse an earlier major against
  `every-record-names-its-format-and-major`.
- *A reader's position at the last delivery it confirmed.* Not taken: a
  delivery owed before, between two confirmed ones, reads as passed,
  and is lost to its reader.
- *No position from the earlier majors.* Not taken: every delivery
  that names a reader reads owed to it again.

A delivery confirmed after an unconfirmed one reads owed once more. Its
hand-overs stay, so a tool that sends a notice once for each hand-over
sends none again.

### D6. The pack takes the new form

The case format gains `[call.past]` (`after`, `reader` that may be
absent) and `[call.let_go]` (`keys`). `already` becomes `[position]`,
with `number` and `key`, for `hand` and `confirm`. A `past` case names
`[past]`, with `keys` and `last`. A `let_go` case holds `kept.rec`, the
records that stay, and the run compares the answer with it. Every case's
`start.rec` and `added.rec` take the current majors, but
`an-earlier-feed-loses-nothing-owed`, whose `start.rec` holds the
earlier majors. `a-second-confirmation` becomes
`a-confirmation-at-the-position`, and
`a-hand-over-to-a-reader-that-confirmed` becomes
`a-hand-over-at-the-position`. Each new case cites the clauses of 100
to 107 it exercises: 100 the record, 102 the confirm, 103 the
hand-over, 105 what is owed and 107 the done and the let-go.

### D7. The tests

- The calls' scenarios are delivery cases where the case format says
  them, and `weir-pack`'s one run of every case through a store of each
  spelling proves them. The crate's own tests hold the rest: the
  records, the spellings, the positions and last number `owed` gives,
  and `upgrade`.
- Two rules hold for every input, and each is one property test with
  `proptest`, a dev-dependency of `weir-delivery`
  (`a-rule-over-every-input-is-one-property-test`,
  `a-pattern-lives-in-code-that-agents-call`): `owed` answers alike
  over an earlier feed and over `upgrade`'s answer, and a let-go of
  every done delivery keeps each reader's position and the last
  number.
- The new kinds of refusal, a `number` out of its shape or missing and
  a format of a later major, join the existing tables
  `a_line_out_of_its_format` and `a_field_missing_or_given_twice`.
  Those tables write each expected field in the test's code, not as an
  `insta` snapshot, which `wrong-input-is-one-table-of-cases-for-each-input`
  asks. This change keeps their form: moving the crate's tables to
  snapshots is a change of its own.
- No test names a tool of the family (`weirs-test-code-names-no-tool-either`).

### D8. The claims this change departs from

- `a-delivery-is-owed-until-its-reader-confirms-it@8a27b26c5834`,
  accepted: a delivery stops being owed when a position passes it, not
  on a confirmation of its key. The accepted
  `a-reader-keeps-its-own-position` asks it, and the proposed
  `a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position@5bed5cf38a25`
  supersedes it.
- `a-delivery-is-recorded-once-per-key-and-never-changes@4a1b43c5fcd9`,
  accepted: `upgrade` and `let_go` give a delivery of an earlier major
  in the current one. Its key, message, readers and times stay, and it
  gains the number its place gave it. Its new version `742d9604d011`,
  proposed, says so.
- `the-delivery-calls-are-functions-over-records-and-times@87367cbeafee`,
  accepted: it says that each call returns the records to add.
  `let_go` and `upgrade` return the records that stay. Its new version
  `3b985f956d3b`, proposed, says so.

Each claim this change proposes names
`a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position@5bed5cf38a25`
as its cause, so one accept of that rule accepts them all.

## Risks / Trade-offs

- [The position rule and the shared form's new version are proposed,
  not accepted] → This change's code waits on nothing of them; where
  the person rules otherwise, the change comes back before it lands,
  and flume's and sluice's changes wait on its landing.
- [A deliverer keeps its records apart, as sluice moves a finished
  submission's delivery out of its live records, and passes `record`
  records that no longer hold the last number] → The spec says the
  last number is read from the records passed; such a deliverer passes
  the records that hold it.
- [A deliverer drops a record of an earlier major by itself, and the
  earlier deliveries after it take other numbers] → The store seam's
  requirement allows no drop but `let_go`'s, and `let_go` answers in
  the current majors.
- [A large feed of a reader with storage, whose deliveries are never
  done] → Only a tool that names such a reader holds them, and it reads
  them with `past` in number order.

## Migration Plan

- A tool's records of the earlier majors read through this revision
  with no step of its own. A tool that writes its records whole, as
  flume does, writes the current majors on its next write; a tool that
  appends, as sluice does, writes `upgrade`'s answer once before it
  moves or drops a record.
- Rollback: an earlier revision of `weir-delivery` refuses a
  `weir-delivery/2` and a `weir-confirmation/2`, naming `format`. A
  tool rolls back with the records it kept from before its own upgrade.
