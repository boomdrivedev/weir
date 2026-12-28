# Design

## Context

See proposal.md for why. The claims:

| Claim | Version |
|---|---|
| `a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach` | `47e68fef4e8d` |
| `weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller` | `e0594a4578d6` |
| `weirs-code-names-no-tool-of-the-family-and-no-source` | `3e9d1926a474` |
| `weirs-test-code-names-no-tool-either` | `eefaa714b65f` |

`registry_statement.rs` is the pattern: a path, a key store, an origin and
a halt go in, and a statement formed in `statement.rs` comes out. The
change stands on weir's main, which its caller pins.

## Goals / Non-Goals

**Goals:** one owner of the offer's bytes, beside every other statement.

**Non-Goals:** no relay's key, no key agreement and no seal, which are the
caller's; no check of a member, a drive or a time, which the caller makes
before it asks; no check of an offer, which the page makes; no part in
weir-resident.

## Decisions

### 1. One function, in the way of `registry_statement`

`relay_offer.rs` holds:

```rust
pub struct RelayOffer<'a> {
    pub origin: &'a Origin,
    pub relay: &'a str,
    pub drive: &'a str,
    pub place: &'a str,
    pub member: &'a str,
    pub browser_key: &'a [u8],
    pub nonce: &'a [u8],
    pub relay_key: &'a [u8],
    pub ends_at: &'a str,
}

pub async fn relay_offer(
    labels: &CallLabels,
    path: &Path,
    store: &dyn KeyStore,
    offer: &RelayOffer<'_>,
    halt: &Halt,
) -> Result<SignedRelayOffer, CallError>
```

`SignedRelayOffer` has `key()`, the host's public key's 32 bytes, and
`signature()`, its 64 bytes. Its debug form shows neither. The fields are
checked first, then `attached` reads the file and `key_of` the key, so a bad
field costs no read of the credential store. The errors are `CallError`'s.

An `Origin` is never empty and holds no NUL byte, so the type refuses what
`field` refuses in the other texts.

### 2. The bytes are formed in `statement.rs`, through `context`

`statement.rs` gains the name `terminal relay` and a function that checks an
offer's fields and forms its bytes. A key or a nonce may hold a NUL byte,
and its fixed length keeps the bytes unambiguous, so another length is
refused. Not taken: a function that signs bytes a caller gives as a whole,
since the host's key would then sign any statement.

### 3. The test reads the cloud's example, copied whole

`crates/weir-attach/tests/relay-vector.json` is a copy, byte for byte, of
the example that both ends of a relay are held to: SHA-256
`f188fc7a3c1e3c6efefc34f53157a2b4ae5f8f7dce635bc6cfca0dfbb1eae00a`. Every key
in it was made up for the file and signs nothing else.

The example holds names of the family's tools, in its origin and in its
signed bytes. The names test reads every file of the crate, so it leaves out
this one file by its path, as it leaves out the generated bodies: the words
are the cloud's, and a copy with other words would no longer be the example.
The rule on names rules out a module's words, and the file is no module. The
Rust of the test names no tool: it takes the first word of the labels from
the example's own signed bytes, before `.v1 terminal relay`.

## Risks / Trade-offs

- [The example's form changes at its source] → The copy names its digest
  here, and one function holds the form.
