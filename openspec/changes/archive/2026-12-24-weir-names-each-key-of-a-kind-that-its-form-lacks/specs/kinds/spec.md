# Spec Delta

## ADDED Requirements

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
