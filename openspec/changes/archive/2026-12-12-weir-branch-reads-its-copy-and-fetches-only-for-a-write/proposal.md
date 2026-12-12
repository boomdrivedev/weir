# Proposal

## Why

weir-branch calls the remote at each read of a branch: a fetch, and a
listing where the fetch fails. A writer reads the branch before each
write, and a reader of many branches reads each one and lists the rest
on its own. So a tool that reads its state each pass calls the remote
many times in each pass. The family now fetches only when an act needs
the remote's state, and every other read uses the copy
(`sluice-host-alone-fetches-and-only-when-an-act-asks`,
`a-host-fetches-only-for-an-act-even-under-load`). weir-branch is the
part of that rule that weir owns: the read and the write of a shared
branch, which other tools take.

## What Changes

- **BREAKING** A read of a branch on a remote reads the tip that its
  copy holds, and makes no call to the remote. A copy that no fetch
  made reads as no tip. A branch with no remote reads as before.
- A new fetch, on a remote and its copy, brings the branches it names
  and every branch under the prefixes it names into the copy in one
  call. A named branch that the remote lacks fails no fetch. Each
  branch of the copy that the fetch covers and the remote no longer
  holds is gone from the copy after it. A fetch of nothing makes no
  call.
- A new listing gives the copy's branches under a prefix, in name
  order, with no call to the remote.
- **BREAKING** A write forms on its copy's tip and pushes with that tip
  as the expected old value. It makes no call before the push. It
  fetches its branch only after the remote refuses the push, then forms
  the write again on the new tip, up to its bound, as before
  (`a-write-lands-only-on-the-tip-it-was-checked-on`). A landed write
  leaves the copy at its commit.
- The listing `git ls-remote` goes: no call of weir-branch's runs it.
  The fetch and the push stay one try each to the family's limit or
  the caller's halt (`no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit`).
  A failed fetch fails at a new step, the fetch.
- The pack's protocol cases gain writes that land on the remote after
  the copy's fetch, and a case of a write on a copy behind its remote.
  A runner fetches the branch into the copy before a case's first
  write.

## Capabilities

### New Capabilities

- `shared-branch-copy`: a remote's copy of its shared branches: the one
  fetch of named branches and prefixes, what it brings and what it
  leaves out of the copy, the listing under a prefix, and the names and
  prefixes it takes.

### Modified Capabilities

- `shared-branch-write`: a read gives the copy's tip with no call; a
  write fetches only after a refused push, and a landed write leaves
  the copy at its commit; the calls that reach the remote are the fetch
  and the push, and a stopped or halted fetch fails the write at its
  fetch step.
- `shared-branch-cases`: a case may land writes on the remote after the
  copy's fetch, a runner fetches the copy before the first write, and
  the pack holds a case of a write on a copy behind its remote.

## Impact

- `crates/weir-branch`: `keeper.rs` (the read, the fetch, the listing,
  a remote and its copy, the fetch step), `write.rs` (the write's
  read and its fetch after a refused push), `lib.rs`, `Cargo.toml`'s
  description, and the tests under `src/` and `tests/git/`.
- `pack/branch/`: a new case, and the case format's new field.
- The public API of `weir-branch` changes. A tool that takes it reads a
  remote's branch from the copy, and calls the fetch where an act needs
  the remote's state. The tool moves to it when it moves its pin of
  weir (`a-tools-flake-takes-each-git-dependency-from-its-lock`).
- No other crate of weir reads a branch on a remote: `weir conform`
  writes a branch with no remote.
