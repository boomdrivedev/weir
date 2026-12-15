# Design

## Context

`weir-attach` makes five calls to the cloud's Worker, each at
`/host/v1/<call>`, and sends and reads the bodies of version 1, which
the crate's generated Rust in `src/bodies/` holds. weir's shell pins
`boomdrivedev/schemas` at `3713d313`, whose `calls/host` holds version 1
alone. `bodies::VERSION` is 1, and `src/calls.rs` builds each path from
it.

`boomdrivedev/schemas` has one branch, `main`. Each of its commits is a
set that one installation of the cloud speaks, and `marks.json` of each
schema marks each version `beta` or `stable`. At `24b8acb5`,
"production speaks control-plane build 2f189e4c", `calls/host` holds
versions 1, 2 and 3, each marked stable. Version 2 is version 1 with
each drive's `stores` in the attach's answer. Version 3 is version 2
with the follow's read, `FollowReleasesRequest` and
`FollowReleasesAnswer`, the machine key's call, `MachineKeyRequest` and
`MachineKeyAnswer`, the refusals `follow`, `repository`, `unreachable`,
`behind` and `entry`, and seven more shared definitions. The other
bodies of version 3 are version 2's, byte for byte.

The cloud answers each call at versions 1, 2 and 3, and the follow's
read at version 3 alone, in `workers/control-plane/src/seam/follow-releases.ts`
of `boomdrivedev/boomdrive-cloud`. It signs every statement over the
same form, `boomdrive.v1`, at every version. The read's context is
`<word>.v1 follow releases`, then the origin, the key, the time, the
nonce, the drive, the follow and the repository
(`followReleasesContext` in `src/seam/hosts.ts`). It refuses 401
`removed` or `statement`, 404 `follow` or `repository`, 502
`unreachable` and 503 `behind`, each with words of its own.

Weir's generator writes every version of a schema into the folder it
writes, with each version's files as text for the one check. The
examples of `AttachAnswer` at versions 2 and 3 name the cloud's stores,
`flume` and `millpond` among them.

The design rests on these claims:

- `a-drive-reads-another-drives-publishes-through-headwater@f56f509ef6b9`
  and `a-follow-reads-releases-and-nothing-else-of-the-drive@5c6570462ba1`:
  the following drive's tool reads the releases through the cloud and
  checks each signed move;
  `who-may-follow-a-repository-is-set-by-its-visibility@c8d896b5c389`:
  the cloud decides who may read.
- `a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach@47e68fef4e8d`:
  `weir-attach` signs the read's statement, and no caller signs one.
- `weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller@e531de022714`
  and `a-hosts-key-is-kept-under-the-path-of-its-host-toml@cb2db88bb6cb`:
  the caller gives the words and the path, and the key is the one kept
  for that `host.toml`.
- `weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy@b57e81d39f71`,
  `weirs-retry-policy-is-the-familys-backon@07c99c918ce4`,
  `every-call-to-a-remote-runs-under-one-retry-policy@eed044751088`,
  `no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit@a058456263de`
  and `an-in-process-call-to-a-remote-reads-its-halt-before-its-try@328c7f7f8e7b`:
  the read is one more call of the crate's one client and policy.
- `each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@fb8b3b331320`,
  `a-released-schema-version-never-changes@8d7857bc2a2e` and
  `weir-instance-holds-the-one-check-of-a-value-against-its-version@a811e75b8816`:
  the bodies are the cloud's published schema, and weir holds each
  body to it through the one check.
- `until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@9e84887c6f29`:
  `weir-attach` writes the newest version of the calls alone.
- `a-store-syncs-with-its-object-while-host-toml-names-its-drive@7903314dfdbc`:
  `host.toml` lists each drive's stores as the cloud writes them at the
  attach; `a-drive-that-gives-no-stores-holds-every-store@eefb06e8a205`,
  proposed with this change: a drive that gives no stores holds every
  store.
- `no-record-of-weirs-holds-a-secret@7e353b9f1b8d`,
  `no-crate-keeps-state-or-outlives-its-call@8a23b0c8daa1`,
  `no-credential-in-the-repository@a349a974ad13`,
  `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`,
  `weirs-test-code-names-no-tool-either@eefaa714b65f`,
  `logic-is-tested-as-units-and-few-tests-run-the-binary@85a7e3da7f26`
  and `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`.

The design departs from two claims, each named at its decision:
`each-tool-offers-only-schema-versions-the-cloud-speaks@b23fcb837246`
(decision 1) and `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`
(decision 8).

## Goals / Non-Goals

**Goals:**

- One call that gives a host's read of one follow's releases, signed by
  the host's key, with the answer whole and each refusal in the cloud's
  words.
- One version of the host's calls in the crate's code.

**Non-Goals:**

- A check of a move's signature, of the chain of moves or of where a
  version runs: the following drive's tool checks each move.
- The machine key's call, which version 3 holds and no caller of weir
  asks for.
- A list of a drive's follows: the caller gives the follow's id.
- A test of the read against the cloud's local stage (decision 9).

## Decisions

### 1. weir pins the set that production speaks with version 3 stable

`devenv.yaml` names `github:boomdrivedev/schemas/24b8acb5260d2cf1b58c520474f6976efd4f6529`,
and `devenv.lock` holds it at that commit. `WEIR_PUBLISHED_SCHEMAS`
names its folder, as it does now.

`each-tool-offers-only-schema-versions-the-cloud-speaks@b23fcb837246`
has a tool's main pin a set of the `stable` branch. The repository has
no `stable` branch: its `main` holds each set, and `marks.json` marks
each version. The commit "production speaks" a build marks the versions
that production speaks. weir pins such a commit, as the pin at
`3713d313` does, and the crate's test holds the version it writes to
the marks (`the_version_written_is_stable`). The pin moves to the
`stable` branch once the repository holds one.

- Not taken: `10e6429`, the staging commit of the same build, where
  version 3 is marked beta.

### 2. weir-attach writes version 3 alone

`bodies::VERSION` is 3, and the crate's code names `v3` alone: each
call posts to `/host/v3/<call>`, and sends and reads the bodies of
version 3, the refusal among them. The statement keeps its form,
`<word>.v1 <name>`, which the cloud signs at every version. The
socket's upgrade keeps `/host/v1/connect`, which the cloud serves at
version 1 alone and whose messages carry their own versions.

The generator writes `v1.rs`, `v2.rs` and `v3.rs`, since it writes each
version of the set and weir's check holds the folder to its output. No
hand-written code names `v1` or `v2`.

- Not taken: the read at version 3 and the five calls at version 1.
  The crate would then name two versions: a version for each call, and
  a refusal read against each version, since version 1's refusal does
  not take `follow`. `until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format`
  rules out code for an older version.

### 3. The attach writes each drive's stores

The attach reads each drive's `stores` from the answer of version 3 and
gives it in the attachment's `Drive::stores`, in the answer's order. A
drive whose answer lists no store gives an empty list, and holds no
store. A `host.toml` that an attach wrote before gives no stores, and
its drives hold every store, as
`a-drive-that-gives-no-stores-holds-every-store` says. Its version
`eefb06e8a205`, proposed with this change, says that a file written by
an attach of version 1 gives none.

- Not taken: read the stores and give none. The attach would discard
  what the cloud gives, and each store would try to sync on a drive
  whose stores the cloud does not keep.

### 4. The read's statement signs three fields after the nonce

`Call` gains `FollowReleases`: its words are `the follow releases
call`, its path `follow-releases`, and its context's name `follow
releases`. `statement` in `src/statement.rs` takes each field after the
nonce as a pair of what it is and its value, refuses an empty field or
one that holds a NUL byte, naming it, and signs them in order. The token
calls give one field each, as they do now, and the read gives the
drive, the follow and the repository.

The request is held to `FollowReleasesRequest` before any try, through
the same check as every body. A drive, a follow or a repository that
the schema refuses fails with `CallError::Given`, in words that name
the field's place and the keyword that failed, as `Ask::new` words
each body's refusal now.

### 5. The read gives the answer in weir's own types

A new `src/follows.rs` holds the read, as `src/downloads.rs` holds the
file downloads call:

- `follow_releases(labels, path, store, drive, follow, repository,
  now, halt)` reads the `host.toml` at `path`, refuses
  `CallError::NotAttached` where none is there, takes the key that
  `store` keeps for it, and asks the Worker at its `cloud_origin` under
  the default `Policy` and `TRY_FOR`. `follow_releases_within` takes a
  limit and a policy for the tests.
- `FollowReleases` gives `repository()`, `channel()` and
  `components()`. `ComponentReleases` gives `component()`, `head()`,
  `moves()` and `releases()`. `Head` gives `index()` and `digest()`.
  `Move` gives `index()`, `digest()`, `predecessor()` and `envelope()`,
  the envelope as the answer's text. `Release` gives `version()`,
  `tag()`, `revision()`, `index()`, `published_at()` as an
  `OffsetDateTime`, and `notes()`. `Notes` gives `last()` and
  `commits()`.
- Each type derives `Debug`, `Clone`, `PartialEq` and `Eq`: the answer
  holds no credential. The generated types stay inside the crate, as
  for every call.

`src/lib.rs` exports the call and its types. `Release` names a version
of a release, apart from a version of the calls.

### 6. weir checks what the read asked, and no move

The read fails `Failure::Unreadable`, naming the call, where its answer
names another repository than the one asked, compared in any ASCII case
as the forge token's answer is, or where a publish time does not read
as RFC 3339. weir checks no signature, no predecessor and no head
against the moves. `a-drive-reads-another-drives-publishes-through-headwater`
has the following drive's tool check each signed move, against the
signers it trusts.

- Not taken: weir checks the chain of moves. The caller checks each
  move again with its signers, so a check in weir is a second owner of
  the same rule.

### 7. A refusal comes back as every call's does

A non-200 answer is held to the refusal of version 3, and the read
fails `Failure::Refused` with its status, its `refused` and its words,
not tried again. A 502 or a 503, the cloud's `unreachable` and
`behind`, is tried again under the policy whatever its body, as for
every call, and a read that ends on one fails `Failure::Busy`, which
`CallError::is_tried_again` answers true for. So the caller asks again
on its own schedule.

- Not taken: read the body of a busy answer for its words. That
  changes `Failure::Busy` for every call, and the caller acts on
  `is_tried_again` alone.

### 8. The test of tool names leaves out the generator's Rust

`src/tests/names.rs` reads every file of the crate but those under
`src/bodies/`. The generator writes those files from the pinned copy,
and `the_committed_rust` holds them to its output byte for byte, so no
word in them is weir's own. Versions 2 and 3 of the published schema
name the cloud's stores in their examples, and a stable version never
changes.

`weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`
names the signals-folder import and the pack's cases as its only
exceptions. Its version `3e9d1926a474`, proposed with this change, adds
the Rust that weir's generator writes from a published schema. The test
leaves out only the folder that the generator writes.

- Not taken: the generator drops each schema's examples from the text
  it writes. That changes the generated Rust of every tool, and a
  description of the cloud's can name a tool as well.
- Not taken: the cloud renames the examples' stores. Versions 2 and 3
  are stable, and never change.

### 9. Tests

Each scenario is a unit test of `weir-attach` over the stand-in Worker
of `src/tests/worker.rs`, which records each request
(`logic-is-tested-as-units-and-few-tests-run-the-binary`). The read's
tests are in a new `src/tests/follows.rs`, its statement's test in
`src/tests/statement.rs`, its tries in `src/tests/retry.rs`, and its
bodies' tests in `src/tests/schema.rs`. Each test's tool is `example`,
and each fixture is the cloud's example or fixed bytes that are no
credential.

`tests/cloud.rs` keeps its tests against the cloud's local stage, which
now attach and ask for tokens at version 3. It holds no test of the
read: a follow at the local stage needs a second drive, its grant and a
store of releases, which the stage's member cannot make through the
calls that the test makes.

## Risks / Trade-offs

- [A host attached again lists its drive's stores, and a store that the
  cloud does not list stays on the host.] →
  `a-store-syncs-with-its-object-while-host-toml-names-its-drive` has
  the cloud's list decide. A file written before gives no stores, and
  each of its stores syncs as it does now.
- [The person rejects
  `weirs-code-names-no-tool-of-the-family-and-no-source@3e9d1926a474`.] → The names
  test fails on the generated files, and the generator's change of
  decision 8 is the way left.
- [A caller of `weir_attach::Call` that matches it whole stops
  building.] → `Call` gains `FollowReleases`, a breaking change named
  in the proposal.
- [The cloud changes the read's answer at version 3.] → Version 3 is
  stable, and never changes.

## Migration Plan

A tool takes this revision of weir. Its next attach writes each drive's
stores. A `host.toml` written before keeps its drives, which hold every
store, until the host attaches again. No store's data moves.
