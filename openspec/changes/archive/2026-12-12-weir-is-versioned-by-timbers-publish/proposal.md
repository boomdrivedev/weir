# Proposal

## Why

No file of a repository's tree carries a version. git-cliff, in
timber's publish, names the version of each landing that changes a
component, and timber tags the commit that main landed
(`no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`,
`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`,
`a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`). A
binary names its revision and its build, never a version
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`).

weir's tree still names `0.0.0`: `[workspace.package]` gives it to each
crate, and both `package.json` files name it. clap's answer to `weir
--version` is `weir 0.0.0`, and the binary, which hands the flag to no
parser, prints its usage. weir keeps no `cliff.toml`, the template that timber's
publish renders a version's notes under, and the file whose outputs say
whether a repository takes a release commit
(`a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs@f9ee780abce3`).

## What Changes

- **No manifest names a version.** `Cargo.toml` drops `version` from
  `[workspace.package]`, and each crate's manifest drops
  `version.workspace = true`. The root's `package.json` and
  `packages/schema-effect/package.json` drop `"version"`. Cargo reads a
  manifest with no version as `0.0.0`, so `Cargo.lock` does not change,
  and neither does any tool's lock of weir's crates.
- **`weir --version` names its revision and its build.** `weir
  --version` and `weir -V` print `weir revision <commit>, built by
  <rustc -V> for <target>`, the line that timber's and millpond's
  binaries print. A build script of `crates/weir` takes the commit from
  `WEIR_REVISION` where the build is given one, else from the HEAD of
  the checkout, else `unknown`. It runs again when HEAD or the branch
  that HEAD names moves.
- **`cliff.toml`** at the root: the template of weir's notes, with the
  family's groups, the filter of `Co-Authored-By` trailers, and links to
  weir's commits. It names no output, so weir takes no release commit.
  It holds no bump settings and no tag pattern, since timber's version
  rule decides those.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `weir-command`: `weir --version` and `weir -V` name the revision and
  the build of the binary, and no version.

## Impact

- `Cargo.toml`, the manifest of each of the 17 crates under `crates/`,
  `package.json` and `packages/schema-effect/package.json`.
- `crates/weir`: `build.rs` and `build/revision.rs`, the version line in
  `src/main.rs` with `run`'s hand of `--version` and `-V` to the parser,
  and unit tests of the line and of the revision, the
  latter over git repositories made in temporary folders.
- `cliff.toml`, which treefmt's taplo lays out and `root:lint-toml`
  lints.
- No tool that takes weir's crates changes. Its `Cargo.lock` still reads
  each weir crate as `0.0.0`, and its flake keys each git crate as
  `weir-<crate>-0.0.0`, as before.
- Not in this change: the run of timber's publish on each landing of
  weir. Main's workflow runs `timber publish` and then `timber follow`
  (`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`).
  weir has no workflow, no `.config/timber.toml` and no tag, so no
  landing of weir takes a version until that workflow runs. The first
  version that a publish names is `v0.1.0`, the initial version of
  timber's given rule.
