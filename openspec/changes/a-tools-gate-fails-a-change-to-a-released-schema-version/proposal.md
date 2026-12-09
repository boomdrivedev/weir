# Proposal

## Why

On 2026-12-09, two tools changed version 1 of their store's schema
after a release had carried it. The cloud had already spoken that
version, and neither tool's gate saw the change. One tool's later
release carries the changed version. Boom now holds that a version of a
store's schema keeps the folder that the first release to carry it had,
and that the tool's gate fails a difference
(`a-released-schema-version-never-changes@c90fddc48e59`). A tool's
repository does not see the cloud's pin, so the check must read the
tool's own release tags. weir owns the one generator and its check of a
store's schema
(`each-stores-events-have-one-schema-and-one-generator@6d8c3ff23647`),
so weir gives the one check that each tool's gate runs.

## What Changes

- `weir-schema` gives `released`: it reads a store's schema's folder
  and the release tags of the git repository that holds it. It holds
  each version folder that a release carries to the folder at the
  first release that carries it, byte for byte. It gives each
  difference, naming the version, the event and the release, and each
  released version with its first release.
- A release is a tag named `v<major>.<minor>.<patch>`, and releases
  are ordered by their numbers. A version that no release carries is
  not compared. A later release that changed a version does not move
  the version's line, so a fix that returns the version to its first
  release's folder passes.
- `weir schema check` takes `--released`, which runs the same check
  after weir reads and checks the schema. A difference fails the
  command with one line for each, and a folder in no git repository is
  named and exits 2.
- `weir schema check` with none of `--rust`, `--typescript` and
  `--released` prints the usage, and `weir schema gen` does not take
  `--released`.

## Capabilities

### New Capabilities

- `released-schema-versions`: the check that holds each version of a
  store's schema that a release carries to the folder of the first
  release that carries it: which tags are releases, which release is a
  version's first, what counts as a difference, how each difference is
  named, and which repository the check reads.

### Modified Capabilities

- `weir-command`: `weir schema check` takes `--released` and runs the
  released check. The usage of the schema commands names `--released`.

## Impact

- `crates/weir-schema`: a new module for the released check, its git
  reads and its answer, a new variant of `Failure` for a repository
  that cannot be read, the crate's doc and its `Cargo.toml`
  description, and `proptest` among its dev-dependencies. Its unit
  tests build trees in memory, and its seam tests make git
  repositories in temporary folders.
- `crates/weir`: `weir schema check --released`, the usage, the
  command's doc and its `Cargo.toml` description, and the command's
  tests.
- The check runs the `git` on the caller's `PATH`, and reads only the
  local repository. It reaches no network and writes nothing.
- Each tool with a store's schema runs the check in its gate when its
  weir pin moves. That is a change in each tool's own repository.
