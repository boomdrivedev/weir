# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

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

### Requirement: A kind's table holding agents and no stages gives settings
A `[kinds.<kind>]` table holding `agents` and none of `version`,
`branch`, `starts_unready`, `lands`, `stages`, `landing_fix`,
`max_landing_fixes`, `change_reader` and `elaboration` SHALL declare no
kind: it SHALL be returned apart from the kinds as settings given to a
kind of that name, its `agents` read as a kind's are and every other key returned unread,
and SHALL never be refused as a kind with no stage (57, C.4).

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
