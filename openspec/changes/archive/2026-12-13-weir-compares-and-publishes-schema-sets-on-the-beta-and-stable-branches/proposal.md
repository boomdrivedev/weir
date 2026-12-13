# Proposal

## Why

Each control-plane version's schemas are one schema set, a commit on
the `beta` or the `stable` branch of `boomdrivedev/schemas`, and a
stable schema version never changes (`schema-set`,
`a-released-schema-version-never-changes`). The cloud holds that rule
today in shell scripts at its deploy, and writes one tree on `main`
marked by `marks.json`. The accepted decision
`weir-checks-and-publishes-each-schema-set` moves the rule into weir:
`weir schema compare` holds each stable version, `weir schema publish`
commits a set onto a branch and refuses a stable version whose files no
beta set held
(`a-schema-version-is-marked-stable-only-with-the-files-it-had-on-beta`),
and `weir schema published` names the version a branch's head holds.

## What Changes

- weir-schema reads a schema set: from a folder that holds a published
  set, or from the head of a branch of a repository through
  weir-branch's copy. Each folder of the set that holds version folders
  `v<N>` is a schema.
- A set compare holds each version of each schema that a stable set
  holds to a candidate set, file for file and byte for byte, and names
  each version that changed or went, by its schema, its version and its
  file. A version that only the candidate holds is not compared.
- A beta check holds each version of a candidate stable set to the
  history of the `beta` branch: some commit of it held that schema's
  version with the same files.
- A publish commits a set onto the `beta` or the `stable` branch as one
  commit whose tree is exactly the set, and whose message names the
  set's version and its archive's digest. Onto `stable`, it first runs
  the set compare against the branch's head and the beta check, on the
  tip it lands on. Publishing a set that the head already holds writes
  nothing.
- A read of a branch's head names the version and the digest that its
  set's commit names.
- `weir schema compare --stable <set> <folder>`, `weir schema publish`
  and `weir schema published` run them. `<set>` is a folder, or
  `<repository>@beta` or `<repository>@stable`. A repository is
  `<owner>/<name>` on GitHub, or a git address. Each run reads the
  remote through a temporary copy that one fetch fills, and the push
  reaches the remote through git's credential helpers.
- weir-branch gains a whole write: one commit whose tree holds exactly
  the files its caller gives, under the same protocol as a write. It
  gains a tip's commit message, and a branch's history read from its
  copy with no call.

## Capabilities

### New Capabilities

- `schema-sets`: a schema set read from a folder or from a branch's
  head, its schemas and versions, the set compare against a stable set,
  the beta check of a stable set, its publish onto the `beta` or the
  `stable` branch, and the version and digest that a branch's head
  names.

### Modified Capabilities

- `shared-branch-write`: a whole write, whose commit's tree holds
  exactly the files its caller gives; a tip's commit message; a
  branch's history, read from its copy with no call to the remote.
- `weir-command`: `weir schema compare`, `weir schema publish` and
  `weir schema published`, their usage, their output and their exit
  status.

## Impact

- `crates/weir-branch`: `write.rs`, `commit.rs` and `keeper.rs` (the
  whole write, a tip's message, a branch's history), `lib.rs`, the
  crate's description, and the tests under `src/` and `tests/git/`.
- `crates/weir-schema`: a new set module beside `stable.rs`, built on
  `stable.rs`'s hold of a version and on weir-branch. The crate takes
  weir-branch and `time` as dependencies, and its moon project takes
  weir-branch's and weir-bounded's files among its inputs.
- `crates/weir`: `main.rs` and its schema tests, with the three new
  commands.
- No new third-party crate. weir's public API gains functions; no
  existing function changes.
- boomdrive-cloud calls the commands from its merge gate, its deploy
  and its `schemas` adapter, in its own change. That change sets up the
  boomdrivedev App's token in git's credential helper, and removes its
  three schema scripts.
