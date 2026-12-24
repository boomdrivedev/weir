# Design

## Context

See proposal.md for why. What stands at the change's base, `98e8beb7`:

- `Declaration::invocation(raw_dir, cursor)` in `crates/weir-capture/src/declaration.rs` forms a run's call: the command line, and the names of the environment variables that the host places. `Declaration.news` names the store whose news runs the adapter. Nothing carries the event.
- `Completion` in `line.rs` holds `listed` and `failed`. Its reader ignores a field that it does not know.
- `take` copies the completion into `Report` in `take.rs`, which is printed and read as `weir-report/1`. Its reader requires each field but `listed` and `cursor`.
- `weir-pack` reads a run step's expected report (`host.rs`) and compares it (`compare.rs`). The built-in adapters refuse a flag that they do not know, and so do the pack's adapter scripts.
- millpond's open change `millpond-host-runs-each-source-when-news-of-it-comes` hands a run the variable `CAPTURE_NEWS`, by weir's name for it, holding the greatest number of the news that no run read. millpond's state keeps a run's report as an opaque JSON value, and no other tool's main reads the format.
- The last published host is millpond v0.4.0 (`4ee73b8`), whose `Cargo.toml` pins weir `d9d6029e`, v0.2.2. `line.rs` and `take.rs` at that commit are the files at this change's base, byte for byte. headwater's main pins the same commit.

The build needs nothing of another repository.

The design rests on these claims:

- `a-channels-move-runs-each-source-that-reads-it-within-a-minute@10aa99154bad`: the host gives the run the number of the tool's own event, and the source names it when it asks the tool. A run that failed, or could not read a repository, is run again.
- `each-version-carries-the-path-of-what-caused-it@3d96c91633ca`: what was not taken stands at the end of the run, with the version and why, and a member can take it from there. The entry's key is what a later act names.
- `an-adapter-line-is-one-offer-cursor-or-completion@6076bbd69b15`: a run speaks in three kinds of line.
- `a-run-is-recorded-whole@acac896a4e72`: a host records what a run says of itself.
- `every-record-names-its-format-and-major@ee7b4c0dedc1` and `until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@4c1fc17f2245`: a new field takes a new major, and a reader reads the newest alone.
- `weir-conform-holds-a-host-through-one-seam@06188bfc0fd3` and `every-profile-host-and-adapter-passes-the-pack@d6eb58473840`.
- `no-record-of-weirs-holds-a-secret@7e353b9f1b8d`: an event's number is no secret, so the call may hold its value.
- `weirs-code-names-no-tool-of-the-family-and-no-source` and `weirs-test-code-names-no-tool-either`.

It departs from the words of one claim. The body of `weir-conform-holds-a-host-through-one-seam@06188bfc0fd3` names `weir-report/1`, and the claim on formats asks for a new major. A new version of it, `weir-conform-holds-a-host-through-one-seam@9f4893d26b3b`, names weir's report without a major. `a-run-is-recorded-whole` gets a new version too, `a-run-is-recorded-whole@55869f24267d`, which adds each item that the run did not take. Both wait on the person, and no task waits on them.

## Goals / Non-Goals

**Goals:** a host can name the event with no harm to an adapter that knows nothing of it; a host can tell what a run left from what it could not read without reading a reason's words.

**Non-Goals:**

- Which number a host hands, when it runs a source, and when it tries again: these are the host's.
- What a source does with the number, and which items it leaves: these are the source's.
- A flag of `weir conform` that hands a host its news. A host learns of news in its own store, outside the seam.
- A meaning for `version` or `repository`. weir compares neither, for any source.
- An event of a store. The change adds none, so nothing needs the mark `x-skippable`.

## Decisions

### 1. The number goes in the environment, as `CAPTURE_NEWS`

`declaration.rs` gains `pub const CAPTURE_NEWS: &str = "CAPTURE_NEWS"` beside `CAPTURE_CONFIG`. A program that does not read a variable runs as it did, so every adapter of today takes the call unchanged.

- Not taken: a flag `--news <number>`. The built-in adapters, and any adapter that refuses an unknown flag, would fail each run that news starts.
- Not taken: a field of the configuration. The configuration is the user's and is held to the adapter's own schema, which can refuse a property that it does not name.
- Not taken: a key in the declaration by which an adapter asks for the number. The variable harms no adapter, so the key would add a step and guard nothing.

### 2. The number alone names the event

`news` in the declaration already names the store, so the number says which event. `invocation` takes a third argument, `news: Option<u64>`, and `Invocation` gains `news: Option<u64>`, the value of `CAPTURE_NEWS`. `env` stays a list of names: `CAPTURE_CONFIG`, then `CAPTURE_NEWS` where the run has a number, then each secret. Where the declaration names no `news`, the number is dropped, since it would name an event of no store.

The doc of `Invocation` says two things to a host: where several events started the run, hand the greatest number; and where `news` is none, start the adapter without the variable, also where the host's own environment holds one.

- Not taken: the store's name with the number, as `notes:4190`. It says twice what the declaration says.
- Not taken: a refusal of a number for a declaration without `news`. It would stop a run that can go on as today.
- Not taken: a second function beside `invocation`. With one function, each caller says whether it has a number.

### 3. `not_taken` is a list of the completion

`line.rs` gains `NotTaken { key: Key, repository: Option<String>, version: Option<String>, why: String }`, and `Completion` gains `not_taken: Vec<NotTaken>`. The list is read as an optional one, where `null` counts as absent, as for an offer's optional fields, and is left out of the line where it is empty. So an adapter that lists none prints the line of today.

The words are weir's, for any source: an item is what a source finds and can offer. `key` is the key that an offer of the item has, read by the key rule, so an act on the item can name it. `why` is the reason. A release has a repository and a version, and a meeting has neither, so the two are optional. One item left for two repositories is two entries with one key, since each can have its own reason. An item can also be offered for one repository and left for another in the same run.

The reader takes an empty `why`, `repository` or `version`, and the adapter checks name it, as both do for a failure's `what` and `why`. `listed` stays the adapter's own count, and no check holds it to the length of the list.

- Not taken: `repository` and `version` required. A source with neither would have to invent them.
- Not taken: the two as facts of the item, as an offer states them. A policy reads facts, and no policy reads an item that was not taken.
- Not taken: a fourth kind of line. It breaks `an-adapter-line-is-one-offer-cursor-or-completion`, and an older host would refuse each one.
- Not taken: a mark on an entry of `failed`. An older host would still count it as a failure and run the source again.
- Not taken: an offer that says it was not taken. An offer becomes a capture that someone must answer.

### 3b. An older host reads past the list

`read_completion` at weir `d9d6029e` takes `listed` and `failed` by name and looks at no other field. So millpond v0.4.0 takes the offers, counts the run complete, keeps the cursor and names the same failures as without the list. It does not run the source again for an item not taken. It keeps and shows nothing of the list, and no error says so. The list is seen once millpond takes this weir.

The proof is a copy of that reader: `src/tests/published/line.rs` holds `crates/weir-capture/src/line.rs` of `d9d6029e` without its own tests, unchanged otherwise. A test writes a completion with today's writer and reads the line with the copy. The copy is of the tests alone, and goes once no published host has that reader.

- Not taken: weir's own crate at that commit as a dependency of the tests. Two packages named `weir-capture` make `cargo test -p weir-capture` ambiguous, and each gate task of the crate names it so.
- Not taken: a test of today's reader with a field that it does not know. It says nothing of the published one once the two differ.

### 4. The report becomes `weir-report/2`

`Report` gains `not_taken: Vec<NotTaken>`, which `take` copies from the completion and `finish` does not read. `to_json` writes it after `failed`, always, as it writes `failed`. `read_report` requires it. `REPORT_FORMAT` becomes `weir-report/2`, and no code reads `weir-report/1`. weir keeps no report at rest, so nothing is moved.

- Not taken: an optional field in `weir-report/1`. The claim on formats names that as a break of the rule. A host that dropped the list would also read as one that had none.

### 5. The pack holds a host to it

A run step gains `[[step.not_taken]]` with `key`, `why`, and optionally `repository` and `version`, none where left out. `ExpectedRun` gains the list. `compare_report` compares the two whole, after the failures, and says "it reports as not taken …, and the case expects …". Its words for a report that does not read take the format from `REPORT_FORMAT`.

The case `pack/host/a-run-that-did-not-take-an-item` cites 9 and 23. Its script prints one offer, a cursor and a completion with one item not taken. The step expects the offer taken, no failure, the cursor kept and the run complete. The example host needs no code for it but the third argument of `invocation`, which is none, since the seam's declaration names no news.

## Risks / Trade-offs

- [A host moves its pin of weir and something still reads `weir-report/1`] → the reader refuses, naming the format. A search of the family's mains on 2026-12-23 found one user, millpond, which takes the report through weir.
- [An adapter puts a repository that it could not read in `not_taken`] → no host runs it again for that. The doc of `NotTaken` says that what could not be read is a failure.
- [An adapter prints the list out of its form] → the completion is malformed, so the run is incomplete and is run again, as with a malformed `failed`. The adapter checks name the field before the adapter is published.
- [A host starts an adapter with a `CAPTURE_NEWS` that it inherited] → the doc of `Invocation` tells the host to start the adapter without it.
