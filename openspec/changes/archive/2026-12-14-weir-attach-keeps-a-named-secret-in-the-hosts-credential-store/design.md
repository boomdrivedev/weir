# Design

## Context

`weir-attach` keeps one secret, the host's key, in the host's credential
store (`the-hosts-key-is-kept-only-in-the-hosts-credential-store@c1481886e7e1`).
It names the key by its `host.toml`'s path
(`a-hosts-key-is-kept-under-the-path-of-its-host-toml@cb2db88bb6cb`).
On macOS it runs `/usr/bin/security` alone
(`the-hosts-key-is-read-through-macos-own-security@bef59f2501f6`,
`weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy@b57e81d39f71`).
On Linux it runs the user's `systemd-creds` of systemd 256 or later, in
`credstore.encrypted` beside the `host.toml`
(`weir-attach-keeps-a-hosts-key-on-linux-beside-its-host-toml@0b1d96297164`).

`KeyStore` is the trait of the key's stores. Seven tools implement it in
their own code: flume, sluice, timber, millpond, boom, headwater and
rollway, each to wrap `credential_store` or to fake a store in a test.

The first caller of a tool's secret is eddy's part for Wispr Flow, which
keeps a person's sign-in and writes it back each time it renews it
(`eddys-wispr-part-reads-wispr-flows-remote-mcp-server@98a60088b796`).

The design rests on these claims besides:
`no-crate-keeps-state-or-outlives-its-call@8a23b0c8daa1`, so the caller
gives every part of a secret's name and weir reads no environment
variable; `no-record-of-weirs-holds-a-secret@7e353b9f1b8d`, so no
command line, error or debug form holds a secret;
`weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da` and
`weirs-test-code-names-no-tool-either@eefaa714b65f`, so the code and
its tests name the tool `example`;
`no-credential-in-the-repository@a349a974ad13`, so each test makes its
secrets from random bytes or fixed bytes that are no credential;
`logic-is-tested-as-units-and-few-tests-run-the-binary@85a7e3da7f26`;
and `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`. The
design departs from no claim.

## Goals / Non-Goals

**Goals:**

- One store of a tool's secrets in weir, the same on macOS and Linux,
  which every tool calls in place of a store of its own.
- The host's key, its names and its callers stay as they are.

**Non-Goals:**

- A delete of a secret. A tool replaces a secret with a new one.
- A store on an operating system other than macOS and Linux.
- An access list for each program on macOS (see Risks).
- eddy's sign-in itself: eddy calls the store from its own code.

## Decisions

### 1. A secret is named by its tool's folder, its tool and its name

`SecretName::of(folder, tool, name)` takes the three parts from its
caller.

- On macOS the keychain item's service is `weir-attach.<tool>.<name>`,
  and its account is the lowercase hex SHA-256 digest of the bytes of
  the folder's absolute path, as the host's key's account is of its
  `host.toml`'s path.
- On Linux the credential is `weir-attach.<tool>.<name>`, in the folder
  `credstore.encrypted` inside the tool's folder, made mode 0700.
- The tool's name and the secret's name are each 1 to 32 characters of
  lowercase ASCII letters, digits and hyphens, the first a letter. Each
  goes unquoted into a line of `security -i`, a systemd credential's
  name and a file's name. With no dot in either, `weir-attach.<tool>.<name>`
  splits one way only. The host's key is `weir-attach` with one account
  on macOS, and `weir-attach.<64 hex digits>` on Linux, so no secret's
  name is a key's name.
- weir does not resolve the folder's path. A tool gives the same path
  each time, as a tool gives its `host.toml`'s path.

A tool gets back only what it kept under its own three parts. Two
folders, as two configurations of one tool, keep two secrets on both
operating systems alike.

Not taken:

- The tool and the name alone, with the Linux folder from the caller.
  macOS would keep one secret where Linux keeps two.
- The folder from `$XDG_CONFIG_HOME`. weir reads no environment
  variable, and a shell and a service that differ in it would read two
  secrets.
- The folder of a `host.toml`. A host with no account has no
  `host.toml`, and a tool's secret is no part of the host's attachment.
- The service `weir-attach.<tool>` with the account `<name>.<digest>`.
  The chosen form shows the tool and the secret together in the
  keychain, and keeps the account form of the host's key.

### 2. A secret is 1 to 2048 bytes, held in base64 on macOS

A `Secret` holds any bytes, 1 to 2048 of them, in memory that is wiped
when it drops. Its debug form is `Secret(..)`. `Secret::new` refuses an
empty or a longer secret with its length and the bound.

- On macOS the keychain item holds the secret in standard base64 with
  padding: `security -i` reads one line of text for each command, and
  base64 holds 3 bytes in 4 characters. A read decodes the item. An item
  that does not decode, or that decodes to 0 or more than 2048 bytes, is
  refused, naming the run.
- On Linux `systemd-creds` takes the secret's bytes as they are on
  standard input, and gives them back on standard output. Output of 0
  or more than 2048 bytes is refused, naming the run.

The bound comes from `security -i`. On macOS 27.0.1 (26A434), checked
on 2026-12-14 in keychains made for the check, `security -i` reads at
most 4096 bytes of a line. It cuts a longer line and runs the rest as a
second command. So an `add-generic-password` whose line is longer keeps
a cut password, in the default keychain where the cut drops the
keychain's argument. A base64 secret with `+`, `/` and `=` came back
the same through a line of 2908 bytes.

The longest line is `add-generic-password -U -s ` (27 bytes), the
service of 77 bytes, ` -a ` and the account (68 bytes), ` -w ` and
2732 characters of base64: 2908 bytes. A keychain's path, quoted, adds
at most 1027 bytes, since macOS opens no path past 1024 bytes. So each
line holds 3935 bytes or fewer. Linux takes the same bound, so a tool's
secret is kept on both or on neither.

A tool whose secret is longer keeps its parts as several named secrets,
such as a sign-in's renewal token alone.

Not taken:

- Hex, as the host's key is held. It halves the bound to about 1900
  bytes.
- One secret over several keychain items. A keep that stops between
  items leaves a mix of an old and a new secret.
- A file that a key in the keychain encrypts. It adds a cipher and a
  file format of weir's own, for a bound that no caller needs now.
- The secret as an argument of `security`. Any process of the host
  reads a command line (`no-record-of-weirs-holds-a-secret`).

### 3. One trait for the secret's stores, beside `KeyStore`

```rust
pub trait SecretStore: Send + Sync {
    fn keep_secret(&self, name: &SecretName, secret: &Secret) -> Result<(), KeyError>;
    fn read_secret(&self, name: &SecretName) -> Result<Option<Secret>, KeyError>;
}
pub fn secret_store() -> Result<Box<dyn SecretStore>, KeyError>;
pub fn secret_store_for(os: &str) -> Result<Box<dyn SecretStore>, KeyError>;
pub fn keep_secret_and_read_back(
    name: &SecretName,
    secret: &Secret,
    store: &dyn SecretStore,
) -> Result<(), KeyError>;
```

- `Keychain` and `SystemdCreds` implement `SecretStore` beside
  `KeyStore`, through the runs they have: `Keychain` forms its
  `security -i` line and its `find-generic-password` arguments for a
  service and an account, and `SystemdCreds` runs `encrypt` and
  `decrypt` for a credential in a folder. A key and a secret share each
  run.
- `secret_store_for` gives the keychain for `macos`, opens
  `SystemdCreds::for_user` for `linux`, and refuses any other operating
  system, as `credential_store_for` does.
- `keep_secret_and_read_back` keeps the secret, reads it back and
  refuses where the store gives another secret or none, as
  `key_for_attach` does for a new key. It finds a store that cuts or
  drops the secret before the tool relies on it.
- The methods are named `keep_secret` and `read_secret`, so a type that
  implements both traits calls each with no qualified path.

Not taken: methods added to `KeyStore`. Each of the seven tools'
implementations would stop building.

### 4. `KeyError` holds the refusals of a secret

`KeyError` is the error of each store's opening and of each run. It
gains:

- `RelativeFolder(PathBuf)`: the folder is not absolute.
- `SecretName { part, given }`: the tool's name or the secret's name,
  with which part it is, breaks the alphabet or the length.
- `SecretLength(usize)`: a secret of 0 or more than 2048 bytes.
- `SecretNotGivenBack { folder, tool, name }`: the read-back found
  another secret or none.

The words of `NoStore`, `NoSystemdCreds`, `OldSystemd` and
`NoSystemdVersion` name a host's key and a tool's secret, since one
refusal comes from both. Two tests compare those words, and change
with them. No variant holds a byte of a secret.

Not taken: an error of its own for secrets. Each store's opening and
each run already give `KeyError`, and a second type would copy each of
their refusals.

## Risks / Trade-offs

- [Every program that runs as the person's user can ask `security` or
  `systemd-creds` for any item of that user. Every agent on a host runs
  as that user (`every-agent-on-a-host-runs-as-its-persons-user@c6c894cece54`).
  weir gives a secret back to its own tool's three parts alone, and the
  credential store keeps other users out.] → The same holds of the
  host's key. On macOS an access list for one program needs that
  program to write the item through the Security framework, which
  `weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy`
  did not take.
- [A tool's folder that moves leaves its secrets under the old path.]
  → The tool asks the person to sign in again, as a moved `host.toml`
  attaches again.
- [A later macOS reads a shorter line in `security -i`.] → The keep
  reads each secret back and refuses a cut one.
- [Boomdrive's `boomdrive-hosted` crate keeps a partition's key in a
  keychain and `systemd-creds` store of its own.] → That store is
  boomdrive's to move onto weir's, under
  `a-host-has-no-runner@01104ae2c7cf`; this
  change does not touch boomdrive.

## Migration Plan

None. A secret is a new item or credential, and the host's key keeps
its names. A weir that predates the change leaves a secret's item and
credential alone.

## Claim

This design proposes the decision
`weir-attach-keeps-a-tools-secret-under-its-folder-its-tool-and-its-name`
to Boom, from decisions 1 and 2.
