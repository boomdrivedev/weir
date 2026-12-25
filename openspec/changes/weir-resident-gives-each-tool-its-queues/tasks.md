# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. A test holds the scenario whose name it takes in
snake case. Tests of `weir-resident` and `weir-testing` run in the kit on its
paused clock, but where a task says otherwise. A project's `test-files` task
passes what follows `--` to `cargo test`, so `-- <path>` runs the tests whose
path holds it, and a check passes only where it ran the tests that its task
names. Run each check as written, one at a time. A formatter runs by itself.
Each public item has its doc, which names the claims that it rests on. No
code, doc or test names a tool of the family
(`weirs-test-code-names-no-tool-either`). Each task leaves the crates and
their tests building. Each commit is made with `PREK_ALLOW_NO_CONFIG=1` set.

## 1. The types of a decision

- [x] 1.1 `crates/weir-decide` is a crate with no dependency, dev-dependencies aside, a member of the workspace and the moon project `decide`, with the tasks `format`, `lint`, `test` and `test-files` and the inputs that `crates/weir-tree/moon.yml` has for a crate alone. It joins `.moon/workspace.yml`. `src/tests/names.rs` holds the crate to the rule on tool names, as `weir-tree`'s does, and `src/tests/manifest.rs` holds `no_package`. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run decide:test-files -- tests::names` and `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run decide:test-files -- tests::manifest` pass.
- [x] 1.2 `src/lib.rs` holds `Decide`, `Message`, `Decision`, `Act` and `End` as design decision 1 has them, and its doc shows one small tool's function. `src/tests/decision.rs` holds `a_decision_tested_alone` and `each_part_of_a_decision_is_read_back`. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run decide:test-files -- tests::decision` passes.

## 2. Settled events

- [x] 2.1 `OpenStore::settled` waits as design decision 3 says. `crates/weir-resident/src/tests/settled.rs` holds the five scenarios of `store-sync-health`. Those with an object use the kit's fake cloud, its `hold_pushes_of` and `let_pushes_go`, on a runtime with a real clock, as `src/tests/ahead.rs` does. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::settled` passes.

## 3. The queue of a thing

The code of groups 3 to 6 is in `crates/weir-resident/src/queues/`, and its tests in `crates/weir-resident/src/tests/queues/`.

- [x] 3.1 `weir-resident` depends on `weir-decide` and gives its types again from `queues`. The inputs of `resident`, `ledger`, `command` and `weir`, the projects that build it, hold `/crates/weir-decide/**/*`. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run root:lint-yaml` and `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run ledger:lint` pass.
- [x] 3.2 `limit.rs` holds `Limit` and `Permit` as design decision 5 has them. `limit.rs` of the tests holds `a_limit_gives_no_more_permits_than_its_count`, `a_dropped_permit_lets_the_next_in` and `a_permit_taken_past_the_limit_counts`. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::limit` passes.
- [x] 3.3 `Records`, `Acts`, `Stores`, `Queues::open` and `Queues::request` run each thing's turns as design decisions 1 and 2 say, for events that stand on commit. The tests' `mod.rs` holds their own store and deciding function, whose events count, begin an act and end one. `turn.rs` holds the scenarios of "Each thing has one queue that takes one message at a time", "A decision's events are written before anything follows" and "No request ends its thing's queue", with `a_message_as_the_queue_ends`. `a_commit_that_fails` reads the store alone here, and 4.1 adds the act. `two_things_side_by_side` runs on a runtime of two threads with a real clock. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::turn` passes.
- [x] 3.4 A decision's events for the host's store are written first. `both_stores.rs` holds the two scenarios of "Events for the host's own store are written first", each reading the stores, and 4.1 adds the act to both. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::both_stores` passes.
- [x] 3.5 `Queues::news` wakes a queue, waiting news takes in later news, and `Queues::open` queues news for each of `Records::things`. `news.rs` holds `ten_pieces_of_news` and `news_for_each_thing_at_a_start`. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::news` passes.

## 4. Acts

- [x] 4.1 An act runs in a task of its own to `End::Done` or `End::Panicked`, and `Decision::begin` of an act that runs or is unfinished is refused. The tests give an `Acts` of their own, made of channels. `act.rs` holds the scenarios of "An act runs beside its queue" and "Each end of an act comes back to its queue", and `a_second_begin_of_one_act`. `a_commit_that_fails` and `both_stores.rs` read whether the act ran. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::act` and `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::turn::a_commit_that_fails` and `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::both_stores` pass.
- [x] 4.2 An act ends at its timeout with its halt set and 7 seconds to return in, as design decision 5 says. `timeout.rs` holds the two scenarios of "Each act ends at its timeout", and `a_timeout_past_the_clocks_end`. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::timeout` passes.
- [x] 4.3 An act that names a limit waits for its permit, and a run can keep its permit. `permits.rs` holds the scenarios of "An act counts only against a limit that it names" and "A permit can outlast its act". True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::permits` passes.
- [x] 4.4 `Decision::read` runs an act with no event, and a read asked for while it runs is run once more. `read.rs` holds the two scenarios of "A read changes nothing and needs no event", and `a_restart_during_a_read`. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::read` passes.

## 5. Ends, retries and stops

- [x] 5.1 The turn of an end that fails is tried again as design decision 4 says, and `Queues::waiting` gives what waits and why. `recorded.rs` holds the scenarios of "An end is tried until it is recorded" and "Queues say what waits and why". A field for tests alone, beside `OpenStore::after_try`, makes a commit fail or answer `Unheld`. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::recorded` passes.
- [x] 5.2 `Queues::open`, `Queues::recover` and a commit that answers `Unheld` hand back each unfinished act that does not run. `unfinished.rs` holds the three scenarios of "An act with no recorded end is handed back", and `news_at_a_start` of "News wakes a queue and carries no fact". A restart here is a stop of the queues' scope and a new opening on the same store. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::unfinished` passes.
- [x] 5.3 `Decision::retry` checks, then runs the act or ends it, and waits first for an earlier run to end. `retry.rs` holds the three scenarios of "A retry checks first whether the act happened", `a_retry_while_a_part_still_runs`, and `a_retry_of_an_act_that_runs`, which starts nothing. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::retry` passes.
- [x] 5.4 A stop ends the queues as design decision 6 says. `stop.rs` holds the two scenarios of "A stop leaves every act to be checked". True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::stop` passes.

## 6. Events that stand once ordered

These tests use the kit's fake cloud on a runtime with a real clock.

- [x] 6.1 `Records::confirm` is asked for each thing. With `Confirm::OnSync`, a task beside the queue waits for `settled` and `Records::applied` before the answer and the acts, and `waiting` shows it. `ordered.rs` holds the three scenarios of "A tool says for each thing when its events stand", `two_sorts_of_thing_in_one_store` among them, with `a_store_with_no_backend` and `a_retry_waits_for_the_order`. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::ordered` passes.
- [x] 6.2 A decision whose events did not stand goes back to its queue before all later messages. The tests' tables pass over an event that names another last write than the one that stands. `overtaken.rs` holds `another_writers_event_comes_first`, which compares the whole order, `stored` included, and `another_writers_event_where_events_stand_on_commit`. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::overtaken` passes.
- [x] 6.3 The queues follow the store's log from their opening and hand over each settled event of another writer, as design decision 3 says. `stored.rs` holds the two scenarios of "Another writer's event wakes its thing's queue". True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::stored` passes.
- [x] 6.4 A decision with no event of a thing with `Confirm::OnSync` waits for the events that it rests on, as design decision 3 says, and is decided again where one fell. `rests.rs` holds the five scenarios of "A decision with no event waits for the events that it rests on". True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::rests` passes.
- [x] 6.5 `Queues::feed` gives each event that stood, from the task that follows the log, as design decision 3 says. `feed.rs` holds the three scenarios of "A tool has one feed of the events that stood", with `a_feed_on_a_store_with_no_backend`. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::feed` passes.
- [x] 6.6 No later message of a thing is decided until each overtaken one is back in its place, as design decision 3 says. `overtaken.rs` holds the four scenarios of "No later message goes before an overtaken one": `a_later_request_as_another_writers_event_arrives`, which overtakes 60 things on a runtime with a real clock and compares the whole order of each, `later_messages_while_the_overtaken_ones_wait`, `a_stop_while_the_overtaken_ones_wait` and `a_shut_store_while_the_overtaken_ones_wait`. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::overtaken` passes.

## 7. The kit

- [x] 7.1 `src/kit/queues.rs` holds `FakeActs` and `Kit::queues` as design decision 7 has them, and the kit's doc in `src/kit/mod.rs` names them. `kit.rs` of the queues' tests holds, in a module `scripted`, the three scenarios of "A kit runs a tool's queues with fake acts", and `queues_that_are_idle`. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::kit::scripted` passes.
- [x] 7.2 The kit kills the queues at each `StopPoint` and opens them again. `kit.rs` holds, in a module `killed`, one test for each point: `a_kill_before_a_commit`, `a_kill_before_an_act_runs`, `a_kill_before_an_ends_commit` and `a_kill_before_news_is_read`. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::kit::killed` passes.
- [x] 7.3 `any.rs` holds `any_order_of_acts_and_kills`, a `proptest` that draws the requests, how each act goes and where the queues are killed. Its doc says how many cases it runs, as many as take some seconds. A failure that it finds is mended in the queues, never in the draw. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::queues::any` passes.

## 8. The restart cases

- [x] 8.1 `crates/weir-testing` is a crate that depends on `weir-resident` with `kit`, a member of the workspace and the moon project `testing`, with the four tasks and, as its inputs, its own folder, `weir-decide`'s and all that `resident` reads. It joins `.moon/workspace.yml`. No crate of weir depends on it. `src/tests/names.rs` holds the crate to the rule on tool names, and `src/tests/manifests.rs` holds `only_tests_take_the_crate`, which reads each crate's manifest, so the test's inputs hold `/crates/*/Cargo.toml`. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run testing:test-files -- tests::names` and `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run testing:test-files -- tests::manifests` pass.
- [x] 8.2 `src/restart.rs` holds `RestartScenario` and `restart_cases` as design decision 7 has them. `src/tests/restart.rs` holds a small tool of its own, once with `Confirm::OnCommit` and once with `Confirm::OnSync` on a store with no backend, and in a module `passes` the scenario `a_tool_that_passes` for each. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run testing:test-files -- tests::restart::passes` passes.
- [x] 8.3 The helper fails a wrong tool with the words of its case. `src/tests/restart.rs` holds, in a module `fails`, `a_tool_that_acts_as_it_decides`, `a_tool_that_forgets_an_unfinished_act`, `a_tool_that_repeats_with_no_look` and `a_tool_that_ignores_the_news_of_its_start`, each reading the failure's words. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run testing:test-files -- tests::restart::fails` passes.

## 9. The crates' own words

- [x] 9.1 The doc of `crates/weir-resident/src/lib.rs` lists the queues among its parts with their claims, and the doc of `queues` shows a small tool's records, acts and opening. `README.md`'s table of crates has a row for each new crate, and `weir-resident`'s row names the queues. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:test-files -- tests::names` passes.
- [x] 9.2 The root `Cargo.toml` has a line for each new crate in its list, and each new or changed manifest is formatted. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run root:lint-toml` passes.
- [x] 9.3 The Rust of `weir-decide` is formatted with `devenv shell -- cargo fmt -p weir-decide` and lint-clean. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run decide:lint` passes.
- [x] 9.4 The Rust of `weir-resident` is formatted with `devenv shell -- cargo fmt -p weir-resident` and lint-clean. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run resident:lint` passes.
- [x] 9.5 The Rust of `weir-testing` is formatted with `devenv shell -- cargo fmt -p weir-testing` and lint-clean. True when `devenv shell -- sluice exec bolt/weir-gives-each-tool-its-queues -- moon run testing:lint` passes.

## Workflow follow-up

- The verify stage runs the gate's layers once, after every task is done.
- Archive the change with `openspec archive`, so that the four specs hold its
  requirements.
