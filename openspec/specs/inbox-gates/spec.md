# inbox-gates Specification

## Purpose
An inbox's gates: the ordered tables of its settings that say which news passes by itself and which waits for a yes, how they are read and refused, and the one answer that they give for a signal.

## Requirements

### Requirement: An inbox's gates are read whole, in order

An inbox's gates SHALL be read from its settings document's `[[gates]]`, in order, each with a `name`, a condition under `match` and a `policy`, `auto` or `manual`. A document with no `[[gates]]` SHALL give no gates, and its other tables SHALL be left unread (every-tools-policy-spells-a-gate-with-require-policy-and-approvers, a-batch-that-passes-its-gates-is-one-event-and-curation-hands-it-over-in-one-file).

#### Scenario: Two gates read
- **WHEN** the settings hold a gate `my-own-words`, whose `match` is `{ source = "palette" }` and `policy` is `auto`, and after it a gate `the-rest`, whose `match` is `{ all = [] }` and `policy` is `manual`
- **THEN** the gates are `my-own-words`, `auto`, and `the-rest`, `manual`, in that order, each with its condition

#### Scenario: Settings with no gates
- **WHEN** the settings hold rules, a people list and a table of the host's own, and no `[[gates]]`
- **THEN** there are no gates, and nothing is refused

### Requirement: A gate out of its form is refused with what to write

A gate that lacks a `name`, a `match` or a `policy`, that gives one out of its form, that takes the name of a gate before it or that holds any other key SHALL refuse the gates whole. The refusal SHALL name the field by its path, counted from 0, and SHALL say what is wrong, with what to write where the form gives it (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).

#### Scenario: Each kind of refusal
- **WHEN** a gate has no `name`, is named `My words`, has the name of the gate before it, has no `match`, has `polcy` for `policy`, has no `policy`, or has `policy = "automatic"`
- **THEN** each is refused, naming `gates[0].name`, `gates[0].name`, `gates[1].name`, `gates[0].match`, `gates[0].polcy`, `gates[0].policy` and `gates[0].policy`, in that order, and the last three say to write `policy`, `auto` or `manual`, and `auto` or `manual`

#### Scenario: A condition under when
- **WHEN** a gate gives its condition under `when`
- **THEN** the gates are refused, naming `gates[0].when`, and the reason says to write the condition under `match`

#### Scenario: An age in a gate
- **WHEN** a gate's `match` is `{ source = "palette", older = "1d" }`
- **THEN** the gates are refused, naming `gates[0].match.older`

#### Scenario: A gate that names approvers
- **WHEN** a gate holds `approvers = ["@release"]`
- **THEN** the gates are refused, naming `gates[0].approvers`, and the list is not passed over

#### Scenario: Gates that are one table
- **WHEN** the settings hold `[gates]` in place of `[[gates]]`
- **THEN** the gates are refused, naming `gates`

### Requirement: An auto gate names its sources

An `auto` gate SHALL name each source that it lets through, in a `source` whose value is a text or a list of texts, none of them empty and the list neither, as its whole condition or as one part of the condition's top `all`. Any other `auto` gate SHALL be refused, naming its `match` and saying to write the sources there, or `policy = "manual"`. A `manual` gate need name none (a-member-accepts-changes-or-declines-curations-batch-on-the-rail).

#### Scenario: Conditions that name their sources
- **WHEN** an `auto` gate's `match` is `{ source = "palette" }`, `{ source = ["palette", "meeting"] }`, `{ source = "meeting", title = { contains = "Daily stand-up" } }` or `{ all = [{ source = "meeting" }, { title = { contains = "Daily stand-up" } }] }`
- **THEN** each is read

#### Scenario: Conditions that name none
- **WHEN** an `auto` gate's `match` is `{ title = { contains = "Daily stand-up" } }`, `{ all = [] }`, `{ source = { contains = "pal" } }`, `{ source = { exists = true } }`, `{ source = [] }`, `{ source = "" }`, `{ source = 3 }`, `{ not = { source = "form" } }`, `{ any = [{ source = "palette" }, { level = "patch" }] }` or `{ title = "x", all = [{ source = "palette" }] }`
- **THEN** each is refused, naming `gates[0].match`

#### Scenario: What to write in its place
- **WHEN** an `auto` gate's `match` is `{ title = { contains = "Daily stand-up" } }`
- **THEN** the reason gives `source = "meeting"` as an example to write in `match`, and `policy = "manual"` as the other way

#### Scenario: A manual gate that names no source
- **WHEN** a gate's `match` is `{ title = { contains = "Daily stand-up" } }` and its `policy` is `manual`
- **THEN** it is read

#### Scenario: No source passes unnamed
- **WHEN** an `auto` gate with any condition is read, and a signal comes from a source that the condition does not name
- **THEN** the gate does not hold for the signal, whatever its other facts

### Requirement: A signal passes the first gate that fits it

A signal's gate SHALL be the first, in the settings' order, whose condition holds over the signal's stated, joined and read facts, and the answer SHALL give that gate and its policy. Where none holds, the answer SHALL be `manual`, with no gate. The same gates, people list and facts SHALL give the same answer, and no time and no soak SHALL be read (a-rule-reads-facts-and-age-alone-and-its-drive-owners-set-its-outcome).

#### Scenario: The first gate counts
- **WHEN** the gates are `not-the-retro`, `{ source = "meeting", title = { contains = "retro" } }`, `manual`, and then `meetings`, `{ source = "meeting" }`, `auto`
- **THEN** a signal of a meeting titled `Web retro` has the gate `not-the-retro`, `manual`, and one titled `Daily stand-up` has the gate `meetings`, `auto`

#### Scenario: No gate fits
- **WHEN** the one gate is `{ source = "palette" }`, `auto`, and a signal comes from `form`, or there are no gates
- **THEN** the answer is `manual`, with no gate

#### Scenario: A fact joined from the people list
- **WHEN** a gate is `{ source = "meeting", "speaker.role" = "executive" }`, `auto`, and the people list gives the signal's speaker the role `executive`
- **THEN** the signal has that gate, `auto`, and a signal of the same meeting whose speaker the list does not hold is `manual`, with no gate
