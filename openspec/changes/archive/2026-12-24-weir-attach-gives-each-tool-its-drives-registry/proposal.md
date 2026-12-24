# Proposal

## Why

A tool on an attached host learns its drive's registry only from the
cloud's answer to a sync token's ask
(`a-timber-sync-tokens-answer-names-the-drives-registry@c9a9c123b0c8`,
`timber-binds-the-registry-of-the-checkouts-drive@0530fb986adc`).
weir-attach makes that ask for every tool, and drops the registry from
the answer it reads. So no tool on an attached host can bind the registry
that the cloud names, and none may make a signed call of its own to learn
it.

## What Changes

- A sync token of weir-attach keeps the drive's registry that the cloud's
  answer names: its name, the drive's path in it and whether it is the
  hosted one.
- An open store of weir-resident gives its tool that registry when the
  tool asks, from the sync token that the store's sync holds or its next.
  The tool's own resident then answers it over the tool's socket.
- The ask for the registry follows the rules of each other ask for the
  store's token: its renewal, the hour after the cloud's refusal, the
  store's shut, and a bound that the tool names.

No version of the calls moves. weir-attach already makes version 7 of the
host's calls, whose sync token answer names the registry, from the
published set that weir's shell pins, which marks version 7 stable.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `host-sync-tokens`: a sync token keeps the registry that its answer
  names.
- `store-sync`: an open store gives its tool the drive's registry.

## Impact

- `crates/weir-attach`: `tokens.rs`, which gains the type `DriveRegistry`,
  and its export.
- `crates/weir-resident`: a new module `registry`, a method of the open
  store, and the one ask for a store's token that its connections share
  with it.
- No breaking change: `SyncToken::new` and the trait `Tokens` stay as they
  are, so a tool takes the new weir by its pin alone.
- The tool that publishes to the registry binds it in its own repository,
  by a fix that takes this weir.
