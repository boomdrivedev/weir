# weir

**Designed, not built.** The design is settled in
[boomdrivedev/blueprints](https://github.com/boomdrivedev/blueprints); no code
exists yet.

weir is the shared code of the agentplot tool family. It defines, once,
what every open tool shares: the capture contract, the record formats,
the shared-branch write protocol, the kind format, cadence and the
built-in adapters. millpond, headwater, eddy, sounding and flume build on
its crates, and Boomdrive builds on the same crates later. A conformance
pack holds each host to the contract: contract lines go in, and the
records a host must write from them come out.

A weir measures and regulates a stream's flow. The contract and its
conformance pack do that for the family's captures.

- **The design:** `design/capture/design.md` in boomdrivedev/blueprints,
  and its plan, `plan.md` beside it.
- **The statement**, weir's invariants as numbered clauses, comes next,
  as `design/weir/requirements.md` in boomdrivedev/blueprints.

## The crates

| crate | what |
|---|---|
| `weir-capture` | The capture contract: its types and key rules, JSON in flight, recutils at rest, a sha256 content hash and the excerpt cut, and an adapter's declaration, which can name the store that triggers it. |
| `weir-signals` | The signal, move and item records, and the inbox's layout. |
| `weir-adapters` | The folder drop, the meeting file and the signals-folder import. |
| `weir-branch` | The one write protocol for a shared branch. |
| `weir-bounded` | A call to a remote run to the family's limit for a try, or to its caller's halt, ended with everything it started. |
| `weir-kinds` | The one kind format, its simple and statechart kinds, with an elaboration kind's section, a kind's packages, their content hash and locks. |
| `weir-engine` | A statechart's types, which `weir-kinds` reads a statechart kind into, and the engine's tick: one pass over one object's state and one snapshot, giving the transitions that fire, their effects and the next state. |
| `weir-cadence` | Five-field cron, caught up once after a missed run. |
| `weir-policy` | The facts a signal carries, the people list they are joined from, and the keeper's policy, read and checked once for every host, which `weir-capture`'s `take` reads in a capture's write. |
| `weir-delivery` | One form for a message a tool owes a reader, owed until the reader confirms it by its key: its records, their spellings and the calls over a deliverer's own store, where a reader has one position for each writer. |
| `weir-schema` | A store's schema, closed JSON Schema in one folder for each version, read and checked whole, each event's permission and its skippable mark read from its file, and the one generator that writes from it the Rust event types of LiveStore's Rust client, with each version's files, the lists of versions, of events or bodies and of the events marked skippable and the check of a value against its version through `weir-instance`, and for a store `Event`, which reads an event without each property that its version lacks and gives its LiveStore input only once it passes its check, and writes one only from JSON that its version holds whole, and the TypeScript events in Effect Schema with their permissions and their skippable marks, with the check of what is committed. |
| `weir-instance` | The one check of a value against its version: an event against the JSON Schema of its version in a store's schema, or a body against its schema of calls, with every limit and format of the file, fetching nothing, and a refusal that names each place and keyword and none of the value's text; and the read beside it, which leaves out each property that the file lacks, at any depth, and holds the rest to the file; and a writer's check, which refuses an event that holds such a property and names it. Each is also a call of a checker, the file of one name built once, which its caller holds for many values. |
| `weir-words` | The one set of patterns that finds a path of the computer and a secret in words, and the cleaning of words from outside by the same set, so what a tool cleans always passes the check of its events. It needs no other package. |
| `weir-attach` | A host's attachment to the cloud: `host.toml` read and written at its caller's path, the host's key kept in its credential store, and the attach, sync token and forge token calls to the cloud's Worker that the key signs. |
| `weir-sign` | A person's act signed at the machine with their security key or a plain `ssh-ed25519` key through `ssh-keygen`, and the check of a security key's, a passkey's or a plain key's signature: the caller's namespace, SHA-512, the key, the signature and, for a security key's or a passkey's, the person present. It answers whether a touch signed the act. |
| `weir-resident` | The resident's skeleton: a tool's store for a drive, in its own folder of the tool's state, its tables named by its tool's build, led by one process, committed to and shut once, each event of a commit held to be free of secrets and of paths, to fit the store as the cloud speaks it and to pass the tool's own check before LiveStore takes it, by the checker of each event kind, which the open store builds once and gives to its tool's reads too, synced with the store's object in the cloud while `host.toml` names its drive, and served to the other programs of its user on its host, on the resident's own Unix socket. Its `queues` run a tool's one deciding function: each thing's requests and news one at a time, its events written before anything follows, and its acts beside the queue, each to its timeout, whose recorded end no restart loses. A request that comes again, under the id of its cause, gets the first answer's events. Its `wake` starts a tool's resident with the variables that it needs and nothing else of the command that woke it. Its `client` asks a resident: where that one ends in the middle, a read is asked once more, and a commit is looked for by its events' ids before it is sent again. |
| `weir-decide` | The types that a tool's deciding function takes and answers: a message of a thing, each request with the id of its cause, and the events to write and the acts to run. It needs no other package. |
| `weir-testing` | The test helpers that only tests take: the four restart cases, which stop a tool's own function and acts at each place where a stop can lose or repeat something, and make a request a second time. |
| `weir-ledger` | The reader of the host's copy of an account's ledger, for every tool that counts approvals: the ledger's events as weir's generator writes them from the published schema, the copy's opening, and each team of the account with its members at a moment, read from the copy's log whatever schema the tool opened it with. It reads a computer's own ledger, which has no cloud, by its owner's signatures, from the opened store or from the entries that the store's holder hands over. |
| `weir-duration` | The one reader of a length of time in a settings file or a command: a whole number and one unit, `s`, `m`, `h`, `d` or `w`, within the least and the greatest time that its caller gives, and a refusal that says what to write. It needs no other package. |
| `weir-terminal` | How a tool prints for a person: five states, each a mark and a color, four weights of words, a heading, an item, a line with a time, a command and words laid out for the terminal's width, one live line that shows the time so far, and a plain form that a script reads. It cleans all words that it is given, and holds none of a tool's own. |
| `weir-git-tree` | The one way a tool names a build by its files: a build script's one call, which gives the program the tree id of its checkout's tracked files as they are on disk, never a commit, with its compiler and target; and `source-tree.sh`, which gives a flake's source the same id inside a Nix build. It needs no other package. |
| `weir-command` | The `weir` command line whole, a caller of the crates above, but for the name of its build. |
| `weir` | The `weir` program: the tree id of its files and its build, handed to `weir-command`. It alone is compiled again at each commit. |
| the conformance pack | Contract lines in, the records a host must write out. |

Each record format is named `weir-<record>/<major>`. Every crate is
public, and none knows which tool or host uses it. None keeps state but
`weir-resident`, the resident's skeleton.

## This repository

| path | what |
|---|---|
| `Cargo.toml` | the Rust workspace of weir's crates |
| `devenv.nix` | the shell: moon through proto, and OpenSpec |
| `LICENSE-MIT`, `LICENSE-APACHE` | weir's two licenses |
| `deny.toml` | the licenses that leave weir free, which the gate holds each crate and each package the emitter bundles to |
| `CONTRIBUTING.md` | how a contribution comes in: its license and its sign-off |
| `.config/timber.toml` | timber's policy for weir: the one component it releases, its three archives, two for Linux and one for macOS, and the task that builds each, the paths that version it, the prefix of its tags, its bump, its signers, the claims a version counts on and the release on GitHub that each version becomes |
| `.config/sluice.toml` | the gate of `main` and of each bolt: the checks it requires, and for `main` each archive built on the pool on its own system, off since 28 December 2026 until GitHub's jobs can fetch moon's plugins |
| `crates/weir/dist.sh` | the build of the `weir` command line's archive for one system, Linux or macOS, with the zig and the cargo-zigbuild `.prototools` lists |
| `.github/workflows/` | sluice's pool, `sluice.yml` and `sluice-pr.yml`, whose run pushes each build's cache entry to timber's store, and `timber.yml`, timber's one workflow, which publishes each landing of `main` by timber's action |

```sh
sluice exec main   # the gate's checks, check-static, check-fast and check-openspec: format, the commits' messages, each crate's checks, the specs and the open changes as they would archive, through moon
```

## Releases

A landing on `main` that changes `Cargo.toml`, `Cargo.lock`, `crates/`,
`pack/`, `rust-toolchain.toml` or `.prototools` is a version of weir,
`v<x.y.z>`, which timber's publish names and tags on the landed commit.
`.config/timber.toml` declares it, and no file of the tree names a
version. No gate runs the tests that ask the computer's own service
manager, since it refuses a sandbox: before a release that changes how a
resident is woken, run `moon run resident:test-manager` on a Mac and on
Linux, outside of `sluice exec`. Nor does any gate run the tests that
make a real keychain, since the merge queue shuts the key store to every
check: before each release, and after each change of
`crates/weir-attach/src/keychain.rs`, run `moon run attach:test-keychain`
on a Mac with a key store, outside of `sluice exec`. The gate runs the
same cases on a script that stands in for `security`. Each version carries `weir-x86_64-linux.tar.gz`,
`weir-aarch64-linux.tar.gz` and `weir-aarch64-darwin.tar.gz`, the `weir`
command line for Linux and for a Mac, and becomes a release on weir's
GitHub page that holds the three. The gate of `main` builds and tests
each on the pool, on its own system; a publish takes each from the pool's
build and builds nothing. The workflow `timber` publishes each landing of
`main` by the one step of timber's action, `boomdrivedev/timber-action`.
Each tool takes weir's crates at a revision that `main` holds. A mend for
the tools on an older revision is one commit on that revision, and `main`
takes it by a merge that changes no file: `9485643a3` is the mend
`494028e8a` on `d9d6029e0`. weir's first version is `v0.1.0`.

## License

weir is licensed under either of

- the Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE)), or
- the MIT license ([LICENSE-MIT](LICENSE-MIT)),

at your option. Copyright (c) 2026 MadSwan LLC.

A contribution comes in under the same two licenses, with a Developer
Certificate of Origin sign-off on each of its commits
([CONTRIBUTING.md](CONTRIBUTING.md)).
