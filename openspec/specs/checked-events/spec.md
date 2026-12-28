# checked-events Specification

## Purpose
What weir looks for in each event beside what the cloud checks: a path of the computer, a secret, and what the event's tool adds. It also holds that no event reaches a store by a way that passes the check by.

## Requirements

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

### Requirement: A refusal says which form of secret it found

The refusal of an event for a secret SHALL say in plain words which form opens on the line that it names, as `clean-words` gives the form: a private key, a token with a known opening, or a long run of mixed characters. It SHALL hold no part of the secret or of the words around it.

#### Scenario: The form of a secret
- **WHEN** a tool commits three events whose `text` holds a token after an issuer's prefix, a private key's block, and a file's name of 39 characters with upper case, lower case and digits
- **THEN** weir refuses each, and the refusals end with `a token with a known opening`, `a private key` and `a long run of mixed characters`, and hold no part of the `text`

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

### Requirement: A tool names the fields that may hold a path

A tool SHALL be able to name, at the opening of a store, the fields of its events that may hold a path of the computer, each by its event and its place, with `*` for each item of a list or each value of a map. weir SHALL still refuse a secret there.

#### Scenario: A named field
- **WHEN** a tool opens a store that never syncs, names `/folder` of `v1.PlaceMade` for a path, and commits that event with a path in `/folder`
- **THEN** the store holds the event

#### Scenario: A path beside a named field
- **WHEN** the same tool commits the event with a path in `/title`
- **THEN** weir refuses it, naming the field `/title`

#### Scenario: A secret in a named field
- **WHEN** the same tool commits the event with a token in `/folder`
- **THEN** weir refuses it, naming the field `/folder` and that it holds a secret

### Requirement: Only a store that never syncs may name a field for a path

weir SHALL refuse an opening that names a field for a path and also gives a way to sync, through `host.toml` or of the tool's own, whether or not the store syncs now. The refusal SHALL name the store, and nothing SHALL be opened.

#### Scenario: A store that can sync
- **WHEN** a tool opens a store with a path to `host.toml` and names a field for a path
- **THEN** the opening is refused, naming the store, and the store's folder is not made

### Requirement: A tool names the fields that hold an identifier

A tool SHALL be able to name the fields that hold an identifier, such as a key, a digest or a signature. In those weir SHALL refuse every form of secret but the mixed run, which such a value can look like. A value there that is as a whole a digest, a key or a signature in standard base64, of 43 characters or more, SHALL hold no issuer's token.

#### Scenario: A revision, an id and a fingerprint
- **WHEN** a tool that names no field commits an event that holds a revision, a UUID and a labelled SHA-256 fingerprint
- **THEN** the store holds the event

#### Scenario: A digest in a named field
- **WHEN** a tool names `/root` of an event for an identifier, and commits the event with a digest in base64 there
- **THEN** the store holds the event

#### Scenario: An OpenPGP private key in a named field
- **WHEN** the same tool commits the event with the block of an OpenPGP private key in `/root`
- **THEN** weir refuses it, naming the field `/root` and that it holds a secret

#### Scenario: A token in a named field
- **WHEN** the same tool commits the event with a token after an issuer's prefix in `/root`
- **THEN** weir refuses it, naming the field `/root`

#### Scenario: An issuer's prefix inside long base64
- **WHEN** the same tool commits the event with 64 characters of base64 in `/root`, in which `AKIA` and 16 capitals stand behind a slash
- **THEN** the store holds the event

#### Scenario: A key that is not inside long base64
- **WHEN** the same tool commits the event with `AKIA` and 16 capitals in `/root`, alone, at the end of 42 characters of base64, or in a text with a space
- **THEN** weir refuses each, naming the field `/root` and that it holds a secret

### Requirement: A tool names the fields that hold a name out of a repository

A tool SHALL be able to name the fields that hold a name out of a repository. In those weir SHALL refuse a path only by the narrower form of `clean-words` or by a folder that the tool names, and every form of secret but the mixed run. A field that no list names SHALL be read as ordinary words.

#### Scenario: A check with slashes
- **WHEN** a tool names `/check` of an event so, and commits the event with `//home/web:test` there
- **THEN** the store holds the event, and gives the name back as it was

#### Scenario: A person's path in a check
- **WHEN** the same tool commits the event with `reads[/Users/someone/x.csv]` in `/check`
- **THEN** weir refuses it, naming the field `/check` and that it holds a path of the computer

### Requirement: Base64 in an identifier's field is no path

In a field that is named for an identifier, a digest, a key or a signature in base64 SHALL be no path, though it opens with a slash, nor SHALL a line of base64 in an armored signature. Where it opens with a folder of a computer's root, it SHALL be a path.

#### Scenario: A digest that opens with a slash
- **WHEN** the same tool commits the event with a digest in base64 that opens with a slash in `/root`, alone and as a line of an armored signature, and then with a path beside the digest
- **THEN** the store holds the first two, and weir refuses the third, naming the field `/root` and that it holds a path of the computer

#### Scenario: A path of base64's characters in a named field
- **WHEN** the same tool commits the event with `/Users/someone/Code/notes2/target/debug/notes1` in `/root`
- **THEN** weir refuses it, naming the field `/root` and that it holds a path of the computer

### Requirement: weir names the identifiers of its own events

weir SHALL name the roots of its own loss entry as fields that hold an identifier. Its opening of a ledger's copy SHALL name so the fields of the ledger's events that hold a key, a digest or a signature.

#### Scenario: A loss entry of weir's
- **WHEN** a tool that names no field opens a restored history that lost events
- **THEN** the store holds the loss entry with both its roots

#### Scenario: Each published example is taken
- **WHEN** a tool opens a ledger's copy through weir's opening, and commits each example of each event of the ledger's published schema
- **THEN** the copy holds each of them

### Requirement: A tool adds its own checks

A tool SHALL be able to give a check of its own at a store's opening. weir SHALL ask it of each event that passed every check of weir's, before the store takes any event of the commit. Where it refuses an event, weir SHALL refuse the commit, naming the event and the check's field and reason. The field and the reason SHALL be words that the tool's program fixes, so neither can hold a value.

#### Scenario: A tool's own bound
- **WHEN** a tool gives a check that refuses more than two items in `/lines`, and commits an event with three
- **THEN** weir refuses it, naming the event, the field `/lines` and the tool's reason, and the store holds no event of the commit

#### Scenario: An event that weir refuses
- **WHEN** the same tool commits an event with three items in `/lines` and a token in `/text`
- **THEN** weir refuses it for the secret, and the tool's check is not asked

### Requirement: No event reaches a store unchecked

Every write of an event through weir SHALL pass the one check: a decision's events, an event of no thing that a tool commits, a caller's commit on the socket, and weir's own loss entry. Only the test kit's `brought`, which stands in for a store's sync, SHALL write without it. weir SHALL give a tool no call that hands out LiveStore's own store or leader, since each of them can write.

#### Scenario: A caller's commit on the socket
- **WHEN** a caller commits an event whose `text` holds a token on the resident's socket
- **THEN** it is refused with the code `unfit`, the event's place, its name and the field `/text`, and the store holds no new event

#### Scenario: A program outside weir
- **WHEN** a program built against weir as a tool is asks an open store for LiveStore's store or its leader, names weir's checked events, or hands weir a query of a type of its own
- **THEN** the program does not build for each of the four, and the same program without that line builds

### Requirement: No refusal holds a value

The text and the debug form of each refusal of an event SHALL hold the event's name, the field, the reason and, for a secret, its line and its form, and no part of any argument's value or of a key that is refused. Where a key on the way to the field holds a secret, a path of the computer or a folder that the tool names, the refusal SHALL give the place of the object that has the key.

#### Scenario: A secret beside a key that is a path
- **WHEN** a tool names the map `/labels` for a path, and commits an event whose `labels` has a path as a key with a token as its value
- **THEN** weir refuses it, naming the field `/labels`

#### Scenario: A refusal beside a key that holds a known folder
- **WHEN** a tool names the map `/labels` for a path and the folder `/srv/someone`, and an event's `labels` has the key `-I/srv/someone/inc` with a token as its value, or with one that the store's check refuses
- **THEN** each refusal names the field `/labels`

#### Scenario: Any refused event
- **WHEN** a property test puts a token or a path at any place of an event's arguments, as a text or as a key, and holds the event to weir's check
- **THEN** the check refuses it, and neither the refusal's text nor its debug form holds the token or the path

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

In a field that a tool names for words that somebody wrote for others, weir SHALL refuse every form of secret, and of the mixed run each but a plain name, as `clean-words` says. This SHALL hold also where the tool names the field for an identifier, a name out of a repository or a path.

#### Scenario: A token in written words
- **WHEN** a tool names `/text` of an event so, and commits the event with a path in the first line of `text` and a token after an issuer's prefix in the second
- **THEN** weir refuses it, naming the field `/text`, the line 2 and that it holds a secret, and the refusal holds neither the token nor the path

#### Scenario: A long name in written words
- **WHEN** the same tool commits events whose `text` holds `fix/ABC-1234-the-check-refuses-a-route-in-a-plan`, `2026-12-27T10-00-00Z-what-we-saw.md` and `~/.claude/projects/-Users-ada-Code-acme-web2-service/`, and then each of them in `/folder`
- **THEN** the store holds the first three, and weir refuses each of the others for a long run of mixed characters

#### Scenario: A key parted by hyphens in written words
- **WHEN** the same tool commits the event with `aB3x-K9qZ-Lm2N-pR7t-U5vW-x1Y2-z3Q4` in `/text`, and with `myService-Prod-9f8e7d6c5b4a39281706f5e4`
- **THEN** weir refuses each, naming the field `/text` and that it holds a secret

#### Scenario: A mixed run in written words
- **WHEN** the same tool commits the event with a mixed run in `/text`
- **THEN** weir refuses it, naming the field `/text` and that it holds a secret

#### Scenario: A field named twice
- **WHEN** a tool names one field so, and also for an identifier, for a name out of a repository and for a path, and commits the event with a mixed run there, and then with a path there
- **THEN** weir refuses the first for the secret, and the store holds the second

### Requirement: A refusal in written words says what to write instead

Where weir refuses a mixed run in a field of words that somebody wrote for others, the refusal SHALL say what to write in its place: for a link to a document whose id opens it, the document's title, and for a digest in base64, the digest with its label before it, naming each label that `clean-words` takes.

#### Scenario: A link and a digest
- **WHEN** a tool names `/text` of an event so, and commits the event with a link that holds a document's id, and with a digest in base64 with no label
- **THEN** weir refuses each, and says to write the document's title and to write the digest's label

#### Scenario: A digest with its label
- **WHEN** the same tool commits the event with `SHA256:` right before the digest
- **THEN** the store holds the event
