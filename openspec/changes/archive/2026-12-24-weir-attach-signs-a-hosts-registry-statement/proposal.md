# Proposal

## Why

A host signs in to the cloud's registry with its own key
(`a-host-signs-in-to-the-registry-with-its-key-and-a-job-with-githubs-token@9d7a14e6380c`),
and the cloud takes a statement that the key signs as the host's refresh
token. Each statement of a host's key comes from weir-attach
(`a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach@47e68fef4e8d`),
which forms none for the registry yet, so no host can sign in there.

## What Changes

- weir-attach gives a host's registry statement for a `host.toml`, an
  origin and a time: `host.<key>.<time>.<signature>`, signed by the key
  kept for that file over the registry's context, with no nonce.
- weir-resident gives that statement to a tool's resident, whose socket
  answers the program that asks for it. It signs at the time of the ask
  and keeps nothing of it.
- No word, debug form or error of either holds a statement or a
  signature.

## Capabilities

### New Capabilities

- `registry-statement`: a host's statement for the cloud's registry: its
  form and what its key signs, the key and the origin it is for, how a
  resident gives it to an ask on its socket, and how an ask is refused.

### Modified Capabilities

None.

## Impact

- `crates/weir-attach`: a module of the registry statement, one form in
  the statement's module, and two exports.
- `crates/weir-resident`: a module that a resident's socket code calls.
- No new dependency, no call to the cloud, no change of a stored format,
  and nothing breaking. A tool takes the change by a new pin of weir.
