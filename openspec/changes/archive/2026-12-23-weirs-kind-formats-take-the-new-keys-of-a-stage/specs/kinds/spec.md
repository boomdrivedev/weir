# Spec Delta

## ADDED Requirements

### Requirement: A deliverable is one of seven spellings, claims among them
A deliverable SHALL be spelled `commits`, `change`, `tasks`, `archived`,
`report:<path>`, `committed:<path>` or `claims`, and any other SHALL be
refused naming `deliverables`, `plan` among them. `claims` SHALL name no
path. A stage's `deliverables`, where it gives it, SHALL hold exactly
one. A statechart state's `params.deliverables` SHALL take the same
seven spellings (51, 54, C.4;
a-deliverable-is-one-of-seven-spellings-claims-among-them).

#### Scenario: Each spelling reads as its form
- **WHEN** seven stages declare `commits`, `change`, `tasks`, `archived`, `report:out/conclusion.md`, `committed:docs/verify.md` and, with `policy = "manual"`, `claims`
- **THEN** they read as commits, a change written, tasks ticked, a change archived, a report at `out/conclusion.md`, a committed report at `docs/verify.md` and claims, and each spells back as declared

#### Scenario: A state whose params deliver each spelling
- **WHEN** a statechart kind's states each declare one of the seven spellings in their `params.deliverables`, the one delivering `claims` with `policy = "manual"`
- **THEN** each state's params read with that one deliverable, which spells back as declared

#### Scenario: Two deliverables are refused
- **WHEN** a stage declares `deliverables = ["commits", "tasks"]`
- **THEN** the declaration is refused naming that stage's `deliverables` field (S12)

#### Scenario: A spelling not of the seven is refused
- **WHEN** a stage declares `deliverables = ["commit"]`, `deliverables = ["report:"]`, `deliverables = ["plan"]` or `deliverables = ["claims:docs/claims.md"]`
- **THEN** the declaration is refused naming that stage's `deliverables` field, and the reason for `commit` names the seven spellings

#### Scenario: Deliverables that name none
- **WHEN** a stage declares `policy = "manual"` and `deliverables = []`
- **THEN** the declaration is refused naming that stage's `deliverables` field, the reason saying a stage with no deliverable leaves the field out

### Requirement: A stage reads its policy
A stage's `policy` SHALL read with the stage: `auto`, which ends it once
its deliverable exists, or `manual`, which also waits for a person's
word. A stage that leaves `policy` out SHALL read as `auto`, and
`policy` SHALL never be among the stage's sections. How a reader ends a
stage SHALL be left to the reader
(a-stages-end-takes-the-policy-auto-or-manual).

#### Scenario: A stage reads who ends it
- **WHEN** a kind's four stages declare `deliverables = ["change"]` with `policy = "manual"`, `deliverables = ["tasks"]` with `policy = "auto"`, `deliverables = ["archived"]` with no `policy`, and `policy = "manual"` with no `deliverables`
- **THEN** they read manual, auto, auto and manual, the last with no deliverable, each policy spells back as `auto` or `manual`, and none holds `policy` among its sections

#### Scenario: A policy that is neither
- **WHEN** a stage delivering commits declares `policy = "review"`, and another `policy = true`
- **THEN** the declaration is refused naming each stage's `policy` field, each reason naming `auto` and `manual`

### Requirement: An auto stage delivers what ends it
An `auto` stage with no deliverable SHALL be refused naming its
`deliverables`, since nothing would end it, and an `auto` stage that
delivers `claims` SHALL be refused naming its `policy`, since a person
answers claims, whether the stage gives `auto` or leaves `policy` out. A
stage whose `policy` or `deliverables` is refused SHALL be judged by
neither rule
(a-stages-end-takes-the-policy-auto-or-manual).

#### Scenario: An auto stage with no deliverable
- **WHEN** a stage declares `policy = "auto"` and no `deliverables`, and another declares neither
- **THEN** the declaration is refused naming each stage's `deliverables` field by its kind and its place among the stages, each reason naming `policy = "manual"`

#### Scenario: An auto stage that delivers claims
- **WHEN** a stage declares `deliverables = ["claims"]` with `policy = "auto"`, and another with no `policy`
- **THEN** the declaration is refused naming each stage's `policy` field, each reason naming `policy = "manual"`

#### Scenario: A stage refused once for its end
- **WHEN** a stage declares `policy = "review"` and no `deliverables`, and another `deliverables = ["claim"]` and no `policy`
- **THEN** the declaration is refused naming the first's `policy` alone and the second's `deliverables` alone

### Requirement: A manual stage has one agent
A `manual` stage whose `agents` lists more than one SHALL be refused
naming its `agents`, since one word ends it and one session goes on
after a send back. A `manual` stage that lists one agent or none, and an
`auto` stage that lists several, SHALL read
(a-stages-end-takes-the-policy-auto-or-manual).

#### Scenario: A manual stage that lists several agents
- **WHEN** a stage delivering a change declares `policy = "manual"` and `agents = [{ model = "opus" }, { model = "sonnet" }]`
- **THEN** the declaration is refused naming that stage's `agents` field, the reason saying a manual stage has one agent

#### Scenario: Agents that a stage may list
- **WHEN** a manual stage lists one agent, another lists none, and an auto stage delivering commits lists two
- **THEN** the declaration reads, each stage with its agents as written

### Requirement: A stage's retired keys are refused naming the key that says it
A stage that holds `conversation`, `proposes`, `wait` or `ending`,
whatever its value, SHALL be refused naming each such key it holds, the
reason naming the key that now says it: `policy` for `conversation` and
`ending`, `deliverables` for `proposes`, and the `policy` of the stage
before it for `wait`. Such a stage's end SHALL be judged no further
(a-stages-end-takes-the-policy-auto-or-manual).

#### Scenario: A stage that holds each retired key
- **WHEN** a stage of `talk` declares `conversation = true`, `proposes = ["decision"]`, `wait = true` and `ending = "standing"`, and no `deliverables`
- **THEN** the declaration is refused naming that stage's `conversation`, `proposes`, `wait` and `ending`, in that order, and not its `deliverables`, the first and last reasons naming `policy = "manual"`, the second `deliverables = ["claims"]` and the third the `policy` of the stage before it

#### Scenario: A retired key whatever its value
- **WHEN** a stage delivering commits declares `conversation = false`, and another `wait = 1`
- **THEN** the declaration is refused naming the first's `conversation` and the second's `wait`, each once

#### Scenario: A retired key on a kind's table is a section
- **WHEN** a kind's own table declares `proposes = ["decision"]` beside its one stage, which delivers commits
- **THEN** the kind reads with `proposes` returned unread among its sections, as any key the format does not name on a kind is

### Requirement: A stage reads whether it asks for its repository's rules
A stage's `repository_rules` SHALL read with the stage: `true`, which
asks for every rule of the repository at its agent's start, or `false`,
as it reads when left out. Any stage MAY give it, and it SHALL never be
among the stage's sections. Any other value SHALL be refused naming the
field. Which rules those are, and how an agent gets them, SHALL be left
to the reader
(a-stage-that-plans-designs-or-judges-starts-with-every-rule-of-its-repository).

#### Scenario: A stage that asks and two that do not
- **WHEN** a kind's three stages declare `repository_rules = true`, `repository_rules = false` and no `repository_rules`
- **THEN** the first reads asking for the repository's rules, the other two not, and none holds `repository_rules` among its sections

#### Scenario: A repository_rules that is not a bool
- **WHEN** a stage delivering commits declares `repository_rules = "yes"`
- **THEN** the declaration is refused naming that stage's `repository_rules` field, the reason saying it must be true or false

### Requirement: A kind that lands reads what its merges land as
A kind that lands MAY give `lands_as`, the Conventional Commits type of
its merges, one word of ASCII lowercase letters. It SHALL read as
written, SHALL be returned left out when left out, with no value
standing in for it, and SHALL never be among the kind's sections. weir
SHALL hold the word against no list of types
(flume-lands-a-place-under-its-title-and-its-kinds-type).

#### Scenario: A kind reads what it lands as
- **WHEN** three kinds that land declare `lands_as = "feat"` with stages, `lands_as = "docs"` with `stages = []`, and no `lands_as`
- **THEN** the first reads landing as `feat`, the second as `docs` and the third with it left out, and none holds `lands_as` among its sections

### Requirement: A lands_as the format does not allow is refused
A `lands_as` that is not a string of one or more ASCII lowercase letters
SHALL be refused naming the field, and so SHALL one on a kind whose
`lands` reads false, each named once. Beside a `lands` that is refused,
`lands_as` SHALL be judged by its shape alone
(a-kind-declaration-is-checked-whole-and-refused-naming-the-field).

#### Scenario: A lands_as that is no word
- **WHEN** kinds that land declare `lands_as = "Feat"`, `lands_as = "feat!"`, `lands_as = ""` and `lands_as = 3`
- **THEN** the declaration is refused naming each kind's `lands_as`

#### Scenario: A lands_as on a kind that does not land
- **WHEN** a kind with `lands` left out declares `lands_as = "feat"`
- **THEN** the declaration is refused naming that kind's `lands_as`, the reason saying the kind does not land

#### Scenario: A lands_as beside a lands already refused
- **WHEN** a kind declares `lands = "yes"` and `lands_as = "feat"`
- **THEN** the one refusal names that kind's `lands` and not its `lands_as`

### Requirement: weir check lists what a kind lands as
`weir check` SHALL print the line `  lands as <type>` for a kind of
either format that gives `lands_as`, before its landing fix, and SHALL
print no such line where it is left out.

#### Scenario: A kind of each format that says what it lands as
- **WHEN** `weir check` is given a file declaring a simple kind and a statechart kind that each land with `lands_as = "feat"`
- **THEN** it prints `  lands as feat` once among each kind's lines, and exits 0

### Requirement: The pack's kinds cases hold the keys that say a stage's end
Among its kinds cases citing 51 to 58, the pack SHALL hold one kind
written in both formats with `policy`, `claims`, `repository_rules` and
`lands_as`, read alike, and, in each format, a declaration refused for
each way a stage's policy, its retired keys, its `repository_rules` and
a kind's `lands_as` may fail (C.7).

#### Scenario: One kind in both formats is a case of its own
- **WHEN** the case's declaration gives a simple kind and a statechart kind that each land as `feat`, with `propose`, delivering a change, manual and asking for the repository's rules, `rule`, delivering claims and manual, `talk`, manual with no deliverable, and `apply`, delivering tasks
- **THEN** the case expects each stage and its state with the same policy, deliverable and `repository_rules`, and the crate gives each

#### Scenario: The refusals of each format
- **WHEN** the kinds crate's tests read the case of refused stages and the case of refused states
- **THEN** each is refused naming exactly the fields its case expects, each with the phrase its reason holds

### Requirement: A case whose kind or stage differs in a key of its end is named
A case whose stage differs from the stage read in its policy or its
`repository_rules`, or whose kind differs in its `lands_as`, SHALL be
named, with what is read and what the case expects, for a kind of either
format (C.7).

#### Scenario: A case that differs in each key
- **WHEN** a case expects a stage auto that reads manual, a stage not asking for the repository's rules that reads asking, and a kind landing as `fix` that reads landing as `feat`, once in each format
- **THEN** the crate's tests give differences naming the case, the kind and both values of each

## MODIFIED Requirements

### Requirement: A stage reads with its name, prompt and end
A stage SHALL read with its name, its prompt as written, and what ends
it: its policy, and its one deliverable where it gives one (53). It
SHALL read its agents with their settings, whether it repeats per task
group (none when left out), and its `quiet`, `on_fail` and
`max_send_backs`, each of the last three returned left out when left out
(52, 53, 57, 58, C.4).

#### Scenario: A stage reads with its settings
- **WHEN** a stage declares `name = "review"`, a prompt, `policy = "manual"`, `agents = [{ beside = "operator" }]`, `on_fail = "code"` and `max_send_backs = 3`
- **THEN** it reads as `review`, manual and with no deliverable, with one agent holding `beside = "operator"`, sending a failed place back to `code` at most three times

#### Scenario: Settings left out are returned left out
- **WHEN** a stage declares no `quiet`, `on_fail`, `max_send_backs` or `repeat`
- **THEN** it reads with each of the four left out, and no value stands in for any of them

#### Scenario: A stage reads what it makes
- **WHEN** a stage declares `makes = ["preview", "page"]`, and another stage declares no `makes`
- **THEN** the first reads making `preview` then `page`, with no section unread, and the second making nothing

#### Scenario: A stage reads its standing instructions
- **WHEN** a stage declares `standing = "prompts/bump-code-standing.md"`, and another stage declares no `standing`
- **THEN** the first reads with that path as written, with no section unread, and the second with none

#### Scenario: Standing instructions of the wrong shape
- **WHEN** a stage declares `standing = ""` or `standing = 3`
- **THEN** the declaration is refused naming that stage's `standing` field

### Requirement: An elaboration kind's section is read only by whoever runs elaborations
A kind's `elaboration` section SHALL read, for a reader of places, as a
section it does not know (55, 56): the kind's stages read and a
malformed section never refuses them. Read as an elaboration, the
section SHALL give its inputs, the sections a conclusion adds, whether
earlier transcripts are handed, and what lands, checked whole and
refused naming the field (55, 57). It SHALL give no ending: a stage's
policy says who ends it.

#### Scenario: Both readers read one elaboration kind
- **WHEN** a declaration holds `writeback` with stages and an elaboration section declaring `inputs`, `conclusion`, `transcripts = false` and `lands`
- **THEN** a read of its kinds gives `writeback`'s stages with the section returned unread, and a read of its elaboration gives every field the section declares, and neither fails on the other's part (S11)

#### Scenario: A malformed elaboration section
- **WHEN** an elaboration section declares `transcripts = "no"`
- **THEN** a read of the kinds still succeeds, and a read of the elaboration is refused naming `kinds.writeback.elaboration.transcripts`

#### Scenario: An elaboration section with no ending
- **WHEN** an elaboration section declares its inputs and no `ending`
- **THEN** a read of the elaboration gives its inputs, and is not refused

#### Scenario: An elaboration section that names its ending
- **WHEN** an elaboration section declares `ending = "self-closing"`
- **THEN** a read of the kinds still succeeds, and a read of the elaboration is refused naming `kinds.writeback.elaboration.ending`, the reason naming a stage's `policy`

#### Scenario: A kind with no elaboration section
- **WHEN** a kind has no `elaboration` table
- **THEN** a read of its elaboration says it has none, and is not refused

### Requirement: weir check reads a declaration
`weir check <declaration>` SHALL read the file it names as a
declaration, the elaboration sections included. When it reads, it SHALL
list each kind of either format in name order with its version, a simple
kind with its stages, each with its deliverable and, where a person ends
it, `manual`, and exit 0. When it is refused, it SHALL name each failing
field with its reason on standard error and exit non-zero. It SHALL
leave the file as it was.

#### Scenario: A declaration that reads
- **WHEN** `weir check` is given a file declaring `fix` and `change`
- **THEN** it prints `fix@1` and `change@1` with their stages and deliverables, and exits 0

#### Scenario: Stages that a person ends are listed
- **WHEN** `weir check` is given a file declaring `study` with the stages `gather` delivering commits, `talk` with `policy = "manual"` and no deliverable, and `rule` delivering claims with `policy = "manual"`
- **THEN** it prints `study@1`, `  gather: commits`, `  talk: manual` and `  rule: claims, manual`, in that order, and exits 0

#### Scenario: An elaboration kind is listed
- **WHEN** `weir check` is given a file declaring `writeback` with one stage `write` delivering `committed:books/conclusion.md` and an elaboration section
- **THEN** it prints `writeback@1`, `  write: committed:books/conclusion.md` and `  elaboration`, in that order, and exits 0

#### Scenario: A kind that lands with no stages is listed
- **WHEN** `weir check` is given a file declaring `train` with `lands = true` and `stages = []`
- **THEN** it prints `train@1` and then `  lands with no stages`, and exits 0

#### Scenario: A kind that names its fix is listed
- **WHEN** `weir check` is given a file declaring `train` with `lands = true`, `stages = []`, `landing_fix = "acme/fix@1"` and `max_landing_fixes = 2`
- **THEN** it prints `train@1`, `  lands with no stages`, `  landing fix acme/fix@1` and `  landing fixes at most 2`, in that order, and exits 0

#### Scenario: A declaration that is refused
- **WHEN** `weir check` is given a file whose stage declares two deliverables
- **THEN** it prints that stage's `deliverables` field with its reason on standard error, prints no kind, and exits non-zero

#### Scenario: Checking changes nothing
- **WHEN** `weir check` reads a file
- **THEN** the file's bytes after the check are the bytes before it

### Requirement: A repeat the format does not allow is refused
A stage's `repeat` SHALL be refused naming the field when it is any
value but `per-task-group`, when the stage's deliverable is not `tasks`,
or when its policy is manual, since one word ends a manual stage (57,
C.4). A stage whose own policy or deliverable is refused SHALL have that
field named and its `repeat` judged against neither.

#### Scenario: Another value of repeat
- **WHEN** a stage delivering `tasks` declares `repeat = "per-task"`, `repeat = true` or `repeat = ["per-task-group"]`
- **THEN** the declaration is refused naming that stage's `repeat` field

#### Scenario: Repeat on a stage that does not deliver tasks
- **WHEN** a stage delivering `commits` declares `repeat = "per-task-group"`
- **THEN** the declaration is refused naming that stage's `repeat` field, with its deliverable in the reason

#### Scenario: Repeat beside an end already refused
- **WHEN** a stage declares `repeat = "per-task-group"` and `deliverables = ["commit"]`
- **THEN** the one refusal names that stage's `deliverables` and not its `repeat`

#### Scenario: Repeat on a manual stage
- **WHEN** a stage delivering `tasks` with `policy = "manual"`, and a manual stage with no deliverable, each declare `repeat = "per-task-group"`
- **THEN** the declaration is refused naming each stage's `repeat` field once, the reason saying a manual stage does not repeat

### Requirement: A kind's table holding agents and no stages gives settings
A `[kinds.<kind>]` table holding `agents` and none of `version`,
`branch`, `starts_unready`, `lands`, `lands_as`, `stages`,
`landing_fix`, `max_landing_fixes` and `elaboration` SHALL declare no
kind: it SHALL be returned apart from the kinds as settings given to a
kind of that name, its `agents` read as a kind's are and every other key
returned unread, and SHALL never be refused as a kind with no stage (57,
C.4).

#### Scenario: Settings for a kind the declaration does not declare
- **WHEN** a declaration holds `[kinds.change.agents]` with `model = "sonnet"` and `[kinds.change.agents.stages.verify]` with `model = "opus"`, beside a kind `tidy` it declares
- **THEN** it reads with the one kind `tidy`, and settings for `change`: `model = "sonnet"` for every stage and `model = "opus"` for `verify`

#### Scenario: Settings carry every field as written
- **WHEN** a settings-only table gives `program = "claude"` and `env = { ACCOUNT = "work" }`, with an unknown key `owner` beside `agents`
- **THEN** the settings hold both as written, and `owner` is returned unread beside them

#### Scenario: A table with neither agents nor stages
- **WHEN** a kind's table holds only `owner = "docs"`
- **THEN** the declaration is refused naming that kind's `stages`

#### Scenario: Agents beside stages declared as none
- **WHEN** a kind's table holds `[kinds.train.agents]` with `model = "opus"`, `lands = true` and `stages = []`
- **THEN** it reads as the kind `train` with no stages and that `agents` table, and gives no settings for `train`

#### Scenario: Agents beside a fix with no stages
- **WHEN** one kind's table holds `[kinds.train.agents]` with `model = "opus"` and `landing_fix = "acme/fix@1"`, and another's holds `[kinds.yard.agents]` with `model = "opus"` and `max_landing_fixes = 2`, neither with `stages`
- **THEN** the declaration is refused naming `kinds.train.stages` and `kinds.yard.stages`, each with the reason that a kind declares its stages, and gives no settings for either

#### Scenario: Agents beside a lands_as with no stages
- **WHEN** a kind's table holds an `agents` table and `lands_as = "feat"`, and no `stages`
- **THEN** the declaration is refused naming that kind's `stages`, and gives no settings for it

### Requirement: A declaration's kinds case gives each kind's version, stages and landing fix
Each kind a declaration's case expects SHALL give its version, its
stages in order, none where it lands with none, and its landing fix, how
many it runs and what its merges land as, each where it names it and
only there. Each stage SHALL give its name, its deliverable where it has
one, its policy, auto when left out, its `repeat` where it repeats, its
`hibernate` where it declares one, and whether it asks for the
repository's rules, false when left out (C.4; C.7).

#### Scenario: A kind that names its fix, and one with stages that may not
- **WHEN** one case's declaration gives `train` `lands = true`, `stages = []`, `landing_fix = "acme/fix@1"` and `max_landing_fixes = 2`, a second gives `bump` one stage, `lands = true`, `landing_fix = "acme/fix@1"` and `max_landing_fixes = 2`, and a third holds a package whose one file is a `kind.toml` declaring `train` as the first does, held at `acme/train@1`
- **THEN** the first expects `train` at version 1 with no stages, `landing_fix` `acme/fix@1` and `max_landing_fixes` 2; the second the refusal naming `kinds.bump.landing_fix` and then `kinds.bump.max_landing_fixes`; the third the identity `acme/train@1`, the hash of that one file and `train` with `landing_fix` `acme/fix@1` and `max_landing_fixes` 2; and the crate gives each

### Requirement: Any stage may declare that it hibernates
Any stage MAY declare `hibernate`, whatever its policy, with a
deliverable or none, one that repeats or not, and none SHALL be refused
for it but by its shape. What hibernating means, and what a stage that
leaves it out does, SHALL be left to the reader (53, 58; core.32).

#### Scenario: Any stage may hibernate
- **WHEN** a manual stage with no deliverable, and a stage delivering `tasks` with `repeat = "per-task-group"`, each declare `hibernate = true`
- **THEN** the declaration reads, both stages hibernating, the first manual and the second repeating per task group

### Requirement: The pack's kinds cases hold a stage that hibernates
Among its kinds cases citing 51 to 58, the pack SHALL hold a kind whose
stages declare `hibernate = true`, `hibernate = false` and none, read
with each as written (53, 58 and C.4 as amended at blueprints 30dce35;
C.7).

#### Scenario: A stage that hibernates is a case of its own
- **WHEN** a case's declaration gives `talk` the stages `draft`, manual with no deliverable and `hibernate = true`, `code`, delivering commits with `hibernate = false`, and `review`, manual and declaring no `hibernate`
- **THEN** the case cites 53 and 58 and expects `draft` hibernating, `code` not hibernating and `review` with `hibernate` left out, and the crate gives each

### Requirement: A case whose stage differs in its hibernate is named
A stage a declaration's kinds case expects with `hibernate` left out
SHALL be one read with it left out, and a case whose stage differs from
the stage read in its `hibernate` SHALL be named, with the stages read
and the stages the case expects (C.4 as amended at blueprints 30dce35;
C.7).

#### Scenario: A case whose stage differs in its hibernate is named
- **WHEN** a case expects `talk`'s one stage `draft`, manual with no deliverable, with `hibernate = true`, and the stage read leaves `hibernate` out
- **THEN** the crate's tests give one difference naming the case, the stages read with `draft`'s `hibernate` left out and the stages the case expects with it `true`

## REMOVED Requirements

### Requirement: A stage reads the kinds of claims it proposes
**Reason**: No stage says which kinds of claims it proposes: `claims` is a deliverable, and the stage's prompt says the kinds (a-stages-end-takes-the-policy-auto-or-manual).
**Migration**: Write `deliverables = ["claims"]` with `policy = "manual"` on the stage, and name the kinds of claims in its prompt.

### Requirement: Any stage may name the kinds it proposes, and what they are is the reader's
**Reason**: No stage says which kinds of claims it proposes: `claims` is a deliverable, and the stage's prompt says the kinds (a-stages-end-takes-the-policy-auto-or-manual).
**Migration**: Write `deliverables = ["claims"]` with `policy = "manual"` on the stage, and name the kinds of claims in its prompt.

### Requirement: A stage's proposes of the wrong shape is refused
**Reason**: No stage says which kinds of claims it proposes: `claims` is a deliverable, and the stage's prompt says the kinds (a-stages-end-takes-the-policy-auto-or-manual).
**Migration**: Write `deliverables = ["claims"]` with `policy = "manual"` on the stage, and name the kinds of claims in its prompt.

### Requirement: A proposes on a kind's table is a section
**Reason**: `proposes` is a retired key of a stage, and the requirement on retired keys holds what a kind's table does with it.
**Migration**: None: a `proposes` on a kind's own table is still returned unread.

### Requirement: The pack's kinds cases hold a stage that proposes
**Reason**: No stage gives `proposes`.
**Migration**: The pack's case of one kind in both formats holds a stage that delivers `claims`.

### Requirement: A case whose stage differs in what it proposes is named
**Reason**: No stage gives `proposes`.
**Migration**: A case's stage gives its deliverable, `claims` among them, and its policy, each compared with the stage read.

### Requirement: A deliverable is one of seven spellings
**Reason**: `claims` is one of the seven and `plan` is not, and a stage with no deliverable is a manual one, not a conversation (a-deliverable-is-one-of-seven-spellings-claims-among-them).
**Migration**: Write `policy = "manual"` on the stage that writes what a person reads first, in place of `deliverables = ["plan"]`.
