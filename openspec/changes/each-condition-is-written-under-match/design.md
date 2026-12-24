# Design

## Context

See proposal.md for the motivation. `weir-policy` reads each `[[rules]]` today through a private function, `read_match` (`crates/weir-policy/src/policy.rs:627`), which knows one form and answers most mistakes with one long sentence, `NOT_A_MATCH` (`:481`). No tool can call it for a condition that stands anywhere but in a rule.

Claims this design relies on:

- `every-condition-is-a-match-in-one-form@ec5a9547e673`: the form, its examples and its one reader.
- `a-rule-reads-facts-and-age-alone-and-its-drive-owners-set-its-outcome@dcd47d568345`: an inbox's gates read no age and no soak.
- `a-soak-names-an-installation-and-a-duration-in-timber-and-weir@85322d0d72b6`: a soak's two keys.
- `a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused@9a5dab7e209a`: a refusal names the closest key, and the new name of a renamed one.
- `until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@4c1fc17f2245`: no reader keeps the old form.
- `weir-policy-alone-reads-the-facts-the-people-list-and-the-policy@e5a0cc977a3d`, `a-fact-is-a-name-with-values-of-one-of-three-sorts@93b10da81c9e` and `a-policys-value-for-a-title-or-a-source-is-read-as-text@9c46808f0f91`.
- `weirs-code-names-no-tool-of-the-family-and-no-source@3e9d1926a474`: no doc or message of the crate names a tool.

`weir-policy-holds-the-facts-and-the-policy-and-a-rules-move-is-formed-at-the-tip-its-write-lands-on@935128638ce3` spells a refusal's path as `rules[1].when.all[0].fact`. That example is in the old form, and the later decision on `match` sets the new one. Its rule, a path counted from 0, stands.

## Goals / Non-Goals

**Goals:**
- One public function that any tool calls for a condition at any path.
- A refusal that a person can act on without the reference page.

**Non-Goals:**
- An inbox's `[[gates]]`: no key, type or reading of it.
- A gate or a wake of a standing agent. Flume reads those later, through this function.
- The length of time. The change `weir-reads-a-length-of-time-for-every-tool` replaces `Span` and its refusals.
- The guard of a statechart kind, whose key stays `when`, and a requirement of a timber channel.
- The other keys of a rule. `person` and `drop` stay.

## Decisions

### 1. One function, which its caller tells what the condition may read

```rust
pub enum Reads { Facts, FactsAgeAndSoaks }

impl Match {
    pub fn read(value: &toml::Value, at: &str, reads: Reads) -> Result<Match, SettingsError>;
}
```

`at` is the path of the condition in its file, such as `rules[0].match` or `roles."shop/ops".gates[0].match`, and each refusal starts with it. `Policy::read` calls it for each rule with `FactsAgeAndSoaks`. The gates of an inbox, and the gates and wakes of a standing agent, call it with `Facts`. That is all the room that they need here: their tables, names and policies are their own readers'.

The function takes a `toml::Value`, since each caller has parsed its file already and a TOML date must be told from a text. `toml` 1.x becomes part of the crate's public interface. Every tool of ours that reads a condition locks a 1.x, which cargo unifies.

Not taken: a function for each kind of condition, which lets the forms part. Not taken: a reader of TOML text, which would parse a file twice and could not give the path.

`Match::holds` keeps its signature. A caller that reads facts alone hands `Soaks::new()` and its own time.

### 2. The type `Match` stays, and a table of several keys is `Match::All`

`Match` and `Test` keep their variants. `level = "patch"` is `Test::Is`, a list is `Test::In`, and a table is `Test::Contains` or `Test::Exists`. A table of one key reads as that key's match alone. A table of several reads as `Match::All` of each, in the order of the keys' names, with a soak at `installation`'s place. So `holds`, `names_a_read_fact` and the wait of a soak need no change, and a later reader of gates can see whether a condition names its sources at the top.

`Match::read` walks each table's keys sorted by name, whatever order the parser keeps, so every tool gives the same first refusal. It looks for `fact` first, so the old form is always answered as the old form.

`Rule::when` becomes `Rule::condition`. No tool of ours reads that field.

### 3. The words of the form name no fact

One list in `fact.rs` holds the words that no fact is named by: `all`, `any`, `not`, `older`, `soak_time`, `contains`, `exists`, `fact`, `is` and `in`. The first seven are the form's own. The last three are those of the old form: without them `{ fact = "level", is = "patch" }` would read as two facts and hold for nothing, with no word said.

`Match::read` refuses each where a fact's name is due, and `Facts::stated` refuses an offer that states one, since no condition could test it. `installation` is not on the list: the claim makes it a fact where no `soak_time` stands beside it. `Facts::from_fields` reads a recorded fact of any such name as before, so no recorded capture becomes unreadable. No adapter of ours states one.

### 4. What a refusal looks like

A refusal is a `SettingsError`, as today: `field`, the path of the wrong key, and `reason`. Printed, it reads as one line. The caller adds the file's name.

| Written | Refusal |
|---|---|
| `when = { … }` in a rule | `` `rules[0].when` is not a key of a rule: write the condition under `match`, such as `match = { level = "patch" }` `` |
| no `match` | `` `rules[0].match` is missing: write the rule's condition, such as `match = { level = "patch" }` `` |
| `mach = { … }` | `` `rules[0].mach` is not a key here: write `match` `` |
| `{ fact = "level", in = ["patch"] }` | `` `rules[0].match.fact` is not a word of a condition: the fact is the key and its test is the value. Write `level = ["patch"]` `` |
| `{ is = "patch" }` | `` `rules[0].match.is` is not a word of a condition: write the fact as the key and its value beside it, such as `level = "patch"` `` |
| `{ contains = "stand-up" }` | `` `rules[0].match.contains` tests a fact and names none: write it in the fact's value, such as `title = { contains = "stand-up" }` `` |
| `{ level = { in = ["patch"] } }` | `` `rules[0].match.level.in` is not a test: write `level = ["patch"]` `` |
| `{ title = { contain = "x" } }` | `` `rules[0].match.title.contain` is not a test: write `contains` `` |
| `{ level = { above = 3 } }` | `` `rules[0].match.level.above` is not a test: write a value, a list of values, `{ contains = "…" }` or `{ exists = true }` `` |
| `{ "speaker.rol" = "x" }` | `` `rules[0].match."speaker.rol"` is not a fact's name: write `"speaker.role"` `` |
| `{ speaker.role = "x" }` | `` `rules[0].match.speaker.role` is a fact whose name holds a dot: quote the name, as `"speaker.role" = "x"` `` |
| `{ soak_time = "1d" }` | `` `rules[0].match.soak_time` names no installation: write `installation = "production"` beside it `` |
| `{ installation = ["a", "b"], soak_time = "1d" }` | `` `rules[0].match.installation` is not one installation's name: write one soak for each under `all` `` |
| `{ older = "1d" }` in a gate | `` `gates[0].match.older` tests an age, which only an inbox's rule reads: take it out `` |
| `{ due = 2026-11-14 }` | `` `rules[0].match.due` is a TOML date: write it in quotes, `"2026-11-14"` `` |
| `{}` | `` `rules[0].match` is empty: name a fact, or write `{ all = [] }` to match everything `` |

- The refusal of the old form gives the reader's own fact and values, where the table holds `fact`, a text that is a fact's name, and exactly one of the four tests in its right shape. Otherwise it gives the example `level = "patch"`. It never reads the old form as a condition.
- A test table of both `contains` and `exists`, or of neither, is refused at the fact.
- Close means at most one edit for each three letters of the word written, and at least one, by `strsim::osa_distance`. The words compared are those of the place: a rule's keys, the two tests, or the facts whose names are fixed. `unnamed` in `people.rs` takes the same help, so a person's or an org's misspelled key names the right one too. `strsim` is MIT, is in `Cargo.lock` already and has no dependency. Not taken: an edit distance of our own.
- A path quotes each key that TOML would quote. `path` in `people.rs` does it, for every field.

A stated fact's name is a source's to choose, so `levle = "patch"` is a condition on a fact named `levle`, and nothing here can call it wrong.

### 5. An empty table is refused

`match = {}` would hold for everything, and a gate that a person left empty would let everything through. The catch-all stays `{ all = [] }`, which is written on purpose. An empty `any`, and an empty list of values, hold for nothing, as today.

## Who writes and who reads the form

Read at each repository's `origin/main` on 2026-12-24. weir's revision there is `3577fc4c`.

| Repository | What | Reads or writes | Lines that change with it |
|---|---|---|---|
| weir | `crates/weir-policy` | reads | this change |
| millpond | the settings of an inbox, through `Policy::read` at `crates/millpond/src/settings/mod.rs:207`, pin at `Cargo.toml:22` | reads, and its tests write | `crates/millpond/src/items.rs:254`, `notes.rs:696`, `offers.rs:451`, `take.rs:256-259`, `store/fixture.rs:39`, `settings/mod.rs:424`, `settings/wrong/a-refused-policy.toml:3`, `settings/wrong/settings-that-read.toml:13`, `crates/millpond/tests/end_to_end/common.rs:433`, `flow.rs:171`, `offers.rs:474` |
| headwater | the plugin's default rules, which a drive copies into its settings, pin at `Cargo.toml:56` | writes, and a test reads them through `Policy::read` | `plugins/boomdrive/rules.toml:12`, `:33`, `:53`, `:67` and `:82`, each with its table; `plugins/boomdrive/tests/rules.rs:83`; `site/src/content/docs/how-it-fits.mdx:177-181` and `:187-190` |
| boomdrive | the set's pins of weir for the two tools | neither | `nix/packages/millpond-git-crates.nix` and `headwater-git-crates.nix`, the `rev` and `hash` of `weir`, with the tools' own versions |
| boomdrive-cloud | an example of millpond's settings, kept as text that the cloud does not read | writes | `packages/store-tables/src/millpond-examples.ts:94` |
| flume | nothing today; `weir-policy` is in its lock through another crate | will read gates and wakes | none now |
| blueprints | the older statement of weir | shows it | `design/weir/requirements.md:1579`, `:1584`, `:1592` and `:1597-1604`. Boom wins over it |

rollway, timber and sluice lock `weir-policy` through another crate and read no condition. No action, test drive, crew module or other plugin holds one. boomdrive-cloud's test drive `busy.json` records settings with no rule. The dated pages under `design/research/` stay as they were written.

## Risks / Trade-offs

- [A drive's recorded settings hold a rule in the old form] → millpond refuses the policy with the new words, runs no rule and leaves every signal unmoved, so none is lost. An owner saves the settings again. The planner's words say that no store held any on 2026-12-24, and millpond's change checks it again.
- [A person copies headwater's new rules into a drive whose millpond is older] → the old millpond refuses the policy. So one set carries both tools, millpond first.
- [An adapter outside our tools states a fact such as `any`] → its offer is refused, naming the fact. No outside account runs one today.
- [The change of the length of time edits the same lines] → see the next part.

## Migration Plan

1. This change lands in weir. Nothing that runs changes, since each tool pins weir by its revision.
2. millpond moves its pin and rewrites its own rules in one commit (`millponds-settings-take-match-and-a-unit-for-each-time`). A drive whose settings hold a rule saves them in the new form as that millpond reaches its host.
3. headwater moves its pin and rewrites `rules.toml`, its test and its page in one commit (`headwaters-rules-take-match-and-a-unit-for-each-time`).
4. boomdrive's set takes both versions together. boomdrive-cloud's example changes at any time, since the cloud does not read it.
5. Flume takes the function when it builds a standing agent's gates.

No record of a store changes its schema: the settings are one text inside an event. So nothing waits on the cloud. To go back, a tool returns to its earlier pin, and its rules return with the same commit.

`weir-reads-a-length-of-time-for-every-tool` lands in the same bolt. This change calls `read_span` at one place for `older` and one for `soak_time`, and leaves `Span` as it is. Whichever lands second takes the other's: the second one's delta of "A soak's form is read whole and refused naming the field" starts from the spec as the first left it. No scenario or test here uses `w` as a unit that is refused, since that change makes it one that reads.

## What a builder checks again

- `crates/weir-policy/src/policy.rs`: `Rule::when` at `:33`, the docs' examples at `:78-93` and `:240-267`, `Match` at `:201-300`, `RULE_FIELDS` and `NOT_A_MATCH` at `:470-483`, `read_match` at `:627` and `read_span` at `:710`.
- `Rule::when` is read in `reading.rs:96`, `:165` and `:174`, and by no other crate and no other repository.
- `path`, `unnamed` and `SettingsError` in `people.rs`, whose doc at `:63` shows an old path.
- Whether the change of the length of time has landed in the bolt, and what it left of `Span` and `read_span`.
- That `toml` is still 1.x in weir, millpond, headwater and flume (1.1.8, 1.2.1, 1.2.1 and 1.1.8 at the reading), and that `strsim` 0.11 is still in `Cargo.lock`.
- That no adapter states a fact under one of the ten words. The facts found were headwater's `label`, `tier`, `pin`, `version`, `level`, `date`, `advisories` and `lookup`, and millpond's `new_intent`, `identity` and `offered_to`.
