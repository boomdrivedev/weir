# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. Unit tests are in each crate's `src/tests/`, and
each new test is named for its scenario in snake case. A project's
`test-files` task runs the crate's `cargo test` with what follows `--`.
Each doc comment says its point or names the claims it rests on, by the
names design.md gives. No code, doc or test names a tool of the family.
The tests of `serve` open their stores through the kit, are declared under
the feature `kit`, and lie in `crates/weir-resident/src/tests/serve/`, one
file for each file that a task names.

## 1. The name of a store, and an adapter's news

- [x] 1.1 `StoreName`, its form and its refusal move from `crates/weir-resident/src/store.rs` to `crates/weir-drive-id/src/form.rs` (design D12), with a test there of each name that the form takes and refuses. `weir-resident` re-exports `StoreName` at `store::StoreName` and gives the same `OpenError::Name`. The crate doc and the `Cargo.toml` description of `weir-drive-id` name the store's name. True when `devenv shell -- moon run drive-id:test-files -- tests::form` passes.
- [x] 1.2 `weir-resident` opens stores by the moved type. True when `devenv shell -- moon run resident:test-files -- tests::names` passes.
- [x] 1.3 `crates/weir-capture/src/declaration.rs` reads `news` as design D12 says, with the scenarios of adapter-contract's "A declaration can name the store whose news runs its adapter" as tests beside the file's others, the refusals as one table. `weir-capture` takes `weir-drive-id`, and each `moon.yml` that lists `/crates/weir-capture/**/*` among its inputs lists `/crates/weir-drive-id/**/*` and `/crates/weir-sign/**/*` too. The crate's docs of a declaration name the field and `a-channels-move-runs-each-source-that-reads-it-within-a-minute`. True when `devenv shell -- moon run capture:test-files -- declaration` passes.

## 2. The commit at the leader

- [x] 2.1 `OpenStore` holds the turn of design D4: `commit` and `end` take it, and `CommitError` gains `Busy`, with its text. `src/tests/commit.rs` gains `a_commit_whose_turn_does_not_come` and `a_shut_as_a_commit_is_written`. True when `devenv shell -- moon run resident:test-files -- tests::commit` passes.
- [x] 2.2 `OpenStore::commit_at(events, last)` commits as design D3 says, with the leader's `local_push_batch_size` at `usize::MAX`, and gives each refusal of D3 as a variant of a crate-private error. A field for tests alone holds a call that runs between the try and the push. `src/tests/commit_at.rs`, declared under `kit`, holds the scenarios of store-serving's "A caller's events are written together or not at all", "An event that the store's tables refuse stops nothing", "A commit at the last event writes nothing where the store moved", "A commit that names no last event is written after what came" and "A caller's commit and the tool's own take turns". `any_commits_at_once` is a `proptest`. The two scenarios where the cloud's event comes use the kit's fake cloud and wait in the test's call until the leader holds its event. True when `devenv shell -- moon run resident:test-files -- tests::commit_at` passes.
- [x] 2.3 `src/tests/commit_at.rs` holds the scenarios of "A commit is answered within 30 seconds", with the test's call holding the leader's database lock from once the commit has reached it, and the deadline short by a field for tests. The two are `a_commit_in_time_a_leader_that_does_not_write` and `a_commit_in_time_a_stopped_leader`. True when `devenv shell -- moon run resident:test-files -- tests::commit_at::a_commit_in_time` passes.

## 3. The follower of a store's log

- [x] 3.1 `crates/weir-resident/src/serve/follow.rs` gives the follower of design D5, one look at a time, with the store's last and settled number at each. `src/tests/serve/follow.rs` holds `any_log_followed`, a `proptest` over a store with no backend that any commits grow between any looks, which gives each event once and in order; `an_event_that_waits_to_go`; `an_event_of_another_host_at_a_waiting_events_number`; `two_renumberings_in_a_row`, where the object brings two events one after the other under two that wait; and `waiting_events_that_the_object_takes`. True when `devenv shell -- moon run resident:test-files -- tests::serve::follow` passes.

## 4. The lines and the connection

- [x] 4.1 `crates/weir-resident/src/serve/wire.rs` gives the asks and the answers of design D2 as public types that serialize both ways, and the reading of an ask field by field. Its docs say what a caller keeps as its position (D6) and what the cloud adds to a commit's promise (the design's risks). `src/tests/serve/wire.rs` holds the scenarios "Asks out of their form" and "A field misspelled" as one table of asks and refusals, a round trip of each line, and that no refusal of an ask holds a value of it. True when `devenv shell -- moon run resident:test-files -- tests::serve::wire` passes.
- [x] 4.2 `crates/weir-resident/src/serve/connection.rs` gives `Connection`, generic in the crate and made in public from a `UnixStream` alone, with the check of the user (D7) and the bounds of a line in, of the hello and of each line out (D9). `Cargo.toml` takes `net` of `tokio` for the crate, and the workspace takes `codec` of `tokio-util` and `user` of `nix`, each with its reason. `src/tests/serve/connection.rs` holds the scenarios of "Only a process of the resident's own user is answered" but the socket's mode, "A line that is no object" and "No hello", the last over `tokio::io::duplex` on the kit's paused clock. True when `devenv shell -- moon run resident:test-files -- tests::serve::connection` passes.
- [x] 4.3 `crates/weir-resident/src/serve/socket.rs` makes a socket as design D8 says. `src/tests/serve/socket.rs` holds "The socket's mode" and the scenarios of "A resident takes its socket only where none answers on it" but the listening socket that the tool gives, and `two_residents_that_start_at_once`, of which one is refused. True when `devenv shell -- moon run resident:test-files -- tests::serve::socket` passes.

## 5. The serving of stores

- [x] 5.1 `crates/weir-resident/src/serve/mod.rs` gives `Serving` with the hello and `after` (design D1, D2, D5). `src/tests/serve/after.rs` holds the scenarios of "A connection begins with a hello" but "No hello", "A resident serves its open stores by their ids", "A caller reads a store's events after a number", "A number past the store's last event is refused" for `after`, "Each answer gives the number up to which numbers are final", "A log that does not read", and "A listening socket that the tool gives". True when `devenv shell -- moon run resident:test-files -- tests::serve::after` passes.
- [x] 5.2 `Serving` answers `commit` through `commit_at`, with the codes and the words of design D11. `src/tests/serve/commit.rs` holds the scenarios of "A caller's commit is checked as the cloud checks a push" and of "A refusal holds no argument's value", "A commit to a refused restore", the numbers of a commit of two, and each code of a refused commit as it goes over the wire. True when `devenv shell -- moon run resident:test-files -- tests::serve::commit` passes.
- [x] 5.3 `Serving` answers `subscribe` (design D5, D9). `src/tests/serve/subscribe.rs` holds the scenarios of "A subscriber gets each event as it enters the store", "A subscriber learns which events were numbered again", "A caller that does not read holds nothing up", the last over `tokio::io::duplex` on the paused clock, the refusal of a subscription past the last event, and `a_subscriber_that_goes`, whose connection's task ends. True when `devenv shell -- moon run resident:test-files -- tests::serve::subscribe` passes.
- [x] 5.4 `Serving` passes a tool's other asks to its `Asks`, and `Serving::answer` answers one ask on a connection that the tool took (design D1, D10). `src/tests/serve/asks.rs` holds the scenarios of "A tool answers its other asks on the same socket", an answer of three lines, and `a_panic_in_a_tools_ask`, after which another connection is answered. True when `devenv shell -- moon run resident:test-files -- tests::serve::asks` passes.
- [x] 5.5 A stop of the tasks and a shut of a store end what they must (design D4, D9). `src/tests/serve/stop.rs` holds the scenarios of "A resident's stop ends each connection". True when `devenv shell -- moon run resident:test-files -- tests::serve::stop` passes.

## 6. The words of the crate

- [ ] 6.1 The crate doc of `crates/weir-resident/src/lib.rs` gains the part **The serving** with its claims, and says that a restart in place, the socket's folder and a client's start of a resident stay each tool's. The crate's `Cargo.toml` description and its line of `README.md` name the serving, and the line of `weir-capture` there names an adapter's news. True when `devenv shell -- moon run resident:lint` passes.
