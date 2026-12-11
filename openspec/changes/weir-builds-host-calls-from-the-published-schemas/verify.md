# Verify

The change `weir-builds-host-calls-from-the-published-schemas`, on the
branch `change/weir-builds-host-calls-from-the-published-schemas` at
`193ad703`, verified on 2026-12-11. The whole checks pass, the work holds,
and the change archives.

## The whole checks

Each layer ran once, through `devenv shell --`, as CLAUDE.md names them.

| layer | command | outcome |
|---|---|---|
| `check-static` | `devenv shell -- moon run :#check-static` | passed, exit 0: 61 tasks |
| `check-fast` | `devenv shell -- check-fast` | passed, exit 0: 85 tasks |

`check-fast` ran each project's format, lint, typecheck and test, and
the root's `format`, `lint-shell`, `lint-nix`, `lint-yaml`, `lint-toml`,
`lint-json`, `hooks`, `toolchain`, `specs` (51 items), `changes` and
`changes-cases`. No test failed. Among them:

- `schema:test`: `tests::marks::gives_the_marks_read`, `gives_no_marks`
  and `each_refusal`, `tests::versions::root_` (3),
  `tests::whole::a_refused_mark_beside_a_refused_event` and
  `tests::rust::one_schema_three_sets_of_marks` pass among the crate's
  113 unit tests; its seam tests pass (17, 4 and 8).
- `attach:test`, inside the shell with `WEIR_PUBLISHED_SCHEMAS` set:
  `tests::schema::` (18), `the_schema_read`, `the_committed_rust`,
  `the_version_written_is_stable`, `the_crates_folder` and
  `the_published_folder_where_the_variable_names_none` among them, pass
  among the crate's 147 unit tests. `tests/cloud.rs`'s 5 tests are
  ignored, as before: they need the cloud's local stage, the live tier
  that no gate runs.
- `schema-effect:lint`, `bundle` and `test` pass, the bundle unchanged.

## OpenSpec

- `openspec instructions apply --change weir-builds-host-calls-from-the-published-schemas --json`:
  state `all_done`, each of the 12 tasks done.
- `openspec validate weir-builds-host-calls-from-the-published-schemas --strict`:
  the change is valid.

## The pinned copy

In weir's shell, `WEIR_PUBLISHED_SCHEMAS` is
`/nix/store/p0yl6l3fyvq2gjjms7z8byxp07jnnkb3-source`, the input
`schemas` that `devenv.yaml` pins at
`3713d3138a934704e357f70c646e2c693f96c8ba` and `devenv.lock` holds with
its `narHash`. Its `calls/host/` holds `v1/`, the eleven bodies and
`shared.schema.json`, and `marks.json`, `[{"version": 1, "mark":
"stable"}]`. weir's tree at the base, `86909aa4`, held
`crates/weir-attach/schema/v1` as the git tree
`f9e67ae6669403c53ec2618cd5bb1c93f1cea48b`, the tree the design names
for the published `calls/host/v1`, and `the_committed_rust` finds
`src/bodies/` alike with the pinned folder.

## Each requirement against the work

### published-schema-marks

| requirement | where the work meets it | tests |
|---|---|---|
| A published schema marks each of its versions | `check_schema` takes the root file `marks.json`; `marks::marks` reads it and sets `Version.mark` to each entry's `Mark` | `tests::marks::gives_the_marks_read` |
| A schema with no marks gives no mark | `Version.mark` stays `None` where the root holds no `marks.json` | `tests::marks::gives_no_marks` |
| Marks that break the form are refused | `marks::marks`: not JSON (root, serde_json's words), no array (root), an entry not exactly `version` and `mark` (`/<i>`), a version that is no whole number from 1 (`/<i>/version`), a mark neither `beta` nor `stable` (`/<i>/mark`), a version at or below the one before (`/<i>/version`), a version with no folder (`/<i>/version`, naming it), a folder no entry marks (root, naming it); each names `marks.json` | `tests::marks::each_refusal`, 13 cases compared as text: each scenario of the requirement, `0`, `1.5` and `"1"` each a case, and an entry with no mark and an entry that is no object beside them |
| The marks are checked with the schema whole | the marks' refusals join the one `refusals` list of `check_schema`, and `generate` writes nothing where it is not empty | `tests::whole::a_refused_mark_beside_a_refused_event`: both refusals at once, the same from `generate`, and no Rust folder made |
| A mark changes nothing that the generator writes | `rust`, `documents` and `typescript` read no `mark` | `tests::rust::one_schema_three_sets_of_marks`: the test schema of notes with no marks, each version beta, each version stable, its Rust and documents equal |

### store-schema

| requirement | where the work meets it | tests |
|---|---|---|
| A store's schema is a folder of version folders (modified) | `check_schema` takes `v<N>` folders and at most the file `marks.json`; a folder `marks.json`, any other entry and a root of no version are refused as before | `tests::versions::two_versions`, `root_two_versions_and_their_marks`, `root_marks_in_a_folder`, `root_marks_and_no_version`, and the earlier scenarios' tests, unchanged |

### host-calls-schema

| requirement | where the work meets it | tests |
|---|---|---|
| The calls' bodies are the published schema of calls that weir pins | `src/tests/schema.rs`'s `folder()` reads `$WEIR_PUBLISHED_SCHEMAS/calls/host`, and fails naming the variable and the shell where it is unset or holds no `calls/host` | `the_schema_read`: form calls, version 1, the eleven bodies, the four shared definitions, each body's examples taken; `the_published_folder_where_the_variable_names_none` |
| weir's tree holds no schema of the calls | `crates/weir-attach/schema/` is gone | `the_crates_folder` walks the crate's folder and finds no folder `schema` and no `*.schema.json` |
| weir-attach writes only a version that the pinned copy marks stable | `bodies::VERSION`, `1`; `bodies::check` names `v{VERSION}.<Name>`, `calls.rs` posts to `<origin>/host/v{VERSION}/<call>` | `the_version_written_is_stable` reads the pinned marks through weir-schema and finds version 1 stable; `tests::calls::` pass |
| The calls' Rust is what weir's generator writes (modified) | `src/bodies/` is unchanged and compared with the generator's output from the pinned folder; a difference names `weir schema gen "$WEIR_PUBLISHED_SCHEMAS/calls/host" --calls --rust crates/weir-attach/src/bodies` | `the_committed_rust` |
| The calls' bodies are a schema of calls in weir's tree (removed) | the folder and every reader of it are gone | `the_crates_folder` |

`attach:test` takes `$WEIR_PUBLISHED_SCHEMAS` among its inputs, so its
key moves with the pinned store path, and `attach:format`, `lint` and
`typecheck` read only the commit's files (design decision 6). No
comment of weir's code names
`a-hosts-calls-have-one-schema-in-weir-that-the-cloud-pins`, and no
added line of code names a tool of the family or the published
repository; only `devenv.yaml` names `boomdrivedev/schemas`.

## Claims

The work names
`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@585de421af60`
and `each-stores-events-have-one-schema-and-one-generator`, and the
design's
`weir-schema-reads-a-published-schemas-marks-and-writes-nothing-from-them`,
which Boom holds as proposed by this change's propose stage
(`412db06b4a0c`, entry 4266), beside
`weir-pins-the-published-schemas-as-an-input-of-its-shell`
(`4ca8967e1053`, entry 4265). Both wait on a person's acceptance.

## Notes

- This host's `boom` judges by rule set 6, and the entries from 4134 on
  that this change rests on were written under rule set 7, so
  `boom show` here answers no claim for them; `boom log` lists each,
  the accept of `each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@585de421af60`
  among them (entry 4143). A newer `boom` judges them.
- Once archived, `openspec/specs/host-calls-schema/spec.md`'s Purpose
  still says the schema is in weir's tree and the cloud pins it, since a
  delta carries no Purpose. The requirements say otherwise; a later
  change can bring the Purpose in line.
