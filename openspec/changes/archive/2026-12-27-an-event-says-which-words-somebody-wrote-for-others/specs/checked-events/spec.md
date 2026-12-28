# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: Only a store that never syncs may hold a path`
- TO: `### Requirement: Only a store that never syncs may name a field for a path`

## MODIFIED Requirements

### Requirement: An event that holds a secret is refused

weir SHALL refuse an event where any text of its arguments, at any depth, or any key of an object in them holds a secret, as `clean-words` finds one. The refusal SHALL name the event, the field and the line on which the first secret opens, counted from 1 in the text or the key that holds it, and SHALL say that it holds a secret.

#### Scenario: A secret in a field
- **WHEN** a tool commits `v1.NoteWritten` whose `text` holds a token after an issuer's prefix
- **THEN** weir refuses it, naming `v1.NoteWritten`, the field `/text` and that it holds a secret, and the store holds no event of the commit

#### Scenario: A secret inside a list
- **WHEN** the second item of a list `lines` in an event's arguments holds a token
- **THEN** weir refuses the event, naming the field `/lines/1`

#### Scenario: A secret as a key
- **WHEN** a map `labels` in an event's arguments has a token as a key
- **THEN** weir refuses the event, naming the field `/labels`, and the refusal does not hold the key

#### Scenario: A secret on a later line
- **WHEN** a tool commits `v1.NoteWritten` whose `text` has three lines, with a token in the third
- **THEN** weir refuses it, naming the field `/text` and the line 3, and the refusal does not hold the token

### Requirement: An event that holds a path of the computer is refused

weir SHALL refuse an event where any text of its arguments, at any depth, or any key of an object in them holds a path of the computer, as `clean-words` finds one for the field, but in a field that its tool names for a path or for words that somebody wrote for others. The refusal SHALL name the event and the field and SHALL say that it holds a path.

#### Scenario: A path in a field
- **WHEN** a tool commits `v1.NoteWritten` whose `text` holds an absolute path
- **THEN** weir refuses it, naming `v1.NoteWritten`, the field `/text` and that it holds a path of the computer

#### Scenario: Cleaned words
- **WHEN** a tool cleans words that hold an absolute path and a token, and commits `v1.NoteWritten` with them as its `text`
- **THEN** the store holds the note

### Requirement: A tool names the folders that it knows

A tool SHALL be able to name folders of the computer at the opening of a store. weir SHALL refuse an event that holds one of them, wherever it stands in a text or a key, but in a field that the tool names for a path or for words that somebody wrote for others. One of a single name SHALL count only as a whole: where a word can begin before it, as `clean-words` says for the field, and its name ends behind it.

#### Scenario: A known folder of one name
- **WHEN** a tool names the folder `/root`, and commits an event whose `text` holds `fix/root-cause`, and one whose `text` holds `@/root`
- **THEN** the store holds the first, and weir refuses the second, naming the field `/text`

#### Scenario: A known folder behind a mark
- **WHEN** a tool names the folder `/srv/someone`, and commits an event whose `text` holds `-I/srv/someone/inc`
- **THEN** weir refuses it, naming the field `/text` and that it holds a path of the computer

### Requirement: No refusal holds a value

The text and the debug form of each refusal of an event SHALL hold the event's name, the field, the reason and, for a secret, its line, and no part of any argument's value or of a key that is refused. Where a key on the way to the field holds a secret, a path of the computer or a folder that the tool names, the refusal SHALL give the place of the object that has the key.

#### Scenario: A secret beside a key that is a path
- **WHEN** a tool names the map `/labels` for a path, and commits an event whose `labels` has a path as a key with a token as its value
- **THEN** weir refuses it, naming the field `/labels`

#### Scenario: A refusal beside a key that holds a known folder
- **WHEN** a tool names the map `/labels` for a path and the folder `/srv/someone`, and an event's `labels` has the key `-I/srv/someone/inc` with a token as its value, or with one that the store's check refuses
- **THEN** each refusal names the field `/labels`

#### Scenario: Any refused event
- **WHEN** a property test puts a token or a path at any place of an event's arguments, as a text or as a key, and holds the event to weir's check
- **THEN** the check refuses it, and neither the refusal's text nor its debug form holds the token or the path

## ADDED Requirements

### Requirement: A tool names the fields of words that somebody wrote for others

A tool SHALL be able to name the fields that hold words that a person or an agent wrote for others, in a store that syncs too. weir SHALL refuse no path there, a folder that the tool knows among them, and SHALL keep the words as they came.

#### Scenario: Words that name paths
- **WHEN** a tool that knows the folder `/srv/someone` names `/text` of an event so, and commits the event with a `text` of many lines that hold `/health`, `~/notes`, a path under `/Users/` and `-I/srv/someone/inc`
- **THEN** the store holds the event, and gives the text back byte for byte

#### Scenario: Written words in a store that syncs
- **WHEN** a tool opens a store with a way to sync, names a field so, and commits an event with a path of a person's computer in it
- **THEN** the store opens and holds the event, and the store's object gets it with the path as it was

#### Scenario: A path in what the tool writes by itself
- **WHEN** a tool names `/text` of an event so, and commits the event with `/health` in `/folder`
- **THEN** weir refuses it, naming the field `/folder` and that it holds a path of the computer

#### Scenario: Each item of a list
- **WHEN** a tool names `/lines/*` of an event so, and commits the event with a path in each of two items
- **THEN** the store holds the event

### Requirement: A secret in written words is refused

In a field that a tool names for words that somebody wrote for others, weir SHALL refuse every form of secret, the mixed run among them. This SHALL hold also where the tool names the field for an identifier, a name out of a repository or a path.

#### Scenario: A token in written words
- **WHEN** a tool names `/text` of an event so, and commits the event with a path in the first line of `text` and a token after an issuer's prefix in the second
- **THEN** weir refuses it, naming the field `/text`, the line 2 and that it holds a secret, and the refusal holds neither the token nor the path

#### Scenario: A mixed run in written words
- **WHEN** the same tool commits the event with a mixed run in `/text`
- **THEN** weir refuses it, naming the field `/text` and that it holds a secret

#### Scenario: A field named twice
- **WHEN** a tool names one field so, and also for an identifier, for a name out of a repository and for a path, and commits the event with a mixed run there, and then with a path there
- **THEN** weir refuses the first for the secret, and the store holds the second
