# Design

## Context

See proposal.md for why. Today:

- `Cargo.toml`'s `[workspace.package]` holds `version = "0.0.0"`, and
  each of the 17 crates takes it by `version.workspace = true`. The
  root's `package.json` and `packages/schema-effect/package.json` each
  hold `"version": "0.0.0"`. Both packages are private.
- `crates/weir/src/main.rs` declares `#[command(name = "weir", version,
  ...)]`, so clap's answer to `--version` is `CARGO_PKG_VERSION`:
  `weir 0.0.0`. `run` hands only `weir check` to clap, so `weir
  --version` prints the usage and exits 2. No other code of weir reads a
  package's version.
- weir has no tag, no `cliff.toml`, no `.config/timber.toml` and no
  workflow.
- timber and millpond already print their revision and their build.
  Each has a `build.rs` and a `build/revision.rs` of the same shape,
  and each prints `<name> revision <commit>, built by <rustc -V> for
  <target>`
  (`timbers-binary-names-its-revision-and-its-build@0961172594e9`,
  `millpond-is-released-as-boom-is@5fc3d61c2de4`).
- timber's publish derives a version under the rule that
  `.config/timber.toml`'s `[version]` gives, or its given rule where the
  repository keeps no such file: the prefix `v`, the initial version
  `0.1.0`, the prerelease `pre`, and both of git-cliff's bump settings
  true. With no `[[component]]`, the repository is one component over
  every path (`a-version-belongs-to-a-declared-component@599ce9146994`).
  It renders a version's notes under the first of git-cliff's file
  names that the tree holds at the landed revision, laid over
  git-cliff's default
  (`a-versions-notes-are-rendered-by-the-version-rules-tool@69f971311f1b`).

## Goals / Non-Goals

**Goals:**

- No manifest of weir's tree names a version
  (`no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`).
- `weir --version` names the revision and the build of the binary, in
  the family's line
  (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`).
- weir's tree holds what timber's publish reads to name and note a
  version: Conventional Commits, which the commit-msg hook already
  holds, and a `cliff.toml` for the notes
  (`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`).
- weir takes no release commit
  (`a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs@f9ee780abce3`).

**Non-Goals:**

- The run of timber's publish on a landing of weir: main's workflow,
  `.config/timber.toml` with its signers, acceptance and channels, and
  the job's reach to the drive's timber store
  (`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`,
  `a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@d49745a67d91`).
  The brief names none of these, and the tag of each landing waits on
  them (`a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`).
- The versions that a tool gives weir-resident. They are the tool's
  own, which weir-resident compares, and another change holds them.
- A check in the gate that a manifest names no version. See decision 5.

## Decisions

### 1. Each manifest leaves its version out

`[workspace.package]` keeps `edition` and `license` and drops
`version`. Each crate's `[package]` drops `version.workspace = true`.
Cargo has taken a manifest with no version since 1.75, reading it as
`0.0.0` and as not to be published to a registry. weir pins Rust
1.99.1. Both `package.json` files drop `"version"`. pnpm takes a
private package with no version, and `pnpm-lock.yaml` records no
version of a workspace importer.

Not taken: a placeholder such as `0.0.0` kept in the workspace. The
claim names that as breaking the rule.

### 2. Cargo's lock keeps its own `0.0.0`

Cargo's lock records a version for each package, and for a manifest
with no version it writes `0.0.0`. So `Cargo.lock` stays byte for byte.
No person and no script writes it, and nothing reads it as weir's
version. Each tool that takes weir's crates by git keeps its lock as
it is, and its flake keys each git crate as `weir-<crate>-0.0.0` as
before. timber's cargo projection writes the version into each crate
that it packs.

This departs from the letter of
`no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`, which names "a
version, or `0.0.0`, written into a tracked file" as a break. The claim
has a manifest leave its version out "where its ecosystem allows it",
and Cargo's lock format allows no package without a version. The other
course, an untracked `Cargo.lock`, breaks the pins that weir's
workspace holds for each tool
(`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision@ac0289e9480d`).

### 3. The version line, as timber's and millpond's

`crates/weir/build.rs` gives the binary two values at build time:

- `WEIR_REVISION`: the value of `WEIR_REVISION` in the build's
  environment where it is not empty, else what `git rev-parse HEAD`
  gives in the crate's folder, else `unknown`. A build with no `.git`,
  such as a Nix build, has no HEAD, so a flake that builds weir gives
  its tree's own commit there, as timber's and millpond's flakes do.
- `WEIR_BUILD`: what `$RUSTC -V` prints, then ` for ` and `$TARGET`.

It prints `cargo:rerun-if-env-changed=WEIR_REVISION`, and a
`cargo:rerun-if-changed` for HEAD's file and, where HEAD names a
branch, for that branch's file, each found by `git rev-parse
--path-format=absolute --git-path`. So a commit, a checkout or a reset
builds the line again, in a worktree as in a clone. A branch that git
holds only packed has no file, and a missing file makes Cargo run the
script each time, which still stamps the right commit.

`crates/weir/build/revision.rs` holds that logic as functions: the
commit of a folder's checkout, the files to watch, and the choice
between a given revision, HEAD and `unknown`. `build.rs` includes it by
`#[path]`, and the crate's unit tests include it the same way.

`src/main.rs` declares `version = VERSION_LINE`, where
`VERSION_LINE` is `concat!("revision ", env!("WEIR_REVISION"), ",
built by ", env!("WEIR_BUILD"))`. clap answers `weir <VERSION_LINE>` for
both `--version` and `-V`. `run` hands either flag alone to the parser,
as it hands `weir check`, and writes the parser's answer on standard
output with exit 0.

Not taken: a version compiled in from `CARGO_PKG_VERSION` or from the
publish. The build never knows the version that it becomes.

Not taken: one crate of weir's that every tool's build script calls
for the line. timber and millpond each hold the same two files already,
and the briefs to version the other tools are in flight. weir takes
the same shape and cites them. A crate for it is a later change that
the family's design would ask for, not this one's.

### 4. The tests

The line is tested as a unit in `crates/weir/src/tests`: clap's answer
to `weir --version` and to `weir -V`, read through the command's
parser, is `weir revision <WEIR_REVISION>, built by <WEIR_BUILD>` and
a newline. `WEIR_BUILD` begins `rustc ` and holds ` for `, and the line
holds no `CARGO_PKG_VERSION`, which reads `0.0.0` for a manifest with
no version.

`revision.rs` is tested over git repositories made in temporary
folders, with no configuration of the host's git: the commit of HEAD,
a given revision over HEAD, an empty given revision as none, a folder
in no checkout as `unknown`, and the files watched with a branch and
with a detached HEAD. These tests run git, as the tests of `weir
schema check --stable` do, and start no `weir` process
(`logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`).

A replay of `weir:test` from moon's cache after HEAD moves still
stands. The line test compares the line with the values that the same
build gave, and the revision tests make their own repositories, so no
test reads the tree's HEAD
(`a-test-tasks-key-changes-only-with-what-its-tests-read@97cf1ca4d38d`,
`a-tasks-key-names-only-files-the-commit-holds@3c7bea18acdf`).

### 5. No check of the manifests in the gate

No moon task searches the manifests for a version. A rule of what the
code holds lives in the code that is written right, and no gate task
checks that it was kept
(`a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a`). So the
manifests are a task's edit, and the spec holds the behaviour that the
binary shows.

Not taken: `root:versions` and its cases, a script that fails on each
manifest that names a version. It is the kind of check that the person
refused on 2026-12-02.

### 6. `cliff.toml`: the notes, and no release commit

`cliff.toml` at the root holds git-cliff's `[changelog]` and `[git]`
tables, as timber's own `cliff.toml` holds them, with links to
`https://github.com/boomdrivedev/weir/commit/<id>`:

- The body heads each version and its date, then a group for each of
  breaking changes, features, fixes, performance, refactors and
  documentation, in that order. Each commit is a line of its scope, its
  subject and its link.
- Conventional commits alone, a `chore` skipped, and each
  `Co-Authored-By` trailer taken out before the commit is read.
- No `output`, so weir takes no release commit and keeps no changelog
  file.
- No `[bump]` table and no `tag_pattern`. timber's version rule gives
  the bump, the initial version and the prefix. A bump in
  `cliff.toml` would be a second rule that timber does not read.

Not taken: no `cliff.toml`, which leaves weir's notes in git-cliff's
default form, with its other groups and with each landing's `chore`
line. weir's notes reach the same readers as each tool's, so they take
the same form.

Not taken: a release commit with `CHANGELOG.md`. weir keeps no
changelog file, and each version would wait one more landing for its
tag.

## Risks / Trade-offs

- [No landing of weir takes a version until a workflow runs timber's
  publish] → The proposal names the gap, and the release's own change
  adds main's workflow and `.config/timber.toml`.
- [A template that git-cliff cannot read makes the notes of a publish
  unreadable] → The template is timber's, which renders timber's own
  notes. `root:lint-toml` and treefmt's taplo read the file.
- [weir's first version is `v0.1.0` from timber's given rule, and a
  breaking change after it bumps the major version] → Both are timber's
  given rule. A `[version]` table in `.config/timber.toml` changes them,
  with the release's change.
- [A build with neither `.git` nor `WEIR_REVISION` names `unknown`] →
  The line says so, and names no false commit.

## Claims

This design's own choices, decisions 1 to 6, are proposed to Boom as
`weir-names-no-version-in-its-tree-and-takes-no-release-commit@09658014d532`.

This design relies on:

- `no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`, with the
  departure that decision 2 names.
- `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`.
- `a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`.
- `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`.
- `a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs@f9ee780abce3`.
- `a-versions-notes-are-rendered-by-the-version-rules-tool@69f971311f1b`
  and `a-version-belongs-to-a-declared-component@599ce9146994`, for what
  timber reads of weir's tree.
- `timbers-binary-names-its-revision-and-its-build@0961172594e9` and
  `millpond-is-released-as-boom-is@5fc3d61c2de4`, for the line's form.
- `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`,
  `a-test-tasks-key-changes-only-with-what-its-tests-read@97cf1ca4d38d`
  and `a-tasks-key-names-only-files-the-commit-holds@3c7bea18acdf`, for
  the tests.
- `a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a`, for no check
  of the manifests.
- `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`
  and `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`:
  `build.rs`, `build/revision.rs` and the tests name no tool, and their
  comments name only claims whose names hold no tool's name, such as
  `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`.
- `each-tracked-file-has-a-formatter@7bd720a7a6c1`: treefmt's taplo
  takes `cliff.toml` by its extension, and rustfmt the new Rust.
- `each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision@ac0289e9480d`,
  for why `Cargo.lock` stays tracked.
- `mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406` and
  `a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@d49745a67d91`,
  for what this change leaves out.
