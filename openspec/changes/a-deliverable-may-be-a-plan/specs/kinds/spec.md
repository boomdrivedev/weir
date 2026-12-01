## REMOVED Requirements

### Requirement: A deliverable is one of six spellings
**Reason**: A deliverable is one of seven spellings, `plan` among them
(a-deliverable-is-one-of-seven-spellings-plan-among-them).
**Migration**: "A deliverable is one of seven spellings" holds every
scenario of this requirement, with `plan` among the spellings.

## ADDED Requirements

### Requirement: A deliverable is one of seven spellings
A stage that is not a conversation SHALL declare exactly one
deliverable, spelled `commits`, `change`, `tasks`, `archived`,
`report:<path>`, `committed:<path>` or `plan`, and a conversation SHALL
declare none. `plan` SHALL name no path. A statechart state's
`params.deliverables` SHALL take the same seven spellings (51, 54, C.4;
a-deliverable-is-one-of-seven-spellings-plan-among-them).

#### Scenario: Each spelling reads as its form
- **WHEN** seven stages declare `commits`, `change`, `tasks`, `archived`, `report:out/conclusion.md`, `committed:docs/verify.md` and `plan`
- **THEN** they read as commits, a change written, tasks ticked, a change archived, a report at `out/conclusion.md`, a committed report at `docs/verify.md` and a plan, and each spells back as declared

#### Scenario: A stage that delivers a plan
- **WHEN** a simple kind's stage declares `deliverables = ["plan"]`
- **THEN** the stage reads with its deliverable a plan, which spells back as `plan`

#### Scenario: A state whose params deliver a plan
- **WHEN** a statechart kind's state declares `params = { deliverables = ["plan"] }`
- **THEN** the state's params read with the one deliverable a plan, which spells back as `plan`

#### Scenario: Two deliverables are refused
- **WHEN** a stage declares `deliverables = ["commits", "tasks"]`
- **THEN** the declaration is refused naming that stage's `deliverables` field (S12)

#### Scenario: A spelling not of the seven is refused
- **WHEN** a stage declares `deliverables = ["commit"]`, `deliverables = ["report:"]` or `deliverables = ["plan:docs/plan.md"]`
- **THEN** the declaration is refused naming that stage's `deliverables` field, and the reason for `commit` names the seven spellings

#### Scenario: A stage with neither a deliverable nor a conversation
- **WHEN** a stage declares no `deliverables` and no `conversation = true`
- **THEN** the declaration is refused naming that stage's `deliverables` field

#### Scenario: A conversation with a deliverable
- **WHEN** a stage declares `conversation = true` and `deliverables = ["commits"]`
- **THEN** the declaration is refused naming that stage's `deliverables` field

## MODIFIED Requirements

### Requirement: A declaration is refused for a field of the wrong shape
A declaration SHALL be refused whole when a field the format names has
the wrong shape, a kind's `agents` table among them, a stage's `makes`
that is not a list of non-empty names, and a `landing_fix` that is no
identity with its version, or when a deliverable is not of the seven
(51, 52 and 57, as amended at blueprints 51b6316 and 8eec6dd; C.4). A
`landing_fix` or a `max_landing_fixes` of the wrong shape SHALL be named
once, by its shape.

#### Scenario: A field of the wrong shape is refused
- **WHEN** a kind declares `version = "two"`, `version = 0` or `lands = "yes"`, or a stage declares `quiet = 45`, `quiet = "1.5h"`, `makes = "preview"`, `makes = ["preview", 3]` or `makes = [""]`
- **THEN** the declaration is refused naming that field

#### Scenario: A fix of the wrong shape beside stages
- **WHEN** a kind with one stage declares `landing_fix = 3`
- **THEN** the one refusal names that kind's `landing_fix` once, with the reason that it must be a kind's identity with its version written as a string
