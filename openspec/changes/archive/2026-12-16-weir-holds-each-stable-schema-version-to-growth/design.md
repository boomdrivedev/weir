# Design

## Context

See proposal.md for why. The design rests on these claims in Boom:

- `a-released-schema-version-only-grows@7420e75352dd`: a version that
  production speaks may gain an event, a property that no event
  requires or a shared definition, and any other change takes a new
  version. It supersedes `a-released-schema-version-never-changes`,
  which the code's docs still cite.
- `weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names@9d3c770ef906`,
  outcome points 3 and 4: a file that differs passes only where it
  grows, each property and definition at the revision the same and what
  it adds a property that no event requires or a shared definition; a
  new event's file passes; a file removed, or any other difference,
  fails; and the answer gives each version compared and each event,
  property or definition that a version grew by.
- `weir-checks-and-publishes-each-schema-set@56adb9f3c08e`, outcome
  points 1 and 5: `weir schema compare --stable <set> <folder>` holds
  each version of a published stable set to growth, naming the schema,
  the version and the file of each refusal, and a publish onto `stable`
  runs the compare.
- `a-schema-version-is-marked-stable-only-with-the-files-it-had-on-beta@4f6cabff6dbc`:
  the beta check, which this change leaves byte for byte.
- `each-schema-version-holds-only-what-it-adds-replaces-or-drops@e6fc32f2c279`:
  versions are incremental, so a new version of one event is one file.
- `a-write-lands-only-on-the-tip-it-was-checked-on@e41e5b1843b6`: the
  publish's compare on each tip, unchanged.
- `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`,
  `no-crate-keeps-state-or-outlives-its-call@8a23b0c8daa1`,
  `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`.
- For the tests:
  `a-rule-over-every-input-is-one-property-test@e907c4f925b9`,
  `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`,
  `logic-is-tested-as-units-and-few-tests-run-the-binary@85a7e3da7f26`,
  `weirs-test-code-names-no-tool-either@eefaa714b65f`.

`boom query --path` names no claim of its own for `stable.rs`, `set.rs`,
`lib.rs` or `main.rs`; the claims above are the ones their docs cite.

Where weir stands:

- `weir-schema`'s `stable.rs`: `hold(now, carried, release)` compares
  each file of each carried version byte for byte and gives a `Stable`
  of the versions compared and each `Change`, `Added`, `Removed` or
  `Differs`, ordered by version, then by `role` (shared definitions,
  then events by name, then other files by path). `stable()` reads the
  release through git and calls `hold`.
- `set.rs`: `compare_sets` calls `hold` once for each schema of the
  stable set and gives a `SetCompare` of versions and `SetChange`s.
  `publish` onto `stable` refuses on any `SetChange`.
- `weir`'s `main.rs`: `weir schema compare` prints
  `compared <n> versions of the stable set <name>, and none changed`
  on a pass, each `SetChange` on standard error on a failure, and
  `weir schema check --stable` prints each `Change` on standard error.
- The JSON of a schema's file is read with `serde_json`, which
  weir-schema already takes; an event's file is a JSON object whose
  `properties` and `required` sit at its root, and a version's
  `shared.schema.json` holds its definitions in `$defs` at its root.

## Goals / Non-Goals

**Goals:**

- One line of growth, in `stable.rs`, that the stable check, the set
  compare and a publish onto `stable` each run.
- An answer that names what each version grew by, which the library
  gives and `weir schema compare` prints.

**Non-Goals:**

- The beta check: a version is marked stable only with the files that
  a set of `beta` held, byte for byte, as it stands.
- Growth inside a property or a definition: see decision 2.
- The form of an added event's file: `weir schema check` holds it.
- Naming the member of a file that changed: a difference names its
  file, as now.
- The cloud's gate, its deploy and its pins: they run the same command
  and read its exit.

## Decisions

1. **The same is the same JSON value.** Two files with the same bytes
   are the same, unread. Otherwise both are read as JSON, and two that
   hold the same JSON value are the same: another spacing or another
   order of an object's members changes nothing. A file that is no JSON
   on either side, and differs, is changed.
   - Not taken: bytes. A file written again with other spacing would
     take a new version, though no event that production holds reads
     otherwise.
   - Not taken: RFC 8785 text. It gives the same line as value equality
     with more code.

2. **An event's file grows at its root alone.** Where the bytes differ
   and the values differ, an event's file grows where both are JSON
   objects; each member but `properties` is the same value in both;
   `properties`, absent read as none and otherwise an object on both
   sides, holds in the later file each property of the earlier, the
   same value; and no property that the later adds is named in the
   later file's `required`, an array or absent. Each added property is
   a growth. Any other difference is a change: a member other than
   `properties` changed (`title`, `description`, `examples`, `required`
   among them), a property removed or changed, a property added that
   `required` names.
   - Not taken: growth inside a property or a definition, such as a new
     optional property of an object that an event's property holds, or
     a new variant of a `oneOf`. The rule names a property of an event,
     and a walk into a property would have to read what each keyword
     means for what an event holds. A later change can let more through
     without refusing anything this one passes.
   - Not taken: letting a note (`title`, `description`, `$comment`,
     `examples`) change. The decision of weir's stable check makes any
     other difference fail; see the first risk.

3. **The shared definitions grow by `$defs` at their root.** Where the
   bytes and the values differ, `shared.schema.json` grows where both
   are JSON objects; each member but `$defs` is the same; and `$defs`,
   an object on both sides, holds in the later file each definition of
   the earlier, the same value. Each added definition is a growth. A
   `shared.schema.json` that the release did not hold grows by each
   definition of its `$defs` where it is a JSON object whose `$defs` is
   an object, and is a file added otherwise.
   - Not taken: refusing a `shared.schema.json` added to a carried
     version. A version with no shared definitions could then never
     gain one, which the rule allows.

4. **A file's role decides how it is held.** The roles stay as
   `stable.rs` gives them. An event's file that the release did not
   hold is a growth by the event, whatever it holds. The shared
   definitions grow as decision 3 gives. Any other file is held byte
   for byte: one added is `Changed::Added`, one removed `Removed`, one
   changed `Differs`. A file removed is `Removed` whatever its role,
   and a carried version that the folder no longer holds is one
   `Removed` with no file, as now.

5. **The answer gives each growth.** `Stable` gains
   `grown: Vec<Growth>`; `Growth { version: u32, grew: Grew }`;
   `enum Grew { Event(String), Property { event: String, property: String }, Definition(String) }`,
   each name as the file and the JSON give it, the event by its stem.
   Its line is ``version <N> grew by the event v<N>.<Name>``,
   ``version <N> grew by the property `<p>` of v<N>.<Name>`` or
   ``version <N> grew by the shared definition `<d>` ``. The growths come
   in the order of decision 4's files, then of the property's or the
   definition's name, and whether or not the check fails. `SetCompare`
   gains `grown: Vec<SetGrowth>`, `SetGrowth { schema, growth }`, whose
   line is `<schema>: ` before the growth's. `lib.rs` exports `Growth`,
   `Grew` and `SetGrowth`.
   - Not taken: growth kept by version, beside `versions`. A flat list
     reads as `changes` does, one line each.

6. **The commands.** `weir schema compare` on a pass writes
   `compared <n> versions of the stable set <name>, and none changed other than by growth`,
   with `no version` and `1 version` as now, then each `SetGrowth`'s
   line, on standard output. On a failure it writes each `SetChange` on
   standard error and nothing on standard output, as now. `weir schema
   check --stable` and `weir schema publish` keep their lines and exits;
   a version that only grew passes them.
   - Not taken: the words `and none changed`. A grown version changed.
   - Not taken: `and each kept what it held`. It reads wrongly where no
     version was compared.
   - Not taken: growth on standard output from `weir schema check
     --stable`. It writes nothing there today, and its caller reads its
     exit; the library's answer holds the growth.

7. **The property tests generate the schema, not its bytes.** A shared
   test module, `src/tests/grown.rs`, generates a version as files of
   three kinds: events, each a few properties from a small set of names
   with values from a small set, a `required` naming some of them and a
   `description` from a small set; shared definitions, each a few names
   with small values; and other files of raw bytes below 3, which never
   read as JSON. Each JSON file is written either compact or pretty with
   its members in another order, so the same value often comes in other
   bytes. The edits keep a file; add an event, a property (required or
   not) or a definition; change a property, a definition, a `required`
   or a `description`; remove a property, a definition, a file or a
   version; write raw bytes over a file; and add another file. The
   oracle reads the generated models, never the bytes: a carried
   version only grew where no file is removed, each kept file is the
   same model or grew by decisions 2 and 3, each raw file kept its
   bytes, and each added file is an event's or shared definitions; its
   growths are the events, properties and definitions added. The stable
   check's test and the set compare's both read it, the latter over the
   schemas of a set.

8. **The docs cite the claim that holds.** Each doc in `crates/weir-schema`
   and `crates/weir` that cites `a-released-schema-version-never-changes`
   cites `a-released-schema-version-only-grows`, and says the version
   grows where it said it keeps its bytes. `SetBranch::Stable` and
   `Mark::Stable` say that the version only grows. The crates'
   `description`s say that the stable check and the compare hold each
   version to growth.

## Risks / Trade-offs

- [The check refuses some changes that
  `a-released-schema-version-only-grows` says break nothing: a note
  changed (an example, a comment, a description) and a `maximum` of
  9007199254740991 added to an integer.] → This departs from that
  claim's list of what does not break it, and follows the later,
  narrower decision of weir's stable check, which fails any difference
  but growth. Such a change takes a new version of its event, one file
  under incremental versions. Letting a note through later is one
  change to decision 2's line and to the oracle of decision 7.
- [Growth inside a property is refused.] → A new version of the event,
  as above.
- [`1` and `1.0` are different JSON values, and `required` is an array
  whose order counts.] → A file written again that changes either is a
  change, named by its file; its author writes it back.
- [An added event's file passes whatever it holds.] → `weir schema
  check`, which each schema's owner runs, holds its form.
- [The pass line's words change.] → The cloud's gate and deploy read
  the exit; the proposal marks it **BREAKING** for any reader of the
  words.
- [The sibling change of this bolt,
  `weir-schema-publish-names-the-index-digest-and-published-answers-json`,
  edits `set.rs`, `main.rs` and the weir crate's description too.] → No
  requirement is modified by both changes, so each archives alone;
  their code meets where the bolt merges.
