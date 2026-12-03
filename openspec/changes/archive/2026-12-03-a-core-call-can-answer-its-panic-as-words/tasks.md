# Tasks

One agent works these in order, reading this change (proposal, design,
specs). The crate's unit tests are in `crates/weir-resident/src/tests/`.
Each check runs through the resident project's moon task, which passes
what follows `--` to `cargo test -p weir-resident`. No doc or test names
a tool (`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`).

## 1. A caught core call gives its panic back as words

- [x] 1.1 `Tasks::core_caught` runs a core call through the private call that `Tasks::core` runs it through, on the blocking pool as a task of the resident's tracker, and gives `Result<T, Panicked>`. `Tasks::core` resumes the payload as before. True when `devenv shell -- moon run resident:typecheck` passes.
- [x] 1.2 `Panicked` holds the words of a `String` or a `&str` payload, or none, gives them through `words`, and its `Display` says that the core call panicked with them, or with no words. It is an error. True when `devenv shell -- moon run resident:lint` passes.
- [x] 1.3 Add `gives_a_panic_back_as_its_words_and_the_next_call_runs`, `says_where_a_panic_had_no_words` and `holds_the_stop_until_it_answers` to the module `core_caught` of `src/tests/tasks.rs`, through the kit. They hold the scenarios "A caught core call that panics with words", "A caught core call that panics with no words" and "A caught core call and a stop". True when `devenv shell -- moon run resident:test -- tests::tasks` passes.

## 2. The checks of the projects the change touches

- [x] 2.1 Run the checks of the resident project and of root's specs and changes. True when `devenv shell -- moon run resident:format resident:lint resident:typecheck resident:test root:specs root:changes root:changes-cases` passes.

## Workflow follow-up

- Archive the change with `openspec archive`, so that resident-tasks holds the added requirement, and `devenv shell -- moon run root:specs` passes on the archived result.
