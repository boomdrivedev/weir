# Tasks

One agent works these in order, reading this change (proposal, design,
specs). The crate's tests are in `crates/weir-resident/src/tests/`. A
test named for a scenario holds the tool-stores spec's scenario of that
name. Each check runs one test by name through the resident project's
moon task, which passes what follows `--` to
`cargo test -p weir-resident`. No doc or test names a tool
(`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`).

## 1. The opening takes no client id from its tool

- [ ] 1.1 Remove `first_client_id` from `Opening` and from `Opening::new`, whose doc says "no `host.toml`" alone. The opening reads `client-id` in the store's folder, and where the folder holds none it writes 32 random lowercase hex digits through a file beside it renamed onto it. `client_id` takes the folder alone, and its doc says so. Remove `OpenError::ClientId` and its words. True when `devenv shell -- moon run resident:typecheck` passes.
- [ ] 1.2 Remove `a_first_client_id_given` and `a_first_client_id_that_is_refused` from `src/tests/folder.rs`. Its helper `notes` takes no first client id. `a_client_id_kept` opens `notes_local`, shuts it, and opens it again with nothing given, and asserts that the second opening's client id and the folder's `client-id` are the first's (the scenario "A client id kept"). True when `devenv shell -- moon run resident:test -- a_client_id_kept` passes.
- [ ] 1.3 Add `a_client_id_that_the_folder_holds_before_the_first_opening` to `src/tests/folder.rs`. It writes `atlas` and a line end into `stores/notes_local/client-id` of a scratch state folder, opens `notes_local`, and asserts that the store's client id, LiveStore's store's client id and the folder's `client-id` are each `atlas`. True when `devenv shell -- moon run resident:test -- a_client_id_that_the_folder_holds_before_the_first_opening` passes.
- [ ] 1.4 Remove `a_store_that_a_tool_opened_on_its_own` and its helper `opened_on_its_own` from `src/tests/commit.rs`, and each import that only they used (the requirement "A store that a tool wrote before keeps its events" is removed). True when `devenv shell -- moon run resident:lint` passes.

## 2. The checks of the projects the change touches

- [ ] 2.1 Run the checks of the resident project and of root's specs and changes. True when `devenv shell -- moon run resident:format resident:lint resident:typecheck resident:test root:specs root:changes root:changes-cases` passes.

## Workflow follow-up

- Archive the change with `openspec archive`, so that tool-stores holds the modified requirement and no longer holds the removed one, and `devenv shell -- moon run root:specs` passes on the archived result.
