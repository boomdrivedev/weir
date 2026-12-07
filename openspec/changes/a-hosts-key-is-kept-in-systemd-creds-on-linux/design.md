# Design

## Context

See proposal.md for why. `credential_store_for` gives the macOS
keychain for `macos` and refuses every other operating system with
`KeyError::NoStore`. flume's `host attach` and `flume host` call
`credential_store` at each ask of the store, and refuse with its error
before any call to the cloud
(`an-enrollment-checks-the-host-before-it-sends-the-token@c8696ac50890`).

Boomdrive's runner keeps each partition's key on Linux with
`boomdrive-hosted`'s `SystemdCreds`: it runs `systemd-creds` by name,
asks its `--version` when it opens the store and refuses a systemd older
than 256, makes the user's `$XDG_CONFIG_HOME/credstore.encrypted` for
the user alone, and runs `encrypt --user --name=<name> - <file>` and
`decrypt --user --name=<name> <file> -`, the key on standard input and
standard output. A file that is not there is a key that is not kept.

The claims this design rests on:

- `the-hosts-key-is-kept-only-in-the-hosts-credential-store@c1481886e7e1`
- `a-hosts-key-is-kept-under-the-path-of-its-host-toml@cb2db88bb6cb`
- `a-hosts-identity-is-a-key-pair-made-on-the-host@67862e2729d6`
- `a-host-has-no-runner@d655f73900fe`
- `weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller@e531de022714`
- `weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy@b57e81d39f71`,
  whose macOS store stays as it is
- `an-enrollment-checks-the-host-before-it-sends-the-token@c8696ac50890`
- `no-crate-keeps-state-or-outlives-its-call@8a23b0c8daa1`
- `no-record-of-weirs-holds-a-secret@7e353b9f1b8d`
- `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`
  and `weirs-test-code-names-no-tool-either@eefaa714b65f`
- `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`
  and `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`
- `a-code-comment-says-its-point-or-names-a-claim@95c8978e9bfe`

## Goals / Non-Goals

**Goals:**

- On Linux, each host's key is kept and read as a credential that the
  user's `systemd-creds` encrypts, systemd 256 or later, under the name
  that its `host.toml`'s path gives.
- Every tool that reads one `host.toml`, as the same user, reads one
  key, whatever its environment.
- An old or missing systemd is refused before anything is kept, naming
  the version found and the version needed.

**Non-Goals:**

- macOS. The keychain store stays as it is.
- flume. It calls `credential_store` as it does now.
- Boomdrive's runner. Its partition keys keep their own names and their
  own store, `boomdrive-hosted`'s `SystemdCreds`, until Boomdrive builds
  on weir (`a-host-has-no-runner@d655f73900fe`).

## Decisions

### One store alike with Boomdrive's

`SystemdCreds` in a new `src/systemd.rs` keeps `boomdrive-hosted`'s
store as it is, so the two read alike and Boomdrive can take weir's
when it builds on weir:

- It runs `systemd-creds` by name, as `weir-branch` runs `git`. A
  credential binds to the host's key, its TPM where it has one, and
  with `--user` to the user, not to the program that made it, so no
  fixed path is needed, unlike the keychain's `/usr/bin/security`.
- `SystemdCreds::open` asks `<program> --version`, reads the number
  after `systemd ` on its first line, and refuses a number under
  `SystemdCreds::LEAST`, 256, the first systemd whose `systemd-creds`
  keeps a user's credential. `SystemdCreds::for_user` opens
  `systemd-creds`.
- Keeping runs `encrypt --user --name=<credential> - <file>`, and
  reading runs `decrypt --user --name=<credential> <file> -`. The name
  is sealed into the credential, so `systemd-creds` refuses a file
  given under another name.
- It makes its folder for the user alone, mode 0700, and
  `systemd-creds` writes the credential file itself. A credential file
  that is not there is a key that is not kept, and nothing runs.

It differs from Boomdrive's in four things, each for a claim of weir's:

- The name is `weir-attach.` and the account of its `host.toml`'s path
  (`a-hosts-key-is-kept-under-the-path-of-its-host-toml@cb2db88bb6cb`),
  given by `KeyName::credential`, as Boomdrive's is
  `boomdrive.<label>.<host>`.
- The folder lies beside the `host.toml`, as the next decision says.
- The credential holds the key's 64 lowercase hex digits, the form that
  the keychain's item holds, so weir's two stores keep one form.
- An error names the run and why it failed, and holds none of the run's
  input or output, as the keychain's errors do
  (`no-record-of-weirs-holds-a-secret@7e353b9f1b8d`).

### The credential lies beside its host.toml

The credential file is `credstore.encrypted/weir-attach.<account>` in
the folder of its `host.toml`. Its place is a function of the
`host.toml`'s path alone, so every tool that reads that `host.toml`
reads the same credential, flume host's user service among them, and a
host whose `host.toml` was lost finds its key again at the same path.

The options considered:

1. Beside the `host.toml`, in `credstore.encrypted`. Chosen.
2. The user's `$XDG_CONFIG_HOME/credstore.encrypted`, Boomdrive's
   folder, which the user's service manager searches. weir-attach
   would read an environment variable, which
   `no-crate-keeps-state-or-outlives-its-call@8a23b0c8daa1` rules out,
   and a person's shell and a user service that differ in
   `XDG_CONFIG_HOME` would read two credentials for one `host.toml`.
3. A folder that each caller gives. Each tool would name the folder
   alike by a rule of its own, which
   `a-hosts-key-is-kept-under-the-path-of-its-host-toml@cb2db88bb6cb`
   rejects for the key's name, and flume's calls of `credential_store`
   would change.

A tool reads the credential through `systemd-creds decrypt`, not
through a unit's `LoadCredentialEncrypted=`, so no service manager needs
to search the folder. This is proposed to Boom as the decision
`weir-attach-keeps-a-hosts-key-on-linux-beside-its-host-toml@0b1d96297164`.

### Three refusals of an old or missing systemd

`KeyError` gains `NoSystemdCreds`, with why the program could not be
run, `OldSystemd`, with the version found, and `NoSystemdVersion`, for
a `--version` that names none. Each one's words name what was found and
systemd 256. `NoStore`'s words name both stores. Before any of them,
nothing runs but `--version`, and no file is written.

`credential_store_for("linux")` opens `SystemdCreds::for_user`, and
gives its refusal as its own. flume refuses its attach with those words,
before it spends the code.

## Risks / Trade-offs

- [A unit that loads the credential with `LoadCredentialEncrypted=`
  does not find it in the folder that the service manager searches] →
  No tool loads it so. A tool that wants to gives the unit the file's
  path.
- [The tests run a script that stands in for `systemd-creds`, and seal
  nothing] → The script's own sealing turns the key's digits into other
  letters, so a test finds the key in the clear wherever weir wrote it.
  The attach on a NixOS host is the person's.
- [A `host.toml` moved to another path finds no key] → As
  `a-hosts-key-is-kept-under-the-path-of-its-host-toml@cb2db88bb6cb`
  says: the host attaches again with a new key.
