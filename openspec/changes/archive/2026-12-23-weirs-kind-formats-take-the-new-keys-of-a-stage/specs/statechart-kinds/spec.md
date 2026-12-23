# Spec Delta

## ADDED Requirements

### Requirement: A state's params read who ends its stage
A state's `params.policy` SHALL be `auto` or `manual`, `auto` when left
out, and its `params.repository_rules` `true` or `false`, `false` when
left out, each meaning what it means on a simple kind's stage; any other
value SHALL be refused naming the field by its kind, its state and its
key
(a-stages-end-takes-the-policy-auto-or-manual).

#### Scenario: A state's policy and rules read
- **WHEN** one state's params declare `deliverables = ["change"]`, `policy = "manual"` and `repository_rules = true`, and another's `deliverables = ["tasks"]` alone
- **THEN** the first reads manual and asking for the repository's rules, and the second auto and not asking

#### Scenario: A policy or rules of the wrong shape
- **WHEN** a state's params declare `policy = "review"` and another's `repository_rules = "yes"`, each delivering commits
- **THEN** the declaration is refused naming the first's `params.policy` and the second's `params.repository_rules`

### Requirement: An auto state with an agent delivers what ends it
A state whose `params` give `agents`, `policy` or `repository_rules`
runs an agent's stage. Where it is `auto` and gives no deliverable, it
SHALL be refused naming its `params.deliverables`. A state whose params
give none of the three SHALL not be, since what it runs may have no
agent. Beside an `agents`, `policy`, `deliverables` or
`repository_rules` that is refused, it SHALL not be judged
(a-stages-end-takes-the-policy-auto-or-manual).

#### Scenario: An auto state with no deliverable
- **WHEN** states' params declare `policy = "auto"` alone, `agents = [{ model = "opus" }]` alone, and `agents = [{ model = "opus" }]` with `deliverables = []`
- **THEN** the declaration is refused naming each state's `params.deliverables`, each reason naming `policy = "manual"`

#### Scenario: A state that runs no agent
- **WHEN** a state runs `command` with `params = { command = ["bin/move"], max_send_backs = 1 }`
- **THEN** it reads, with no deliverable, and is not refused

### Requirement: An auto state delivers no claims
A state whose `params` are `auto`, given or left out, and whose
`params.deliverables` hold `claims`, alone or among others, SHALL be
refused naming its `params.policy`, since a person answers claims
(a-statechart-kind-is-read-by-read-kinds-and-checked-whole).

#### Scenario: An auto state that delivers claims
- **WHEN** a state's params declare `deliverables = ["claims"]` and no `policy`, and another's `deliverables = ["commits", "claims"]` with `policy = "auto"`
- **THEN** the declaration is refused naming each state's `params.policy`, each reason naming `policy = "manual"`

#### Scenario: A manual state that delivers claims
- **WHEN** a state's params declare `deliverables = ["claims"]` and `policy = "manual"`
- **THEN** it reads, manual and delivering claims

### Requirement: A manual state has one agent and does not repeat
A state whose `params.policy` is `manual` SHALL be refused naming its
`params.agents` where they list more than one agent or are a rule, which
may give several, and naming its `params.repeat` where its params hold
that key. On an `auto` state `repeat` SHALL stay a key the format does
not name, returned as written
(a-stages-end-takes-the-policy-auto-or-manual).

#### Scenario: A manual state with several agents
- **WHEN** a manual state's params list two agents, and another's give `agents = { rule = "every-file" }`
- **THEN** the declaration is refused naming each state's `params.agents`, each reason saying a manual stage has one agent

#### Scenario: A manual state that repeats
- **WHEN** a manual state delivering tasks gives `repeat = "per-task-group"` in its params, and an auto state delivering tasks gives the same
- **THEN** the declaration is refused naming the manual state's `params.repeat` alone

### Requirement: A state's retired keys are refused naming the key that says it
A state whose `params` hold `conversation`, `proposes`, `wait` or
`ending`, whatever its value and whatever the state's `machine` names,
SHALL be refused naming each such key it holds, with the reason a simple
kind's stage has for it, and its end SHALL be judged no further
(a-statechart-kind-is-read-by-read-kinds-and-checked-whole).

#### Scenario: A state that holds each retired key
- **WHEN** a state's params declare `agents = [{ model = "opus" }]`, `conversation = true`, `proposes = ["decision"]`, `wait = true` and `ending = "standing"`
- **THEN** the declaration is refused naming that state's `params.conversation`, `params.proposes`, `params.wait` and `params.ending`, in that order, and not its `params.deliverables`

### Requirement: A statechart kind that lands reads what its merges land as
A statechart kind's `lands_as` SHALL be read and refused as a simple
kind's is: one word of ASCII lowercase letters, returned as written, on
a kind that lands alone, and judged by its shape alone beside a `lands`
that is refused
(flume-lands-a-place-under-its-title-and-its-kinds-type).

#### Scenario: A statechart kind's lands_as refused
- **WHEN** a statechart kind that lands declares `lands_as = "Feat"`, and one with `lands` left out `lands_as = "feat"`
- **THEN** the declaration is refused naming each kind's `lands_as`, the second's reason saying the kind does not land

### Requirement: A kind reads alike in both formats
A stage of a simple kind and a state whose `params` give the same
`policy`, `deliverables` and `repository_rules` SHALL read with the same
policy, the same deliverable and the same answer on the repository's
rules, and two kinds that give the same `lands` and `lands_as` SHALL
read with the same of each, a key left out reading the same in both
(a-stages-end-takes-the-policy-auto-or-manual).

#### Scenario: One kind written in each format
- **WHEN** a declaration writes the same stages, `propose`, `rule`, `talk` and `apply`, once as a simple kind and once as a statechart kind, each landing as `feat`
- **THEN** each stage and the state of its name give the same policy, deliverable and `repository_rules`, and both kinds land as `feat`

## MODIFIED Requirements

### Requirement: A statechart kind reads its own fields
A statechart kind SHALL read its `version`, 1 when left out; its
`title`; its `label`; its `branch`, its name when left out; its `lands`,
false when left out; its `lands_as`; and its `landing_fix` and
`max_landing_fixes`, either without the other. Each SHALL have a simple
kind's shape, and `label`, `lands_as`, `landing_fix` and
`max_landing_fixes` SHALL be returned left out when left out (52, 57,
94; C.4). Every other key of its table SHALL be returned among its
sections (56).

#### Scenario: A statechart kind reads with every field
- **WHEN** a statechart kind declares `version = 2`, `title = "Persona test"`, `label = "construction"`, `branch = "persona"`, `lands = true`, `lands_as = "feat"`, `landing_fix = "acme/fix@1"`, `max_landing_fixes = 2` and `owner = "release"` beside its regions
- **THEN** it reads at version 2 with that title, label and branch, landing as `feat`, its landing fix `acme/fix@1` and its bound 2, and `owner` returned unread

#### Scenario: A statechart kind's fields left out
- **WHEN** a statechart kind declares its title and regions alone
- **THEN** it reads at version 1, its branch its own name, not landing, with its label, `lands_as`, landing fix and bound left out and no section unread

### Requirement: A state's params read the stage template's parameters
Wherever a state gives `params`, whatever its `machine` names,
`read-kinds` SHALL read its `agents`, `join`, `on_fail`,
`max_send_backs`, `policy`, `deliverables` and `repository_rules` as the
stage template's parameters, returned in the kind's `params` by the
state's path, its regions' and its own names joined by `.`. Every other
key of `params` SHALL be returned as written in the state's `params`
(94; C.4).

#### Scenario: A state's params read as the stage template's
- **WHEN** C.4's `persona` is read, and a state `move` of another kind runs `command` with `params = { command = ["bin/move"], deliverables = ["commits"], on_fail = "fix", max_send_backs = 3 }` beside a state `fix`
- **THEN** `persona`'s params at `stages.build` give one agent entry, join all, a send-back to `build` at most twice and the deliverable commits; at `stages.test` the rule `every-persona-definition` with the pattern `personas/*.md`, join all and the deliverable a committed report at `tests/personas.md`; and `move`'s give a send-back to `fix` at most three times and commits, its `command` returned as written in its state's `params`

### Requirement: A statechart kind is checked whole
A declaration holding a failing statechart kind SHALL be refused whole,
returning no kind and naming every failing field in the reader's walk:
`version`, `branch`, `title`, `label`, `lands`, `lands_as`, the regions
in name order, then `landing_fix` and `max_landing_fixes`. A region's
states come in name order, then its `initial`, each `to` and each
`params.on_fail` checked against them; where its `states` is refused,
`initial` is named for its shape alone (57, 81, 95).

#### Scenario: A statechart kind checked whole
- **WHEN** a declaration holds a simple kind that reads and a statechart kind with `version = 0`, a region `a` declaring `initial = "x"` and no states, and a region `b` whose `initial` names no state it holds, whose state `s` declares `final = "yes"` and `params = { join = "most" }`, and whose transition from `s` goes to `nowhere`
- **THEN** the declaration is refused naming, in order, the kind's `version`, `regions.a.states`, `regions.b.states.s.final`, `regions.b.states.s.params.join`, `regions.b.initial` and `regions.b.states.s.transitions[0].to`, and returns no kind

### Requirement: A declaration's kinds case expects its statechart kinds
A declaration's kinds case SHALL name in `statecharts`, beside `kinds`,
the statechart kinds it reads into: each one's version, title, label,
`lands_as`, landing fix and bound where named, sections unread, regions'
initials and states, each state's `final`, `machine`, targets, answers
and own regions, and `params` by path. The kinds crate's tests SHALL
name the case, the kind and the field of each difference (C.4; C.7).

#### Scenario: A case whose statechart differs is named
- **WHEN** a case expects `persona`'s `test` state's transitions to go to `passed` and `stopped`, and the kind read goes to `passed`, `build` and `stopped`
- **THEN** the crate's tests give a difference naming the case, `persona`, the state and both lists of targets
