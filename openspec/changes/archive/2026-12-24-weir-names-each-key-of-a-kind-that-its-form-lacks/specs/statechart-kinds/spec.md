# Spec Delta

## ADDED Requirements

### Requirement: A statechart kind gives the unknown keys of each of its tables
A statechart kind that reads SHALL give its unknown keys as a simple
kind does: one for each key that the format does not name on its own
table, a region, a state, a decision, an effect and a transition, at any
depth. The kind's own table SHALL come first, then its regions and their
states in name order: a state's own table, its decision, its `entry`,
its `exit`, its own regions, and each transition before its effects.

#### Scenario: An unknown key in each table
- **WHEN** a statechart kind `ship` holds one unknown key on its own table, on its region `main`, on that region's state `build`, on the state's decision, on its first `entry` and `exit` effect, on a state of its nested region `checks`, on its first transition and on that transition's first effect
- **THEN** its unknown keys are those nine in that order, their tables ending in `kinds.ship`, `regions.main`, `states.build`, `decision`, `entry[0]`, `exit[0]`, `regions.checks.states.lint`, `transitions[0]` and `transitions[0].effects[0]`

#### Scenario: A misspelled key of a transition
- **WHEN** a transition holds `efects = []`, and a state holds `transitons = []`
- **THEN** they suggest `effects` and `transitions`

#### Scenario: Words for a person
- **WHEN** an effect holds `note = "softly"` and `doc = "Dims the light."`
- **THEN** both are unknown keys of that effect, neither with a suggestion

### Requirement: An unnamed key of a state's params is no unknown key
A key of a state's `params` that the format does not name SHALL be
returned as written in the state's `params`, and SHALL be no unknown
key, since a template's parameters are its reader's. So SHALL a key of an
effect's `args` and of an entry of `agents`.

#### Scenario: A template's own parameters
- **WHEN** a state gives `params = { prompt = "prompts/build.md", timeout = "1h", deliverables = ["commits"] }` and an effect with `args = { level = 3 }`
- **THEN** the kind gives no unknown key, and `prompt`, `timeout` and `level` are returned as written

### Requirement: A guard still holds the keys of its form alone
A guard that holds a key beside those of its form, `doc` and `note`
among them, SHALL refuse the declaration, as before, and SHALL give no
unknown key.

#### Scenario: A note inside a guard and one beside it
- **WHEN** one transition gives `when = { always = true, note = "at once" }`, and in another declaration a transition gives `note = "at once"` beside `when = { always = true }`
- **THEN** the first declaration is refused naming that `when`, and the second reads with `note` an unknown key of its transition
