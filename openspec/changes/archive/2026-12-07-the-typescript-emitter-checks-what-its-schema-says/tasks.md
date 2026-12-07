# Tasks

One agent works these in order, reading this change (proposal, design,
specs). A test named for a scenario holds the scenario of that name; a
test that reads a table of cases holds each scenario that one of its
cases names. Each check runs as written, through the shell. No doc,
schema example or test names a tool
(`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`).

## 1. weir's check of a schema holds its formats and its integers

- [x] 1.1 In `crates/weir-schema/src/check.rs`, `walk` holds each schema to `limits`, which refuses a format other than `date-time`, a format beside a `type` that is not `string`, and an integer whose `maximum` is missing or past 9007199254740991, each at the field's place, as design decision 1 gives it. In `src/tests/keywords.rs`, `every_keyword_of_the_set` gives `date-time`. A new `src/tests/limits.rs` holds `a_format_neither_end_checks`, `a_format_on_what_is_no_text`, `a_date_time`, `an_integer_with_no_maximum`, `an_integer_past_what_javascript_holds`, `an_integer_javascript_holds` and `an_integer_in_a_shared_definition`, the store-schema scenarios of their names. True when `devenv shell -- moon run schema:test-files -- tests::limits` passes.

## 2. The test schema meets the rule, and its cases are held with formats checked

- [x] 2.1 The test schema of notes gives `author.email` and the link's `url` their `pattern` and version 2's integers their `maximum`, as design decision 4 gives them. `refused.json` gains `v1.NoteWritten` with `written_at` `soon` and `v2.NoteWritten` with `revision` 9007199254740992, and the new `date-times.json` lists the date-times each end takes and the texts each refuses. In `src/tests/notes.rs`, `validators` builds each event's validator with its formats checked, `holds_its_instances` reads it, and `the_date_times_read_alike` holds the table, as design decision 3 gives them. `packages/schema-effect/test/notes/documents.json` is written again by `WEIR_SCHEMA_WRITE=1 devenv shell -- cargo test -p weir-schema`. True when `devenv shell -- moon run schema:test` passes.

## 3. The emitter checks each date-time and refuses what it cannot check alike

- [x] 3.1 In `packages/schema-effect/src/emit.ts`, `emit` refuses each version through `unchecked`, and `write` gives each date-time the check `isDateTime` through `dateTimes`, and declares it before the shared definitions, as design decisions 1 and 2 give them. The test schema's TypeScript is written again by `WEIR_SCHEMA_WRITE=1 node --test "test/*.test.ts"` from the project's folder, and the bundle by `devenv shell -- pnpm --dir packages/schema-effect run bundle`. In `test/emit.test.ts`, "reads each date-time as each end's check reads it" holds the scenario "The date-times read alike", "decodes each example and refuses each refused instance" holds "The test schema's instances", and "refuses a format it does not check", "refuses an integer with no maximum", "refuses an integer of a shared definition with no maximum, naming it" and "refuses an integer past what JavaScript holds" hold the emitter's three scenarios. True when `devenv shell -- moon run schema-effect:test schema-effect:typecheck schema-effect:bundle` passes.

## 4. weir-attach's schema of calls bounds a file's size

- [x] 4.1 `crates/weir-attach/schema/v1/shared.schema.json` gives `size` a `maximum` of 9007199254740991. In `src/tests/schema.rs`, `a_size_past_what_javascript_holds` is the host-calls-schema scenario of its name, and in `src/tests/uploads.rs`, `the_asks_for_uploads_refused` gains the case "A size past what JavaScript holds asked", the host-calls scenario of its name. True when `devenv shell -- moon run attach:test` passes.

## Workflow follow-up

- Archive the change with `openspec archive`, so that store-schema,
  schema-generation, host-calls-schema and host-calls hold its
  requirements.
