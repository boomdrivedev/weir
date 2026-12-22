# Spec Delta

## ADDED Requirements

### Requirement: A statechart kind names its change reader by a plugin's name
A statechart kind's `change_reader` SHALL be the name of the plugin that
gives its change reader, whether or not the kind lands, and one that is
no plugin's name SHALL be refused naming the field, as a simple kind's
is. A statechart kind that names none SHALL be returned with none, and
reads no change
(a-kind-names-its-change-reader-by-the-plugin-that-gives-it).

#### Scenario: A statechart kind that does not land names its change reader
- **WHEN** a statechart kind with `lands` left out declares `change_reader = "openspec"`
- **THEN** it reads not landing, with the change reader `openspec` and no section unread

#### Scenario: A statechart kind's change reader that is no plugin's name
- **WHEN** one statechart kind declares `change_reader = "../change-reader.toml"` and another `change_reader = 3`
- **THEN** the declaration is refused naming each kind's `change_reader` once, the first because of what a plugin's name is and the second because it must be a plugin's name written as a string

### Requirement: A region's failing fields are named in the region's walk
A refusal SHALL name the failing fields of a region's states in name
order, then its `initial`, each `to` and each `params.on_fail`, checked
against those states. Where a region's `states` is refused, its `initial`
SHALL be named for its shape alone (57, 81, 95).

#### Scenario: A region's states refused beside its initial
- **WHEN** a statechart kind's region `a` declares `initial = "x"` and no states, and its region `b` holds a state `s` with `final = "yes"` and declares an `initial` that names no state it holds
- **THEN** the declaration is refused naming, in order, `regions.a.states`, `regions.b.states.s.final` and `regions.b.initial`, and not `regions.a.initial`

## MODIFIED Requirements

### Requirement: A statechart kind reads its own fields

A statechart kind SHALL read its `version`, 1 when left out; its `title`; its `label`, left out when left out; its `branch`, its name when left out; its `lands`, false when left out; and its `landing_fix`, `max_landing_fixes` and `change_reader`, each left out when left out and any without the others, each in a simple kind's shape (52, 57, 94; C.4). Every other key of its table SHALL be returned among its sections (56).

#### Scenario: A statechart kind reads with every field
- **WHEN** a statechart kind declares `version = 2`, `title = "Persona test"`, `label = "construction"`, `branch = "persona"`, `lands = true`, `landing_fix = "acme/fix@1"`, `max_landing_fixes = 2`, `change_reader = "openspec"` and `owner = "release"` beside its regions
- **THEN** it reads at version 2 with that title, label and branch, landing, its landing fix `acme/fix@1`, its bound 2 and its change reader `openspec`, and `owner` alone returned unread

#### Scenario: A statechart kind's fields left out
- **WHEN** a statechart kind declares its title and regions alone
- **THEN** it reads at version 1, its branch its own name, not landing, with its label, landing fix, bound and change reader left out and no section unread

### Requirement: A statechart kind is checked whole

A declaration holding a failing statechart kind SHALL be refused whole, returning no kind, its simple kinds' included, and naming every failing field in the reader's walk: `version`, `branch`, `title`, `label`, `lands`, the regions in name order, then `landing_fix`, `max_landing_fixes` and `change_reader`. Within a region, the order is the region's own (57, 81, 95).

#### Scenario: A statechart kind checked whole
- **WHEN** a declaration holds a simple kind that reads and a statechart kind with `version = 0`, a region `a` declaring `initial = "x"` and no states, and a region `b` whose `initial` names no state it holds, whose state `s` declares `final = "yes"` and `params = { join = "most" }`, and whose transition from `s` goes to `nowhere`
- **THEN** the declaration is refused naming, in order, the kind's `version`, `regions.a.states`, `regions.b.states.s.final`, `regions.b.states.s.params.join`, `regions.b.initial` and `regions.b.states.s.transitions[0].to`, and returns no kind

#### Scenario: A statechart kind's change reader is refused last
- **WHEN** a statechart kind that lands declares `change_reader = "a b"`, `max_landing_fixes = -1` and a region whose `initial` names no state it holds
- **THEN** the declaration is refused naming, in order, that region's `initial`, the kind's `max_landing_fixes` and its `change_reader`, and returns no kind
