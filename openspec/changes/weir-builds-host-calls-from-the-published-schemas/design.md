# Design

## Context

See proposal.md for why. The code at the bolt's base, weir main
`86909aa49389f25fa1438ba1ca1f2e6954c9fd28`:

- `crates/weir-attach/schema/v1/` holds the schema of a host's calls:
  eleven bodies and `shared.schema.json`. Its git tree is
  `f9e67ae6669403c53ec2618cd5bb1c93f1cea48b`.
  `crates/weir-attach/src/bodies/` is what `weir schema gen
  crates/weir-attach/schema --calls --rust crates/weir-attach/src/bodies`
  writes from it. The crate's test `the_committed_rust` holds the two
  alike, and the tests in `src/tests/schema.rs` hold the bodies' limits
  to the folder's files.
- `bodies::check` names each body `v1.<Name>`, and `calls.rs` posts to
  `<origin>/host/v1/<call>`. Version 1 is written as a literal in each.
- `weir-schema`'s `check_schema` reads a schema's folder whole. Each
  entry of the folder's root is a folder `v<N>`, and any other entry is
  refused, naming it (openspec/specs/store-schema). A schema of calls is
  read by the same rules (openspec/specs/call-schema). The stable check,
  `stable`, compares only the version folders, and passes over any
  other entry of the root.
- `boomdrivedev/schemas` is public. Its main, at
  `3713d3138a934704e357f70c646e2c693f96c8ba` ("production speaks
  control-plane build dba0c02e…"), holds `calls/host/v1/` with the git
  tree `f9e67ae6669403c53ec2618cd5bb1c93f1cea48b`, the same as weir's
  folder, and `calls/host/marks.json`, `[{"version": 1, "mark":
  "stable"}]`. The cloud's spec `published-schemas` gives the layout: a
  folder `<kind>/<name>/` for each schema, a folder `v<N>/` for each
  version, byte for byte as the cloud defines it, and `marks.json`, a
  JSON array in ascending order with one `{"version": N, "mark": "beta"
  | "stable"}` for each version folder and no entry of a version with no
  folder (`each-published-schema-holds-a-folder-for-each-version-and-its-marks@4e47eeafa2c7`,
  which waits on the person).
- weir's shell pins what it fetches: nixpkgs, treefmt-nix and git-hooks
  as inputs of `devenv.yaml` that `devenv.lock` holds, and node, pnpm
  and proto by URL and hash in `devenv.nix`. The cloud keeps its pin of
  another repository, Boom's flake, as an input of its `devenv.yaml`,
  moved by `devenv update boom`.
- `crates/weir-resident/tests/fixtures/test-store/schema/` holds a copy
  of the cloud's test store. The cloud alone reads and writes that
  store, and never publishes it
  (`the-clouds-own-stores-schemas-live-in-its-repository@2a5feedfe6e4`).

## Goals / Non-Goals

**Goals:**

- weir pins the published copy by commit, and builds a host's calls
  from it alone
  (`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@585de421af60`,
  its points 5 and 7).
- weir's generator takes a published schema's folder as it stands,
  `marks.json` beside the versions, and gives each version's mark, so
  that a tool's check of the versions it writes reads the marks through
  weir (`each-stores-events-have-one-schema-and-one-generator@357351239810`).
- weir-attach writes only a version that the pinned copy marks stable
  (`each-tool-offers-only-schema-versions-the-cloud-speaks@eed559941302`).
- The generated Rust of the calls stays byte for byte, so no tool that
  uses weir-attach changes.

**Non-Goals:**

- Any tool's own pin of the published copy. Each tool pins it in a
  change of its own, as the cloud's design said. weir's way, decision
  1, is one each can cite.
- The cloud's test store, which stays a fixture of weir-resident's
  tests. It is never published, so no pin can give it.
- weir-schema's test schemas, `notes` and `greetings`. They are the
  fixtures of the generator's own tests, and no tool's schema.
- The TypeScript of the calls. The cloud writes it from its own folder,
  and weir writes none for itself.
- The socket's route, `/host/v1/connect`. Its messages are the socket's
  own schema, `sockets/flume-host`, and its route is the socket's
  (`weir-attach-forms-the-address-of-each-socket-at-the-clouds-origin@c289cfc1c20a`).
- The stable check of a tool's release, `weir schema check --stable`.
  It already passes over `marks.json`, and the cloud's apply holds each
  stable version unchanged
  (`a-schema-version-is-marked-stable-only-with-the-files-it-had-on-beta@fdbe6d0bc956`,
  which waits on the person).
- A new version of the calls. Version 1 stays as it is.

## Decisions

### 1. weir pins the published copy as an input of its shell, by commit

`devenv.yaml` gains the input `schemas`:

```yaml
schemas:
  url: github:boomdrivedev/schemas/3713d3138a934704e357f70c646e2c693f96c8ba
  flake: false
```

The URL names the commit, so no `devenv update` moves the pin unasked.
`devenv.lock` holds the commit with the hash of its tree, so Nix refuses
a fetch whose files differ. A move of the pin is a change of weir: the
commit in the URL, then `devenv update schemas`, then the generator and
the tests run again against the new copy.

Not taken:

- A byte copy of `calls/host/` in weir's tree, with a file naming the
  commit and a check that fetches the commit and compares. It is the
  pin that the cloud dropped. The copy is a second copy of the schema,
  and only a check over the network holds it to the commit. Nix's hash
  holds the pinned files on each fetch, with no check of weir's.
- A git submodule. Each place is a git worktree, so flume's readiness
  and sluice's checkouts would each have to fetch it, and moon hashes
  no file of it.
- An input that follows main, with the lock alone holding the commit.
  A `devenv update` of nixpkgs would then move the pin with it.
- `fetchFromGitHub` in `devenv.nix` with the commit and a hash written
  by hand. It pins the same files. The cloud keeps its pin of another
  repository as a `devenv.yaml` input, so the family keeps one way.

### 2. One variable names the pinned copy's folder

`devenv.nix` takes `inputs` and sets
`env.WEIR_PUBLISHED_SCHEMAS = "${inputs.schemas}"`: the pinned copy's
folder in the Nix store, read only. Every reader of the copy reads it
there: weir-attach's tests, and a person or an agent who runs `weir
schema gen "$WEIR_PUBLISHED_SCHEMAS/calls/host" --calls --rust
crates/weir-attach/src/bodies`.

No crate reads the variable. `weir-schema` reads the folder its caller
names, as it does now
(`no-crate-keeps-state-or-outlives-its-call@8a23b0c8daa1`). The variable
and `calls/host` name no tool, and only `devenv.yaml` names
`boomdrivedev/schemas`
(`weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`,
`weirs-test-code-names-no-tool-either@eefaa714b65f`).

Not taken: a path in weir's tree that the shell links to the copy. A
link is a file that git would have to ignore, and a reader outside the
shell would find a dead link where the variable names what is missing.

### 3. weir-schema takes marks.json beside the versions

`check_schema` takes one more entry of the schema's root, the file
`marks.json`. Any other entry is refused as now, a folder named
`marks.json` among them. The marks are read once the version folders
are known, and checked whole with the schema, each refusal naming
`marks.json` and a JSON Pointer (openspec/specs/published-schema-marks):

| what the file holds | the place | the words name |
|---|---|---|
| text that is not JSON | root | why serde_json refused it |
| a value that is no array | root | an array |
| an entry that is not an object of exactly `version` and `mark` | `/<i>` | the two fields |
| a `version` that is no whole number from 1 | `/<i>/version` | a whole number from 1 |
| a `mark` that is neither `beta` nor `stable` | `/<i>/mark` | `beta` and `stable` |
| a version at or below the entry before it | `/<i>/version` | the version, and that each comes once, in ascending order |
| a version with no folder | `/<i>/version` | the version, and that the folder holds none |
| a version folder that no entry marks | root | the version |

`Version` gains `mark: Option<Mark>`, and the crate exports `Mark`, with
`Beta` and `Stable`. A version's mark is its entry's, and none where the
root holds no `marks.json`. So a tool's folder that is no published
copy, the cloud's own folders and weir's fixtures read as they do now.

The form is the cloud's spec's, which weir reads and does not widen: no
other field, no other mark, no gap. A file the cloud's publish would not
write is refused, so a copy that is not the cloud's is never read as
one.

Not taken:

- Passing over `marks.json` unread. A tool that holds its versions to
  the marks would then read the file a second way of its own.
- A reader of the marks apart from `check_schema`. The marks name the
  version folders, so they are checked with them, and a schema is
  checked whole (openspec/specs/store-schema, "A schema is checked
  whole").

### 4. A mark changes nothing that the generator writes

`rust`, `documents` and `typescript` read each version's events and
shared definitions, and never its mark. So a version that moves from
beta to stable rewrites no file, and a tool's committed code stays
when its pin moves for a mark alone. `check` compares as now.

Not taken: a list of the stable versions in the generated Rust. Each
tool's committed Rust would change at each move of a mark, and the
form of every store's Rust would change at the next pin of weir.

### 5. weir-attach builds from the pinned calls/host

- `crates/weir-attach/schema/` goes, and weir's tree holds no schema of
  its own. weir-resident's copy of the cloud's test store stays, as a
  fixture (Non-Goals).
- `src/tests/schema.rs` reads the schema from
  `$WEIR_PUBLISHED_SCHEMAS/calls/host`. Where the variable is not set,
  or its folder holds no `calls/host`, the tests fail, naming the
  variable and saying that weir's shell sets it.
- `the_committed_rust` holds `src/bodies/` to the generator's output
  from the pinned folder, and names `weir schema gen
  "$WEIR_PUBLISHED_SCHEMAS/calls/host" --calls --rust
  crates/weir-attach/src/bodies` where they differ. The two trees are
  one, so the committed files stay byte for byte.
- `bodies.rs` gives `VERSION`, `1`, the version of the calls whose
  bodies the crate sends and reads. `bodies::check` names each body
  `v{VERSION}.<Name>`, and `calls.rs` posts to
  `<origin>/host/v{VERSION}/<call>`. A test reads the pinned copy's
  marks and finds `VERSION` marked stable
  (`each-tool-offers-only-schema-versions-the-cloud-speaks@eed559941302`).
  A stable version never changes
  (`a-released-schema-version-never-changes@063543dc9215`), so the
  bodies that weir-attach writes are the ones that production speaks.
- A test walks the crate's folder and finds no folder `schema` and no
  file `<Name>.schema.json`, so a copy that comes back fails.

Not taken: deriving the version from the marks at build time. The
generated types are a version's own, `v1::AttachRequest`, so code
written against them names its version.

### 6. The test task's key holds the pinned copy

The copy lies outside the workspace, so moon hashes none of its files.
`attach:test`'s inputs gain `$WEIR_PUBLISHED_SCHEMAS`. Its value is a
Nix store path, which holds the hash of the copy's files, so the task's
key changes exactly when the pinned files do
(`a-test-tasks-key-changes-only-with-what-its-tests-read@97cf1ca4d38d`).
No other task reads the copy. `attach:format`, `attach:lint` and
`attach:typecheck` build the committed Rust alone, so the gate's tasks
read nothing that the commit does not hold
(`a-tasks-key-names-only-files-the-commit-holds@3c7bea18acdf`).

### 7. Each comment names the claim that now stands

Each comment that names
`a-hosts-calls-have-one-schema-in-weir-that-the-cloud-pins` names, in
weir-attach, `each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published`,
and in weir-schema and `packages/schema-effect`, where it says that a
schema of calls has a store's form,
`each-stores-events-have-one-schema-and-one-generator`
(`a-code-comment-says-its-point-or-names-a-claim@78105795d12c`). Each
doc that says where the bodies come from says the pinned copy.

### 8. Tests

- The marks are proved as units over trees in memory, in
  `crates/weir-schema/src/tests/marks.rs`, starting no process
  (`logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`).
  The refusals are one table test, one case for each row of decision
  3's table, each answer compared as text
  (`wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`).
- The folder rule's new scenarios join `src/tests/versions.rs`, and the
  whole check's joins `src/tests/whole.rs`.
- That a mark changes nothing is one test in `src/tests/rust.rs` over
  the test schema of notes and two copies of it with marks.
- weir-attach's tests stay in `src/tests/schema.rs`, as seam tests over
  the pinned folder.

## Claims

This design rests on
`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@585de421af60`,
`each-stores-events-have-one-schema-and-one-generator@357351239810`,
`each-tool-offers-only-schema-versions-the-cloud-speaks@eed559941302`,
`a-released-schema-version-never-changes@063543dc9215`,
`the-clouds-own-stores-schemas-live-in-its-repository@2a5feedfe6e4`,
`no-crate-keeps-state-or-outlives-its-call@8a23b0c8daa1`,
`weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`,
`weirs-test-code-names-no-tool-either@eefaa714b65f`,
`a-test-tasks-key-changes-only-with-what-its-tests-read@97cf1ca4d38d`,
`a-tasks-key-names-only-files-the-commit-holds@3c7bea18acdf`,
`a-code-comment-says-its-point-or-names-a-claim@78105795d12c`,
`logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`
and `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`. It
reads the published layout as the cloud's spec gives it, which
`each-published-schema-holds-a-folder-for-each-version-and-its-marks@4e47eeafa2c7`
proposes and which waits on the person.

It departs from
`a-hosts-calls-have-one-schema-in-weir-that-the-cloud-pins@ba7d2c17c5b7`,
which says that weir holds the calls' schema and the cloud pins weir.
The accepted
`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@585de421af60`
names it as superseded, and
`each-stores-events-have-one-schema-and-one-generator@fdb635162496`,
which supersedes it in Boom, waits on the person.

This change proposes decisions 1 and 2 to Boom as
`weir-pins-the-published-schemas-as-an-input-of-its-shell`, and
decisions 3 and 4 as
`weir-schema-reads-a-published-schemas-marks-and-writes-nothing-from-them`.

## Risks / Trade-offs

- [The cloud changes `calls/host` version 1] → It cannot: version 1 is
  stable, and the cloud's apply refuses a build that changes a stable
  version. A beta version that weir-attach does not write may change,
  and the next move of the pin shows it through `the_committed_rust`.
- [A host has no network on its first shell] → Nix fetches the pinned
  commit once and holds it. The gate's tasks read nothing of it.
- [`cargo test -p weir-attach` outside the shell fails] → Every check
  runs in the shell, and the failure names the variable and the shell.
- [A move of the pin lands a beta version's Rust in weir-attach] → The
  Rust of a version weir-attach does not write is only types. The test
  of decision 5 holds the version it writes to a stable mark.

## Migration Plan

Nothing is deployed. Once this lands, a weir that a tool pins reads a
published folder with its marks, and builds weir-attach's calls from
the copy it pins. A rollback is a revert of the change: the folder
comes back, and the generator refuses `marks.json` again.
