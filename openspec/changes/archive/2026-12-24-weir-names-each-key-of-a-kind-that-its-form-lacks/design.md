# Design

## Context

See proposal.md for why. `weir-kinds` keeps the format's names in constants, one for each table (`KIND_FIELDS`, `STAGE_FIELDS`, `REGION_FIELDS` and the others), and `unnamed` in `fields.rs` copies every other key into the `sections` of the type that it reads. A tool that would refuse such a key must walk every `sections` of a kind, build each path again, and copy the format's names to suggest one. No tool does.

This design relies on these claims:

- `a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused@9a5dab7e209a`: weir returns each key that the format does not name, the tool that runs the kind refuses it in the kind's own table and in a stage's, but for `doc` and `note`, and passes over a section for another tool. The refusal names the closest key, and the new name of a renamed one.
- `the-kind-format-is-weirs-and-read-through-weir-kinds-alone@71994cf7abc8`: a reader returns a section that it does not know unread, and fails on none.
- `a-statechart-kind-is-read-by-read-kinds-and-checked-whole@c6ce0ea81412` and `a-guard-holds-the-keys-of-its-form-alone@45f0d60dc053`: what a statechart's tables return.
- `flume-defines-no-field-of-the-kind-format@6b922a0063c7`: Flume holds no list of the format's names, so the suggestion is weir's to give.
- `a-kinds-agents-tables-are-returned-as-written@60ed0b2870d6` and `weir-resolves-no-kind-name-and-checks-no-agent-setting@87440f32ff7a`: an agent's settings are its reader's.
- `a-rule-over-every-input-is-one-property-test@e907c4f925b9`, `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d` and `logic-is-tested-as-units-and-few-tests-run-the-binary@719ad2373a73`: the form of the tests.
- `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`: one rule of closeness, which `weir-policy` holds.

It departs from none of them.

## Goals / Non-Goals

**Goals:**

- One list for each kind, so that a tool that refuses the launch of one kind reads that kind's list and no other's.
- Everything that a refusal needs, in the entry: the table, the key, and what to write in its place.

**Non-Goals:**

- A refusal by weir of a key that the format does not name.
- `weir check`. It runs no kind, and it prints what it printed. That it passes a misspelled key without a word is a question for the planner, and no part of this change.
- The keys inside an `elaboration` section. `read_elaboration` returns them in `Elaboration.sections`, as today.
- A lock's keys, and a declaration's or a package's top-level keys. They stay in their `sections`, and are no part of a kind.

## Decisions

### The list is worked out from the kind that was read

A new file, `unknown.rs`, holds `UnknownKey` and gives `Kind`, `StatechartKind`, `KindSettings` and `PackageKind` a method each, `unknown_keys(&self) -> Vec<UnknownKey>`. It walks the `sections` that these types and the engine's hold already. The path comes from the kind's name, a stage's place in its list, and the names of regions and states, spelled by `fields::field`, as a refusal's is.

```rust
pub struct UnknownKey {
    pub table: String,
    pub key: String,
    pub is_table: bool,
    pub suggestion: Option<&'static str>,
}
```

Its `Display` is the field's path, `kinds.bump.stages[1].polcy`. The words of a refusal are the tool's.

- Not taken: a field on `Declaration` or on each kind, filled during the read. Every place that builds a `Kind` by hand would change, and the list would say again what `sections` says.
- Not taken: one list for a declaration. A misspelled key in one kind would then stop the launch of another, unless each tool sorted the list by path.

### `doc` and `note` are on the list

The accepted rule has weir return each key and the tool let these two stand. So weir does not decide which keys a tool forgives. They carry no suggestion: on an effect, `doc` is one edit from `do`.

### A table for another tool is on the list, marked

`is_table` lets a tool pass over a section such as `[kinds.x.elaboration]`. The accepted rule also counts a table whose name is misspelled as a breach. The entry holds what is needed to tell the two apart: a table with a suggestion is a misspelling, and a table with none is another tool's. An array of tables is no table here, since `[[kinds.x.stagse]]` is a list that the format would have read. `elaboration` is among the names suggested for a kind's own table, because weir's `read_elaboration` reads it.

What Flume does with the mark is Flume's to design. One case needs its care: a statechart kind's own `agents` table is a key that the format does not name, so it is on the list, as a table with no suggestion, and it is not another tool's.

### The suggestion is by edits, with weir-policy's `closest`

`closest` in `crates/weir-policy/src/people.rs` names the closest word in a refusal of a policy or a people list. It counts an added, dropped or changed letter and a swap of two neighbours as one edit each, by `strsim::osa_distance`. The limit is one edit for each three letters of the key, and at least one, and the first of two as close is given. It becomes public, and `weir-kinds` calls it. `weir-kinds` already builds `weir-policy` through `weir-capture`, so no crate joins its build, and `strsim` stays a dependency of `weir-policy` alone.

Each table takes its own constant's names. A kind's own table adds `elaboration`. Settings take the names of a kind's own table in both formats, since `agents` beside a misspelled `stages` or `regions` reads as settings, and the list is then the one place that says so.

`fix` and `max_fixes` are the two keys of a kind's table that took a new name, `landing_fix` and `max_landing_fixes`, and neither is close by edits. A small table of the two gives them, on settings too, whose table is a kind's own. It reads no old form.

- Not taken: a second `closest` in `weir-kinds`, or a crate for the one function.
- Not taken: every known name in the entry, for the tool to choose. Each tool would then hold a rule of closeness of its own.

### Where the new rule meets the statechart rules

| Table | Line at 3577fc4c | What it returns today | With this change |
|---|---|---|---|
| a simple kind's own | `kinds.rs:483` | `Kind.sections` | also listed |
| a stage's | `kinds.rs:818` | `Stage.sections` | also listed |
| settings' | `kinds.rs:371` | `KindSettings.sections` | also listed |
| a statechart kind's own | `statechart.rs:313` | `StatechartKind.sections` | also listed |
| a region's | `statechart.rs:485` | `Region.sections` | also listed |
| a state's | `statechart.rs:535` | `State.sections` | also listed |
| a transition's | `statechart.rs:752` | `Transition.sections` | also listed |
| an effect's | `statechart.rs:800` | `Effect.sections` | also listed |
| a decision's | `statechart.rs:828` | `Decision.sections` | also listed |
| a state's `params` | `statechart.rs:545` | the state's `params`, as written | the same, and not listed |
| a rule in `params.agents` | `statechart.rs:905` | refused for any key but `rule` and `pattern` | the same |
| a guard | `guard.rs`, `form` | refused for any key beside its form's, `doc` and `note` too | the same |

`a-statechart-kind-is-read-by-read-kinds-and-checked-whole` says that a key of a statechart's tables returns unread, `doc` and `note` among them. That holds: the list adds a path and refuses nothing. `a-guard-holds-the-keys-of-its-form-alone` refuses `doc` and `note` in a guard. The new rule frees them in a kind's own table and in a stage's, and a guard is neither.

The accepted rule names a refusal in the kind's own table and in a stage's. A state is a statechart's stage. For a region, a decision, an effect and a transition the rule's words name no table, but it says that a tool never passes over a key in silence. weir lists them all, and Flume's plan says which it refuses.

A misspelled key of `params`, such as `polcy`, is on no list, because a template's parameters are their reader's. Only the tool that binds the templates knows all their names.

### No case is added to the pack

A kinds case says what a text reads into, or what is refused. This change alters neither, so each case answers as it did. The rules lie in the crate's own tests.

## Who writes and who reads the kind format today

Read at each repository's `origin/main` on 24 December 2026.

| Repository | Writes | Reads |
|---|---|---|
| weir `3577fc4c` | the pack's cases and fixtures | `crates/weir/src/main.rs:281` (`weir check`), `crates/weir-pack/src/tick.rs:171` |
| flume `bd768dfb` | its own 17 kinds under `crates/flume/src/profiles/kinds/weir/own/`, the templates `crates/flume-core/src/stage@1.toml` and `command@1.toml` | `crates/flume/src/profiles/kinds/weir/mod.rs:820` (its own), `:998` (a declaration), `:1097` (a package), `:1128` and `:1172` (each format), `crates/flume-fakes/src/kinds.rs:633` and `:650` |
| headwater `53b67217` | `plugins/boomdrive/kinds/bump@1/kind.toml` | `plugins/boomdrive/tests/kind.rs:36`, a test |
| rollway `b12e0f7d` | `plugins/boomdrive/kinds/plan@1/kind.toml`, `plan@2/kind.toml` | `plugins/boomdrive/tests/kind.rs:67` and `:180`, a test |
| crew `2268edff` | `plugin/flume/kinds.toml`, `plugin/flume/kinds/bolt@1/kind.toml` | `tests/py/test_role_kinds.py:21-24`, a copy of the format's names |
| boomdrive `ae5227a3` | `.config/flume.toml`, `examples/claim-to-main.sh:480`, the kind in `crates/boomdrive/tests/family.rs:814` | none |
| blueprints `cddd70e`, strategy `cb45969`, boomdrive-web `4ed5fbe` | `.config/flume.toml` | none |
| boomdrive-cloud `fb52d63d` | two example kinds under `design/research/2026-12-15-policies-presets-and-plugins/spike/fixtures/plugins/` | none |

sluice, millpond and boomdrive build `weir-kinds` with weir's other crates and call no reader of kinds. No action, page or Nix module reads a kind. Flume's Nix module writes a host's settings, whose `[kinds.<kind>]` table is Flume's own and is read without weir.

## What the reader returns for each kind of ours

weir's reader at `3577fc4c` read 35 files: every kind file above, crew's bolt as this computer holds it, and the two plugin packages that it has installed. It also read 16 examples from the documents of flume and headwater and from boomdrive's script. Files were only read. Three of the examples are excerpts of a kind, which the reader refuses for what they leave out, so their keys were read by eye, as was the kind in boomdrive's `family.rs`. The kinds inside flume's Rust tests were not read: Flume's change meets them in its own test run.

- **No kind that reads holds a key that the format does not name.** No kind, stage, region, state, decision, effect or transition gave one.
- **Settings:** `undeclared = "passes as written"` under `[kinds.change]` in flume's `nix/tests/files/every-key.toml:29`, which `nix/tests/every-key.nix:145` writes. It is a host's settings file and no kind. Flume's own change says whether that key stays.
- **`params`:** the unnamed keys are `prompt` and `command` alone, both of which Flume reads.
- **Refused already**, by the reader at `3577fc4c`, for keys that the format reads no more:

| File | Keys |
|---|---|
| blueprints `.config/flume.toml:21` | `conversation` |
| strategy `.config/flume.toml:20` | `conversation` |
| boomdrive `.config/flume.toml:20-21` | `conversation`, `wait` |
| boomdrive-web `.config/flume.toml:25-26` | `conversation`, `wait` |
| boomdrive-cloud `design/research/…/boomdrive-alpha@0.1.0/flume/kinds/research@1/kind.toml` | `conversation` |
| boomdrive-cloud `design/research/…/acme-accessibility@1.2.0/flume/kinds/review@1/kind.toml` | `stages` is missing |

A refused kind gives no list, so these six were also read at the weir that Flume pins, `d9d6029e`. The four settings files and `research@1` read there and gave no unnamed key either. `review@1` is refused there too, and holds `title` and `version` alone; `title` is no name of a simple kind's table, so a kind made of it takes regions or drops the key.

So nothing is to be mended for an unnamed key. The four settings files are to be mended for the retired keys, before or as a Flume with a newer weir reaches a computer.

## Migration Plan

No record and no cloud store changes. The order is:

1. This change lands on weir's `main`. It adds to `weir-kinds`, and one public function to `weir-policy`, so no reader stops.
2. Flume moves its weir revision, `Cargo.toml:119-144`, `Cargo.lock` and `nix/packages/git-crates.nix:37-93`. Any weir after `d9d6029e` also brings the stage's `policy`, so `mod.rs:116`, `:1471` and `:1472`, which read `End`, change first or in the same move.
3. Flume refuses the keys, in `flume-refuses-a-key-that-a-kind-does-not-have`. With it change `mod.rs:5-6` and `:1125-1127`, which say that such keys are ignored, the test `fix_and_max_fixes_are_sections_naming_no_landing_fix` at `mod.rs:2660`, and the list of refusals in `site/src/content/docs/guides/kinds.mdx:1004-1021`. The test `an_elaboration_section_is_ignored`, `crates/flume/tests/profiles/kinds_weir.rs:840`, stays.
4. The four settings files take `policy = "manual"` with the release of that Flume. A stage that is a talk with no deliverable reads in no form under both weirs: the older one needs `conversation`, and the newer one refuses it. So each file lands when the computers that launch from it take the new Flume, and not before.
5. crew's `tests/py/test_role_kinds.py:21-24` holds a copy of the names, with `conversation` and `wait` in it. It drops them when crew's kinds are read by the new Flume.
6. headwater (`Cargo.toml:55`) and rollway (`Cargo.toml:67`, `nix/packages/git-crates.nix:74`) move their weir when they next do. Their tests may then assert that their package gives no unknown key.

A place that already runs keeps the kind that its launch fixed. Going back is Flume's step alone: an older Flume does not call the new method.

## Facts that a builder checks again

- The line numbers in the tables above, at the head that the build starts from. Other changes of the bolt may move them, one that reads a length of time among them.
- That `unnamed` is called at those nine places of a kind and at no new one, and that no new table of the format has come.
- Each constant of names, a new `input` or `starts_unready` among them. The list takes a constant as it stands, so a new name needs no work here.
- That `strsim` in `Cargo.lock` is still one version.
- Whether `fix` and `max_fixes` are still the only renamed keys of a kind's table.
- That each file in the two tables of our kinds still reads as said, before Flume refuses.

## Risks / Trade-offs

- [A suggestion can be wrong, since a short key is one edit from several names] → It is only a suggestion. The refusal names the key and its table first.
- [Another tool's table with a name one edit from the format's is marked as a misspelling] → None of ours is. A tool that adds one takes a name further away.
- [A new table of the format is read and its keys are left out of the list] → The property test adds a key to each table in turn, and its list of tables stands beside the constants of names.
