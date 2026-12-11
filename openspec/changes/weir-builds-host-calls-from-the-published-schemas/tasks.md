# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. `weir-schema`'s unit tests are in
`crates/weir-schema/src/tests/`, each module declared in
`src/tests/mod.rs`, and build trees in memory as design decision 8 says.
weir-attach's tests of the calls' schema are in
`crates/weir-attach/src/tests/schema.rs`. Each test is named for its
scenario in snake case, after the prefix that its task gives. The
schema project's `test-files` task runs `cargo test -p weir-schema`
with what follows `--`, and the attach project's runs
`cargo test -p weir-attach` the same way, each inside weir's shell, so
`WEIR_PUBLISHED_SCHEMAS` is set. Each doc comment says its point or
names the claims it rests on, by the names design.md gives. No code,
doc, test or fixture names a tool of the family.

## 1. weir pins the published copy

- [x] 1.1 `devenv.yaml` holds the input `schemas`, its `url`
  `github:boomdrivedev/schemas/3713d3138a934704e357f70c646e2c693f96c8ba`
  and `flake: false`, and `devenv.lock` holds it at that commit with its
  hash (design decision 1). `devenv.nix` takes `inputs` and sets
  `env.WEIR_PUBLISHED_SCHEMAS = "${inputs.schemas}"`, with a comment
  that says the variable names the pinned copy's folder and names
  `each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published`
  (design decision 2). True when
  `devenv shell -- moon run root:lint-nix root:lint-yaml root:hooks`
  passes.

## 2. weir-schema reads a published schema's marks

- [x] 2.1 `check_schema` takes the file `marks.json` at the schema's
  root beside the version folders, refuses a folder of that name, and
  still refuses a root that holds no version (design decision 3).
  `src/tests/versions.rs` holds "Two versions and their marks", "Marks
  in a folder" and "Marks and no version", each test prefixed `root_`.
  True when
  `devenv shell -- moon run schema:test-files -- tests::versions::root_`
  passes.
- [x] 2.2 The crate exports `Mark`, with `Beta` and `Stable`, and
  `Version` gives `mark`, its entry's mark in `marks.json`, or none
  where the root holds no `marks.json` (design decision 3). A new module
  `src/tests/marks.rs` holds "The marks read" and "No marks", each test
  prefixed `gives_`. True when
  `devenv shell -- moon run schema:test-files -- tests::marks::gives_`
  passes.
- [x] 2.3 `check_schema` refuses each break of the marks' form, naming
  `marks.json` and the JSON Pointer of decision 3's table, and the
  version where the table names it. `src/tests/marks.rs` holds one
  table test, `each_refusal`, with one case for each scenario of the
  requirement "Marks that break the form are refused", each answer
  compared with its expected refusals as text
  (`wrong-input-is-one-table-of-cases-for-each-input`). True when
  `devenv shell -- moon run schema:test-files -- tests::marks::each_refusal`
  passes.
- [x] 2.4 The marks are checked with the schema whole: their refusals
  come with the other files' at once, and nothing is generated from a
  schema whose marks are refused. `src/tests/whole.rs` holds "A refused
  mark beside a refused event". True when
  `devenv shell -- moon run schema:test-files -- tests::whole::a_refused_mark_beside_a_refused_event`
  passes.
- [x] 2.5 A mark changes nothing that the generator writes (design
  decision 4). `src/tests/rust.rs` holds "One schema, three sets of
  marks", over the test schema of notes copied into three folders: one
  with no `marks.json`, one that marks each version beta and one that
  marks each version stable. It compares the Rust and the documents
  that the emitter reads, byte for byte. True when
  `devenv shell -- moon run schema:test-files -- tests::rust::one_schema_three_sets_of_marks`
  passes.
- [x] 2.6 `src/lib.rs`'s crate doc says that the crate reads a
  published schema's marks beside its versions, gives each version's
  mark and writes nothing from it, and each new public item has its doc.
  Each comment of the crate that names
  `a-hosts-calls-have-one-schema-in-weir-that-the-cloud-pins`, in
  `src/check.rs`, `src/rust.rs`, `src/tests/calls.rs`,
  `src/tests/greetings.rs` and `tests/greetings.rs`, names
  `each-stores-events-have-one-schema-and-one-generator` in its place
  (design decision 7). True when
  `devenv shell -- moon run schema:lint schema:format` passes.
- [x] 2.7 The comments of `packages/schema-effect/src/emit.ts` and
  `packages/schema-effect/test/calls.test.ts` that name
  `a-hosts-calls-have-one-schema-in-weir-that-the-cloud-pins` name
  `each-stores-events-have-one-schema-and-one-generator` in its place,
  and the emitter's bundle is unchanged (design decision 7). True when
  `devenv shell -- moon run schema-effect:lint schema-effect:bundle`
  passes.

## 3. weir-attach builds from the pinned calls/host

- [x] 3.1 `crates/weir-attach/schema/` is gone. `src/tests/schema.rs`
  reads the schema of calls from `$WEIR_PUBLISHED_SCHEMAS/calls/host`,
  and fails, naming the variable and saying that weir's shell sets it,
  where the variable is not set or its folder holds no `calls/host`.
  `the_schema_read` holds "The schema read", and `the_committed_rust`
  holds "The committed Rust", naming `weir schema gen
  "$WEIR_PUBLISHED_SCHEMAS/calls/host" --calls --rust
  crates/weir-attach/src/bodies` where they differ. `src/bodies/` is
  unchanged. `crates/weir-attach/moon.yml`'s `test` task takes
  `$WEIR_PUBLISHED_SCHEMAS` among its inputs, and its comment says that
  the test reads the pinned copy (design decisions 5 and 6). True when
  `devenv shell -- moon run attach:test-files -- tests::schema::`
  passes.
- [x] 3.2 `src/bodies.rs` gives `VERSION`, `1`, the version of the calls
  whose bodies the crate sends and reads. `bodies::check` names each
  body `v{VERSION}.<Name>`, and `src/calls.rs` posts to
  `<origin>/host/v{VERSION}/<call>` (design decision 5).
  `src/tests/schema.rs` holds "The version written is stable", which
  reads the marks of the pinned `calls/host` through `weir-schema` and
  finds `VERSION` marked stable. True when
  `devenv shell -- moon run attach:test-files -- tests::schema::the_version_written_is_stable`
  and `devenv shell -- moon run attach:test-files -- tests::calls::`
  pass.
- [x] 3.3 `src/tests/schema.rs` holds "The crate's folder", which reads
  every entry of the crate's folder and finds no folder `schema` and no
  file whose name ends in `.schema.json`. True when
  `devenv shell -- moon run attach:test-files -- tests::schema::the_crates_folder`
  passes.
- [ ] 3.4 Each comment of weir-attach that names
  `a-hosts-calls-have-one-schema-in-weir-that-the-cloud-pins`, in
  `src/bodies.rs`, `src/calls.rs`, `src/files.rs` and
  `src/tests/{bodies,calls,downloads,schema,uploads}.rs`, names
  `each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published` in
  its place. The docs of `src/bodies.rs` and `src/tests/schema.rs`, and
  the comments of `Cargo.toml`'s dev-dependencies, say that the bodies'
  schema is the pinned copy's `calls/host`, and `src/bodies.rs` names
  the command that writes `src/bodies/` again (design decision 7). True
  when `devenv shell -- moon run attach:lint attach:format` passes.
