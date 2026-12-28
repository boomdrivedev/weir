# Design

## Context

See proposal.md for the motivation. weir holds two of the ten readers today: `parse` in `crates/weir-kinds/src/quiet.rs:16`, for a stage's `quiet` and a guard's `older`, and `Span::parse` in `crates/weir-policy/src/policy.rs:324`, for a rule's `older` and `soak_time`. The other eight stand in seven other repositories.

Claims this design relies on:

- `a-length-of-time-is-a-whole-number-and-one-unit@90e119624628`: the form, the units, `0s`, the limits that a refusal names, and weir as the owner of the one reader.
- `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`: each tool calls this reader and keeps none.
- `a-soak-names-an-installation-and-a-duration-in-timber-and-weir@85322d0d72b6`: a soak's `soak_time`.
- `until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@4c1fc17f2245`: no reader keeps an old form.
- `no-crate-keeps-state-or-outlives-its-call@b1554fa01d59` and `weirs-code-names-no-tool-of-the-family-and-no-source@3e9d1926a474`.
- `a-kind-declaration-is-checked-whole-and-refused-naming-the-field@e2292b606016`: a kind's refusal names its field.
- `each-part-is-a-moon-project@561ca40fb85c`, `one-task-per-check@b09b9c7af93a` and `a-rule-over-every-input-is-one-property-test@e907c4f925b9`.

## Goals / Non-Goals

**Goals:**
- One reader that a tool takes without the rest of weir, for a settings file and for a command alike.
- A refusal whose answer reads when it is written.

**Non-Goals:**
- A least or a greatest time for `quiet`, `older` or `soak_time` in weir. None has one today.
- A length of time in JSON, which is a number whose field names its unit.
- A cron line, and a length of time that another program prints, such as moon's `2m 3s`, which sluice reads at `crates/sluice/src/profiles/moon.rs:1482`.
- A change in another repository. "Who writes and who reads" names each one for its own unit.

## Decisions

### 1. A crate of its own, `weir-duration`

It holds one module, takes no dependency and gives `std::time::Duration`. boom, boomdrive and sluice take neither `weir-kinds` nor `weir-policy` themselves, and `weir-kinds` brings `weir-capture` and `weir-engine`. `timber-verify`, which reads timber's policy, builds for `wasm32-unknown-unknown`, so the crate has a `build-wasm` task as `weir-tree` has.

Not taken: a module of `weir-policy` or `weir-kinds`, which brings the rest of the crate. Not taken: the crate `humantime`, which reads `1h 30m`, months and milliseconds.

### 2. The calls

```rust
pub fn parse_duration(text: &str, options: &DurationOptions) -> Result<Duration, DurationError>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DurationOptions { /* private */ }

impl DurationOptions {
    pub const fn new() -> DurationOptions;
    pub const fn min(self, least: Duration) -> DurationOptions;
    pub const fn max(self, greatest: Duration) -> DurationOptions;
    pub const fn suggest_seconds(self) -> DurationOptions;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DurationError { /* private */ }   // Display and std::error::Error

impl DurationError {
    pub fn suggestion(&self) -> Option<&str>;
}
```

- A key's options can be one `const`: `const LOCK_STALE: DurationOptions = DurationOptions::new().min(Duration::from_secs(1)).suggest_seconds();`.
- `suggest_seconds` changes the words of a refusal alone. A bare number is refused with it and without it.
- A limit is whole seconds. A part of a second is rounded up in `min` and down in `max`, which changes no answer, since every time read is whole seconds.
- A least time above the greatest is a mistake of the calling code: `min` and `max` panic, and their docs say so. In a `const` it stops the build.
- The longest time held is `i64::MAX` seconds, so that a time always fits jiff's and chrono's signed seconds. It is the greatest time where the caller gives none, and a caller's limit past it is taken as it. A number too long for 64 bits, and a product or a sum past the longest, are over the greatest time.
- The reader takes text. A caller whose file holds a number, such as `lock_stale = 3600` in TOML, hands over its digits, `parse_duration(&number.to_string(), …)`, gets the refusal with `3600s`, and adds `, in quotes`. So the crate needs no `toml`.
- A caller puts its file, table and key before the error, `<file>: [<table>] <key>: <error>`. A caller that lists several faults in one refusal takes `suggestion`.
- The error is `Error + Send + Sync + 'static`, so a clap `value_parser` can give it.

### 3. The form

ASCII digits, then one lower-case unit, and nothing around them. Nought is `0` with any unit, since the rule asks for a whole number and one unit, and `0m` reads in a policy today.

A needless zero, as in `048h`, is refused with `48h` to write. timber and headwater refuse it today. The published pattern of a recorded `soak_time` refuses it too (`^[1-9][0-9]*[mhd]$`, boomdrive-cloud `workers/control-plane/stores/timber/schema/v5/shared.schema.json:46`), so a reader that took it would let through a value that the store then refuses. weir's own two readers took it until now. No kind, policy or settings file on the `main` of ours was found to write one.

### 4. What a refusal says

The first line that fits answers. The text is shown in backticks, each control character escaped. "In range" means that the key's limits allow it.

| Written | Limits | Refusal | `suggestion` |
|---|---|---|---|
| `1h30m` | none | `` `1h30m` has more than one part: write `90m` `` | `90m` |
| `30` | `suggest_seconds` | `` `30` has no unit: write `30s` `` | `30s` |
| `0` | none | `` `0` has no unit: write `0s` `` | `0s` |
| `30` | none | `` `30` has no unit: write `30s`, `30m`, `30h`, `30d` or `30w` `` | none |
| `30` | up to `1h` | `` `30` has no unit: write `30s` or `30m` `` | none |
| `048h` | none | `` `048h` starts with a needless zero: write `48h` `` | `48h` |
| `5s` | `1m` to `1h` | `` `5s` is under the least time, `1m`: write a time from `1m` to `1h` `` | none |
| `2h` | up to `1h` | `` `2h` is over the greatest time, `1h`: write `1h` or less `` | none |
| `0s` | from `1s` | `` `0s` is under the least time, `1s`: write `1s` or more `` | none |
| `1h30m` | up to `1h` | `` `1h30m` is `90m`, which is over the greatest time, `1h`: write `1h` or less `` | none |
| `1.5h` | none | `` `1.5h` is not a whole number and one unit, `s`, `m`, `h`, `d` or `w`: write one such as `90m` `` | none |
| `1.5h` | up to `1h` | the same, `` write one such as `1h` `` | none |

- Several parts are two or more of a number and a unit, in any order. Their sum is written in the largest unit that holds it whole, so `1h30m` is `90m` and `1d12h` is `36h`. A limit is written in the same way.
- A needless zero keeps its unit. A bare number with needless zeros loses them: `007` of a key that counted seconds gives `7s`.
- Each form that has one meaning is checked against the limits first. Out of range, the refusal says so with the limits, as in the tenth row, so a person is never told to write what is refused next. This holds for a bare number of a key that counted seconds, and for `0`, too.
- A bare number with no unit in range is refused as not a whole number and one unit.
- The example is `90m` where it is in range, else the greatest time where the caller gives one, else the least.
- `suggestion` is given only where the words give exactly one form for exactly what was written. A list of one unit in range counts as one.

Not taken: a guess for `1.5h`, `45 min` or `45M`. The example says enough, and `M` is a month to some.

### 5. weir's own readers

- `weir-kinds`: `quiet.rs` goes. One function in `fields.rs`, `duration(value, at, problems) -> Option<Duration>`, reads `quiet` (`kinds.rs:756`) and `older` (`guard.rs:155`). A string goes to `parse_duration` with no limits. An integer hands over its digits, and the reason ends `, in quotes`. Any other value keeps today's words, `must be a duration written as a string, such as "45m"`. The reason is the error's own words.
- `weir-policy`: `Span` goes. `Match::Older` and `Match::Soak::soak_time` hold a `std::time::Duration`, as `weir-engine`'s `Test::Older` does. `read_span` becomes `read_duration`, with the same treatment of an integer, and its reason is `is refused: <error>`, which reads after the key that `SettingsError` prints. An age and a soak are judged as before, and a due time past what a `Timestamp` holds is at no time, as before. `Span` is read by no other crate and no other repository.
- The pack's case `a-declaration-checked-whole` holds the new words for `quiet = "an hour"`.

Both take more than they took, but for the needless zero. No kind's hash and no lock changes, since each is of the bytes.

### 6. The change beside this one

`each-condition-is-written-under-match` is planned for the same bolt and edits the same lines of `weir-policy`. It leaves the reading of `older` and `soak_time` as it finds it. Whichever is built second starts from what the first left:

- The delta of `policy`, "A soak's form is read whole and refused naming the field", is copied again from the spec as it then stands. This change alters only two things in it: `a span` is `a length of time`, and a unit that is refused is `2x`, not `2w`.
- Where `Match::read` stands already, it calls `read_duration` for the two keys, and the tests here take the form under `match`.

## Who writes and who reads the form

Read at each repository's `origin/main` on 2026-12-24. "Limits" are today's, as each reader has them. The unit of that repository decides them.

| Repository | Reader today | Takes | Limits | Lines that change with it |
|---|---|---|---|---|
| weir | `weir-kinds` `quiet.rs:16`; `weir-policy` `policy.rs:324` | `s m h`; `m h d` | none | this change |
| sluice | `parse_duration`, `crates/sluice-core/src/policy.rs:1909` | `s m h`, several parts | `[peers]` above nought; the two intervals from `1m`; `expire_after` from `1s`; the others none | callers `policy.rs:997`, `:1003`, `:1446`; `crates/sluice/src/instance.rs:638`, `:873`, `:892`, `:1088`; `crates/sluice/src/lib.rs:367` with its words at `:517` and `:711`; tests `policy.rs:3464-3469`, `crates/sluice/src/profiles/worktrunk/mod.rs:700-704`; `site/src/content/docs/reference/commands.md:1191` and `:2318`, which show `1h30m` |
| timber | `SoakTime::parse`, `crates/timber-seams/src/policy.rs:108`; `AccessTime::parse`, `:670` | `m h d`; `m h` | soak above nought; access above nought, to `1h` | the two types, `crates/timber-seams/src/arbitrary.rs:299`; `crates/timber-verify/src/policy/mod.rs:1678`, `:2309`, `:2417`, `:2672`; the tests of both |
| flume | `read_span`, `crates/flume-seams/src/lib.rs:128` | `s m h`, and a bare number as seconds | `ends_expire` from `1s` | settings: `crates/flume/src/host/config.rs:2165`, `:2187`; kept values: `crates/flume-core/src/agent_acts.rs:371`, `end.rs:740`; commands: `crates/flume/src/commands/launch.rs:109`, `:117`, `commands/mod.rs:929`, `:1174`, `:1246`, `:1267`, `:1305`, `:1702`; the Nix module's pattern, `nix/modules/options.nix:64-66` and `:196` |
| headwater | `length`, `crates/headwater-core/src/config.rs:633` | `h d w` | above nought | `:447-460`, `:559` and the tests in the file; `site/src/content/docs/how-it-works.mdx:100`, which says the units |
| millpond | `lock_stale`, `crates/millpond/src/settings/mod.rs:141` | a TOML integer, seconds | above nought | `:141-149`; `settings/wrong/a-lock-stale-of-no-seconds.toml:1`. `:291` prints seconds as JSON under a field that names no unit |
| boom | `wait_time`, `crates/boom/src/cli.rs:1347`, for `boom wait --timeout` | `s m h` | none | `:1342` and `:1346-1369` |
| boomdrive | `Interval::parse`, `crates/boomdrive/src/config.rs:369` | `s m h` | above nought | `:362-384`, `:893-909`, `:1651-1670`, the tests at `:2332-2335`; `README.md:77` and `:1777` |

Not readers through this crate, but they hold the form:

- boomdrive-cloud: `soak_time`'s pattern `^[1-9][0-9]*[mhd]$` in timber's store schema, `stores/timber/schema/v4/shared.schema.json:43` and `v5/shared.schema.json:46`, and in the policy format, `formats/policy/schema/v3/policy.schema.json:148`, all under `workers/control-plane/`. A published version never changes, so `s`, `w` and `0s` need a new version of each. Its test `test/node/policy-format.test.ts:149` holds `2w` as refused.
- crew: `nix/modules/runner/options.nix:66` lets `poll_interval` and `fetch_interval` take `s`, `m` and `h`. `plugin/lib/hold.py:632` and `plugin/lib/plan.py:22766` take `--timeout` as milliseconds. The accepted rule does not bind crew.
- Every repository's `.config/sluice.toml` writes `timeout` as minutes, such as `"20m"`, which stays right. No `soak_time`, `cadence` or `lock_stale` stands in a settings file of ours outside tests, examples and docs, and no committed settings file writes a value in several parts.
- No action, page or test drive reads a length of time from a file.

## The order

1. This change merges into weir's `main`. That is all the publishing that a Rust tool needs, since each takes weir's crates by a revision. Nothing that runs changes.
2. The cloud, in production, before timber takes the two new units: a new version of timber's store schema whose `soak_time` takes `s` and `w`. Until then, a timber that read `soak_time = "1w"` would record what the store refuses. A timber that moves its reader first keeps to `m`, `h` and `d` for `soak_time` and says so in its refusal, for that time alone. The policy format needs its new version before a policy of a tier writes `1w`.
3. Each tool, in any order, moves its pin and drops its own reader in one commit, with its docs. Its own unit says what becomes of a value in the older form:
   - timber reads its policy at older revisions too, and signs over its bytes. A `soak_time` or an `access` that is right today is right in the new form, so no older revision stops.
   - flume keeps `keep_open` and `hibernate_after` in a place as written, and a bare number can stand there. Its unit reads those kept values.
   - millpond's `lock_stale` can stand in recorded settings. Where one does, a millpond of the new form refuses the settings until an owner saves them again.
4. A Nix module that checks the form widens its pattern only with the tool that it writes for, never before it: flume's own, and crew's for Boomdrive's two intervals.
5. boomdrive's set takes each tool's new version, and with it the revision and hash of weir in `nix/packages/millpond-git-crates.nix` and `nix/packages/headwater-git-crates.nix`.

To go back, a tool returns to its earlier pin. A file that writes `d` or `w` for a key that did not take it then has to change too.

## Risks / Trade-offs

- [A tool takes the reader for `soak_time` before the cloud's new schema] → step 2, which timber's unit has to name as what it waits for.
- [A host's own file, which no repository holds, writes `1h30m` or a needless zero] → the refusal gives the form to write. Each tool's unit reads the hosts' files before it moves.
- [A kind that writes `quiet = "1d"` reaches a tool with an older weir] → that tool refuses the kind, naming the field. A kind takes `d` or `w` once the tools that read it have moved.
- [A person writes the form of a refusal into TOML with no quotes] → the caller adds `, in quotes` where the file held a number, as weir's two readers do.

## What a builder checks again

- `crates/weir-kinds`: `quiet.rs`, `kinds.rs:14`, `:63`, `:190-194` and `:756-776`, `guard.rs:155-172`, and `lib.rs:121`.
- `crates/weir-policy/src/policy.rs`: the docs at `:206-218`, `Span` at `:314-352`, `holds` at `:419-426`, `read_match` at `:657-667` and `read_span` at `:709-720`. The export at `lib.rs:39`.
- `crates/weir-engine/src/guard.rs:73-75`, a doc that names three units.
- Each `moon.yml` that lists `/crates/weir-kinds/**/*` or `/crates/weir-policy/**/*` among its inputs: adapters, attach, capture, delivery, kinds, ledger, pack, policy, resident, schema, signals and weir at the reading.
- Whether `each-condition-is-written-under-match` has landed in the bolt (decision 6).
- That no kind, policy or pack case on `main` writes a needless zero.
- That jiff, 0.2.38 at the reading, still adds a `std::time::Duration` to a `Timestamp` and answers an error past its range.
- Before the cloud's step is skipped or taken: whether the newest version of timber's store schema still holds the pattern.
