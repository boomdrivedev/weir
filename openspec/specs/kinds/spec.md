# kinds Specification

## Purpose
The one kind format of the family: how a tool, a repository or a launch
declares the kinds of work it runs, and how every reader reads and
checks such a declaration the same way (51 to 58, 81, 82, C.4).

## Requirements

### Requirement: A declaration reads into its kinds
A declaration SHALL read into every kind under its `kinds` table, each
with its version, its stages in the order written, its branch prefix,
whether its first stage starts unready and whether it lands (51, 52,
C.4). A version left out SHALL read as 1, a branch left out as the
kind's name, and `starts_unready` and `lands` left out as false.

#### Scenario: A kind reads with every field
- **WHEN** a declaration holds `kinds.bump` with `version = 2`, `branch = "bump"`, `starts_unready = false`, `lands = true` and two stages, `code` then `review`
- **THEN** the read holds one kind, `bump`, at version 2, with branch prefix `bump`, not starting unready, landing, and its stages `code` then `review` in that order

#### Scenario: Fields left out read as the format says
- **WHEN** a kind declares only its stages
- **THEN** it reads at version 1, with its own name as its branch prefix, not starting unready and not landing

#### Scenario: A declaration with no kinds
- **WHEN** a declaration holds no `kinds` table
- **THEN** it reads with no kinds and is not refused

#### Scenario: A kind that lands with no stages
- **WHEN** a declaration holds `[kinds.train]` with `branch = "train"`, `lands = true` and `stages = []`
- **THEN** the read holds one kind, `train`, at version 1, with branch prefix `train`, landing, with no stages and no section unread

#### Scenario: A kind with no stages holds what any kind holds
- **WHEN** a kind declares `lands = true`, `stages = []`, `version = 2`, `starts_unready = true`, an `agents` table with `model = "opus"`, and `owner = "release"`
- **THEN** it reads at version 2, starting unready, landing, with no stages, the `agents` table as written, and `owner` returned unread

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

### Requirement: A stage's quiet time is a length of time
A stage's `quiet` SHALL be a string holding a length of time, a whole
number and one unit, `s`, `m`, `h`, `d` or `w`, and SHALL read as the
time it names (a-length-of-time-is-a-whole-number-and-one-unit).
Any other value SHALL be refused naming the field and what to write.

#### Scenario: A stage's quiet time reads as a duration
- **WHEN** five stages declare `quiet = "45m"`, `quiet = "90s"`, `quiet = "2h"`, `quiet = "1d"` and `quiet = "1w"`
- **THEN** they read as forty-five minutes, ninety seconds, two hours, one day and one week

#### Scenario: A quiet time of more than one part is refused
- **WHEN** a stage declares `quiet = "1h30m"`
- **THEN** the declaration is refused naming that stage's `quiet` field, with `90m` to write

#### Scenario: A quiet time with no unit is refused
- **WHEN** a stage declares `quiet = 45`, and another `quiet = "45"`
- **THEN** the declaration is refused naming each stage's `quiet` field, each with `45m` among the forms to write, and the first says to write it in quotes

### Requirement: A declaration is checked whole and refused naming the field
A declaration SHALL be checked whole, and its refusal SHALL name every
field that fails, in the order the reader walks the declaration, a
kind's stages before its `landing_fix`, its `landing_fix` before its
`max_landing_fixes` and that before its `change_reader`, each by its path
and with its reason, and SHALL return no kind (81).

#### Scenario: A kind with no stage is refused
- **WHEN** a kind that does not land, one with `lands` left out and another with `lands = false`, declares `stages = []`
- **THEN** the declaration is refused naming each kind's `stages` field, the reason saying a kind that does not land has at least one stage (S12)

#### Scenario: A kind's stages left out are refused, whether it lands or not
- **WHEN** a kind declares `version = 1` and no stages, and another declares `lands = true` and no stages
- **THEN** the declaration is refused naming each kind's `stages` field, the reason saying a kind declares its stages, one or more, or none as `stages = []` where it lands

#### Scenario: Empty stages beside a lands of the wrong shape
- **WHEN** a kind declares `lands = "yes"` and `stages = []`
- **THEN** the one refusal names that kind's `lands` and not its `stages`

#### Scenario: A kind with stages that names its fix is refused
- **WHEN** a kind that lands, and another that does not, each with one stage `code` delivering commits, declare `landing_fix = "acme/fix@1"` and `max_landing_fixes = 2`
- **THEN** the declaration is refused naming each kind's `landing_fix` and then its `max_landing_fixes`, each reason saying only a kind that lands with no stages names it

#### Scenario: A fix of the wrong shape beside stages
- **WHEN** a kind with one stage declares `landing_fix = 3`
- **THEN** the one refusal names that kind's `landing_fix` once, with the reason that it must be a kind's identity with its version written as a string

#### Scenario: A fix beside stages already refused
- **WHEN** a kind declares `lands = true` and `landing_fix = "acme/fix@1"` and leaves `stages` out, and another declares `stages = []`, `landing_fix = "acme/fix@1"` and `max_landing_fixes = 2` and does not land
- **THEN** the refusal names each kind's `stages` once, and neither kind's `landing_fix` or `max_landing_fixes`

#### Scenario: A stage with no prompt is refused
- **WHEN** the second stage of `bump` has a name and no prompt
- **THEN** the declaration is refused naming `kinds.bump.stages[1].prompt`

#### Scenario: A field of the wrong shape is refused
- **WHEN** a kind declares `version = "two"`, `version = 0` or `lands = "yes"`, or a stage declares `quiet = 45`, `quiet = "1.5h"`, `makes = "preview"`, `makes = ["preview", 3]` or `makes = [""]`
- **THEN** the declaration is refused naming that field

#### Scenario: A send-back naming no stage of its kind is refused
- **WHEN** a stage of `bump` declares `on_fail = "deploy"` and `bump` has no stage named `deploy`
- **THEN** the declaration is refused naming that stage's `on_fail` field

#### Scenario: Two stages of one kind share a name
- **WHEN** two stages of one kind are both named `code`
- **THEN** the declaration is refused naming the second one's `name` field

#### Scenario: Every failing field is named
- **WHEN** one kind that does not land has no stage and another kind's stage has no prompt
- **THEN** the one refusal names both fields, and no kind is returned

#### Scenario: Text that is not TOML is refused
- **WHEN** a declaration's text does not parse as TOML
- **THEN** it is refused saying where in the text it fails and why

#### Scenario: A change reader refused after the kind's other fields
- **WHEN** a kind that lands with no stages declares `change_reader = ""`, `max_landing_fixes = -1` and `landing_fix = "fix"`
- **THEN** the one refusal names that kind's `landing_fix`, then its `max_landing_fixes`, then its `change_reader`

### Requirement: A section the reader does not know never fails the read
A table or field the format does not name SHALL be returned unread and
unrefused, beside the declaration, the kind or the stage that holds it
(56, 82). Nothing in such a section SHALL make a declaration refused.

#### Scenario: A tool's own table beside the kinds
- **WHEN** a declaration holds a `[profiles]` table beside its kinds
- **THEN** its kinds read as they would without it, and the `profiles` table is returned as written

#### Scenario: An unknown field on a stage
- **WHEN** a stage holds a field the format does not name, such as `colour = 3`
- **THEN** the stage reads, and the field is returned as written beside it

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

### Requirement: The same declaration always reads the same
Reading a declaration SHALL depend on its text alone: the same text
SHALL give the same kinds or the same refusal every time, and reading
SHALL change nothing (58, 82, I7).

#### Scenario: Two kinds read the same twice
- **WHEN** a declaration holds `fix` at version 1, with one stage `code` delivering commits, starting unready and landing, and `change` at version 1, with `construct`, `code` and `verify` delivering a change written, tasks ticked and a change archived
- **THEN** each kind reads with exactly those stages and deliverables, and a second read gives a result equal to the first (S10)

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

### Requirement: The pack holds the kind format's cases

The conformance pack SHALL hold cases of the kinds shape at
`pack/kinds/<case>/case.toml` (C.4; C.7), each of a declaration, a
package or a lock, and each citing the clauses it exercises (67). The
kinds crate's tests SHALL read every case and fail naming each one whose
kinds, settings, identity, hash or refusal differ, a kind's
`landing_fix` and `max_landing_fixes` among them (65, 87; core.36).

#### Scenario: Every kinds case is answered as it says
- **WHEN** each kinds case of the pack is read by the kinds crate
- **THEN** every declaration reads into the kinds and settings its case expects, every package into its kind, identity and hash, and every lock into its entries, or each is refused naming the fields its case expects

#### Scenario: A stage with two deliverables (S12)
- **WHEN** a case's declaration gives a stage `deliverables = ["commits", "tasks"]`
- **THEN** the case expects the refusal naming that stage's `deliverables`, and the crate gives it

#### Scenario: A kind that lands with no stages and its two neighbours
- **WHEN** one case's declaration gives `train` `lands = true` and `stages = []`, a second gives a kind `stages = []` with `lands` left out, and a third gives a kind `lands = true` with `stages` left out
- **THEN** the first expects `train` at version 1 with no stages, the second and third each the refusal naming that kind's `stages`, and the crate gives each

#### Scenario: A kind that names its fix, and one with stages that may not
- **WHEN** one case's declaration gives `train` `lands = true`, `stages = []`, `landing_fix = "acme/fix@1"` and `max_landing_fixes = 2`, a second gives `bump` one stage, `lands = true`, `landing_fix = "acme/fix@1"` and `max_landing_fixes = 2`, and a third holds a package whose one file is a `kind.toml` declaring `train` as the first does, held at `acme/train@1`
- **THEN** the first expects `train` at version 1 with no stages, `landing_fix` `acme/fix@1` and `max_landing_fixes` 2; the second the refusal naming `kinds.bump.landing_fix` and then `kinds.bump.max_landing_fixes`; the third the identity `acme/train@1`, the hash of that one file and `train` with `landing_fix` `acme/fix@1` and `max_landing_fixes` 2; and the crate gives each

#### Scenario: A landing fix that is no identity is a case of its own
- **WHEN** a case's declaration gives `train` `lands = true`, `stages = []` and `landing_fix = "fix"`
- **THEN** the case expects the refusal naming `kinds.train.landing_fix`, its reason holding `is no identity`, and the crate gives it

#### Scenario: A case whose kind differs in its fix is named
- **WHEN** a case expects a kind with `landing_fix = "acme/fix@1"` and the kind read names `acme/other@1`, or expects a kind with no `max_landing_fixes` and the kind read names 2
- **THEN** the crate's tests give a difference naming the case, the kind's `landing_fix` or `max_landing_fixes` read and the one the case expects

#### Scenario: Settings for a kind declared elsewhere
- **WHEN** a case's declaration gives `change` an `agents` table and no stages, beside `bump` with an `agents` table and stages
- **THEN** the case expects `bump` with no section unread and settings for `change`, and the crate gives them

#### Scenario: flume's change@2 (S10)
- **WHEN** a case's declaration gives `change` at version 2 with `construct`, `code` and `verify`, its `code` delivering `tasks` with `repeat = "per-task-group"`
- **THEN** the case expects `change@2` with `code` repeating per task group and the other two stages not, and the crate gives it, the same twice

#### Scenario: A misspelt field of the case
- **WHEN** a kinds case names `kind` in place of `expect`
- **THEN** reading it fails, naming the case and the field

#### Scenario: A case of more than one form
- **WHEN** a kinds case holds both a `declaration` and a `lock`
- **THEN** reading it fails, naming the case and saying it holds one of a declaration, a package and a lock

### Requirement: A kind's agents table reads with the kind
A kind's `agents` table SHALL read with the kind: every key of it but
`stages` as the settings for every stage's agents, and each
`agents.stages.<stage>` table as the settings for that stage's agents,
all as written (52, C.4). A kind with no `agents` table SHALL read with
none. A stage's own `agents` SHALL read beside it as before (53). An
`agents` table, its `stages` table, or a stage's table there, that is
not a table SHALL be refused naming the field (57).

#### Scenario: A kind's agents table for every stage and for one
- **WHEN** a kind declares `[kinds.bump.agents]` with `program`, `model`, `instructions` and `env`, and `[kinds.bump.agents.stages.review]` with `model = "opus"`
- **THEN** the kind reads with those four settings for every stage, `model = "opus"` for `review`, and no section unread

#### Scenario: An inline agents table
- **WHEN** a kind declares `agents = { model = "haiku" }`
- **THEN** it reads as the same table written as a header would

#### Scenario: A stage's own agents beside the kind's
- **WHEN** a kind declares an `agents` table and its stage `code` declares `agents = [{ model = "haiku" }]`
- **THEN** both read, the kind's with the kind and the stage's with the stage

#### Scenario: An agents table of the wrong shape is refused
- **WHEN** a kind declares `agents = ["claude"]`, `agents = 3`, `agents.stages = 3` or `agents.stages.code = "opus"`
- **THEN** the declaration is refused naming that field

### Requirement: A kind's table holding agents and no stages gives settings
A `[kinds.<kind>]` table holding `agents` and none of `version`,
`branch`, `starts_unready`, `lands`, `lands_as`, `stages`,
`landing_fix`, `max_landing_fixes`, `change_reader` and `elaboration`
SHALL declare no kind: it SHALL be returned apart from the kinds as
settings given to a kind of that name, its `agents` read as a kind's are
and every other key returned unread, and SHALL never be refused as a
kind with no stage (57, C.4).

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

#### Scenario: Agents beside a change reader with no stages
- **WHEN** a kind's table holds `[kinds.propose.agents]` with `model = "opus"` and `change_reader = "openspec"`, and no `stages`
- **THEN** the declaration is refused naming `kinds.propose.stages`, with the reason that a kind declares its stages, and gives no settings for `propose`

#### Scenario: Agents beside a lands_as with no stages
- **WHEN** a kind's table holds an `agents` table and `lands_as = "feat"`, and no `stages`
- **THEN** the declaration is refused naming that kind's `stages`, and gives no settings for it

### Requirement: A stage reads whether it repeats per task group
A stage's `repeat` SHALL read with the stage: `per-task-group`, worked
one group of its change's tasks at a time, the one value the format
gives it, and none when left out (53, C.4). How a reader works a
repetition SHALL be left to the reader (58).

#### Scenario: A stage that repeats per task group
- **WHEN** a stage delivering `tasks` declares `repeat = "per-task-group"`, and the kind's other stages declare no `repeat`
- **THEN** that stage reads repeating per task group, with no section unread, and every other stage reads with no `repeat`

#### Scenario: The spelling reads back
- **WHEN** a stage's `repeat` reads as per task group
- **THEN** it is spelled `per-task-group`, as the declaration wrote it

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

### Requirement: A kind's key is a name
`read-kinds` SHALL refuse a kind's table, or a table of settings, under
a key that is not one or more ASCII letters, digits, `_` and `-`,
naming the field by its key as TOML quotes it, and SHALL return no kind,
so every kind it reads has an identity (57, 88; C.4 as amended at
blueprints 361a599; record 0004).

#### Scenario: A kind under a key that is not a name
- **WHEN** a declaration holds `[[kinds."a/b".stages]]` with a name, a prompt and `deliverables = ["commits"]`
- **THEN** it is refused naming `kinds."a/b"`, the reason saying a kind's name is one or more ASCII letters, digits, `_` and `-`

#### Scenario: Settings under a key that is not a name
- **WHEN** a declaration holds `[kinds."review@2".agents]` with `model = "opus"`, beside a kind `bump` it declares
- **THEN** it is refused naming `kinds."review@2"`, and returns no kind

#### Scenario: Names of every allowed character
- **WHEN** a declaration declares `code_review`, `review-2` and `R2`
- **THEN** it reads with all three kinds

### Requirement: The pack holds package and lock cases
A package's case SHALL hold the package's files, and its links where it
has any, written in the case, the identity it is held at, and a lock to
check it against where it names one; and either its kind with its
identity and content hash, or the refusal. A lock's case SHALL hold the
lock and either its identities with their hashes, or the refusal (C.7
as amended at blueprints 361a599). The pack SHALL hold a case citing
each of 88 to 93.

#### Scenario: A package laid out in two folders (S17)
- **WHEN** the kinds crate's tests read a package's case
- **THEN** they lay its files and links out in two folders at different paths, read each at the case's identity, and fail naming the case where the two answers differ or either differs from the case's

#### Scenario: The cases the statement gives
- **WHEN** the pack's kinds cases are listed
- **THEN** they hold flume's change@1 and change@2 each read as a package of its own (S10); a prompt named `../prompts/code.md` refused, the same package with the prompt inside it read, and its prompt a link to another file inside it refused naming the link (S17); a package changed by a byte refused against a lock naming the kind and both hashes (S18); a package held at another version refused naming both identities; a lock read with two versions of a kind; a lock recording one identity twice refused; and a declaration naming a kind by a key that is not a name refused naming it

#### Scenario: The cases cite 88 to 93
- **WHEN** the clauses the kinds cases cite are gathered
- **THEN** each of 88, 89, 90, 91, 92 and 93 is among them

### Requirement: A kind that lands with no stages may name its landing fix and its bound
A kind SHALL read `landing_fix`, the kind a place runs when the merge
queue sends its branch back, and `max_landing_fixes`, how many landing
fixes it runs before its place waits on its caller, and SHALL return
neither among its sections (52 and C.4 as amended at blueprints 8eec6dd;
record 0005). Which kind `landing_fix` names, and what that kind holds,
SHALL be the reader's to say (58, 89; core.32).

#### Scenario: A kind that lands with no stages names its fix
- **WHEN** a declaration holds `[kinds.train]` with `branch = "train"`, `lands = true`, `stages = []`, `landing_fix = "acme/fix@1"` and `max_landing_fixes = 2`
- **THEN** the read holds one kind, `train`, at version 1, landing, with no stages, its `landing_fix` the identity `acme/fix@1` spelling back as written, with source `acme`, name `fix` and version 1, its `max_landing_fixes` 2, and no section unread

#### Scenario: A fix and its bound left out are returned left out
- **WHEN** a kind declares `lands = true` and `stages = []` and neither `landing_fix` nor `max_landing_fixes`
- **THEN** it reads with both left out, and no value stands in for either

#### Scenario: A bound without a fix
- **WHEN** a kind that lands with no stages declares `max_landing_fixes = 0` and no `landing_fix`
- **THEN** it reads with `max_landing_fixes` 0 and `landing_fix` left out

#### Scenario: The fields' old spellings are sections
- **WHEN** a kind that lands with no stages declares `fix = "fix"` and `max_fixes = 2`
- **THEN** it reads with `landing_fix` and `max_landing_fixes` left out, and `fix` and `max_fixes` returned unread among its sections

### Requirement: A kind's landing fix is an identity with its version and its bound a count
A kind's `landing_fix` SHALL be an identity with its version,
`<source>/<name>@<version>`, each part checked as an identity's is, and
SHALL spell back as written (C.4 as amended at blueprints 8eec6dd;
core.42; record 0005). A kind's `max_landing_fixes` SHALL be an integer
of at least 0. A `landing_fix` that is not a string, or a string that
is no identity with its version, a bare name among them, or a
`max_landing_fixes` that is not such an integer, SHALL be refused naming
the field (57).

#### Scenario: A fix in every form of a kind's name
- **WHEN** four kinds that land with no stages declare `landing_fix = "fix"`, `landing_fix = "fix@2"`, `landing_fix = "acme/fix"` and `landing_fix = "acme/fix@1"`
- **THEN** the declaration is refused naming the `landing_fix` of the first three and not of the fourth, each reason saying it is no identity, the first two that it names no source and the third that it names no version

#### Scenario: A fix or a bound of the wrong shape
- **WHEN** a kind that lands with no stages declares `landing_fix = 3`, `landing_fix = ""`, `landing_fix = "a b"`, `landing_fix = "../fix"` or `landing_fix = "acme/fix@0"`, or `max_landing_fixes = -1`, `max_landing_fixes = "2"` or `max_landing_fixes = 1.5`
- **THEN** the declaration is refused naming that kind's `landing_fix` or `max_landing_fixes` field, a `landing_fix` string that is no identity with a reason saying it is no identity

### Requirement: A kind that lands may declare no stages
A kind that lands and declares `stages = []` SHALL read as a kind with
no stages. Its version, branch, `starts_unready`, `agents` table and
sections SHALL read as any kind's do, and none SHALL be refused because
it has no stages (51, 52 and 57 as amended at blueprints 51b6316).

#### Scenario: A kind that lands with no stages
- **WHEN** a declaration holds `[kinds.train]` with `branch = "train"`, `lands = true` and `stages = []`
- **THEN** the read holds one kind, `train`, at version 1, with branch prefix `train`, landing, with no stages and no section unread

#### Scenario: A kind with no stages holds what any kind holds
- **WHEN** a kind declares `lands = true`, `stages = []`, `version = 2`, `starts_unready = true`, an `agents` table with `model = "opus"`, and `owner = "release"`
- **THEN** it reads at version 2, starting unready, landing, with no stages, the `agents` table as written, and `owner` returned unread

### Requirement: A stage reads its standing instructions and what it makes
A stage SHALL read its standing instructions' path as written (none when
left out, and refused naming the field when it is not a non-empty
string), and the names of what it makes besides its deliverable (none
when left out) (52, 53, 57, 58, C.4).

#### Scenario: A stage reads what it makes
- **WHEN** a stage declares `makes = ["preview", "page"]`, and another stage declares no `makes`
- **THEN** the first reads making `preview` then `page`, with no section unread, and the second making nothing

#### Scenario: A stage reads its standing instructions
- **WHEN** a stage declares `standing = "prompts/bump-code-standing.md"`, and another stage declares no `standing`
- **THEN** the first reads with that path as written, with no section unread, and the second with none

#### Scenario: Standing instructions of the wrong shape
- **WHEN** a stage declares `standing = ""` or `standing = 3`
- **THEN** the declaration is refused naming that stage's `standing` field

### Requirement: A declaration is refused for a kind's stages
A declaration SHALL be refused whole when a kind that does not land has
no stage, or when a kind's table that declares a kind leaves its
`stages` out, whether or not it lands (51, 52 and 57, as amended at
blueprints 51b6316 and 8eec6dd; C.4). A kind's table that gives settings
(57) is no kind with no stage. A `stages = []` beside a `lands` that is
refused SHALL be judged against no `lands`, and not refused a second
time.

#### Scenario: A kind with no stage is refused
- **WHEN** a kind that does not land, one with `lands` left out and another with `lands = false`, declares `stages = []`
- **THEN** the declaration is refused naming each kind's `stages` field, the reason saying a kind that does not land has at least one stage (S12)

#### Scenario: A kind's stages left out are refused, whether it lands or not
- **WHEN** a kind declares `version = 1` and no stages, and another declares `lands = true` and no stages
- **THEN** the declaration is refused naming each kind's `stages` field, the reason saying a kind declares its stages, one or more, or none as `stages = []` where it lands

#### Scenario: Empty stages beside a lands of the wrong shape
- **WHEN** a kind declares `lands = "yes"` and `stages = []`
- **THEN** the one refusal names that kind's `lands` and not its `stages`

### Requirement: A declaration is refused for a stage that breaks the format
A declaration SHALL be refused whole when a stage has no name or no
prompt, when a stage repeats per task group and does not deliver tasks,
when two stages of one kind share a name, or when an `on_fail` names no
stage of its kind (51, 52 and 57, as amended at blueprints 51b6316 and
8eec6dd; C.4).

#### Scenario: A stage with no prompt is refused
- **WHEN** the second stage of `bump` has a name and no prompt
- **THEN** the declaration is refused naming `kinds.bump.stages[1].prompt`

#### Scenario: A send-back naming no stage of its kind is refused
- **WHEN** a stage of `bump` declares `on_fail = "deploy"` and `bump` has no stage named `deploy`
- **THEN** the declaration is refused naming that stage's `on_fail` field

#### Scenario: Two stages of one kind share a name
- **WHEN** two stages of one kind are both named `code`
- **THEN** the declaration is refused naming the second one's `name` field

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

### Requirement: A declaration is refused for a kind with stages that names its landing fix
A declaration SHALL be refused whole when a kind with stages names its
landing fix, `landing_fix`, or how many landing fixes it runs,
`max_landing_fixes`, whether or not it lands (51, 52 and 57, as amended
at blueprints 51b6316 and 8eec6dd; C.4). These SHALL be judged against
the kind's stages only where they read as one or more stages: where
`stages` is left out, is `[]` on a kind that does not land, or is not an
array of tables, `stages` is named and neither is refused for the kind's
stages.

#### Scenario: A kind with stages that names its fix is refused
- **WHEN** a kind that lands, and another that does not, each with one stage `code` delivering commits, declare `landing_fix = "acme/fix@1"` and `max_landing_fixes = 2`
- **THEN** the declaration is refused naming each kind's `landing_fix` and then its `max_landing_fixes`, each reason saying only a kind that lands with no stages names it

#### Scenario: A fix beside stages already refused
- **WHEN** a kind declares `lands = true` and `landing_fix = "acme/fix@1"` and leaves `stages` out, and another declares `stages = []`, `landing_fix = "acme/fix@1"` and `max_landing_fixes = 2` and does not land
- **THEN** the refusal names each kind's `stages` once, and neither kind's `landing_fix` or `max_landing_fixes`

### Requirement: weir check lists a kind that lands with no stages and its landing fix
`weir check` SHALL list a kind that lands with no stages with the line
`  lands with no stages` after it (51). Below that it SHALL print the
line `  landing fix <identity>` where the kind names its landing fix,
the identity as written, and `  landing fixes at most <n>` where it
names its bound. Neither line SHALL be printed where its field is left
out (52).

#### Scenario: A kind that lands with no stages is listed
- **WHEN** `weir check` is given a file declaring `train` with `lands = true` and `stages = []`
- **THEN** it prints `train@1` and then `  lands with no stages`, and exits 0

#### Scenario: A kind that names its fix is listed
- **WHEN** `weir check` is given a file declaring `train` with `lands = true`, `stages = []`, `landing_fix = "acme/fix@1"` and `max_landing_fixes = 2`
- **THEN** it prints `train@1`, `  lands with no stages`, `  landing fix acme/fix@1` and `  landing fixes at most 2`, in that order, and exits 0

### Requirement: A kinds case of the wrong shape fails its read

A field the case format does not name SHALL fail a kinds case's read,
naming the case and the field.

#### Scenario: A misspelt field of the case
- **WHEN** a kinds case names `kind` in place of `expect`
- **THEN** reading it fails, naming the case and the field

#### Scenario: A case of more than one form
- **WHEN** a kinds case holds both a `declaration` and a `lock`
- **THEN** reading it fails, naming the case and saying it holds one of a declaration, a package and a lock

### Requirement: A declaration's kinds case expects its kinds or its refusal

A declaration's case SHALL hold the declaration, written in the case,
and SHALL expect one of two answers: the kinds it reads into, with the
sections returned unread and the names of the kinds it gives settings to
without declaring them beside them; or the refusal, each field named
with a phrase its reason holds (C.4; C.7).

#### Scenario: Settings for a kind declared elsewhere
- **WHEN** a case's declaration gives `change` an `agents` table and no stages, beside `bump` with an `agents` table and stages
- **THEN** the case expects `bump` with no section unread and settings for `change`, and the crate gives them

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

### Requirement: The pack's kinds cases cite each of 51 to 58

The pack SHALL hold a kinds case citing each of 51 to 58, among them
flume's own declaration read twice the same, and flume's change@2 read
twice the same with its code stage repeating (S10), and an elaboration
kind read with its section returned unread (S11).

#### Scenario: flume's change@2 (S10)
- **WHEN** a case's declaration gives `change` at version 2 with `construct`, `code` and `verify`, its `code` delivering `tasks` with `repeat = "per-task-group"`
- **THEN** the case expects `change@2` with `code` repeating per task group and the other two stages not, and the crate gives it, the same twice

### Requirement: The pack's kinds cases hold S12, settings beside a kind and a repeat refused

Among its kinds cases citing 51 to 58, the pack SHALL hold a stage with
two deliverables, and a kind that does not land declaring no stage, each
refused naming the field (S12); a kind's `agents` table beside settings
given to a kind declared elsewhere (52, 57); and a `repeat` on a stage
of commits refused naming the field (57).

#### Scenario: A stage with two deliverables (S12)
- **WHEN** a case's declaration gives a stage `deliverables = ["commits", "tasks"]`
- **THEN** the case expects the refusal naming that stage's `deliverables`, and the crate gives it

### Requirement: The pack's kinds cases hold a kind that lands with no stages and one that leaves its stages out

Among its kinds cases citing 51 to 58, the pack SHALL hold a kind that
lands declaring `stages = []`, read with no stages, and a kind that
lands with its `stages` left out, refused naming the field (51, 57 as
amended at blueprints 51b6316).

#### Scenario: A kind that lands with no stages and its two neighbours
- **WHEN** one case's declaration gives `train` `lands = true` and `stages = []`, a second gives a kind `stages = []` with `lands` left out, and a third gives a kind `lands = true` with `stages` left out
- **THEN** the first expects `train` at version 1 with no stages, the second and third each the refusal naming that kind's `stages`, and the crate gives each

### Requirement: The pack's kinds cases hold a kind's landing fix

Among its kinds cases citing 51 to 58, the pack SHALL hold a kind that
lands with no stages naming its landing fix and its bound, read with
both, as a declaration and as a package; a kind with stages naming both,
refused naming each; and a landing fix that is no identity, refused
naming it (52, 57 and 89 as amended at blueprints 8eec6dd).

#### Scenario: A landing fix that is no identity is a case of its own
- **WHEN** a case's declaration gives `train` `lands = true`, `stages = []` and `landing_fix = "fix"`
- **THEN** the case expects the refusal naming `kinds.train.landing_fix`, its reason holding `is no identity`, and the crate gives it

### Requirement: Settings given to a kind are left to the reader to join
Whether a stage that settings given to a kind name exists, and which
declaration the settings join, SHALL be left to the reader (58).

#### Scenario: Settings for a kind the declaration does not declare
- **WHEN** a declaration holds `[kinds.change.agents]` with `model = "sonnet"` and `[kinds.change.agents.stages.verify]` with `model = "opus"`, beside a kind `tidy` it declares
- **THEN** it reads with the one kind `tidy`, and settings for `change`: `model = "sonnet"` for every stage and `model = "opus"` for `verify`

### Requirement: A table holding stages or a landing fix is a kind and never settings
A `[kinds.<kind>]` table that holds `stages`, `stages = []` among them,
or `landing_fix` or `max_landing_fixes`, SHALL be read as a kind and
never as settings (57 as amended at blueprints 51b6316 and 8eec6dd).

#### Scenario: Agents beside stages declared as none
- **WHEN** a kind's table holds `[kinds.train.agents]` with `model = "opus"`, `lands = true` and `stages = []`
- **THEN** it reads as the kind `train` with no stages and that `agents` table, and gives no settings for `train`

#### Scenario: Agents beside a fix with no stages
- **WHEN** one kind's table holds `[kinds.train.agents]` with `model = "opus"` and `landing_fix = "acme/fix@1"`, and another's holds `[kinds.yard.agents]` with `model = "opus"` and `max_landing_fixes = 2`, neither with `stages`
- **THEN** the declaration is refused naming `kinds.train.stages` and `kinds.yard.stages`, each with the reason that a kind declares its stages, and gives no settings for either

### Requirement: A landing fix and its bound left out are returned left out
A kind's `landing_fix` and `max_landing_fixes` each left out SHALL be
returned left out, with no default, and either SHALL read without the
other (58).

#### Scenario: A fix and its bound left out are returned left out
- **WHEN** a kind declares `lands = true` and `stages = []` and neither `landing_fix` nor `max_landing_fixes`
- **THEN** it reads with both left out, and no value stands in for either

#### Scenario: A bound without a fix
- **WHEN** a kind that lands with no stages declares `max_landing_fixes = 0` and no `landing_fix`
- **THEN** it reads with `max_landing_fixes` 0 and `landing_fix` left out

### Requirement: A landing fix's old spellings are sections
`fix` and `max_fixes` are no fields the format names, and SHALL be
returned among a kind's sections as any such key is (56).

#### Scenario: The fields' old spellings are sections
- **WHEN** a kind that lands with no stages declares `fix = "fix"` and `max_fixes = 2`
- **THEN** it reads with `landing_fix` and `max_landing_fixes` left out, and `fix` and `max_fixes` returned unread among its sections

### Requirement: weir check lists a statechart kind
When the declaration it reads holds a statechart kind, `weir check`
SHALL list it among the kinds in name order with its version, its
title, its landing fix and its bound where it names them, and each
region with its initial state and its states.

#### Scenario: A statechart kind is listed
- **WHEN** `weir check` is given a file declaring the simple kind `bump` and C.4's statechart kind `persona`
- **THEN** it prints `bump@2` with its stages, then `persona@1`, `  title Persona test` and `  region stages from build: build, dropped (final), passed (final), stopped, test`, in that order, and exits 0

### Requirement: A stage reads whether it hibernates
A stage's `hibernate` SHALL read with the stage, `true` or `false` as
written, and SHALL be returned left out when the stage leaves it out,
with no value standing in for it, and never among the stage's sections
(53, 56, 58 and C.4 as amended at blueprints 30dce35).

#### Scenario: A stage reads whether it hibernates
- **WHEN** a kind's three stages declare `hibernate = true`, `hibernate = false` and no `hibernate`
- **THEN** the first reads hibernating, the second not hibernating, and the third with `hibernate` left out, no value standing in for it, and none of the three holds `hibernate` among its sections

### Requirement: Any stage may declare that it hibernates
Any stage MAY declare `hibernate`, whatever its policy, with a
deliverable or none, one that repeats or not, and none SHALL be refused
for it but by its shape. What hibernating means, and what a stage that
leaves it out does, SHALL be left to the reader (53, 58; core.32).

#### Scenario: Any stage may hibernate
- **WHEN** a manual stage with no deliverable, and a stage delivering `tasks` with `repeat = "per-task-group"`, each declare `hibernate = true`
- **THEN** the declaration reads, both stages hibernating, the first manual and the second repeating per task group

### Requirement: A hibernate on a kind's table is a section
On a kind's own table `hibernate` is no field the format names: it SHALL
be returned among the kind's sections and SHALL never be read as its
stages' (53, 56).

#### Scenario: A hibernate on a kind's table is a section
- **WHEN** a kind's table declares `hibernate = true` beside its one stage, which declares no `hibernate`
- **THEN** the kind reads with `hibernate` returned unread among its sections, and its stage with `hibernate` left out

### Requirement: A stage's hibernate that is not a bool is refused
A stage's `hibernate` that is not a bool SHALL be refused naming that
stage's `hibernate` field, with the reason that it must be true or
false, as a field of the wrong shape is, and the declaration SHALL
return no kind (57, C.4 as amended at blueprints 30dce35).

#### Scenario: A hibernate of the wrong shape
- **WHEN** three stages of one kind declare `hibernate = "yes"`, `hibernate = 1` and `hibernate = [true]`
- **THEN** the declaration is refused naming each stage's `hibernate` field in stage order, each reason `must be true or false`, and no kind is returned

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

### Requirement: A kind may name its change reader
A kind SHALL read `change_reader`, the name of the plugin that gives its
change reader, whatever its stages are and whether or not it lands. It
SHALL be returned as written and never among the kind's sections. Which
plugin the name resolves to, and whether a host holds one, SHALL be the
reader's
(a-kind-names-its-change-reader-by-the-plugin-that-gives-it,
weir-resolves-no-kind-name-and-checks-no-agent-setting).

#### Scenario: A kind with stages names its change reader
- **WHEN** a declaration holds `[kinds.propose]` with `change_reader = "openspec"`, `owner = "docs"` and one stage
- **THEN** it reads with the change reader `openspec`, and `owner` alone among its sections

#### Scenario: A kind that lands with no stages names its change reader
- **WHEN** a kind declares `lands = true`, `stages = []` and `change_reader = "openspec"`
- **THEN** it reads landing with no stages, with the change reader `openspec` and no section unread

#### Scenario: A plugin that no host holds
- **WHEN** a kind declares `change_reader = "no-such_plugin2"`
- **THEN** it reads with that name as written

### Requirement: A change reader left out is returned left out
A kind that leaves `change_reader` out SHALL be returned with none, and
no name SHALL stand in for it: a kind that names no change reader reads
no change (a-kind-names-its-change-reader-by-the-plugin-that-gives-it).

#### Scenario: A kind that names no change reader
- **WHEN** a kind declares only its stages
- **THEN** it reads with its change reader left out, and no section unread

### Requirement: A change reader is a plugin's name
A kind's `change_reader` SHALL be a plugin's name written as a string:
one or more ASCII letters, digits, `_` and `-`, as a kind's name and its
source's are. Any other value SHALL be refused naming the field, its
reason saying what a plugin's name is, and the declaration SHALL return
no kind
(a-kind-declaration-is-checked-whole-and-refused-naming-the-field).

#### Scenario: A change reader that is no plugin's name
- **WHEN** kinds with one stage each declare `change_reader = ""`, `change_reader = "open spec"`, `change_reader = "openspec@1"`, `change_reader = "acme/openspec"` and `change_reader = "../plugin-openspec/change-reader.toml"`
- **THEN** the declaration is refused naming each kind's `change_reader` once, each reason saying that a plugin's name is one or more ASCII letters, digits, `_` and `-`

#### Scenario: A change reader that is not a string
- **WHEN** kinds with one stage each declare `change_reader = 3`, `change_reader = ["openspec"]` and `change_reader = { plugin = "openspec" }`
- **THEN** the declaration is refused naming each kind's `change_reader` once, each reason saying that it must be a plugin's name written as a string

#### Scenario: Any text is read or refused by the one rule of a name
- **WHEN** a kind of either format declares any text as its `change_reader`
- **THEN** it reads with that text where the text is one or more ASCII letters, digits, `_` and `-`, and is refused naming that field alone where it is not

### Requirement: The pack's kinds cases hold a change reader
The pack's kinds cases SHALL hold a kind of each format that names its
change reader, read with it; a package of a kind that names one, read
with its identity and its content hash; and a kind of each format whose
`change_reader` is no plugin's name, refused naming the field
(a-kind-names-its-change-reader-by-the-plugin-that-gives-it).

#### Scenario: The cases of a change reader
- **WHEN** the kinds cases `every-field-of-a-kind`, `every-field-of-a-statechart-kind`, `a-package-of-a-kind-that-names-its-change-reader` and `a-change-reader-that-is-no-plugins-name` are read by the kinds crate
- **THEN** the first three each give their kind with the change reader `openspec`, the third also the identity `acme/propose@1` and its content hash, and the fourth the refusal naming the `change_reader` of its simple kind and of its statechart kind

### Requirement: A case whose kind differs in its change reader is named
A kind of either format that a kinds case expects with no `change_reader`
SHALL be one read with none, and a case whose kind differs from the kind
read in its `change_reader` SHALL be named, with the change reader read
and the one the case expects.

#### Scenario: A case whose kind differs in its change reader is named
- **WHEN** one case expects a simple kind with no `change_reader` and the kind read names `openspec`, and another expects a statechart kind with `change_reader = "openspec"` and the kind read names `speckit`
- **THEN** the crate's tests give one difference for each, naming the case, the kind, the change reader read and the one the case expects

### Requirement: A kind gives each key that the format does not name
A simple kind that reads SHALL give its unknown keys: one entry for each
key of its own table and of each stage's that the kind format does not
name, `doc` and `note` among them. The kind's own table SHALL come
first, then its stages in the order written, and the keys of one table
in name order.

#### Scenario: Misspelled keys on a kind and on a stage
- **WHEN** `[kinds.bump]` holds `brnch = "b"` and `doc = "Moves a pin."`, and its second stage holds `polcy = "manual"`
- **THEN** the kind reads, and its unknown keys are `brnch` and `doc` of `kinds.bump` and then `polcy` of `kinds.bump.stages[1]`

#### Scenario: A kind that holds the format's keys alone
- **WHEN** a kind and its stage hold every key that the format names
- **THEN** the kind gives no unknown key

#### Scenario: Any key in any table of a kind
- **WHEN** a key that the format does not name for a table is added to any one table of a kind of either format
- **THEN** the kind reads, and its unknown keys are that key alone, with the path of that table

### Requirement: An unknown key says where it stands and whether it is a table
An unknown key SHALL give the path of the table that holds it, the key as
written, and whether its value is a table. Written out, it SHALL read as
the path of its field, as a refusal names one, with a key that TOML must
quote in quotes. An array of tables SHALL be no table.

#### Scenario: A section for another tool
- **WHEN** a kind holds an `elaboration` table, and beside it `owner = "docs"`
- **THEN** its unknown keys are `elaboration`, a table with no suggestion, and `owner`, no table, both of the kind's own table

#### Scenario: A key that TOML quotes
- **WHEN** the first stage of `bump` holds `"a b" = 1`
- **THEN** the unknown key's key is `a b`, and it is written out as `kinds.bump.stages[0]."a b"`

#### Scenario: An array of tables under a misspelled name
- **WHEN** a kind that has stages holds `[[kinds.bump.stagse]]`
- **THEN** its unknown key `stagse` is no table, and suggests `stages`

### Requirement: An unknown key suggests the closest name of its table
An unknown key SHALL suggest the closest name that the format has for
its table, where one lies within one edit for each three letters of the
key, and at least one edit. An edit adds, drops or changes a letter, or
swaps two neighbours. Of two as close, the first in the format's order
SHALL be given. `elaboration` SHALL be a name of a kind's own table. A
key SHALL never suggest itself, and `doc` and `note` SHALL suggest none.

#### Scenario: Keys that are close to one of the format's
- **WHEN** a stage holds `max_sendbacks`, `quite`, `polcy` or `agent`, or a kind's own table holds `brnch` or a table `elaboraton`
- **THEN** each suggests, in turn, `max_send_backs`, `quiet`, `policy`, `agents`, `branch` and `elaboration`

#### Scenario: Keys that are close to none
- **WHEN** a stage holds `colour`, and a kind's own table holds `owner`, `hibernate`, `doc` and `note`
- **THEN** none of them suggests a key

### Requirement: A renamed key suggests its new name
On the own table of a kind of either format, and on settings given to a
kind, `fix` SHALL suggest
`landing_fix` and `max_fixes` SHALL suggest `max_landing_fixes`.

#### Scenario: A kind that holds the old names
- **WHEN** a kind that lands with no stages holds `fix = "fix"` and `max_fixes = 2`
- **THEN** it reads with no landing fix and no bound, and its unknown keys suggest `landing_fix` and `max_landing_fixes`

### Requirement: Settings given to a kind give their unknown keys
Settings that a declaration gives a kind that it does not declare SHALL
give an unknown key for each key of their table but `agents`, each
suggesting the closest name of a kind's own table in either format. A
key inside `agents` SHALL be no unknown key, since it is the reader's.

#### Scenario: Agents beside misspelled stages
- **WHEN** a declaration holds `[kinds.change.agents]` with `modle = "opus"` and `[[kinds.change.stagse]]`, and no other key of `change`
- **THEN** it reads as settings for `change`, whose one unknown key is `stagse` of `kinds.change`, suggesting `stages`

### Requirement: Reading a kind refuses no unknown key
A key that the format does not name SHALL refuse no declaration, and its
value SHALL be returned as before beside the table that holds it.
Whether a tool refuses an unknown key SHALL be the tool's to say. A
top-level key beside `kinds` SHALL be returned as before and SHALL be on
no kind's list.

#### Scenario: A tool's own table beside a kind with an unknown key
- **WHEN** a declaration holds a `[profiles]` table and a kind `tidy` whose stage holds `colour = 3`
- **THEN** it reads, `profiles` and `colour` are returned as written, and `tidy`'s one unknown key is `colour`
