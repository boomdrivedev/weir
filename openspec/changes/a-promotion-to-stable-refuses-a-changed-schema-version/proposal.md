# Proposal

## Why

Boom holds that a version of a store's schema that a stable release
carries keeps its folder in every later stable release. A version that
only beta releases carry may change, and the promotion to stable fails
a difference (`a-released-schema-version-never-changes@063543dc9215`).
The person ruled on 2026-12-10 that the rule is enforced only when a
release is promoted to stable, so that a beta version stays open to
change. weir owns the one generator and its check of a store's schema
(`each-stores-events-have-one-schema-and-one-generator@6d8c3ff23647`),
so weir gives the one check that a tool's promotion to stable runs.
Today no code compares a release's schema with the stable release
before it.

## What Changes

- `weir-schema` gives `stable`: given a store's schema's folder, which
  holds the release that is promoted, and the git revision of the
  stable release before it, it compares each version that the stable
  release carries with the folder's version, file for file and byte for
  byte. It gives each difference, naming the version, the event and
  the stable release, and each version that it compared.
- Only the versions that the stable release before carries are
  compared. A version that only beta releases carry is not read, so it
  may change from one beta release to the next. A file beside the
  version folders is not compared.
- The caller names the stable release before, as a revision of the
  repository that holds the folder. weir reads no tag, no channel and
  no network, and it does not decide which release is stable.
- `weir schema check` takes `--stable <revision>`, which runs the same
  check after weir reads and checks the schema. A difference fails the
  command with one line for each. A folder in no git repository, or a
  revision that names no commit there, is named, and the command
  exits 2.
- `weir schema check` with none of `--rust`, `--typescript` and
  `--stable` prints the usage. `weir schema gen` does not take
  `--stable`.

## Capabilities

### New Capabilities

- `stable-schema-versions`: the check that a promotion to stable runs
  over a store's schema. It holds each version that the stable release
  before carries to that release's folder. It covers which versions are
  compared, what counts as a difference, how each difference is named,
  and how the stable release's folder is read from the repository.

### Modified Capabilities

- `weir-command`: `weir schema check` takes `--stable <revision>` and
  runs the stable check. The usage of the schema commands names
  `--stable`, and `weir schema gen` refuses it.

## Impact

- `crates/weir-schema`: a new module for the stable check, its git reads
  and its answer, a new variant of `Failure` for a repository or a
  revision that cannot be read, the crate's doc and its `Cargo.toml`
  description, and `proptest` among its dev-dependencies. Its unit
  tests build trees in memory. Its seam tests make git repositories in
  temporary folders.
- `crates/weir`: `weir schema check --stable`, the usage, the command's
  doc and its `Cargo.toml` description, and the command's tests.
- The check runs the `git` on the caller's `PATH` and reads only the
  local repository. It reaches no network and writes nothing.
- Each tool's promotion to stable runs the check, naming its stable
  release before. That wiring is each tool's own change, in its own
  repository, and is outside this change.
