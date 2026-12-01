# Design

## Context

See proposal.md, "Why". The opening reads `client-id` in the store's
folder first. Where the folder holds none, it writes the tool's first
client id or, with none given, 32 random lowercase hex digits. It writes
through a file beside `client-id` that it renames onto it. Only the
first client id serves a store that a tool wrote before weir opened it.

The claims that bind the files of this change are the whole system's.
`boom query --path weir:crates/weir-resident/src/store.rs` names no
claim of the file's own. The change relies on these:

- `each-tool-keeps-its-own-store-for-each-drive`: one process leads a
  store, by `leader.lock`. The change leaves the lock as it is.
- `the-residents-skeleton-is-the-one-weir-crate-that-keeps-state`: the
  client id stays in the store's folder, and a random one names no
  machine.
- The narrative `what-boomdrive-delivers`, "No code carries a
  transition". The change removes the one part of the opening that
  carries one.

## Goals / Non-Goals

**Goals:**

- The opening takes no client id from its tool.
- A `client-id` that an agent writes into a store's folder before the
  first opening is the store's client id, and a scenario proves it.

**Non-Goals:**

- Moving any tool's store. That is the agent's step that the proposal
  names, when the tool moves to weir-resident.
- A check of what `client-id` holds. The opening takes the file's text,
  trimmed, as it does now.

## Decisions

### The folder's `client-id` is the one way to give a client id

A store's client id is the folder's `client-id`, else one that weir
makes. An agent that moves a store writes the file, and the opening
already reads it first. So weir needs no field and no refusal for a
given id.

Other option: keep the field for a tool that wants a client id of its
own. No tool needs one: LiveStore takes the client id as an input and
keeps it nowhere, and a random one names no machine.

### A new requirement takes the place of the client id's

"A store keeps its client id in its folder" holds the scenario "A first
client id given". OpenSpec refuses a modified requirement that drops a
scenario, so the delta removes the requirement and adds "A store's
client id is the one its folder keeps", with the two scenarios that
still hold and the scenario of a folder that holds `client-id` before
the first opening.

Other option: keep the scenario's name over other words. Its name would
then say what the scenario does not.

### The requirement on stores written before is removed

The requirement holds only for a store that another opening of LiveStore
wrote, and its one scenario gives the first client id. With the field
gone, its proof would be an agent's step, not weir's code. The REMOVED
requirement's Migration names that step. The scenario "A client id that
the folder holds before the first opening" proves the part of it that
is weir's: weir takes the client id that the folder holds.

## Risks / Trade-offs

- [A tool's store is opened through weir before an agent writes its
  `client-id`] → the store opens under a new client id, not the one
  that its events were written under. The agent's step comes before the
  tool's first opening through weir, and the proposal names it.
