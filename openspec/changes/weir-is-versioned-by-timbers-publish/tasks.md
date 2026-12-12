# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. The command's unit tests are in
`crates/weir/src/tests/`, each module declared in `src/tests/mod.rs`.
Each test is named for its scenario in snake case, after the prefix that
its task gives. The weir project's `test-files` task runs
`cargo test -p weir` with what follows `--`. A test that runs git does
so in a repository made in a temporary folder, with no configuration of
the host's git, as `src/tests/schema.rs`'s `git` does. Each doc comment
says its point or names the claims it rests on, by the names design.md
gives. No code, doc, test or comment of the crate names a tool of the
family.

## 1. No manifest names a version

- [x] 1.1 `Cargo.toml`'s `[workspace.package]` holds `edition` and
  `license` and no `version`, and the `[package]` table of each of the
  17 crates under `crates/` holds no `version` key (design decision 1).
  `Cargo.lock` keeps each crate at Cargo's `0.0.0` (design decision 2).
  True when `devenv shell -- moon run root:lint-toml bounded:typecheck`
  passes.
- [ ] 1.2 The root's `package.json` and
  `packages/schema-effect/package.json` hold no `"version"` (design
  decision 1), and `pnpm-lock.yaml` stays as it is. True when
  `devenv shell -- moon run root:lint-json root:install` passes.

## 2. weir names its revision and its build

- [ ] 2.1 `crates/weir/build/revision.rs` gives the commit that a
  folder's checkout is at, the files whose change moves it (HEAD's, and
  the file of the branch that HEAD names, each by `git rev-parse
  --path-format=absolute --git-path`), and the revision chosen: a given
  value that is not empty, else the checkout's commit, else `unknown`
  (design decision 3). Its doc says its point and names
  `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`.
  `src/tests/revision.rs` includes it by `#[path]` and holds "A build in
  a checkout", "A revision given", "An empty revision given", "No
  checkout", "A commit on the branch builds the line again" and "A
  detached HEAD", each test prefixed `revision_` (design decision 4).
  `src/tests/mod.rs`'s doc names these tests among those that run git.
  True when
  `devenv shell -- moon run weir:test-files -- tests::revision::revision_`
  passes.
- [ ] 2.2 `crates/weir/build.rs` includes `build/revision.rs` by
  `#[path]` and gives the crate `WEIR_REVISION`, the revision chosen
  from the build's `WEIR_REVISION` and the crate's folder, and
  `WEIR_BUILD`, what `$RUSTC -V` prints, then ` for ` and `$TARGET`. It
  prints `cargo:rerun-if-env-changed=WEIR_REVISION` and a
  `cargo:rerun-if-changed` for each file that `revision.rs` watches
  (design decision 3). `src/main.rs` declares
  `#[command(name = "weir", version = VERSION_LINE, ...)]`, where
  `VERSION_LINE` is `revision <WEIR_REVISION>, built by <WEIR_BUILD>`,
  and its module doc says that `weir --version` names the revision and
  the build, naming
  `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`.
  `src/tests/version.rs` holds "The version line" and "The short flag",
  each test prefixed `version_`, reading clap's answer to
  `weir --version` and `weir -V` through the command's parser (design
  decision 4). `src/tests/names.rs` reads `build.rs` and `build/` with
  `src` and `examples`. True when
  `devenv shell -- moon run weir:test-files -- tests::version::version_`,
  `devenv shell -- moon run weir:test-files -- tests::names` and
  `devenv shell -- moon run weir:lint` pass.

## 3. weir's notes

- [ ] 3.1 `cliff.toml` at the root holds git-cliff's `[changelog]` and
  `[git]` tables as design decision 6 gives them, from timber's own
  `cliff.toml`, with each commit's link
  `https://github.com/boomdrivedev/weir/commit/<id>`. It names no
  `output`, and holds no `[bump]` table and no `tag_pattern`. Its
  opening comment says that timber's publish renders weir's notes under
  it, that weir takes no release commit since it names no output, and
  that timber's version rule gives the bump, naming
  `a-versions-notes-are-rendered-by-the-version-rules-tool` and
  `a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs`.
  True when `devenv shell -- moon run root:lint-toml root:format`
  passes.
