# Proposal

## Why

A following drive's tool reads each followed repository's releases from
the publishing drive's store through the cloud
(`a-drive-reads-another-drives-publishes-through-headwater@f56f509ef6b9`).
The cloud's Worker answers that read at `POST /host/v3/follow-releases`,
under a statement that the host's key signs over the following drive,
the follow and the repository. Each statement that a host's key signs
comes from `weir-attach`
(`a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach@47e68fef4e8d`),
and `weir-attach` makes no such call. weir pins a set of the published
schemas that holds version 1 of the host's calls alone, and the call's
bodies are in version 3, which the stable set of
`boomdrivedev/schemas` at `24b8acb5` marks stable.

## What Changes

- weir pins `boomdrivedev/schemas` at `24b8acb5260d2cf1b58c520474f6976efd4f6529`,
  the stable set whose `calls/host` holds versions 1, 2 and 3, each
  marked stable. The generator writes the crate's bodies again from it.
- `weir-attach` writes version 3 of the host's calls alone: each of its
  five calls posts to `/host/v3/<call>`, and sends and reads the bodies
  of version 3
  (`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@9e84887c6f29`).
  The statement keeps its form, `<word>.v1 <name>`, and the socket's
  upgrade keeps `/host/v1/connect`.
- The attach writes each drive's stores as the cloud's answer of version
  3 gives them
  (`a-store-syncs-with-its-object-while-host-toml-names-its-drive@7903314dfdbc`).
  A drive whose file gives no stores still holds every store.
- `weir-attach` gives a host's read of one follow's releases:
  `follow_releases` signs the statement `<word>.v1 follow releases` with
  the key kept for the `host.toml` at its caller's path, over the drive,
  the follow and the repository, posts the request to the file's
  `cloud_origin`, and gives the answer: for each component, the
  channel's head, each signed move whole and each version with its
  notes. It checks no move's signature: the following drive's tool does.
- A refusal of the read comes back as the cloud's `refused` and its own
  words. The read tries again under the family's one policy, as the
  token calls do.
- The crate's test of tool names reads every file but the Rust that the
  generator writes from the pinned copy, whose examples name the cloud's
  stores
  (`weirs-code-names-no-tool-of-the-family-and-no-source@3e9d1926a474`,
  proposed with this change).
- **BREAKING** for a caller that matches `weir_attach::Call` whole:
  `Call` gains `FollowReleases`.

## Capabilities

### New Capabilities

- `follow-releases`: a host's read of one follow's releases through
  `weir-attach`: its statement, its request, its answer, its refusals,
  its tries and the words it gives.

### Modified Capabilities

- `host-calls`: the five calls post to version 3's paths, and the attach
  gives each drive's stores.
- `host-calls-schema`: weir pins the set that holds version 3, whose
  bodies weir sends and reads, the follow's read among them; the
  limits of version 3; the crate's test of tool names leaves out the
  generator's output.
- `host-attachment`: the file that the attach writes holds each drive's
  stores, as the cloud's answer gives them.

## Impact

- `devenv.yaml` and `devenv.lock`: the input `schemas` at the new
  commit, and the comment over `WEIR_PUBLISHED_SCHEMAS` in
  `devenv.nix`.
- `crates/weir-attach/src/bodies/`, written again by the generator:
  `mod.rs`, `v1.rs`, and new `v2.rs` and `v3.rs`.
- `crates/weir-attach/src/`: `bodies.rs`, `calls.rs`, `downloads.rs`,
  `error.rs`, `files.rs`, `lib.rs`, `policy.rs`, `statement.rs`,
  `tokens.rs` and `uploads.rs`, a new `follows.rs`, and their unit tests, among them a
  new `src/tests/follows.rs`; the crate's `Cargo.toml` description.
- A tool that attaches a host writes each drive's stores into
  `host.toml` once it takes this revision of weir, so a store that the
  cloud does not keep for a drive stays on the host.
- The following drive's tool calls `follow_releases`, checks each signed
  move and makes each new version a capture. That is the tool's change.
