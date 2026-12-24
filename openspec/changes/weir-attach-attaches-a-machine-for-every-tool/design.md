# Design

## Context

See proposal.md for why. The claims were read in Boom at entry 8342, each
at its newest accepted version. weir is read at main `5ce3fef0`, and
Flume at main `dfcc300b7`.

| Claim | Version |
|---|---|
| `a-machine-attaches-once-through-weir-attach-for-every-tool` | `2d3bc0d0975c` |
| `weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller` | `e0594a4578d6` |
| `flume-host-attach-makes-a-new-key-only-on-the-persons-ask` | `4981b03a6627` |
| `flume-host-attach-writes-only-host-toml` | `f0cfeb33724a` |
| `flume-host-attach-takes-json-and-exits-0-1-or-2` | `e2831d69701e` |
| `a-hosts-identity-is-a-key-pair-made-on-the-host` | `aaea7d8eb019` |
| `an-enrollment-checks-the-host-before-it-sends-the-token` | `990edd61b554` |
| `host-toml-lists-every-drive-the-host-keeps` | `093c6804d7af` |
| `a-hosts-attachment-lies-in-flumes-configuration-folder` | `cdb7ec246e1f` |

The person accepted `4981b03a6627`, on a machine that was removed, in
entry 8342. So this change builds its answer (decision 5).

What stands today:

- `crates/weir-attach` gives `attach()`, the call, and no flow. Its
  `key_for_attach` keeps a new key before the call, which the accepted
  key rule rules out.
- Flume holds the flow, in `crates/flume/src/host/attach.rs`: the code's
  form (`account_of_code`), the account's file (`account_file`), the
  choice of key (`Attach::run`, `kept_key`) and the keep, the put-back and
  the write (`Attach::keep`). It reads the key back only after the cloud
  took the attach.
- Each tool forms the folder itself and gives weir its path. Flume,
  sluice and boomdrive take only an absolute `XDG_CONFIG_HOME`. The
  others take any value that is not empty.
- A key's name is the digest of its `host.toml`'s path
  (`a-hosts-key-is-kept-under-the-path-of-its-host-toml@cb2db88bb6cb`),
  so a file at a new path finds no key.
- weir's shell pins the published schemas at `ac3cdcf1`, whose newest
  host calls are version 4.

## Goals / Non-Goals

**Goals:**

- One flow, whose rules no caller repeats.
- No store of an attached host stops as the tools move to weir's folder.
- Each tool takes the change by a new pin and a few lines.

**Non-Goals:**

- No tool's login, page or command. Each front door is its own tool's.
- No send of a drive's proof to the cloud (decision 8).
- No move of a joined drive's entry out of the host's own `host.toml`.
- weir gives no caller the two answers' new fields, a sync token's
  `registry` and a follow's `policy_records`. A change that needs one
  adds it.

## Decisions

### 1. The pin moves to `f3135766`, and the calls to version 7

`devenv.yaml` names `f3135766a4453a7ad47ccefc1886a829d7e2704b`, and
`devenv update schemas` writes the lock
(`weir-pins-the-published-schemas-as-an-input-of-its-shell@8c006c5f9bcb`).
Its marks call host calls 1 to 7 stable, so production speaks them
(`each-tool-offers-only-schema-versions-the-cloud-speaks@1d0eeebff959`).
weir-attach sends and reads version 7 alone, at `/host/v7/`
(`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@4c1fc17f2245`).

| Body | Version 4 to version 7 |
|---|---|
| attach, forge token, file uploads, file downloads | the same |
| `SyncTokenAnswer` | gains `registry`, optional |
| `FollowReleasesAnswer` | gains `policy_records`, required |
| `SignInCode*`, `AttachCode*` | new |

The statement keeps `<word>.v1 <name>`, and the socket's upgrade keeps
`/host/v1/connect`.

A version that production speaks only grows
(`a-released-schema-version-only-grows@0255d45b5e20`), so an answer of
version 7 can gain an optional property that this pin lacks. weir-attach
holds an answer to its file closed today, and would refuse it, so each
tool's sync would stop at the cloud's deploy. So it reads each answer and
each refusal through `weir_instance::read` over version 7's generated
`SCHEMA`, which leaves out such a property and holds the rest. The
generator does not change. A request stays held closed. Any other
change of a body takes the next version, which the cloud defines first.

The answer of a store's snapshot ask is read the same way, over
`calls/sync` version 1's `SCHEMA`. The pinned copy marks that version
stable, so `SnapshotAnswer` and the snapshot in it can each gain an
optional property too.

Each answer that weir-attach checks was read once for this gap. The
attach, the two tokens, the two file calls, the follow's read and each
refusal go through one function, `read_answer`, which reads them so, and
the two sign-in calls' answers go through it too. The tree-head key is one
line of text with no schema, and weir opens no socket, so neither has the
gap. The snapshot's answer was the one left.

The same set changes the ledger, which weir-ledger generates from: the
words of `v1.DriveStarted`, and two events of version 3,
`DriveRetirementAsked` and `DriveRetired`. The cloud's definition of the
ledger names the maker of each in `by`
(`an-event-that-names-its-maker-is-pushed-by-its-maker@2ad4f8c4d86b`).
The opening takes both, and the classes read each as an event that
carries nothing for the teams, the keys or the heads. The read's stop is
specified and tested with `v9.NoteWritten`, a name that no published set
of the ledger holds, so no later set breaks its scenarios.

Not taken: the sign-in at version 7 and the other calls at version 4,
which reads two versions at once.

### 2. weir forms the folder: `HostFolder`

A new module, `folder.rs`:

- `HostFolder::of(xdg_config_home, home)`, each an `Option<&OsStr>`, forms
  `weir` in the configuration home.
- `HostFolder::at(path)` takes an absolute path whole, for a test and for
  the folder that a copy reads.
- `path()`, `own()`, `accounts()` and `account(id)` give the paths.

The functions that take a folder's path keep their form, so a tool gives
them `folder.path()`. The name `weir` is weir's own, which
`weirs-code-names-no-tool-of-the-family-and-no-source@3e9d1926a474`
allows. weir gives the two values' names in a refusal and reads neither
(`no-crate-keeps-state-or-outlives-its-call@b1554fa01d59`).

### 3. One call attaches the machine: `attach_machine`

A new module, `attach_machine.rs`, takes three arguments:

- `Machine`: the calls' labels, the `HostFolder`, the machine's name, the
  `KeyStore`, the `IdKeyStore` and the halt.
- `Login`: the cloud's address, an attach code or none, and whether the
  person asked for a new key.
- `tell`: a function that is given each `Step`. A step is `Confirm`, with
  the sign-in code, the confirm page's address, the link and the lapse, or
  `JoinsAgain`.

It answers `Attached` or `AttachRefused`. weir prints nothing. The caller
writes each step in its own words, on standard error, so its standard
output holds the answer alone. `JoinsAgain`'s text is the sentence that
`4981b03a6627` gives, which names no product, so each front door says one
thing.

The order:

1. The address, the machine's name, every `host.toml` of the folder, the
   folder's write, and the credential store. With a code, its form and its
   account too.
2. With no code, the sign-in (decision 6), and then the form and the
   account of the code that it gives.
3. The folder's lock, and the account's file read again.
4. The key (decision 4), and each own drive's proof (decision 8).
5. The attach, and once more where the answer is `removed` (decision 5).
6. The key kept and read back, then the file, then the joined drives' id
   keys deleted.

Step 1 keeps Flume's rule that every account's file reads and is one that
an attach wrote. Before a sign-in the account is not known, so a file
that weir may not write is found before the person is asked for anything.

The lock is the one that `make_drive` takes, moved to be shared. It is not
held through a sign-in, which waits on a person for minutes. The flow
tries it and waits on tokio between tries, to the caller's halt. A
blocking wait would hold the runtime's one thread, and with it the attach
that holds the lock.

The code's form is the published one, whose secret is 43 characters.
Flume's reading takes a secret of any length. The exact form refuses a
code cut short in a paste before it is sent.

`attach()`, the call, stays public. A tool that attaches through it today
can take the new pin before it drops its own flow.

### 4. The key

Under the lock, weir reads the key kept under the account's path before
it calls. It sends that key where the account's file stands, the key
gives the file's `host_id`, and no new key was asked for. Otherwise it
sends a key made new.

`a-hosts-key-is-kept-under-the-path-of-its-host-toml@cb2db88bb6cb` says
that a host whose `host.toml` was lost attaches again with its kept key.
Point 3 of `4981b03a6627` says that an account with no file is sent a key
made new. This change follows the second: it is newer, it is the rule of
this very choice, and Flume does it today. weir's spec `host-key` held the
first, and its requirement goes with `key_for_attach`.

A key kept before the call is not replaced until the cloud answers. Where
the file cannot then be written, the key read before the call goes back.
Where there was none, the new key stays under the path with no file, and
the next attach replaces it.

**The store's check.** The accepted rule asks that the store keep a key
and give it back before a code is sent. A key kept under the account's
name for the check would replace the account's own. So the check makes a
drive id key, keeps it under its own id through the `IdKeyStore`, reads it
back and deletes it. It is the same credential store and the same program,
and that trait has a delete. A new method on `KeyStore` was not taken:
every tool implements that trait, so each would have to change.

### 5. A machine that was removed

This is where the answer of `4981b03a6627` comes in: at step 5, between
the first attach's refusal and the refusal of the flow. It adds a step to
`tell` and no field to the answer.

With the cloud's half in place, the cloud refuses a removed machine's key
as `removed` before the code is spent, so the same code goes once more
with a new key. The step is told only once the cloud took that key.

**Until the cloud's half is on its main**, the cloud takes that key. At
`9465191ff3` an attach of a removed machine's key is answered 200, spends
the code, and gives the removed host its own row back. So weir sees an
attach like any other: it sends one attach, keeps the key, writes the file
with the same host, and gives no `JoinsAgain`. The machine comes back as
the host that it was, not as a new one. A person who wants a new machine
asks for a new key. weir does not try to detect the case, since nothing in
the answer shows it.

Neither half waits for the other. `removed` is already a refusal word of
version 7, and weir acts on that word alone, so the day the cloud answers
it, the rule holds with no change of weir and no new version. The tests
hold the rule against a Worker of their own.

The claim says that weir-attach writes the sentence on standard error.
Here the caller writes it, with weir's text. A crate of weir prints
nothing, and the front door owns its own standard error, where it may
draw a prompt.

### 6. The sign-in

Two calls join `Call`, `SignInCode` and `AttachCode`, in `sign_in.rs`.
Neither carries a credential, so an ask's authorization becomes optional.
Both run under the token calls' policy
(`weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy@b57e81d39f71`):
a second sign-in code is harmless, and the attach code's ask can be made
again.

weir refuses a confirm page at another origin than the one asked, since
the link carries the code.

The cloud owns the lapse: it refuses a lapsed code, and weir reads no
clock. An ask that fails in a way that passes is asked again at the next
interval, so a short outage does not throw away the person's confirm.
`SIGN_IN_FOR`, 15 minutes on tokio's clock, ends the sign-in where the
cloud never answers. A sign-in code lives ten.

### 7. The answer

`Answer` in `answer.rs` is made of the flow's result, writes the JSON
object and gives the exit 0 or 1. The exit 2 is the caller's, since only
its parser sees a usage error. `attached` keeps the form that Flume
answers today, `file` among it, so a reader of `attached.file` reads on.
`refused` holds `words`, as the claim says. Flume's holds a `refusal` with
a `reason`.

The words of a refusal are weir's errors' own, which name no product. Each
says what failed and what to do in general terms, such as to take a new
code.

### 8. Each own drive's proof is signed, and the cloud has no call for it

`the-first-run-offers-to-join-each-drive-the-machine-keeps@00d0523ea8a8`
says that the attach names each own drive to the cloud with its proof. No
published version can carry one: `AttachRequest` at version 7 is a closed
object of `key`, `machine` and `signature`, and `JoinRequest` joins a
host's ledger, not a drive. The cloud's page takes a drive's join with its
proof, from a member and not from a host.

So the flow signs each proof for the code's account, before the attach is
sent, and gives them to its caller in `Attached.joins`. The JSON answer
does not hold them, since its form is the claim's. The cloud defines the
way to send them first: an optional field that version 7 gains, or a body
of the next version. weir then sends them at step 5 or after it, and no
caller changes.

A proof is no secret: it lets only the named account take the drive.

### 9. What happens on a computer that is attached already

`host.toml`'s form does not change: today's `weir-attachment/1` is the
form that weir reads and writes after this change. The folder changes,
and with it each key's name.

- **A tool takes the new weir, and nothing else.** Nothing stops. The tool
  still forms today's folder itself and gives weir its path, and the files
  and keys there still read.
- **A tool moves to `HostFolder`.** It looks in weir's folder. Where no
  file is there, it finds no attachment, and each of its stores of each
  drive stops syncing until one is. Its events wait on the host, and none
  is lost.

So every tool moves to weir's folder in one release of the set, and the
files and their keys are put there at that switch.
`weir attachments copy --from <folder>` puts them there. It keeps each key
again under its new name, inside the credential store, so the host stays
the same host in the cloud, no code is spent and no page changes. It
leaves today's folder whole. **Run once on each machine right at the
switch, no store stops.**

`a-hosts-attachment-lies-in-flumes-configuration-folder@cdb7ec246e1f`
names both ways, an attach again or one command that the person runs, and
says that no key passes through an agent's shell. The command prints no
byte of a key.

What the person does, on each attached machine:

1. Right at the switch to the release in which every tool moves, just
   before its tools start, run
   `weir attachments copy --from <today's folder>`, the folder that holds
   `accounts`.
2. Once the tools run from weir's folder, delete today's `accounts` folder,
   and today's own `host.toml` where there is one.

Every tool reads today's folder until the switch and weir's folder after
it. So one list of an account's drives is read and written at any time,
and no tool reads a stale one between the two. A file that stands in
weir's folder is never replaced by a copy, so a second run cannot put old
drives back.

A machine where nobody ran the command stops its stores at the switch.
Run then, the command starts them again at each tool's next read. An
attach there works too, but as a new machine, and the person removes the
old one on the page.

Not taken:

- **Each tool reads today's folder where weir's holds no file.** Nothing
  would stop and nobody would run anything. But weir cannot name that
  folder, so eight tools would each keep a rule for it, which is what this
  change ends (`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`), and
  each would need a second change to drop it. The person also ruled out
  code for an old form while no outside account holds data
  (`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@4c1fc17f2245`).
- **weir copies by itself as a tool first reads.** A read would then write
  files and keys that nobody asked for.
- **A move.** A machine that goes back to the release before the switch
  would find no attachment.

### 10. The command

`weir attachments copy` is the one caller of the copy here. The `weir`
command line may read its environment, and names no tool: the person gives
the folder. A key's read needs a child call, and each process that weir
starts goes through weir-resident's
(`each-process-a-tool-starts-goes-through-weir-residents-child-call@b238a3f99eb0`),
so `crates/weir` takes `weir-attach` and `weir-resident`, with a scratch
state folder for the run. Each archive of weir then holds both crates.

The person runs the command from weir's published archive, on a Mac as on
Linux, on the machine as it stands. The Mac archive is the chore
`weir-publishes-its-mac-archive`'s, which lands on weir's bolt.

### 11. How each tool takes it

| Tool | The change |
|---|---|
| Boom, Rollway, millpond, headwater | The pin, and `HostFolder::of` in place of its own folder function |
| sluice | The same. Its cloud test calls `key_for_attach`, and makes and keeps a `HostKey` instead |
| timber | The same, and it drops its second rule, the folder beside its bindings file. Its login calls `attach_machine` |
| Flume | The same, for its reads and its writes. It drops its attach at that change or later |
| Boomdrive | The same. Its login calls `attach_machine` |

Each tool's pin today is of `d9d6029e` or `ebe20357`. A tool that takes the
new pin also takes what weir's main changed since, such as a key's read
that is awaited. That is none of this change's.

## Risks / Trade-offs

- [The switch reaches a machine before the person ran the copy] → Its
  stores stop and keep each event, and the copy starts them again. The
  release that moves the tools names the command.
- [Until the cloud's half lands, a removed machine comes back as the same
  host] → As today, and it needs a member's code. Decision 5.
- [The cloud learns of no own drive at an attach] → As today. The person
  joins a drive on the page. Decision 8 says where the send goes.
- [A kill between the key's keep and the file's write leaves the new key
  under the file's name] → The next call refuses the key as another
  host's, and an attach again makes a new one.
- [The `weir` archives grow by two crates, with ring and SQLite in C] →
  The gate builds each archive before a merge.
- [Two attaches with a sign-in at once] → Each takes the lock only for its
  own attach, and the later one is the host's key.
