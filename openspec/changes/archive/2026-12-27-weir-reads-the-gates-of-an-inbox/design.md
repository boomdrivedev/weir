# Design

## Context

See proposal.md for the motivation. `crates/weir-policy` holds all that a gate needs but the gate:

- `Match::read(value, at, reads)` in `src/policy.rs` reads one condition at any path. With `Reads::Facts` it refuses `older` and `soak_time`, and reads `installation` as a fact. Its tests call it at `gates[0].match` already.
- `Policy::read` in `src/policy.rs` reads `[[rules]]` from the settings' text, by `document`, `tables`, `unnamed`, `text`, `required_text` and `path` of `src/people.rs`. `read_rule` refuses `when`, and a missing `match`, with its own words.
- `Policy::for_signal` in `src/reading.rs` gathers a signal's facts in three lines: the stated ones with the offer's own `source`, `title` and `event_at`, the read ones, and those joined from both by the people list.

Claims that this design relies on:

- `a-batch-that-passes-its-gates-is-one-event-and-curation-hands-it-over-in-one-file@fcead2aaae5b` (proposed), point 1: the keys, the order, `manual` where none holds, and the refusal of an `auto` gate that names no source.
- `a-member-accepts-changes-or-declines-curations-batch-on-the-rail@af47bdb9be36`, point 1: how an `auto` gate names its sources, "as its whole match or as one part of its top `all`".
- `every-tools-policy-spells-a-gate-with-require-policy-and-approvers@e471d67704b1`, point 6, and the term `promotion-policy@e43e89e33111`: the words `policy`, `auto` and `manual`.
- `every-condition-is-a-match-in-one-form@ec5a9547e673`: the condition under `match`, and its one reader.
- `weir-policy-alone-reads-the-facts-the-people-list-and-the-policy@e5a0cc977a3d`: the reader is in `weir-policy`, and a tool hands it the settings' text.
- `a-rule-reads-facts-and-age-alone-and-its-drive-owners-set-its-outcome@dcd47d568345`: a gate reads no age and no soak, and the same input gives the same answer.
- `a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused@9a5dab7e209a`: an unknown key is refused, with the closest key.
- `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d` and `a-rule-over-every-input-is-one-property-test`: the form of the tests.
- `weirs-code-names-no-tool-of-the-family-and-no-source@3e9d1926a474` and `a-code-comment-says-its-point-or-names-a-claim`: the words of docs and messages.

## Goals / Non-Goals

**Goals:**

- One call that reads the gates, and one that gives a signal's answer, so that no tool holds a part of the rule.
- An `auto` gate that lets a source through unnamed cannot be made from settings.

**Non-Goals:**

- `approvers`, and a rule's own `policy`: pieces of work of their own (proposal.md).
- A JSON form of the answer. A tool prints the gate's name and the policy's word in its own answer.
- A command of `weir`, a build for WebAssembly, or a change to what `take` reads.

## Decisions

### 1. The gates are a type of their own, in a module of their own

`src/gates.rs` holds the reader and the reading, exported from `src/lib.rs`:

```rust
/// An inbox's gates, in order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Gates { gates: Vec<Gate> }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gate {
    pub name: String,
    pub condition: Match,
    pub policy: PromotionPolicy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PromotionPolicy { Auto, Manual }   // as_str(): "auto", "manual"; Display writes as_str()

/// What the gates answer for one signal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gated<'a> { gate: Option<&'a Gate> }

impl Gates {
    pub fn read(settings: &str) -> Result<Gates, SettingsError>;
    pub fn gates(&self) -> &[Gate];
    pub fn for_signal(&self, capture: &Stated, read: &Facts, people: &People) -> Gated<'_>;
}

impl<'a> Gated<'a> {
    pub fn gate(&self) -> Option<&'a Gate>;
    pub fn policy(&self) -> PromotionPolicy;   // the gate's, and Manual where there is none
}
```

`Gates::read` stands beside `Policy::read` and `People::read`: each takes the settings' text and reads its own tables. So `take`, which is handed a `Policy`, does not change, and a tool that reads no gates sees none.

`Gated` keeps its field private, so "no gate means `manual`" is weir's answer and no caller's. Not taken: `Option<&Gate>` alone, with which each tool would write that rule again.

The fields of `Gates` are private too, so `Gates::read` alone makes gates that a signal is read by, and each has passed the check of decision 3.

### 2. The reading is the rules' own gathering of facts, with no time

The three lines of `Policy::for_signal` that gather a signal's facts become one crate-private method in `src/reading.rs`, `Stated::with_read(&self, read: &Facts, people: &People) -> Facts`, which both call. So a rule and a gate see the same facts of a signal.

`Gates::for_signal` gives the first gate whose `condition.holds(&facts, &Soaks::new(), Timestamp::UNIX_EPOCH)` is `Holds::Now`. A condition read with `Reads::Facts` holds no age and no soak, so it reads neither the soaks nor the time, and holds now or never. A comment there says so. The caller hands in no time, since none is read.

### 3. An `auto` gate names its sources at the top of its condition

One function decides it over the condition that was read:

```rust
/// Whether `condition` names each source that it can hold for.
fn names_its_sources(condition: &Match) -> bool {
    match condition {
        Match::All(parts) => parts.iter().any(is_sources),
        one => is_sources(one),
    }
}
```

`is_sources` holds for `Match::Fact` of the name `source` whose test is `Test::Is` of a text that is not empty, or `Test::In` of a list that is not empty and holds only such texts. `Match::read` reads a table of several keys as `Match::All` of each, and a table of the one key `all` as that list, so both spellings of "the top `all`" are one case here.

Two conditions that cannot let an unnamed source through are refused all the same, as the accepted claim draws the line: an `any` whose every branch names a source, which a list of sources says more plainly, and a `source` under an `all` that stands beside other keys. A person who reads the settings then finds each `auto` gate's sources in one place.

### 4. What is checked, in what order, and the words

`read_gate(table, at)` checks in this order, as `read_rule` does: `when`, a key that no gate has, `name`, `match`, `policy`, and then an `auto` gate's sources. `Gates::read` then checks the name against the gates before it. A gate's name is spelled as a rule's, by `is_rule_name`. A gate and a rule may share a name, since they are named apart wherever they are recorded.

The refusal of `when` and the read of a required `match` come out of `read_rule` as two crate-private functions in `src/policy.rs`, which take the word `rule` or `gate`, the example to write, and for the second the `Reads`. A rule's refusals keep their words to the letter. The two examples are `match = { level = "patch" }` for a rule and `match = { source = "meeting" }` for a gate.

| Written | Refusal |
|---|---|
| `[gates]` | `` `gates` is not an array of tables `` |
| `when = { … }` | `` `gates[0].when` is not a key of a gate: write the condition under `match`, such as `match = { source = "meeting" }` `` |
| `polcy = "auto"` | `` `gates[0].polcy` is not a key here: write `policy` `` |
| `approvers = ["@release"]` | `` `gates[0].approvers` is not a key here `` |
| no `name` | `` `gates[0].name` is missing `` |
| `name = "My words"` | `` `gates[0].name` is `My words`, not lowercase letters, digits and `-` `` |
| a second `my-own-words` | `` `gates[1].name` is `my-own-words`, which `gates[0]` is named too `` |
| no `match` | `` `gates[0].match` is missing: write the gate's condition, such as `match = { source = "meeting" }` `` |
| `match = { source = "palette", older = "1d" }` | `` `gates[0].match.older` tests an age, which only an inbox's rule reads: take it out `` |
| no `policy` | `` `gates[0].policy` is missing: write `auto` or `manual` `` |
| `policy = "automatic"` | `` `gates[0].policy` is `automatic`, not `auto` or `manual` `` |
| `policy = true` | `` `gates[0].policy` is not a text `` |
| `auto` with no source | `` `gates[0].match` does not name its sources, and an `auto` gate lets news pass with no question: write each source in `match` itself, such as `source = "meeting"` or `source = ["meeting", "release"]`, or write `policy = "manual"` `` |

A gate with no `policy` is refused, and not read as `manual`. A person who leaves it out has not said which, and a silent default would hide a gate that was meant to be `auto`.

### 5. The tests

- One table holds each refusal: `crates/weir-policy/tests/gates-refused.toml`, a list of `[[case]]`, each with `name`, `settings` as a literal text and `refusal`, the whole line as it prints. One test reads it. The expected words stand in that file and not in the test's code (`wrong-input-is-one-table-of-cases-for-each-input`). It is TOML, which taplo formats already.
- Which conditions name their sources is a table of conditions in the test, each read or refused at `gates[0].match`, with no words, since the words are one kind of refusal.
- One property test holds "No source passes unnamed" over generated conditions. The generator nests facts, `all`, `any` and `not`, and takes `source` among its facts, with values from a few sources. The signal's source is one that no condition can name. Each gate that is read as `auto` gives `manual`, with no gate, for that signal.

## Risks / Trade-offs

- [A drive's settings hold `approvers` in a gate before weir reads them] → the settings are refused, naming the key. The gate would else take an answer from any member.
- [A tool reads its settings' rules and never calls `Gates::read`] → a wrong gate goes unseen in that tool. The tool that owns the settings file refuses a table that it does not know, so it takes `[[gates]]` only as it starts to call `Gates::read`.
- [A source is misspelled in an `auto` gate] → the gate fits nothing, and the news waits for a yes. A source's name is its adapter's to choose, so weir cannot call it wrong.

## Migration Plan

Nothing that runs changes as this lands. A tool moves its pin of weir and calls `Gates::read` with the text that it hands `Policy::read`, and `Gates::for_signal` with what it hands `Policy::for_signal`, less the time. To go back, it returns to its earlier pin.
