# Tasks

One agent works these in order, reading this change (proposal, design,
specs). A test named for a scenario holds the scenario of that name.
Each check runs as written, through the shell. A project's
`test-files` task passes what follows `--` to `cargo test -p <crate>`,
so `-- <name>` runs the tests whose path holds `<name>`. Each doc that
rests on a claim names it. No doc or test names a tool
(`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`).

## 1. The health keeps the cloud's refusal for its hour

- [ ] 1.1 In `crates/weir-resident/src/health.rs`, the memory keeps the refusal's words with its time on tokio's clock. `Memory::refusal` gives the words while the refusal is younger than `REFUSAL_KEPT_FOR`, and drops an older one unless the halt is set. The docs of the module, `CloudSync::token_refusal` and the memory say this, naming the claims they rest on (design, decision 1). True when `devenv shell -- moon run resident:lint` passes.
- [ ] 1.2 In `src/sync.rs`, `headers` keeps a refusal in the memory only where `refused_by_the_cloud` says so, and `leader_sync` wraps the backend that `tried_again` gives in the watch. The docs of the module, `leader_sync` and `headers` say this (design, decision 2). True when `devenv shell -- moon run resident:lint` passes.
- [ ] 1.3 Add `a_refusal_an_hour_old` to `src/tests/sync.rs`, on a paused clock, with a token source that refuses its first ask with `key` and gives a token for each later one. True when `devenv shell -- moon run resident:test-files -- a_refusal_an_hour_old` passes.
- [ ] 1.4 The crate's whole suite passes. True when `devenv shell -- moon run resident:test` passes.

## Workflow follow-up

- Archive the change with `openspec archive`, so that store-sync-health
  holds its requirement.
