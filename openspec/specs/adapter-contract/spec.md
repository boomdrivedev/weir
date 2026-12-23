# adapter-contract Specification

## Purpose
What an adapter tells a host and how it is declared and started: the three kinds of line it prints, the key rule, the offer's fields, its declaration with its configuration's JSON Schema, and the content hash file keys are made from (statement 1 to 12, 72 to 74, C.1).

## Requirements

### Requirement: Every line is exactly one of three

A line SHALL be read as an offer, a cursor or a completion when it is one JSON object holding exactly one of the keys `capture`, `cursor` and `done`; any other line SHALL be refused as malformed, naming its reason (1; C.1; core.5). A top-level key the contract does not name SHALL be ignored, not refused (core.6). A line holding `import` SHALL be refused as malformed, its reason saying an import line is read by a host's import operation and never taken, whatever else it holds (63, 64; C.1).

#### Scenario: One key of three reads as that line
- **WHEN** the lines `{"capture": {…}}`, `{"cursor": "2026-10-17T04:30:05Z"}` and `{"done": {"listed": 14, "failed": []}}` are read
- **THEN** they read as an offer, a cursor and a completion, in that order

#### Scenario: A line with none or two of the keys is malformed
- **WHEN** the line `{"cursor": "a", "done": {"listed": 0, "failed": []}}` is read, and then `{"note": 1}`, and then `not json`
- **THEN** each is refused as malformed with a reason naming what it lacks or holds twice

#### Scenario: An unknown top-level key is ignored
- **WHEN** the line `{"cursor": "c1", "trace": "x"}` is read
- **THEN** it reads as the cursor `c1`

#### Scenario: An import line is not an adapter's line
- **WHEN** the line `{"import": {…}}` is read, and then `{"import": {…}, "capture": {…}}`
- **THEN** each is refused as malformed, the reason naming it an import line for a host's import operation, and `take` names it among the run's refusals and goes on to the next line

### Requirement: An offer carries a key, a source and an event time

An offer SHALL be read only when it holds `key`, `source` and `event_at`, the event time in RFC 3339 with its offset; `title`, `url`, `raw`, `excerpt`, `facts`, `soaks` and `wait` are optional, `facts` an object of the facts its source states, each spelled as C.9 spells it, and a field the contract does not name SHALL be ignored (2, 5, 13; C.1, C.9; core.6). The event time SHALL be kept as offered.

#### Scenario: A missing required field refuses the offer
- **WHEN** an offer holds a key and a source but no `event_at`
- **THEN** it is refused, naming `event_at` as missing

#### Scenario: An event time without its offset refuses the offer
- **WHEN** an offer's `event_at` is `2026-10-10T14:02:11`
- **THEN** it is refused, naming `event_at` as not an RFC 3339 time with an offset

#### Scenario: The event time is kept as offered
- **WHEN** an offer's `event_at` is `2026-10-10T16:02:11+02:00`
- **THEN** the offer read holds `2026-10-10T16:02:11+02:00`, unchanged

#### Scenario: An offer's facts are read
- **WHEN** an offer's `facts` is `{"level": "patch", "attendee": ["dana@acme.com"]}`
- **THEN** the offer read holds the stated facts `attendee` and `level` with those values

#### Scenario: An offer stating a fact C.9 does not spell
- **WHEN** an offer's `facts` is `{"says": "request"}`
- **THEN** it is refused, naming `facts.says` and the offer's key

### Requirement: A key names nothing in an inbox but its own capture

A key SHALL be one or more `/`-separated segments, and SHALL be refused when it starts with `/`; when a segment is empty, `.` or `..`; when a segment is the name of a file the inbox's layout places, `capture.rec`, `signals.rec`, `moves.rec`, `item.rec`, `brief.md` or `sends.rec`, since each segment is a folder; or when its first segment is `captures`, `moves` or `items` (3, 4; C.1; C.2; core.7).

#### Scenario: A key that reaches another root is refused
- **WHEN** keys `moves/x`, `captures/x`, `items/x`, `/release/x` and `release/../x` are checked
- **THEN** each is refused, naming the rule it breaks

#### Scenario: A key that names another key's place is refused
- **WHEN** keys `release//x`, `release/x/`, `release/./x` and the empty key are checked
- **THEN** each is refused, naming the rule it breaks

#### Scenario: A key that names a file of the layout is refused
- **WHEN** keys `release/capture.rec`, `release/x/signals.rec`, `capture.rec`, `deploy/moves.rec`, `deploy/item.rec`, `deploy/brief.md` and `deploy/sends.rec` are checked
- **THEN** each is refused, naming the segment and the file it would stand where

#### Scenario: A key of plain segments is taken
- **WHEN** the key `release/mise/2026.10.10` is checked
- **THEN** it is taken, with the segments `release`, `mise`, `2026.10.10`

### Requirement: An own excerpt holds every field of a signal

An offer's `excerpt` SHALL hold `text`, non-empty; `kind`, one of `constraint`, `ask`, `question`, `commitment`, `reaction`; `asserted_by`; `assertion`; `subjects` and `argues_with`, each a list that may be empty; and `position`. An offer whose excerpt lacks any of them, or holds an empty text or another kind, SHALL be refused naming the field (7, 13, 25; C.1).

#### Scenario: An excerpt with no text is refused
- **WHEN** an offer's excerpt holds every field but `text` is empty
- **THEN** the offer is refused, naming `excerpt.text`

#### Scenario: An excerpt of an unknown nature is refused
- **WHEN** an offer's excerpt has `kind` `"opinion"`
- **THEN** the offer is refused, naming `excerpt.kind`

#### Scenario: An excerpt with empty lists is taken
- **WHEN** an offer's excerpt holds every field and `subjects` and `argues_with` are `[]`
- **THEN** the offer is read with its own excerpt

### Requirement: Raw material is named inside the raw place

Each path in an offer's `raw` SHALL be relative to the raw place, and an offer naming a path that is absolute, holds a `..` segment, or resolves outside the raw place SHALL be refused naming the path (6; C.1).

#### Scenario: A raw path outside the raw place is refused
- **WHEN** an offer's `raw` is `["../elsewhere.md"]`
- **THEN** the offer is refused, naming `../elsewhere.md`

### Requirement: A cursor is opaque and a completion counts the listing

A cursor SHALL be a string kept as given and never parsed or compared (8; core.9). A completion SHALL hold `listed`, a count, and `failed`, each entry with `what` and `why` (9).

#### Scenario: A cursor is kept byte for byte
- **WHEN** the line `{"cursor": "page=3&since=2026-10-17"}` is read
- **THEN** the cursor read is `page=3&since=2026-10-17`, unchanged

#### Scenario: A completion lacking a failure's why is malformed
- **WHEN** the line `{"done": {"listed": 2, "failed": [{"what": "x"}]}}` is read
- **THEN** it is refused as malformed, naming `done.failed[0].why`

### Requirement: Lines are written as the host reads them

An offer, a cursor or a completion SHALL be written as one line of JSON with no newline inside it, which reads back as the same line (C.1; core.34).

#### Scenario: A written offer reads back the same
- **WHEN** an offer with an own excerpt whose text holds several lines is written and the result read
- **THEN** the written form is one line, and the line read equals the offer written

### Requirement: An adapter's declaration is read whole

A declaration SHALL be a TOML table `[adapter.<name>]` holding `command`, a non-empty list of strings; `config`, the path of a JSON Schema beside the declaration; and `secrets`, a list of names. A declaration missing a field, or holding one of the wrong shape, SHALL be refused naming the field (11, 72; C.1).

#### Scenario: A declaration is read
- **WHEN** `[adapter.meetings]` with `command = ["meetings", "capture"]`, `config = "config.schema.json"` and `secrets = ["MEETINGS_TOKEN"]` is read
- **THEN** the declaration of `meetings` holds that command, that schema path and that one secret name

#### Scenario: A declaration with no command is refused
- **WHEN** `[adapter.x]` holds `config` and `secrets` but no `command`
- **THEN** it is refused, naming `adapter.x.command`

### Requirement: A configuration is checked against its JSON Schema

An adapter's configuration SHALL be checked against the JSON Schema its declaration names, as draft 2020-12, without fetching anything a schema refers to; a configuration that fails SHALL be refused naming each place it fails (11; section 10, question 8; record 0002).

#### Scenario: A configuration missing a required property is refused
- **WHEN** the schema requires the property `folder` and the configuration is `{}`
- **THEN** the configuration is refused, naming `folder`

#### Scenario: A configuration that fits is taken
- **WHEN** the schema requires `folder`, a string, and the configuration is `{"folder": "/tmp/drop"}`
- **THEN** the configuration is taken

### Requirement: A run is started from the declaration alone

The command line a run is started with SHALL be the declaration's command followed by `--raw-dir <dir>` and, when a cursor is kept, `--cursor <cursor>`; its environment SHALL name `CAPTURE_CONFIG` and each declared secret by its declared name, and carry no secret's value (11, 12, 73; C.1; core.3).

#### Scenario: A run with a cursor
- **WHEN** a run of `meetings` is formed with raw place `/r/1` and cursor `c9`
- **THEN** its command line is `meetings capture --raw-dir /r/1 --cursor c9` and its environment names `CAPTURE_CONFIG` and `MEETINGS_TOKEN`

#### Scenario: A first run has no cursor
- **WHEN** a run of `meetings` is formed with raw place `/r/1` and no cursor
- **THEN** its command line ends `--raw-dir /r/1`

### Requirement: The content hash is sha256

The content hash of a file's bytes SHALL be their sha256 as 64 lowercase hexadecimal digits, the same for the same bytes whatever the file's name (61, 62; C.6; core.34).

#### Scenario: Known bytes hash as sha256
- **WHEN** the bytes `abc` are hashed
- **THEN** the hash is `ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad`

### Requirement: An offer's soaks name each installation and its soak's start

An offer's `soaks` SHALL be an object whose each key is an installation's name, a text that is not empty, and whose each value is the start of that installation's soak of the version, an RFC 3339 date-time with its offset. A `soaks` that is not such an object, or names an installation with no name, SHALL refuse the offer naming `soaks`, and a start that is no such time naming `soaks.<installation>` (a-soak-names-an-installation-and-a-duration-in-timber-and-weir).

#### Scenario: An offer's soaks are read
- **WHEN** an offer's `soaks` is `{"production": "2026-12-14T09:00:00Z", "staging east": "2026-12-13T04:00:00-05:00"}`
- **THEN** the offer read holds the soak of `production` from 2026-12-14T09:00:00Z and of `staging east` from 2026-12-13T09:00:00Z

#### Scenario: An offer's soaks out of their form
- **WHEN** an offer's `soaks` is `["production"]`, `{"": "2026-12-14T09:00:00Z"}`, `{"production": "2026-12-14T09:00:00"}`, `{"production": "2026-12-14"}` or `{"production": 1765702800}`
- **THEN** each offer is refused with its key, naming `soaks`, `soaks`, `soaks.production`, `soaks.production` and `soaks.production`, in that order

### Requirement: An offer names the wait it answers

An offer's `wait` SHALL be an object of `rule`, a rule's name as a policy spells it, and `signal`, the signal that waits, `<key>#<n>`, its key by the key rule and `<n>` a whole number from 1. A `wait` that is not an object SHALL refuse the offer naming `wait`, and a missing or misspelled part naming `wait.rule` or `wait.signal`. An offer that names a wait and holds an own excerpt SHALL be refused naming `excerpt` (a-rules-soak-waits-as-a-row-in-millpond).

#### Scenario: An offer's wait is read
- **WHEN** an offer's `wait` is `{"rule": "after-production", "signal": "release/x/1.4.1#1"}`
- **THEN** the offer read answers the wait of the signal `release/x/1.4.1#1` on the rule `after-production`

#### Scenario: An offer's wait out of its form
- **WHEN** an offer's `wait` is `"after-production"`, `{"signal": "release/x/1.4.1#1"}`, `{"rule": "After_Production", "signal": "release/x/1.4.1#1"}`, `{"rule": "after-production", "signal": "release/x/1.4.1"}`, `{"rule": "after-production", "signal": "release/x/1.4.1#0"}` or `{"rule": "after-production", "signal": "moves/x#1"}`
- **THEN** each offer is refused with its key, naming `wait`, `wait.rule`, `wait.rule`, `wait.signal`, `wait.signal` and `wait.signal`, in that order

#### Scenario: An offer that answers a wait with an own excerpt
- **WHEN** an offer names a wait and holds an own excerpt
- **THEN** it is refused with its key, naming `excerpt`

### Requirement: A declaration can name the store whose news runs its adapter

An adapter's declaration MAY hold `news`, the name of the tool's store whose news runs the adapter: 1 to 32 lowercase letters and digits, starting with a letter. A declaration that leaves it out SHALL be read with none. A `news` that is not such a name SHALL refuse the declaration, naming `adapter.<name>.news`. The field SHALL change nothing of the command line or the environment that a run is started with.

#### Scenario: A declaration that names a store
- **WHEN** `[adapter.versions]` with `command = ["versions", "capture"]`, `config = "config.schema.json"`, `secrets = []` and `news = "notes"` is read
- **THEN** the declaration of `versions` holds the news of `notes`

#### Scenario: A declaration that names no store
- **WHEN** a declaration with `command`, `config` and `secrets` and no `news` is read
- **THEN** it is read, with no news

#### Scenario: A news out of its form
- **WHEN** `[adapter.x]` holds, beside its three fields, `news` as `""`, `"Notes"`, `"notes_local"`, `"7notes"`, a name of 33 letters, `["notes"]` or `true`
- **THEN** each is refused, naming `adapter.x.news`

#### Scenario: A run of an adapter with news
- **WHEN** a run is formed from two declarations that differ only in their `news`
- **THEN** the two runs have the same command line and the same environment
