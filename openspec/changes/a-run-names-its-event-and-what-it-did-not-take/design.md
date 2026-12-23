# Design

## Context

See proposal.md for why. What stands at the change's base, `98e8beb7`:

- `Declaration::invocation(raw_dir, cursor)` in `crates/weir-capture/src/declaration.rs` forms a run's call: the command line, and the names of the environment variables that the host places. `Declaration.news` names the store whose news runs the adapter. Nothing carries the event.
- `Completion` in `line.rs` holds `listed` and `failed`. Its reader ignores a field that it does not know.
- `take` copies the completion into `Report` in `take.rs`, which is printed and read as `weir-report/1`. Its reader requires each field but `listed` and `cursor`.
- `weir-pack` reads a run step's expected report (`host.rs`) and compares it (`compare.rs`). The built-in adapters refuse a flag that they do not know, and so do the pack's adapter scripts.
- millpond's open change `millpond-host-runs-each-source-when-news-of-it-comes` hands a run the variable `CAPTURE_NEWS`, by weir's name for it, holding the greatest number of the news that no run read. millpond's state keeps a run's report as an opaque JSON value, and no other tool's main reads the format.

The design rests on these claims:

- `a-channels-move-runs-each-source-that-reads-it-within-a-minute@10aa99154bad`: the host gives the run the number of the tool's own event, and the source names it when it asks the tool. A run that failed, or could not read a repository, is run again.
- `each-version-carries-the-path-of-what-caused-it@3d96c91633ca`: what was not taken stands at the end of the run, with the version and why, and a member can take it from there.
- `an-adapter-line-is-one-offer-cursor-or-completion@6076bbd69b15`: a run speaks in three kinds of line.
- `a-run-is-recorded-whole@acac896a4e72`: a host records what a run says of itself.
- `every-record-names-its-format-and-major@ee7b4c0dedc1` and `until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@4c1fc17f2245`: a new field takes a new major, and a reader reads the newest alone.
- `weir-conform-holds-a-host-through-one-seam@06188bfc0fd3` and `every-profile-host-and-adapter-passes-the-pack@d6eb58473840`.
- `no-record-of-weirs-holds-a-secret@7e353b9f1b8d`: an event's number is no secret, so the call may hold its value.
- `weirs-code-names-no-tool-of-the-family-and-no-source` and `weirs-test-code-names-no-tool-either`.

It departs from the words of one claim. The body of `weir-conform-holds-a-host-through-one-seam@06188bfc0fd3` names `weir-report/1`, and the claim on formats asks for a new major. A new version of it, `weir-conform-holds-a-host-through-one-seam@990a35330822`, names weir's report without a major. `a-run-is-recorded-whole` gets a new version too, `a-run-is-recorded-whole@ace2e3dcbb9f`, which adds what the run did not take. Both wait on the person, and no task waits on them.

## Goals / Non-Goals

**Goals:** a host can name the event with no harm to an adapter that knows nothing of it; a host can tell what a run left from what it could not read without reading a reason's words.

**Non-Goals:**

- Which number a host hands, when it runs a source, and when it tries again: these are the host's.
- What a source does with the number, and which versions it leaves: these are the source's.
- A flag of `weir conform` that hands a host its news. A host learns of news in its own store, outside the seam.
- A shape for a version's words. weir compares no version of a package.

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

`line.rs` gains `NotTaken { version, repository, why }`, and `Completion` gains `not_taken: Vec<NotTaken>`. It is read as an optional list, where `null` counts as absent, as for an offer's optional fields, and is left out of the line where it is empty. So an adapter that lists none prints the line of today, and a host on an older weir reads past the field.

`version` is the adapter's words for the component and its version, such as `flake 0.66.3`. `repository` is the one that would have used it, as the adapter names it. One version left for two repositories is two entries, since each can have its own reason and a member acts on one repository.

The reader takes an empty string, and the adapter checks name it, as both do for a failure's `what` and `why`. `listed` stays the adapter's own count, and no check holds it to the length of the list.

- Not taken: a fourth kind of line. It breaks `an-adapter-line-is-one-offer-cursor-or-completion`, and an older host would refuse each one.
- Not taken: a mark on an entry of `failed`. An older host would still count it as a failure and run the source again.
- Not taken: an offer that says it was not taken. An offer becomes a capture that someone must answer.

### 4. The report becomes `weir-report/2`

`Report` gains `not_taken: Vec<NotTaken>`, which `take` copies from the completion and `finish` does not read. `to_json` writes it after `failed`, always, as it writes `failed`. `read_report` requires it. `REPORT_FORMAT` becomes `weir-report/2`, and no code reads `weir-report/1`. weir keeps no report at rest, so nothing is moved.

- Not taken: an optional field in `weir-report/1`. The claim on formats names that as a break of the rule. A host that dropped the list would also read as one that had none.

### 5. The pack holds a host to it

A run step gains `[[step.not_taken]]` with `version`, `repository` and `why`, none where left out. `ExpectedRun` gains the list. `compare_report` compares the two whole, after the failures, and says "it reports as not taken …, and the case expects …". Its words for a report that does not read take the format from `REPORT_FORMAT`.

The case `pack/host/a-run-that-did-not-take-a-version` cites 9 and 23. Its script prints one offer, a cursor and a completion with one version not taken. The step expects the offer taken, no failure, the cursor kept and the run complete. The example host needs no code for it but the third argument of `invocation`, which is none, since the seam's declaration names no news.

## Risks / Trade-offs

- [A host moves its pin of weir and something still reads `weir-report/1`] → the reader refuses, naming the format. A search of the family's mains on 2026-12-23 found one user, millpond, which takes the report through weir.
- [An adapter puts a repository that it could not read in `not_taken`] → no host runs it again for that. The doc of `NotTaken` says that what could not be read is a failure.
- [A host starts an adapter with a `CAPTURE_NEWS` that it inherited] → the doc of `Invocation` tells the host to start the adapter without it.
