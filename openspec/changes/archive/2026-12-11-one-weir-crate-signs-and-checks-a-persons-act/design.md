# Design

## Context

See proposal.md for why. Boom signs a person's act at the machine in
`crates/boom/src/sign.rs`: a `Key` (the private key file and the program
that gives its passphrase), the seams `Keys` and `Signer`, and
`SshKeygen`, which runs `ssh-keygen -Y sign -n boom -f <key>` with the
signed part on standard input, `SSH_ASKPASS` and
`SSH_ASKPASS_REQUIRE=force` where the settings name a passphrase program,
and the program's standard error passed to the person's as it writes it.
Its judge checks the signature in `crates/judge/src/sign.rs`: the key one
of the two security key types, then the namespace `boom`, SHA-512, the
key, the signature over the signed part, and last the user-presence flag,
each refusal in words. The judge also reads a passkey's signature in
OpenSSH's `webauthn-sk-ecdsa-sha2-nistp256@openssh.com` form, which the
drive's page makes in a browser.

Rollway's proposed design takes the same signature at the host in the
namespace `rollway`, from a key its own settings name, refused before
`ssh-keygen` runs where the key is no security key, and checked before
the answer is written.

The claims this design rests on:

- `a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key@29dbbf10f2cc`,
  for the signature, the two key types and the user-presence flag
- `a-proposals-yes-is-signed-in-rollway-and-rollway-links-to-boom@f90647c2bdc1`
  and, proposed,
  `a-members-answer-in-rollway-is-signed-on-the-host-by-their-security-key@45cb6e650d68`,
  for a second namespace
- `boom-keeps-the-persons-key-in-its-own-settings@f39b91a12bda` and,
  proposed, `rollway-keeps-the-members-key-in-its-own-settings@c54c8f31fad5`,
  for the key and its passphrase program in each tool's own settings
- `no-crate-keeps-state-or-outlives-its-call@8a23b0c8daa1`
- `each-process-a-tool-starts-goes-through-weir-residents-child-call@2bce19daa836`,
  from which this design departs (decision 3)
- `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`
  and `weirs-test-code-names-no-tool-either@eefaa714b65f`
- `no-credential-in-the-repository@a349a974ad13`: each test's key is
  made in software when the test runs
- `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`,
  `a-rule-over-every-input-is-one-property-test@e907c4f925b9` and
  `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`
- `each-part-is-a-moon-project@561ca40fb85c` and
  `one-task-per-check@1c550fb50c1d`
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`

This design's own decision is proposed to Boom as
`weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace`.

## Goals / Non-Goals

**Goals:**

- One crate signs a person's act at the machine with their security key
  and checks that signature, in the namespace its caller gives, as Boom
  does today for the namespace `boom`.
- A key that is no security key never reaches `ssh-keygen`, and a
  signature that the check refuses never leaves the signer.

**Non-Goals:**

- Boom and Rollway. Each moves onto the crate in a change of its own.
- A passkey's signature in OpenSSH's webauthn form. The browser makes it
  on the drive's page, not at the machine, and `ssh-key` 0.6 does not
  read it. The check refuses it as no SSH signature.
- Software keys for a caller's tests. Each caller keeps its own until
  two callers hold the same.
- Settings. The caller reads its own and passes the key's path and its
  passphrase program.

## Decisions

### 1. One crate, the namespace its caller's

`weir-sign` holds the whole act at the machine: the key a caller names
(`Key`), the seams `Keys` and `Signer`, `SshKeygen`, and the check,
`verify`. Every call that signs or checks takes the namespace from its
caller, so one crate serves every tool, each in its own namespace, and
the crate names none.

```rust
let keys = SshKeygen::default();
let signer = keys.signer(&Key { path, askpass })?;     // refuses a plain key
signer.tell("The accept takes 3 versions. Touch your key.\n");
let signature = signer.sign("example", act)?;           // checked before it returns
verify("example", signer.public_key(), act, &signature)?;
```

- Not taken: a namespace fixed in the crate, or a crate for each tool.
  Each tool then keeps a copy of the check.

### 2. ssh-key 0.6.7 reads the signature and verifies it

The check reads the armored signature with `ssh-key`'s `SshSig` and
verifies it with `PublicKey::verify`, with the crate's `ed25519` and
`p256` features for the two security key types. It reads the
user-presence flag from the signature's own bytes, where `ssh-key` puts
the authenticator's flags and counter at the end. 0.6.7 is the release
Boom's judge takes, so a build that holds both holds one copy.

- Not taken: OpenSSH's `ssh-keygen -Y verify`. A reader would then need
  OpenSSH, and the check would run a program.
- Not taken: a reader of the wire format of its own. `ssh-key` reads
  and verifies both types, and Boom's judge proves it on real signatures.

### 3. ssh-keygen runs through std's `Command`, waited on to its end

The signer runs `ssh-keygen` with std's `Command`, writes the act to its
standard input, passes its standard error to the caller's as the program
writes it on a scoped thread, keeps those words for a failure, and waits
on the program to its end before the call returns.

This departs from
`each-process-a-tool-starts-goes-through-weir-residents-child-call`. A
child of that call writes its output to files that the run reads once
its group has ended, so the person would not see the key ask for its
touch until the act was signed or refused. The signature is made in a
command's own process, which has no resident and no runtime, and the
program ends with the call (`no-crate-keeps-state-or-outlives-its-call`).
`weir-schema` departs alike for `git` and `node`.

### 4. A security key alone, refused before the program runs

`Keys::signer` reads the key's public half, `<key>.pub`, and refuses a
key of any type but `sk-ssh-ed25519@openssh.com` and
`sk-ecdsa-sha2-nistp256@openssh.com`, naming its type and both of
those, before any program runs. A plain key file signs with no one
present, so it never signs a person's act.

### 5. The signer answers only what the check takes

`SshKeygen`'s signer holds what its program wrote to the check, in the
namespace it was asked and against the key it read, and answers the
refusal in place of the signature. So a caller never writes an act
whose signature its readers refuse.

### 6. Each refusal is a value with its words

`verify` answers a `Refusal`, one variant for each reason, in the
order the check finds them, whose words say why as Boom's judge says
them, with the namespace its caller's. A signer's failure is a
`SignError`: a public half that cannot be read, a key of another type,
a program that did not sign, or a signature that the check refuses.

## Risks / Trade-offs

- `ssh-keygen` waits for the touch with no limit of weir's. The
  authenticator ends the wait when no one touches it.
- macOS's own `ssh-keygen` has no support for security keys. A person
  runs an OpenSSH that does, and `SshKeygen` takes its path.
- The tests never touch a real key. They sign with keys made in
  software, as an authenticator signs, and stand in for `ssh-keygen`
  with a script of their own that writes such a signature.
