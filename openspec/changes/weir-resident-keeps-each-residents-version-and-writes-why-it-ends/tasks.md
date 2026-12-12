# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. weir-resident's unit tests of this change are
`crates/weir-resident/src/tests/version.rs` and
`crates/weir-resident/src/tests/run.rs`, each declared in
`src/tests/mod.rs`. Each test holds the scenario whose name it takes in
snake case, after the prefix that its task gives, and runs in a scratch
state folder from `tempfile`, with no process started. A test that reads
a line's time runs the run's clock on a paused current-thread runtime,
and each test's log is a shared buffer. The project's `test-files` task
runs `cargo test -p weir-resident --all-features` with what follows
`--`. Each doc comment says its point or names the claims it rests on,
by the names that design.md gives. No code, doc or test names a tool of
the family.

## 1. Versions

- [x] 1.1 `crates/weir-resident/Cargo.toml` takes `proptest` from the
  workspace among its dev-dependencies, with a comment that says what
  it is for. A new `src/version.rs`, exported as `pub mod version`,
  gives `Version`: three `u64`s, read by `Version::parse` from text such
  as `0.39.0`, written back the same way, and ordered number by number.
  `parse` gives none for any other text (design decision 2).
  `src/tests/version.rs` holds "Numbers compared in order", the
  property test "Every pair of versions" through `proptest`, and the
  table test "Texts that are no version", each case's answer compared
  as text, each test prefixed `order_`. True when
  `devenv shell -- moon run resident:test-files -- tests::version::order_`
  passes.
- [x] 1.2 `src/version.rs` gives `Newest`, the version and the
  executable that `resident/newest` names, and reads the record from a
  state folder: none where it is not there, and `Unread`, naming the
  file and what is wrong, where its first field is not `format`, its
  format is not `weir-newest/1`, or it names no version. The crate
  raises the record, written whole through a temporary file in
  `resident/` persisted by a rename, and never lowers it (design
  decision 3). `src/tests/version.rs` holds the table test "Records
  that do not read", one case for each refusal of the spec's "Each
  record that does not read", and "A record written and read again",
  each test prefixed `record_`. True when
  `devenv shell -- moon run resident:test-files -- tests::version::record_`
  passes.
- [x] 1.3 `src/version.rs` gives `Reach`, with `Use`, `TakeOver`,
  `Start` and `StartNone`, and `reach(state, own, answered)`, which
  reads the record and decides as design decision 5's table, and
  `Refused`, whose words are design decision 4's. `src/tests/version.rs`
  holds "A newer client", "Clients that use the resident as it is",
  "No resident answers a client of the newest version" and "No
  resident answers an older client", each test prefixed `reach_`. True
  when
  `devenv shell -- moon run resident:test-files -- tests::version::reach_`
  passes.
- [x] 1.4 The doc of `src/version.rs` and of each of its public items
  says what it does, naming
  `an-older-client-never-ends-a-newer-resident`,
  `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`
  and `every-record-names-its-format-and-major` where it rests on them.
  True when `devenv shell -- moon run resident:lint resident:format`
  passes.

## 2. The run

- [ ] 2.1 A new `src/run.rs`, exported as `pub mod run`, gives `Run`
  and `Run::start(state, name, version, clock, log)`, with the log a
  `Box<dyn Write + Send>`, which does design decision 4's steps in their
  order: it refuses a run older than the record, or a record that does
  not read, with `StartError::Refused`, writing `starts no resident:
  <words>` to the log and changing no file; it raises the record; and it
  writes `resident/run` whole with `format: weir-run/1`, the process id,
  the version where it has one and the start time in UTC (design
  decisions 4 and 7). It makes `resident/` in a state folder that
  stands, never the state folder, and gives `StartError::Io` naming the
  path where a write fails. `src/tests/run.rs` holds "A newer run raises
  the record", "A run of no version", "An older run is refused", "A
  person removes the record", the table test "Each record that does not
  read", "The mark of a run that runs", "A state folder that is gone",
  and the property test "Any order of runs" through `proptest`, each
  test prefixed `start_`. True when
  `devenv shell -- moon run resident:test-files -- tests::run::start_`
  passes.
- [ ] 2.2 `src/run.rs` gives `Why`, with `Idle`, `TakeOver`, `Asked`,
  `Signal` and `Error`, and `Run::end(self, why)`, which writes the one
  line of design decision 8's table and then removes `resident/run`.
  Every line that the module writes is the time of the run's clock in
  UTC to the second, a space, the resident's name, `: ` and the words,
  each line break in the words a space, with one `write_all` and a
  `flush` (design decision 8). `src/tests/run.rs` holds the table test
  "Each reason to end", "One line for each run" and "A line's form",
  each test prefixed `end_`. True when
  `devenv shell -- moon run resident:test-files -- tests::run::end_`
  passes.
- [ ] 2.3 `Run::start` writes, before it raises the record, the line
  for a last run whose mark is still there: its version, its process id
  and its start time, or that its mark does not read and why (design
  decision 7). `src/tests/run.rs` holds "A run that was killed", which
  drops a run with no end; "A run that wrote its line", which ends a run
  with `Why::TakeOver` and starts the run of the version that takes over
  in the same process; "A mark that does not read"; and the table test
  "Marks that do not read", one case for each refusal of the mark's
  read, each answer compared as text, each test prefixed `last_run_`.
  True when
  `devenv shell -- moon run resident:test-files -- tests::run::last_run_`
  passes.
- [ ] 2.4 `src/run.rs` gives `Ask`, with `TakeOver { version }` and
  `End { version, pid }`, and `Run::answer(&self, &Ask)`, which gives
  the `Why` for `Run::end` or a `Refused` against the newer of the run's
  version and the record, as design decision 6 says. `src/tests/run.rs`
  holds "A newer client takes over", "Asks to take over that are
  refused", "An older client asks a newer resident to end" and "Clients
  whose ask to end passes", each test prefixed `answer_`. True when
  `devenv shell -- moon run resident:test-files -- tests::run::answer_`
  passes.
- [ ] 2.5 `src/tests/run.rs` holds the property test "Every older
  client", through `proptest`: for a client of any version older than a
  run's, with any record or none, `reach` gives `Use`, and `Run::answer`
  refuses the client's ask to take over and its ask to end. The test is
  named `older_every_older_client`. True when
  `devenv shell -- moon run resident:test-files -- tests::run::older_`
  passes.
- [ ] 2.6 The doc of `src/run.rs` and of each of its public items says
  what it does, naming `a-resident-writes-why-it-ends`,
  `an-older-client-never-ends-a-newer-resident` and
  `the-service-manager-starts-each-resident` where it rests on them.
  `src/lib.rs`'s crate doc lists the version and the run among the
  skeleton's parts, each with the claims that bind it, and says that
  the socket stays each tool's. `Cargo.toml`'s `description` names the
  newest version that has run and the line of why a resident ends. True
  when `devenv shell -- moon run resident:lint resident:format` and
  `devenv shell -- moon run resident:test-files -- tests::names::`
  pass.

## Workflow follow-up

- Archive the change with `openspec archive`, so that
  `openspec/specs/resident-versions` and `openspec/specs/resident-ends`
  hold its requirements.
