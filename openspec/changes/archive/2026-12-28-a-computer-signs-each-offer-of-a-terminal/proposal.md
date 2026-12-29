# Proposal

## Why

A page shows an agent's terminal over a relay that the cloud carries and
cannot read. The page knows which computer it speaks with only where that
computer's own key signs the offer of the relay. weir-attach alone signs
with that key
(`a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach@47e68fef4e8d`),
and it signs no such offer yet.

## What Changes

- weir-attach gains one function that signs the offer of a terminal's relay
  with the key kept for a `host.toml`. It forms the signed bytes itself from
  the offer's fields, and gives the host's public key and the signature.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `host-calls`: gains one requirement, the signed offer of a terminal's
  relay, beside the other statements of the host's key.

## Impact

- `crates/weir-attach`: one module, its exports, one form in the
  statement's module, and one example file that a test reads.
- No new dependency, no call to the cloud and nothing breaking. A tool
  takes the change by a new pin of weir.
