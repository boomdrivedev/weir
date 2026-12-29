# schema-sets Specification

## Purpose
A schema set as weir reads and writes it: its schemas and their versions, read from a folder or from a branch's head; the compare that holds each version of a stable set; the beta check of a stable set; its publish onto the `beta` or the `stable` branch; and the version and digest that a branch's head names.

## Requirements

### Requirement: A set's schemas are the folders that hold its versions

weir SHALL read a schema set as a tree of files, from a folder or from the files at a branch's tip. Each folder of the set, outside a version's folder, that directly holds a folder `v<N>` with a file SHALL be a schema, named by its path in the set, and each such folder `v<N>` SHALL be one of its versions, holding each file beneath it. No other entry of the set SHALL be a version.

#### Scenario: Schemas at two paths
- **WHEN** a set holds `stores/notes/v1/NoteWritten.schema.json`, `stores/notes/v2/NoteWritten.schema.json`, `stores/notes/marks.json`, `calls/host/v1/Hello.schema.json` and `LICENSE`
- **THEN** its schemas are `calls/host`, holding version 1, and `stores/notes`, holding versions 1 and 2, and neither `LICENSE` nor `marks.json` is in a version

#### Scenario: A folder named like a version inside a version
- **WHEN** a set holds `stores/notes/v1/v2/notes.txt` and no other file
- **THEN** its one schema is `stores/notes`, holding version 1 alone, whose one file is `v2/notes.txt`

### Requirement: The set compare holds each version of the stable set

The set compare SHALL hold a candidate set to a stable set: each version of each schema of the stable set SHALL be in the candidate, at the same schema's path, the same or only grown, as weir's stable check holds a carried version. It SHALL compare no version that the stable set does not hold, and no file that lies in no version.

#### Scenario: Stable versions kept, new versions and schemas added
- **WHEN** the stable set holds `stores/notes` versions 1 and 2, and the candidate holds both as the stable set held them, a `stores/notes/v3`, and a schema `stores/tasks`
- **THEN** the compare passes, and compares versions 1 and 2 of `stores/notes` alone

#### Scenario: A file beside the versions changed
- **WHEN** the candidate holds each stable version as the stable set held it, and its `stores/notes/marks.json` and `LICENSE` differ from the stable set's
- **THEN** the compare passes

#### Scenario: A stable event grown
- **WHEN** the candidate's `stores/notes/v1/NoteWritten.schema.json` holds what the stable set's held and a property `summary` more, which its `required` does not name
- **THEN** the compare passes, and gives `stores/notes` version 1 as grown by the property `summary` of `v1.NoteWritten`

#### Scenario: A stable event's notes changed
- **WHEN** the candidate's `stores/notes/v1/NoteWritten.schema.json` holds what the stable set's held but for its `description` and the `examples` of its property `text`
- **THEN** the compare passes, and gives no growth

### Requirement: Each change of a stable version is named

The set compare SHALL fail, as weir's stable check fails a carried version, on each file of a stable version that the candidate removed, on each file but an event's that it added, on each file that changed other than by growth, and once on each stable version that the candidate's schema no longer holds, a schema the candidate lacks holding none. Each difference SHALL name the schema, the version, the file as weir's stable check names a file of a version, and the stable set.

#### Scenario: An event changed
- **WHEN** the candidate's `stores/notes/v1/NoteWritten.schema.json` differs from the stable set's in its `required`
- **THEN** the compare fails, naming `stores/notes`, the event `v1.NoteWritten` as changed, and the stable set

#### Scenario: An event added to a stable version
- **WHEN** the candidate holds `stores/notes/v1/NoteArchived.schema.json`, and the stable set's `stores/notes/v1` holds no such file
- **THEN** the compare names no change, and gives `stores/notes` version 1 as grown by the event `v1.NoteArchived`

#### Scenario: A file that is no event's added to a stable version
- **WHEN** the candidate holds `stores/notes/v1/notes.txt`, and the stable set's `stores/notes/v1` holds no such file
- **THEN** the compare fails, naming `stores/notes`, the file `v1/notes.txt` as added, and the stable set

#### Scenario: A stable version dropped
- **WHEN** the stable set holds `stores/notes` versions 1 and 2, and the candidate holds `stores/notes/v2` alone, as the stable set held it
- **THEN** the compare fails once, naming `stores/notes` and version 1 as removed

#### Scenario: A stable schema dropped
- **WHEN** the stable set holds `calls/host` versions 1 and 2, and the candidate holds no `calls/host`
- **THEN** the compare fails twice, once for each of versions 1 and 2 of `calls/host`, each as removed

#### Scenario: A mark put on a stable event
- **WHEN** the candidate's `stores/notes/v1/NoteWritten.schema.json` holds what the stable set's held and `"x-skippable": true` more
- **THEN** the compare fails, naming `stores/notes`, the event `v1.NoteWritten` as changed, and the stable set

#### Scenario: A mark taken off a stable event
- **WHEN** the stable set's `stores/notes/v1/NoteWritten.schema.json` holds `"x-skippable": true`, and the candidate's holds all else that it holds and no `x-skippable`
- **THEN** the compare fails, naming `stores/notes`, the event `v1.NoteWritten` as changed, and the stable set

### Requirement: The set compare gives its differences and its versions in order

The set compare SHALL give its differences in the order of their schemas' paths, then, within a schema, in the order weir's stable check gives a schema's differences. It SHALL give each schema and version of the stable set that it compared, in the same order.

#### Scenario: Two schemas differ
- **WHEN** `stores/notes/v1/NoteWritten.schema.json` and `calls/host/v2/Hello.schema.json` each differ from the stable set's, which holds `calls/host` versions 1 and 2 and `stores/notes` version 1
- **THEN** the compare gives the difference of `calls/host` first, then that of `stores/notes`, and gives versions 1 and 2 of `calls/host`, then version 1 of `stores/notes`

### Requirement: The set compare passes exactly where each stable version only grew

For every stable set and every candidate set, the set compare SHALL give no difference exactly where each version of each schema of the stable set only grew in the candidate, and SHALL give exactly the events, properties and shared definitions that each grew by.

#### Scenario: Any two sets
- **WHEN** weir's property test generates a stable set of schemas whose versions hold events, shared definitions and other files, each event, definition and property with notes or none, and each event marked skippable or not, and a candidate made from it by edits that each keep, grow, change, add or remove a file, a version or a schema, change a note, or put a mark on an event or take it off, and runs the set compare over them
- **THEN** the compare gives no difference exactly where each version of each schema of the stable set only grew in the candidate, and gives exactly the events, properties and definitions that the edits added to those versions

### Requirement: A set at a branch's head is read from the copy

weir SHALL read the set at a branch's head from the files at the tip that the remote's copy holds, with no call to the remote. A branch the copy does not hold SHALL read as a set that holds no version. A file at the tip that is not UTF-8 text SHALL fail the read, naming the file and the tip.

#### Scenario: A copy behind its remote
- **WHEN** the copy holds `stable` at A, and another machine has moved the remote's `stable` to B
- **THEN** the set read is A's, and the remote is not called

#### Scenario: No stable branch
- **WHEN** the copy holds no `stable` branch, and a candidate set is compared with the set at its head
- **THEN** the compare passes, and compares no version

### Requirement: The beta check holds each stable version to a set the beta branch held

The beta check SHALL hold each version of each schema of a candidate stable set to the history of the `beta` branch that the copy holds. It SHALL pass a version where some commit of that history holds the same schema's version, file for file and byte for byte, and SHALL fail once for each other version, naming its schema and its version. It SHALL make no call to the remote.

#### Scenario: Held by an older beta set
- **WHEN** the candidate holds `stores/notes/v2` as an older commit of `beta` held it, and `beta`'s head holds a changed `stores/notes/v2`
- **THEN** the beta check passes version 2 of `stores/notes`

#### Scenario: Held only with other files
- **WHEN** each commit of `beta` that holds `stores/notes/v2` holds a `NoteWritten.schema.json` other than the candidate's
- **THEN** the beta check fails once, naming `stores/notes` and version 2

#### Scenario: A version of a set that beta never held whole
- **WHEN** no commit of `beta` holds the candidate's set whole, and each version of each of its schemas is held, with the same files, by some commit of `beta`
- **THEN** the beta check passes

#### Scenario: No beta branch
- **WHEN** the copy holds no `beta` branch, and the candidate holds `stores/notes` versions 1 and 2
- **THEN** the beta check fails twice, once for each version

### Requirement: A publish is one commit whose tree is the set

A publish SHALL commit a set onto the `beta` or the `stable` branch of a remote as one write of the shared-branch protocol: one commit whose one parent is the tip it was formed on, none where the branch has no tip, and whose tree holds exactly the set's files. Its message's first line SHALL be `publish the schema set of <version> from the index <digest>`, the version and the digest of the version's index each as given, and it SHALL name who asked.

#### Scenario: A set replaces the set before
- **WHEN** `beta`'s head holds `stores/notes/v1` and `stores/old/v1`, and a set holding `stores/notes/v1` and `stores/notes/v2` is published to `beta` as `v1.9.0` from the index `sha256:ab12`
- **THEN** `beta`'s new head's parent is the old head, its tree holds exactly the set's files, with no `stores/old`, and its message's first line is `publish the schema set of v1.9.0 from the index sha256:ab12`

#### Scenario: The first set of a branch
- **WHEN** the remote holds no `beta` branch, and a set is published to `beta`
- **THEN** the remote's `beta` is one commit with no parent, whose tree holds exactly the set's files

#### Scenario: A set that holds a marked event
- **WHEN** a set whose `stores/notes/v1/NoteArchived.schema.json` holds `"x-skippable": true` is published to `beta`
- **THEN** the file at that path in `beta`'s new head is the set's, byte for byte, with its mark

### Requirement: A publish fetches once before its push

A publish SHALL fetch into the copy, in one call to the remote, the branch it writes, and `beta` too for a publish onto `stable`, once it has checked the set and the ask. It SHALL make no other call to the remote before its first push.

#### Scenario: A publish onto stable through a new copy
- **WHEN** a set is published onto `stable` through a copy that no fetch has made, and it lands on its first try
- **THEN** the remote is called twice, a fetch and then a push, and the copy holds `beta` at the remote's tip

### Requirement: A publish onto stable is checked on the tip it lands on

A publish onto `stable` SHALL run the set compare against the set at the tip it forms on, and the beta check, at each try. Where either fails, it SHALL be refused, naming each difference and each version not held, and the branch SHALL not move. A publish onto `beta` SHALL run neither.

#### Scenario: A stable version changed
- **WHEN** `stable`'s head holds `stores/notes/v1`, and a set whose `stores/notes/v1/NoteWritten.schema.json` differs in its `type` is published to `stable`
- **THEN** the publish is refused, naming `stores/notes` and `v1.NoteWritten` as changed, and `stable` stands where it was

#### Scenario: A stable version grown
- **WHEN** `stable`'s head holds `stores/notes/v1`, and a set whose `stores/notes/v1` holds a `NoteArchived.schema.json` more, as a commit of `beta` holds it, is published to `stable`
- **THEN** the publish lands

#### Scenario: A version that no beta set held
- **WHEN** a set holding `stores/notes/v3`, which no commit of `beta` holds, is published to `stable`
- **THEN** the publish is refused, naming `stores/notes` and version 3, and `stable` stands where it was

#### Scenario: A stable branch that moved
- **WHEN** the copy holds `stable` at A, another machine moves the remote's `stable` to B, which holds a `stores/notes/v2`, and a set whose `stores/notes/v2` differs from B's other than by growth is published to `stable`
- **THEN** the push from A is refused, the publish fetches `stable`, compares the set with B's, and is refused, naming `stores/notes` and version 2, and `stable` stands at B

#### Scenario: A beta version changes
- **WHEN** `beta`'s head holds `stores/notes/v2`, and a set whose `stores/notes/v2` differs is published to `beta`
- **THEN** the publish lands

#### Scenario: A mark put on a stable event
- **WHEN** `stable`'s head holds `stores/notes/v1`, and a set whose `stores/notes/v1/NoteWritten.schema.json` holds `"x-skippable": true` more, as a commit of `beta` holds it, is published to `stable`
- **THEN** the publish is refused, naming `stores/notes` and `v1.NoteWritten` as changed, and `stable` stands where it was

### Requirement: A set the branch already holds is written nothing

A publish SHALL write nothing, and leave the branch where it stands, where the tip it forms on is a commit that names the same version and the same index digest, and whose tree holds exactly the set's files.

#### Scenario: The same set again
- **WHEN** `beta`'s head is the commit that published a set as `v1.9.0` from the index `sha256:ab12`, and the same set is published to `beta` as `v1.9.0` from the index `sha256:ab12`
- **THEN** no commit is made, and the publish says that `beta` already holds it

#### Scenario: The same files as another version
- **WHEN** `beta`'s head published a set as `v1.8.3`, and a set of the same files is published to `beta` as `v1.9.0`
- **THEN** a commit lands on `beta` with the same tree, naming `v1.9.0`

### Requirement: A set or an ask that cannot be published is refused

A publish SHALL be refused, naming why and before it reads the branch, where the set holds no version, a file of the set is not UTF-8 text, the version or the index digest is empty, holds a space or a line break, or begins with `-`, or who asked is empty or more than one line.

#### Scenario: A set that holds no version
- **WHEN** a set holding `LICENSE` alone is published to `beta`
- **THEN** the publish is refused, saying that the set holds no version, and the remote is not called

#### Scenario: A version that holds a space
- **WHEN** a set is published as `v1.9.0 rc`
- **THEN** the publish is refused, naming the version, and the remote is not called

#### Scenario: An index digest that begins with a dash
- **WHEN** a set is published from the index `-sha256:ab12`
- **THEN** the publish is refused, naming the index digest, and the remote is not called

### Requirement: A branch's head names its version, its index digest and its time

weir SHALL read, from the commit at a branch's tip in the copy and with no call to the remote, the version and the index digest that its message's first line names, the commit, and the commit's time. A branch the copy does not hold SHALL name none. A tip whose message's first line is no publish's SHALL fail the read, naming the commit.

#### Scenario: After a publish
- **WHEN** `beta`'s head is the commit C that published a set as `v1.9.0` from the index `sha256:ab12`, made at `2026-12-15T10:00:00Z`
- **THEN** the read gives `v1.9.0`, `sha256:ab12`, C and `2026-12-15T10:00:00Z`

#### Scenario: No branch
- **WHEN** the copy holds no `stable` branch
- **THEN** the read gives no version

#### Scenario: A commit that no publish made
- **WHEN** `beta`'s head is a commit whose message's first line is `add the license`
- **THEN** the read fails, naming the commit

#### Scenario: A commit that names an archive
- **WHEN** `beta`'s head is a commit whose message's first line is `publish the schema set of v1.9.0 from the archive sha256:ab12`
- **THEN** the read fails, naming the commit

### Requirement: The set compare gives what each stable version grew by

With its differences, the set compare SHALL give each growth of each version of each schema of the stable set, as weir's stable check gives a carried version's, each naming its schema. It SHALL give them in the order of the schemas' paths, then in the order the stable check gives a schema's growths.

#### Scenario: Two schemas grown
- **WHEN** the candidate's `stores/notes/v1` gained the event `NoteArchived`, and its `calls/host/v1` gained the shared definition `peer`, since the stable set
- **THEN** the compare passes, and gives the definition `peer` of `calls/host` version 1, then the event `v1.NoteArchived` of `stores/notes`

### Requirement: A store starts over where its maker says so

weir SHALL start one named store over in a published set: the store's folder SHALL be replaced by the one its maker brings, and every other file SHALL stay byte for byte. Every other change of a stable version SHALL be refused as before.

#### Scenario: What happens is worked out whole
- **WHEN** the set holds versions 1 and 2 of `stores/notes`, and the maker brings a changed version 1 alone
- **THEN** weir gives version 2's files as going, version 1's changed files and `marks.json` as changing, each new file of version 1 as coming, and the number of the other files, which stay

### Requirement: A start-over marks versions only where the set holds marks

Where a schema of the published set holds a `marks.json`, a start-over SHALL write the store's `marks.json`, which marks each of its versions beta. Where none does, it SHALL write no mark, and SHALL leave out a `marks.json` that the maker brings.

#### Scenario: A set with marks
- **WHEN** a store starts over on `main`, whose schemas each hold a `marks.json`
- **THEN** the store's `marks.json` marks each version brought beta

#### Scenario: A set with none
- **WHEN** a store starts over on `beta`, whose set holds no `marks.json`, and the folder brought holds one for the store
- **THEN** the set holds no `marks.json` afterwards

### Requirement: A start-over onto stable takes only what beta held

weir SHALL refuse a start-over onto the branch `stable` where no commit of `beta` held a version brought with the same files, naming the store and the version.

#### Scenario: A version that no beta set held
- **WHEN** a store starts over on `stable` with a version 1 that no commit of `beta` holds
- **THEN** the start-over is refused, naming the store and version 1, and `stable` stands where it was

#### Scenario: A version that beta held
- **WHEN** the store has started over on `beta` with the same version 1, and then starts over on `stable`
- **THEN** it lands on `stable`

### Requirement: The set keeps a line that a store started over

The file `started-over.md` at the set's root SHALL gain a line that names the store, the day in UTC, the versions of before and the last commit that held them. Where the set already holds the store as its maker brings it, weir SHALL write nothing.

#### Scenario: A reader with an older pin
- **WHEN** `stores/notes`, versions 1 and 2, starts over on 29 December 2026 in the set at the commit A
- **THEN** `started-over.md` holds a line that names `stores/notes`, `2026-12-29`, versions 1 and 2, and A

#### Scenario: The store is as brought already
- **WHEN** the set holds the store with the files brought, each version marked beta where the set holds marks
- **THEN** nothing changes, and `started-over.md` gains no line

### Requirement: A start-over changes no other file

weir SHALL refuse a start-over where the folder brought holds a file outside the store that differs from the published one or that the set does not hold, or lacks a file of another schema that it holds, but for that schema's `marks.json`, naming each. A schema that the folder does not hold SHALL stay. weir SHALL refuse it too where the set or the folder holds no version of the store.

#### Scenario: The folder holds the store alone
- **WHEN** the folder holds `stores/notes` and nothing else
- **THEN** the store starts over, and every other file of the set stays

#### Scenario: Another store differs
- **WHEN** the folder also holds a changed file of `stores/notes-host`
- **THEN** the start-over is refused, naming that file

### Requirement: A start-over lands on the commit it was said of

weir SHALL say what a start-over does before it writes, and land the write only on the commit that it was worked out on, of the branch that its caller names, whichever it is. Where that branch moved in between, it SHALL refuse the write.

#### Scenario: The branch moves after it was said
- **WHEN** a store starts over on `beta`, and another writer moves `beta` once weir has said what goes, changes and comes
- **THEN** the write is refused, and `beta` stands where the other writer left it
