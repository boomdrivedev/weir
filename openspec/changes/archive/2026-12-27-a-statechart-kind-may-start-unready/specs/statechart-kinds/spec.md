# Spec Delta

## ADDED Requirements

### Requirement: A statechart kind says whether it may start unready
A statechart kind's `starts_unready` SHALL say, as a simple kind's does,
whether its first stage starts in a place that could not be made ready.
It SHALL be returned as written, false when left out, whether or not the
kind lands, and never among the kind's sections or its unknown keys. One
that is neither true nor false SHALL be refused naming the field, in a
simple kind's words
(a-kind-declaration-is-checked-whole-and-refused-naming-the-field).

#### Scenario: A statechart kind that starts unready
- **WHEN** a statechart kind with `lands` left out declares `starts_unready = true`
- **THEN** it reads as starting unready and not landing, with no section unread and no unknown key

#### Scenario: A starts_unready of the wrong shape
- **WHEN** a simple kind and a statechart kind each declare `starts_unready = "no"`
- **THEN** the declaration is refused naming each kind's `starts_unready` once, both with the reason that it must be true or false

## MODIFIED Requirements

### Requirement: A statechart kind reads its own fields
A statechart kind SHALL read its `version`, 1 when left out; its
`title`; its `label`; its `branch`, its name when left out; its
`starts_unready` and `lands`, each false when left out; its `lands_as`;
and its `landing_fix`, `max_landing_fixes` and `change_reader`, any
without the others. Each SHALL have a simple kind's shape, and `label`,
`lands_as` and those three SHALL be returned left out when left out (52,
57, 94; C.4). Every other key of its table SHALL be returned among its
sections (56).

#### Scenario: A statechart kind reads with every field
- **WHEN** a statechart kind declares `version = 2`, `title = "Persona test"`, `label = "construction"`, `branch = "persona"`, `starts_unready = true`, `lands = true`, `lands_as = "feat"`, `landing_fix = "acme/fix@1"`, `max_landing_fixes = 2`, `change_reader = "openspec"` and `owner = "release"` beside its regions
- **THEN** it reads at version 2 with that title, label and branch, starting unready, landing as `feat`, its landing fix `acme/fix@1`, its bound 2 and its change reader `openspec`, and `owner` alone returned unread

#### Scenario: A statechart kind's fields left out
- **WHEN** a statechart kind declares its title and regions alone
- **THEN** it reads at version 1, its branch its own name, neither starting unready nor landing, with its label, `lands_as`, landing fix, bound and change reader left out and no section unread

### Requirement: A statechart kind is checked whole
A declaration holding a failing statechart kind SHALL be refused whole,
returning no kind and naming every failing field in the reader's walk:
`version`, `branch`, `title`, `label`, `starts_unready`, `lands`,
`lands_as`, the regions in name order, then `landing_fix`,
`max_landing_fixes` and `change_reader`. Within a region, the order is
the region's own (57, 81, 95).

#### Scenario: A statechart kind checked whole
- **WHEN** a declaration holds a simple kind that reads and a statechart kind with `version = 0`, a region `a` declaring `initial = "x"` and no states, and a region `b` whose `initial` names no state it holds, whose state `s` declares `final = "yes"` and `params = { join = "most" }`, and whose transition from `s` goes to `nowhere`
- **THEN** the declaration is refused naming, in order, the kind's `version`, `regions.a.states`, `regions.b.states.s.final`, `regions.b.states.s.params.join`, `regions.b.initial` and `regions.b.states.s.transitions[0].to`, and returns no kind

#### Scenario: A statechart kind's change reader is refused last
- **WHEN** a statechart kind that lands declares `change_reader = "a b"`, `max_landing_fixes = -1` and a region whose `initial` names no state it holds
- **THEN** the declaration is refused naming, in order, that region's `initial`, the kind's `max_landing_fixes` and its `change_reader`, and returns no kind

#### Scenario: A starts_unready refused in its place
- **WHEN** a statechart kind with a title declares `label = ""`, `starts_unready = 1` and `lands = "yes"`
- **THEN** the declaration is refused naming, in order, the kind's `label`, `starts_unready` and `lands`, and returns no kind

### Requirement: A declaration's kinds case expects its statechart kinds
A declaration's kinds case SHALL name in `statecharts`, beside `kinds`,
the statechart kinds it reads into: each one's version, title, label,
`starts_unready`, false when left out, `lands_as`, landing fix and bound
where named, sections unread, regions' initials and states, each state's
`final`, `machine`, targets, answers and own regions, and `params` by
path. The kinds crate's tests SHALL name the case, the kind and the field
of each difference (C.4; C.7).

#### Scenario: A case whose statechart differs is named
- **WHEN** a case expects `persona`'s `test` state's transitions to go to `passed` and `stopped`, and the kind read goes to `passed`, `build` and `stopped`
- **THEN** the crate's tests give a difference naming the case, `persona`, the state and both lists of targets

#### Scenario: A case whose statechart differs in how it starts is named
- **WHEN** a case leaves out `starts_unready` for a statechart kind that declares `starts_unready = true`
- **THEN** the crate's tests give one difference, naming the case, the kind, `starts_unready` and both values

### Requirement: A kind reads alike in both formats
A stage of a simple kind and a state whose `params` give the same
`policy`, `deliverables` and `repository_rules` SHALL read with the same
policy, the same deliverable and the same answer on the repository's
rules, and two kinds that give the same `starts_unready`, `lands` and
`lands_as` SHALL read with the same of each, a key left out reading the
same in both (a-stages-end-takes-the-policy-auto-or-manual).

#### Scenario: One kind written in each format
- **WHEN** a declaration writes the same stages, `propose`, `rule`, `talk` and `apply`, once as a simple kind and once as a statechart kind, each starting unready and landing as `feat`
- **THEN** each stage and the state of its name give the same policy, deliverable and `repository_rules`, and both kinds start unready and land as `feat`
