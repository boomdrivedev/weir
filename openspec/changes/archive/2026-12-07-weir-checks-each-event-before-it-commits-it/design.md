# Design

## Context

See proposal.md, "Why". The tree as it stands:

- `weir-resident`'s `OpenStore::commit` (`src/store.rs`) takes
  LiveStore's `EventInput`s and hands them to LiveStore's `commit` with
  no check. `Opening` holds the state folder, the store's name, the
  drive, LiveStore's `Schema` and the optional `Attached`.
- `backend_of` (`src/sync.rs`) reads `host.toml` and gives
  `Backend::Cloud { origin }` where it names the store's drive. The
  attachment's `host_id`, `hst-` and 32 lowercase hex digits, is the id
  that the cloud mints for the host, and the principal that a sync
  token of the host acts as (the cloud's `syncTokenPrincipal`).
- The Rust that `weir schema gen` writes for a store holds `VERSIONS`
  and `check(name, args)`, which holds the arguments to the file of
  their version through `weir-instance`, and `Event`, whose `input`
  checks before it gives LiveStore's input. A tool can still make an
  `EventInput` from a version's type with `.into()`, unchecked.
- The cloud's check of a push (`workers/control-plane/src/store/pushes.ts`
  on boomdrive-cloud's main) refuses a batch at its first event that
  fails, in this order: the event alone in one sync-cf message within
  `MAX_WS_MESSAGE_BYTES`, 900,000 bytes, measured in both of sync-cf's
  encodings of a pull's answer; a name `v<N>.<Name>` of a version that
  the store's definition holds, and arguments that its schema decodes;
  the event's permission in the pusher's set; where the definition's
  `authors` names the field of the event that names its maker, that
  field equal to the pusher's principal id; then the store's own table
  check and the files that R2 holds. The definition holds a version
  only where the cloud's pin marks it spoken
  (`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it@37ee35a78192`).
- livestore-sync-cf's Rust crate gives the same cap as
  `MAX_TRANSPORT_PAYLOAD_BYTES`, and the wire types of a pull's answer,
  `transport::PullResponse`, `PullItem` and `SyncMetadata`, which write
  an Option as `{"_tag": "Some", "value": …}`, the shorter of the two
  encodings.

The claims this design relies on:

- `a-refused-push-waits-on-its-copy-and-is-shown@9d364b2a05c5`, whose
  check before a commit this change builds
- `every-pushed-event-is-checked-against-its-schema-version@744239aea589`
- `an-event-that-names-its-maker-is-pushed-by-its-maker@2ad4f8c4d86b`
- `each-tool-offers-only-schema-versions-the-cloud-speaks@91d76824b72e`
  and `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it@37ee35a78192`
- `an-agent-acts-as-a-principal-of-its-own@7b868f3c87f2`
- `each-stores-events-have-one-schema-and-one-generator@6d8c3ff23647`
- `a-tool-opens-its-store-for-a-drive-through-weir-resident@fc50793fcba9`
- `a-store-syncs-with-its-object-while-host-toml-names-its-drive@2edddd294d83`
- `the-residents-skeleton-is-the-one-weir-crate-that-keeps-state@378624c881e2`
- `weir-resident-builds-on-livestore-tokio-and-tokio-tungstenite@59448fae95a1`
- `no-record-of-weirs-holds-a-secret@7e353b9f1b8d`
- `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`
  and `weirs-test-code-names-no-tool-either@eefaa714b65f`
- `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`
  and `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`
- `each-part-is-a-moon-project@561ca40fb85c` and
  `every-gate-task-leaves-out-what-git-ignores@86a18985a610`
- `a-stores-generated-event-is-checked-and-names-a-later-version-in-its-variant@87cc6f347063`,
  proposed: the generated `Event` keeps its own check; decision 1 adds
  the commit's

This design proposes one decision to Boom, caused by
`a-refused-push-waits-on-its-copy-and-is-shown`:
`weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store`
(decisions 1 to 5).

## Goals / Non-Goals

**Goals:**

- No event that a tool commits through weir-resident fails the cloud's
  checks of its size, its version or its maker.
- One check, in weir, that every tool's commit passes, whatever made
  the event's input.

**Non-Goals:**

- The checks that a host cannot make: the event's permission in the
  host's set, which the cloud's grant holds; the store's table check;
  and the files that R2 holds. A push that fails one of them waits on
  the copy, as the decision gives it.
- Showing a refused push with the store's sync state. That is the
  other half of `a-refused-push-waits-on-its-copy-and-is-shown`, and a
  change of its own.
- The batch's order and its count of at most 100 events, which
  livestore-sync-cf's client keeps as it pushes.
- Each tool's `Spoken`, and its gate's check of its spoken versions
  against the cloud's pin. Each is the tool's change, in its own
  repository.

## Decisions

### 1. The commit checks each event, before LiveStore takes any

`OpenStore::commit` checks each event of its list, in order, before it
calls LiveStore's `commit`. At the first event that fails, it returns
`CommitError::Unfit`, and LiveStore takes nothing. A shut store still
refuses with `CommitError::Refused` first, as it does today.

The commit is the one point that every event of every tool passes, so
the check holds whatever made the event's `EventInput`: the generated
`Event::input`, a version's type with `.into()`, or a hand-written
type. The generated `Event`'s own check stays, for the tool's reads.
An event made through `Event::input` is checked twice against its
schema. At the rates at which a tool commits, that costs little.

Alternative: the check in the generated `Event` alone. A tool that
makes its input another way commits unchecked, and the generator knows
neither the cloud's spoken versions, nor the cap, nor the host.

### 2. The tool gives the store as the cloud speaks it

A new module `check` of weir-resident holds:

```rust
pub struct Spoken {
    /// Each version of the store's schema that the cloud speaks.
    pub versions: &'static [u32],
    /// The store's check of an event's arguments against its version:
    /// the `check` of the Rust that `weir schema gen` writes.
    pub check: fn(&str, &serde_json::Value) -> Result<(), weir_instance::Refused>,
    /// Each event that names its maker, by its full name `v<N>.<Name>`,
    /// with the field that names the maker.
    pub makers: &'static [(&'static str, &'static str)],
}
```

`Opening` gains `pub spoken: Spoken`, and `Opening::new` takes it after
the schema. `Kit::store` takes it after the schema. A tool gives its
spoken versions as its own list, which its gate holds to the cloud's
pin on main (`each-tool-offers-only-schema-versions-the-cloud-speaks`):
the generated `VERSIONS` lists each version in the tree, and a tree can
hold a version that the cloud does not speak yet. The makers mirror
the cloud's `authors` of the same store
(`an-event-that-names-its-maker-is-pushed-by-its-maker`).

`Spoken` holds `fn` pointers and `'static` slices, so a tool writes it
as one `const` beside its generated module, and it derives `Clone`,
`Copy` and `Debug`.

Alternative: the maker's field in the store's schema, as a keyword
`x-maker` that the generator writes into the Rust and the TypeScript.
That gives the field one source for both ends, but it changes the
store-schema form and the cloud's list of stores, which names the
field today. It stays open as a later change of the schema, which
would then fill `makers` from the generated Rust.

### 3. A store's principal is the host that host.toml attaches

`Backend::Cloud` becomes `Cloud { origin: Origin, host: String }`.
`backend_of` takes `host` from the attachment's `host_id`, the id the
cloud mints for the host and the principal that the store's sync token
acts as (`an-agent-acts-as-a-principal-of-its-own`). The store's
principal is `Some(host)` with a backend in the cloud, and `None` with
none. A store with no principal checks no maker: nothing that it holds
is pushed while it has no backend.

Alternative: the tool gives its principal in `Opening`. The tool reads
the same `host.toml` that weir-resident already reads, and a second
source of the host's id could differ from the one whose token the sync
carries.

### 4. The checks, their order and their measure

The module `check` holds one function, which the commit calls for each
event, and which a tool can call itself:

```rust
pub fn check(
    spoken: &Spoken,
    client_id: &str,
    principal: Option<&str>,
    name: &str,
    args: &serde_json::Value,
) -> Result<(), Unfit>;

pub enum Unfit {
    Oversize { size: usize, most: usize },
    Unspoken { version: Option<u32> },   // None: the name is no `v<N>.<Name>`
    Schema(weir_instance::Refused),
    Maker { field: String },
}
```

It checks in the cloud's order, and gives the first failure:

1. **Size.** The size is the bytes of the JSON of
   `livestore_sync_cf::transport::PullResponse` that carries the event
   alone, as `serde_json` writes it: one `PullItem` whose
   `event_encoded` is `GlobalEvent { name, args, seq_num: i64::MAX,
   parent_seq_num: i64::MAX, client_id, session_id: SESSION }`, whose
   metadata is `Some(SyncMetadata { created_at })` with a time of 24
   characters, the form that sync-cf stores; `page_info` `NoMore`; and a
   `backend_id` of 21 characters, the length of the nanoid that
   sync-cf's object makes. To it the check adds the 15 bytes of
   `"_id":"Option",`, which the cloud's longer encoding writes in the
   metadata's Option. Each part that LiveStore or the cloud fills in
   later is at its longest, so the size is never less than either of
   the cloud's measures. The event fails where its size is over
   `livestore_sync_cf::MAX_TRANSPORT_PAYLOAD_BYTES`, and `Oversize`
   gives the size and the cap.
2. **Version.** The name parses as `v<N>.<Name>` with `<N>` a whole
   number written with no leading zero, and `<N>` is in
   `spoken.versions`; otherwise `Unspoken`. Then `spoken.check(name,
   args)` must pass; its refusal is given whole as `Schema`.
3. **Maker.** Where `principal` is `Some` and `spoken.makers` names the
   event, the field must be a JSON string equal to the principal;
   otherwise `Maker` with the field's name. A missing field, a value of
   another type and another principal are each this refusal.

`Unfit`'s `Display` gives the reason in plain words, as the cloud's
refusals do, and holds no argument's value: `Schema` gives
weir-instance's places and keywords alone, and `Maker` names the field
alone (`no-record-of-weirs-holds-a-secret`). The check reads nothing
but its inputs, keeps nothing, and fetches nothing.

Alternative: a fixed allowance for the message's envelope beside the
event's own JSON. It hides where the bytes come from, and breaks
quietly when sync-cf's message grows.

### 5. A refused commit names its event and the reason

```rust
CommitError::Unfit {
    store: String,  // the store's id
    at: usize,      // the event's place in the commit, from 1
    event: String,  // the event's name
    why: Unfit,
}
```

Its `Display` reads: "the store `<id>` refused the commit, as its
event `<at>`, `<name>`, <why>", and LiveStore took none of its events.
Its `Debug` is derived, and holds what `Unfit`'s `Debug` holds: names,
places, keywords, sizes and the field, never a value.

### 6. Tests

Two `Spoken`s serve the tests, in `src/tests/mod.rs`:

- `spoken()`, for the tests' own hand-written schema of
  `v1.NoteWritten`: version 1, and a check that takes `v1.NoteWritten`
  with any arguments and refuses any other name with weir-instance's
  `Refused::Unknown`. The tests that commit to that schema keep their
  notes, such as `note-1`.
- `test_store_spoken()`, for the test store (`tests/fixtures/test-store`,
  a copy of the cloud's test store with no tool's name): its generated
  `VERSIONS` and `check`, and no maker. It sits beside `test_store()`.

The test store, as the cloud's, has no event that names its maker. So
each maker's test gives a `Spoken` whose `makers` names `text` of
`v1.NoteWritten` as the field that names its maker.

`src/tests/check.rs` holds the module's tests as units:

- `the_events_refused`: one table of cases, each a `Spoken`, a
  principal, a name and arguments with the expected `Unfit` compared
  whole, one case for each kind of refusal: "An event past the cap",
  "An event too large of a version not spoken", "A version the cloud
  does not speak", "A name of no version", "Arguments the version
  refuses", "An event the version does not hold", "An event made by
  another" and "An event with no maker"
  (`wrong-input-is-one-table-of-cases-for-each-input`). "An event with
  no maker" gives the check of `spoken()`, which takes arguments with
  no `text`, so the maker's check is reached.
- `an_event_at_the_cap`, `one_event_checked_twice` and
  `the_value_kept_out`, each the commit-checks scenario of its name.
  `an_event_at_the_cap` finds the length of `text` at which the size
  is exactly the cap by measuring a short event first.
  `the_value_kept_out` makes `CommitError::Unfit` of the check's
  refusals and reads its text and its debug form.

At the store:

- `src/tests/commit.rs` adds `a_commit_refused_whole`,
  `a_commit_that_passes`, `the_place_and_the_name_of_the_event` and
  `the_test_store_as_the_cloud_speaks_it`, each the scenario of its
  name, on the test store opened as `notes_local`.
- `src/tests/backend.rs` adds `an_event_made_by_its_host` and
  `an_event_made_by_another`, on `notes_<drive>` opened with a
  `host.toml` that names its drive and a token source that refuses each
  ask, so the store opens with the cloud as its backend and reaches no
  network; and `a_store_with_no_backend_checks_no_maker`, on
  `notes_local`. Each commits the tests' `v1.NoteWritten` with the
  maker's `Spoken`.

## Risks / Trade-offs

- [The cloud's measure of a message changes with sync-cf] → The cap
  and the wire types come from livestore-sync-cf, the Rust port of
  sync-cf, at the revision that weir pins. The longest values leave the
  check a few bytes stricter than the cloud.
- [A tool's spoken versions drift from the cloud's pin] → The tool's
  gate holds them to the pin
  (`each-tool-offers-only-schema-versions-the-cloud-speaks`). A version
  listed that the cloud does not speak is refused by the object, and
  waits on the copy.
- [A tool's makers drift from the cloud's `authors`] → A field the tool
  leaves out is refused by the object and waits on the copy. A field
  it names that the cloud does not is refused on the host, at the
  commit. Moving the field into the schema, decision 2's alternative,
  closes both.
- [A store opened with no backend commits an event made by another,
  and is attached later] → Its push is refused, and waits on the copy.
  A tool on a host makes no event in another principal's name.
- [Each tool's `Opening::new` and `Kit::store` calls break] → Each tool
  gives its `Spoken` when it takes weir's revision, the change that the
  decision asks of each tool.
