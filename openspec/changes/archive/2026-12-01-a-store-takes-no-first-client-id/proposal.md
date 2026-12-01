# Proposal

## Why

weir-resident's opening takes a first client id, so that a store that a
tool wrote before under its own client id keeps that id. Its one use is
to carry over the stores that a tool wrote before weir opened them. That
is transition code. The narrative `what-boomdrive-delivers` says that no
code carries a transition: an agent moves the data, in a step that the
change names. A review of weir-resident found the field and its test.

## What Changes

- **BREAKING** `Opening` loses `first_client_id`. A store's client id is
  the one that `client-id` in its folder holds. Where the folder holds
  none, weir makes 32 random lowercase hex digits and writes them there.
- `OpenError::ClientId`, the refusal of a first client id that is empty
  or holds a space, goes with the field.
- The tool-stores requirement "A store keeps its client id in its
  folder" gives way to "A store's client id is the one its folder
  keeps", which names no first client id. OpenSpec drops no scenario of
  a modified requirement, so the change removes the one and adds the
  other. The new requirement keeps the scenarios "A client id made at
  the first opening" and "A client id kept", and a new scenario proves
  that weir takes a `client-id` that its folder holds before the first
  opening.
- The requirement "A store that a tool wrote before keeps its events" is
  removed. When a tool moves to weir-resident, an agent writes the
  client id that the tool wrote under into `client-id` in the store's
  folder, once, before the tool first opens the store through weir.
- The tests `a_first_client_id_given`,
  `a_first_client_id_that_is_refused` and
  `a_store_that_a_tool_opened_on_its_own` go. `a_client_id_kept` opens
  the store again with nothing given.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tool-stores`: a store's client id is the one its folder keeps, or one
  that weir makes. No tool gives one. A store that a tool wrote before
  weir opened it has no requirement of its own.

## Impact

- `crates/weir-resident/src/store.rs`: `Opening`, `Opening::new`,
  `OpenError` and the opening's reading of the client id.
- `crates/weir-resident/src/tests/folder.rs` and
  `crates/weir-resident/src/tests/commit.rs`.
- No tool sets `first_client_id` yet: no tool takes weir-resident on its
  main.
