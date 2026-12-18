# Tasks

One agent works these in order, reading this change (proposal, design,
specs). A test named for a scenario holds the scenario of that name.
Each check runs as written, through the shell. A project's
`test-files` task passes what follows `--` to `cargo test -p <crate>`,
so `-- <name>` runs the tests whose path holds `<name>`. Each doc that
rests on a claim names it. No doc or test names a tool
(`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`).

## 1. The object on 127.0.0.1

- [x] 1.1 Add `src/tests/object.rs` to `crates/weir-resident`: the store's object on 127.0.0.1, speaking LiveStore's sync protocol as design decision 4 says, with `unlist_first_pull_of`, `list_late`, `drop_after_ahead` and `close_after_page_to`, and `log`, `pulls_of`, `sockets_of` and `aheads_of` for the test to read. True when `devenv shell -- moon run resident:lint` passes.

## 2. A push that meets a server ahead pulls again

- [x] 2.1 Add `src/tests/ahead.rs` with `two_clients_of_one_store` and `a_socket_that_drops_between_the_answer_and_the_retry`, in the order the scenarios force, each within 10 seconds of the answer. Before 2.2, the first fails at its bound. True when it fails so, run as `devenv shell -- moon run resident:test-files -- tests::ahead::two_clients_of_one_store`.
- [x] 2.2 In `src/sync.rs`, the watch counts the object's answers that it is ahead, and each pull it gives ends at the first after it began, with `IsOfflineError` and no error kept (design, decision 1). The docs of the module, `leader_sync`, `watched`, `Watched` and `Pulled` say this, naming the claim that design decision 1 rests on. True when `devenv shell -- moon run resident:test-files -- tests::ahead` passes.

## 2b. A push that the object takes comes back through the pull

- [x] 2b.1 Add `list_late` to the object, and `a_publish_and_a_follow_back_to_back` to `src/tests/ahead.rs`, which fails at its bound before 2b.2. True when it fails so, run as `devenv shell -- moon run resident:test-files -- a_publish_and_a_follow_back_to_back`.
- [x] 2b.2 In `src/sync.rs`, the watch keeps the highest number of an event that its pulls passed on, and `comes_back` asks for a pull again where a push that the object took does not come back within `TAKEN_COMES_BACK_WITHIN` (design, decision 1b), documented so. True when `devenv shell -- moon run resident:test-files -- tests::ahead` passes.

## 3. A closed socket is opened again

- [x] 3.1 Add `a_socket_that_closes_as_a_page_comes` to `src/tests/ahead.rs`, and `a_socket_that_closes_with_nothing_to_open_it` to `src/tests/health.rs`, which fails before 3.2. True when it fails so, run as `devenv shell -- moon run resident:test-files -- a_socket_that_closes_with_nothing_to_open_it`.
- [x] 3.2 In `src/sync.rs`, `watched` takes the store's halt, and starts `kept_open` for each backend it makes (design, decision 2), documented so. True when `devenv shell -- moon run resident:test-files -- a_socket_that_closes` passes.

## 4. The object's last answer, and the words of what waits

- [x] 4.1 In `src/health.rs`, `CloudSync` gains `last_answer: Option<PushAnswer>`, `PushAnswer` its `words` and `at`, `Memory` keeps it through `answered`, and `CloudSync::waits` gives the words of what waits (design, decision 3). In `src/sync.rs`, the watch's push keeps each answer of the object. True when `devenv shell -- moon run resident:lint` passes.
- [x] 4.2 In `src/tests/health.rs`, `a_store_whose_backend_takes_each_event` and `a_store_shut_while_its_push_is_refused` hold the last answer, and `the_answer_of_a_server_that_is_ahead`, `a_push_that_the_cloud_refuses`, `the_words_of_what_waits` and `the_words_of_a_store_that_is_not_connected` hold their scenarios. True when `devenv shell -- moon run resident:test-files -- tests::health` passes.

## 5. The specs and the checks

- [x] 5.1 The delta specs of `store-sync` and `store-sync-health` archive cleanly. True when `devenv shell -- moon run root:changes` passes.
- [x] 5.2 The checks of the projects the change touches pass. True when `devenv shell -- moon run resident:format resident:lint resident:typecheck resident:test root:format root:changes root:specs` passes.

## Workflow follow-up

- Archive the change with `openspec archive`, so that store-sync and
  store-sync-health hold its requirements.
