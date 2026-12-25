# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. All code is in `crates/weir-resident`. A test
holds the scenario whose name it takes in snake case, and each test runs in
the kit, on its paused clock, but where its task says otherwise. A
project's `test-files` task passes what follows `--` to `cargo test`, so
`-- <path>` runs the tests whose path holds it, and a check passes only
where it ran the tests that its task names. Run each check as written, one
at a time. A formatter runs by itself. Each public item has its doc, which
names the claims that it rests on by design.md's names, and no code, doc or
test names a tool of the family (`weirs-test-code-names-no-tool-either`).
Each task leaves the crate and its tests building. Each commit is made with
`PREK_ALLOW_NO_CONFIG=1` set.

## 1. Settled events

- [ ] 1.1 `OpenStore::settled` waits as design decision 7 says. `src/tests/settled.rs` holds the five scenarios of `store-sync-health`, the first three and the last with the kit's fake cloud, its `hold_pushes_of` and `let_pushes_go`, on a runtime with a real clock, as `src/tests/ahead.rs` has them. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::settled` passes.

## 2. The queue of a thing

- [ ] 2.1 `src/queues/mod.rs` and `src/queues/decision.rs` hold the traits and types of design decisions 1 and 2, with `Room` and `Place` in `src/queues/room.rs` as decision 5 has them. `src/tests/queues/mod.rs`, under the feature `kit`, holds the tests' own store, whose events count, begin an act and end one, and its deciding function. `src/tests/queues/room.rs` tests `Room` alone: `a_room_gives_no_more_places_than_its_limit`, `a_dropped_place_lets_the_next_in` and `a_place_taken_past_the_limit_counts`. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::room` passes.
- [ ] 2.2 `Queues::open` and `Queues::ask` run each thing's turns as design decision 3 says, in `src/queues/turn.rs`, with each `AskError`. `src/tests/queues/turn.rs` holds the scenarios of "Each thing has one queue that takes one message at a time", "A turn writes its events before it answers" and "No ask ends its thing's queue", and `a_message_as_the_queue_ends`, where an ask that comes as the thing's task ends is decided. `a_commit_that_fails` here holds the store's words and the store with no new event; 3.1 adds that no call is made. `two_things_side_by_side` takes a runtime of two threads and a limit of its own on the system's clock, as the runtime's test in `src/tests/tasks.rs` does. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::turn` passes.

## 3. The acts

- [ ] 3.1 `src/queues/act.rs` runs an act in its task to its end, as steps 4, 6 and 7 of design decision 4 have it, with `End::Done`, `End::Panicked` and `End::NotBegun`, and `Decision::read`. A second begin of an act is refused. `src/tests/queues/act.rs` holds the scenarios of "An act runs beside its queue", "Each end of an act comes back to its queue" and "A second begin of one act", with `a_read` and `an_act_that_its_state_does_not_hold`, and `turn.rs`'s `a_commit_that_fails` reads that no call was made. The tests give a `Calls` of their own, made of channels. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::act` and `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::turn::a_commit_that_fails` pass.
- [ ] 3.2 An act ends at its limit with its halt set and `RETURNS_WITHIN` to return in, and its end holds what the call answered and whether a part runs on (design, decision 4). `src/tests/queues/limit.rs` holds the three scenarios of "Each act ends at its limit", and `a_limit_past_the_clocks_end`. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::limit` passes.
- [ ] 3.3 An act waits for a place in the room that it names, and a call can keep its place (design, decisions 4 and 5). `src/tests/queues/places.rs` holds the scenarios of "An act counts against a limit only where it names a room" and "A place in a room can outlast its act". True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::places` passes.
- [ ] 3.4 An act that asks for it waits for its event to settle. `src/tests/queues/settles.rs` holds the three scenarios of "An act starts only where its beginning stands", the first two with the kit's fake cloud on a runtime with a real clock. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::settles` passes.

## 4. Ends that are recorded, and acts that have none

- [ ] 4.1 An end whose turn fails is tried as design decision 6 says, and `Queues::waits` gives each act that waits. `src/tests/queues/recorded.rs` holds the scenarios of "An end is tried until it is recorded" and "Queues say what waits and why", with the store's turn held for the store that is busy and the field for tests alone of design decision 10 for `Unheld`. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::recorded` passes.
- [ ] 4.2 `Queues::open`, `Queues::take_up` and an ask's `Unheld` hand back each act with no end that does not run. `src/tests/queues/left.rs` holds the three scenarios of "Queues hand back each act that has no end" and `a_restart_during_a_read`. A tool's end in these tests is a stop of the queues' scope and a new opening on the same store. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::left` passes.
- [ ] 4.3 `Decision::again` looks, then calls or ends the act, and waits first for the earlier call to end (steps 1 and 5 of design decision 4). `src/tests/queues/again.rs` holds the three scenarios of "A repeat of an act looks first", `a_look_past_the_limit`, `a_repeat_of_an_act_that_runs`, which starts nothing, and `a_repeat_after_a_call_that_ignored_its_halt`. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::again` passes.
- [ ] 4.4 A stop ends the queues as design decision 8 says. `src/tests/queues/stop.rs` holds the two scenarios of "A stop ends the queues and leaves each act to be looked at". True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::stop` passes.

## 5. The kit

- [ ] 5.1 `src/kit/queues.rs` holds `Outside`, `Plan`, `Running` and `Kit::queues` as design decision 9 has them, but for the restart, and the kit's doc in `src/kit/mod.rs` names them. `src/tests/queues/kit.rs` holds, in a module `planned`, the scenarios of "A kit opens a tool's queues over a fake of the outside" and "A kit makes a call late". True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::kit::planned` passes.
- [ ] 5.2 `Running::restart` ends the queues as a kill does and opens them again. `src/tests/queues/kit.rs` holds, in a module `restarted`, the three scenarios of "A kit restarts a tool in the middle of a call". True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::kit::restarted` passes.
- [ ] 5.3 `src/tests/queues/any.rs` holds `any_order_of_calls_and_restarts`, a `proptest` through the kit that draws the asks, each call's plan and where the tool restarts, with as many cases as run in some seconds, and says in its doc how many. A failure that it finds is mended in the queues, never in the draw. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::any` passes.

## 6. The crate's own words

- [ ] 6.1 The crate's doc in `src/lib.rs` lists the queues among its parts with their claims, and names the kit's fake of the outside. The doc of `queues` shows one small tool's function, its calls and its opening. The `description` in `Cargo.toml` and the crate's row in `README.md` name the queues. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::names` passes.
- [ ] 6.2 `Cargo.toml` is lint-clean. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run root:lint-toml` passes.
- [ ] 6.3 The Rust of the crate is formatted with `devenv shell -- cargo fmt -p weir-resident` and lint-clean. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:lint` passes.

## Workflow follow-up

- The verify stage runs the gate's layers once, after every task is done.
- Archive the change with `openspec archive`, so that the three specs hold its requirements.
- Each tool with queues of its own moves them onto the module in a change of its own.
