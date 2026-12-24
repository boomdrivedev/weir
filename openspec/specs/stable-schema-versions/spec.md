# stable-schema-versions Specification

## Purpose
The check that a tool's promotion to stable runs over its store's schema: it holds each version that the stable release before carries to that release's folder, and names each difference by its version, its event and the stable release.

## Requirements

### Requirement: Only the versions the stable release before carries are compared

The check SHALL compare each version that the stable release before carries: each folder `v<N>` that holds a file, in the schema's folder at the stable release's revision, at the path the schema's folder has in its repository now. It SHALL compare no other version, and no entry of the schema's folder that is no version.

#### Scenario: A version that only beta releases carry
- **WHEN** the stable release before holds `v1` alone, and the schema's folder holds `v1` as that release held it and a `v2` that changed since a beta release
- **THEN** the check passes, and compares version 1 alone

#### Scenario: No version carried
- **WHEN** the stable release before holds no schema's folder at the path the schema's folder has now
- **THEN** the check passes, and compares no version

#### Scenario: A file beside the versions
- **WHEN** the stable release before holds `v1` and a file `README.md` beside it, and the schema's folder holds `v1` as that release held it and a changed `README.md`
- **THEN** the check passes

### Requirement: Each carried version only grows since the stable release

The check SHALL compare each file under each carried version's folder with the file at the same path at the stable release before. A file SHALL pass where it is the same or grew, and an event's file that the stable release did not hold SHALL pass. The check SHALL fail on each other file added, on each file removed, on each file changed other than by growth, and once on a carried version that the schema's folder no longer holds.

#### Scenario: Alike
- **WHEN** `v1` holds, file for file and byte for byte, what it held at `v0.1.0`, the stable release before
- **THEN** the check passes

#### Scenario: An event added
- **WHEN** `v1/NoteArchived.schema.json` is in the schema's folder, and `v0.1.0`, the stable release before, holds no such file
- **THEN** the check passes, and gives version 1 as grown by the event `v1.NoteArchived`

#### Scenario: An event changed
- **WHEN** `v1/NoteWritten.schema.json` differs from the file at `v0.1.0`, the stable release before, in its `required`
- **THEN** the check fails, naming the event `v1.NoteWritten` as changed, and `v0.1.0`

#### Scenario: An event removed
- **WHEN** `v0.1.0`, the stable release before, holds `v1/NoteArchived.schema.json`, and the schema's folder holds no such file
- **THEN** the check fails, naming version 1, the event `v1.NoteArchived` as removed, and `v0.1.0`

#### Scenario: The shared definitions changed
- **WHEN** `v1/shared.schema.json` differs from the file at `v0.1.0`, the stable release before, in the `type` of its definition `text`
- **THEN** the check fails, naming version 1, its shared definitions as changed, and `v0.1.0`

#### Scenario: A file that is no event's added
- **WHEN** `v1/notes.txt` is in the schema's folder, and `v0.1.0`, the stable release before, holds no such file
- **THEN** the check fails, naming version 1, the file `v1/notes.txt` as added, and `v0.1.0`

#### Scenario: A carried version removed
- **WHEN** `v0.1.0`, the stable release before, holds `v1`, and the schema's folder holds no `v1`
- **THEN** the check fails once for version 1, naming it as removed and `v0.1.0`

### Requirement: The check passes exactly where each carried version only grew

For every stable release's folder and every schema's folder, the check SHALL give no difference exactly where each version that the stable release's folder holds only grew in the schema's folder, and SHALL give exactly the events, properties and shared definitions that each grew by.

#### Scenario: Any two folders
- **WHEN** weir's property test generates a stable release's folder of events, shared definitions and other files, each event, definition and property with notes or none, and each event marked skippable or not, and a schema's folder made from it by edits that each keep, grow, change, add or remove a file or a version, change a note, or put a mark on an event or take it off, and runs the check over them
- **THEN** the check gives no difference exactly where each version of the stable release's folder only grew in the schema's folder, and gives exactly the events, properties and definitions that the edits added to those versions

### Requirement: Each difference names its file in the terms of the schema

Each difference SHALL name an event's file by the event's name, `v<N>.<Name>`, the file `shared.schema.json` as its version's shared definitions, and any other file by its path in its version's folder. Each SHALL name the stable release before as its caller gave it. The check SHALL give its differences in the order of their versions' numbers, then of their files' names.

#### Scenario: Differences in order
- **WHEN** `v2/NoteWritten.schema.json`, `v1/shared.schema.json` and `v1/notes.txt` each differ, other than by growth, from the files at `v0.3.0`, the stable release before, which holds `v1` and `v2`
- **THEN** the check gives three differences, in order: the shared definitions of version 1, `v1/notes.txt`, and the event `v2.NoteWritten`, each naming `v0.3.0`

### Requirement: The check gives each version it compared

With its differences, the check SHALL give each version that the stable release before carries, in the order of the versions' numbers, so that its caller can say what it held the schema's folder to.

#### Scenario: The versions compared
- **WHEN** the stable release before holds `v1` and `v2`, and the schema's folder holds `v1`, `v2` and `v3`
- **THEN** the check gives versions 1 and 2, and not version 3

### Requirement: The check reads the stable release from the repository that holds the schema's folder

The check SHALL read the stable release before at the revision its caller gives, from the git repository that holds the schema's folder, at the path the folder has in that repository, whatever git's environment names as the repository, its work tree or its index. It SHALL read only that local repository, reach no network and write nothing.

#### Scenario: A schema's folder below the repository's root
- **WHEN** the schema's folder is `crates/notes/schema` in a repository whose revision `v0.1.0` holds `crates/notes/schema/v1`
- **THEN** the check compares `v1` with its folder at `v0.1.0`

#### Scenario: A release commit off the main branch
- **WHEN** the revision given is the tag `v0.1.0`, which names a commit that no branch holds
- **THEN** the check reads the schema's folder from the tree of that commit

#### Scenario: An annotated tag
- **WHEN** the revision given is `v0.1.0`, an annotated tag
- **THEN** the check reads the schema's folder from the tree of the commit the tag names

#### Scenario: A commit given by its id
- **WHEN** the revision given is the full id of the commit that the tag `v0.1.0` names
- **THEN** the check compares as it does for `v0.1.0`, and names the stable release by the id

#### Scenario: git's environment names another repository
- **WHEN** the check runs with `GIT_DIR` and `GIT_INDEX_FILE` naming another repository's
- **THEN** it reads the stable release from the repository that holds the schema's folder

### Requirement: A repository or a revision that cannot be read is named

The check SHALL fail, naming the schema's folder, the revision and why, where the folder lies in no git repository, where `git` cannot be run, where the revision names no commit of the repository, or where git cannot read the revision's tree. It SHALL give no difference then.

#### Scenario: A folder in no repository
- **WHEN** the check runs over a schema's folder that lies in no git repository
- **THEN** it fails, naming the folder, and gives no difference

#### Scenario: A revision that names no commit
- **WHEN** the check runs with the revision `v9.9.9`, which the repository does not hold
- **THEN** it fails, naming the folder and `v9.9.9`, and gives no difference

#### Scenario: A revision written as an option
- **WHEN** the check runs with the revision `--output=x`
- **THEN** it fails, naming the folder and `--output=x`, gives no difference, and writes no file

### Requirement: A file grows by properties that no event requires and by shared definitions

Two files that hold the same JSON value, their notes taken out, SHALL be the same. An event's file SHALL grow where both hold JSON objects and its schema grew, by each property added at its root or beneath it. A `shared.schema.json` SHALL grow where each member but `$defs` is the same and each earlier definition is the same or grown, by each definition and each property added; one the stable release did not hold, whose `$defs` is an object, SHALL grow by each of its definitions.

#### Scenario: A property that no event requires added
- **WHEN** `v1/NoteWritten.schema.json` holds what it held at `v0.1.0`, the stable release before, and a property `summary` more, which its `required` does not name
- **THEN** the check passes, and gives version 1 as grown by the property `summary` of `v1.NoteWritten`

#### Scenario: A property that the event requires added
- **WHEN** `v1/NoteWritten.schema.json` holds what it held at `v0.1.0`, and a property `summary` more, which its `required` names
- **THEN** the check fails, naming the event `v1.NoteWritten` as changed, and `v0.1.0`

#### Scenario: A description changed beside a property added
- **WHEN** `v1/NoteWritten.schema.json` holds a property `summary` more, which its `required` does not name, and a `description` other than the one it held at `v0.1.0`
- **THEN** the check passes, and gives version 1 as grown by the property `summary` of `v1.NoteWritten`

#### Scenario: A shared definition added
- **WHEN** `v1/shared.schema.json` holds each definition it held at `v0.1.0`, the same, and a definition `tag` more
- **THEN** the check passes, and gives version 1 as grown by the shared definition `tag`

#### Scenario: Shared definitions added to a version that had none
- **WHEN** `v0.1.0` holds no `v1/shared.schema.json`, and the schema's folder holds one whose `$defs` holds `tag`
- **THEN** the check passes, and gives version 1 as grown by the shared definition `tag`

#### Scenario: The same JSON in other bytes
- **WHEN** `v1/NoteWritten.schema.json` holds the JSON value it held at `v0.1.0`, written with other spaces and its members in another order
- **THEN** the check passes, and gives no growth of version 1

#### Scenario: A file that is no JSON object
- **WHEN** `v1/NoteWritten.schema.json` differs from the file at `v0.1.0`, and either of the two is not a JSON object
- **THEN** the check fails, naming the event `v1.NoteWritten` as changed, and `v0.1.0`

### Requirement: A schema grows by properties that no object requires, at any depth

A schema SHALL grow where both are JSON objects, each member but `properties` and `items` is the same, each earlier property is the same or grown, each property added is one its `required` does not name, and `items`, where both hold one, is the same or grown. Any other value SHALL grow only by being the same. Each property added SHALL be named by its path from its file's root or from its definition, as `installations[].applied_by.machine`.

#### Scenario: A property that no object requires added inside an object of an array
- **WHEN** `v4/Declared.schema.json` holds what it held at the stable release before, and, in the object `applied_by` of the items of its array `installations`, a property `machine` more, which that object's `required` does not name
- **THEN** the check passes, and gives version 4 as grown by the property `installations[].applied_by.machine` of `v4.Declared`

#### Scenario: A property that the object requires added inside an object
- **WHEN** `v4/Declared.schema.json` holds what it held at the stable release before, and, in the object `applied_by` of the items of its array `installations`, a property `machine` more, which that object's `required` names
- **THEN** the check fails, naming the event `v4.Declared` as changed

#### Scenario: A property inside an object removed, its type changed or its bound tightened
- **WHEN** `v4/Declared.schema.json` differs from the file at the stable release before only in a property of an object of the items of its array `installations`, removed, given another `type` or a greater `minLength`
- **THEN** the check fails, naming the event `v4.Declared` as changed

#### Scenario: A property that no object requires added inside a shared definition
- **WHEN** `v4/shared.schema.json` holds what it held at the stable release before, and, in its definition `source`, an object, a property `profile` more, which the definition's `required` does not name
- **THEN** the check passes, and gives version 4 as grown by the property `profile` of the shared definition `source`

### Requirement: The check gives what each carried version grew by

With its differences, the check SHALL give each growth of each carried version, whether or not it fails: each event's file added, each property added to an event, each shared definition added, and each property added in a shared definition, each naming its version. It SHALL give them in the order of their versions' numbers, then of their files as it orders its differences, then of the definitions' names, then of the properties' paths.

#### Scenario: Growths in order
- **WHEN** since `v0.1.0`, `v1` gained the shared definition `tag`, the event `NoteArchived` and the property `summary` of `NoteWritten`, and `v2` gained the property `labels` of `NoteWritten`
- **THEN** the check passes, and gives, in order, version 1's definition `tag`, the event `v1.NoteArchived`, the property `summary` of `v1.NoteWritten`, and the property `labels` of `v2.NoteWritten`

#### Scenario: A growth beside a difference
- **WHEN** since `v0.1.0`, `v1` gained the event `NoteArchived`, and `v1/NoteWritten.schema.json` changed other than by growth
- **THEN** the check fails, naming the event `v1.NoteWritten` as changed, and gives version 1 as grown by the event `v1.NoteArchived`

### Requirement: A schema's notes can change

Before it compares an event's file or a version's shared definitions, the check SHALL take each `description`, `examples` and `$comment` out of the file's schema and out of each schema beneath it: each property's and definition's, the schema of `additionalProperties` and of `items`, and each variant of `oneOf`. It SHALL take no property or definition out by its name, and no other keyword.

#### Scenario: A description changed
- **WHEN** `v1/NoteWritten.schema.json` holds what it held at `v0.1.0`, the stable release before, but for its `description`
- **THEN** the check passes, and gives no growth of version 1

#### Scenario: A property's example and comment changed
- **WHEN** `v1/NoteWritten.schema.json` holds what it held at `v0.1.0` but for the `examples` and the `$comment` of its property `text`
- **THEN** the check passes, and gives no growth of version 1

#### Scenario: A shared definition's description changed
- **WHEN** `v1/shared.schema.json` holds what it held at `v0.1.0` but for the description of its definition `text`
- **THEN** the check passes, and gives no growth of version 1

#### Scenario: A note beneath a property's values, items and variants changed
- **WHEN** the property `labels` of `v1/NoteWritten.schema.json` holds what it held at `v0.1.0` but for a `description` and a `$comment` of the variants of the `oneOf` of the `items` of its `additionalProperties`
- **THEN** the check passes, and gives no growth of version 1

#### Scenario: A property named as a note removed
- **WHEN** `v1/NoteWritten.schema.json` held a property `description` at `v0.1.0`, and holds none now
- **THEN** the check fails, naming the event `v1.NoteWritten` as changed, and `v0.1.0`

#### Scenario: A title changed
- **WHEN** `v1/NoteWritten.schema.json` holds what it held at `v0.1.0` and a `title` more
- **THEN** the check fails, naming the event `v1.NoteWritten` as changed, and `v0.1.0`

### Requirement: A stable event's mark never changes

An event's file of a carried version that holds `x-skippable` where the file at the stable release before holds none, or holds none where that file holds it, SHALL be a file changed other than by growth, whatever else it holds. An event's file that the stable release before did not hold SHALL pass with the mark or without it.

#### Scenario: A mark put on
- **WHEN** `v1/NoteWritten.schema.json` holds what it held at `v0.1.0`, the stable release before, and `"x-skippable": true` more
- **THEN** the check fails, naming the event `v1.NoteWritten` as changed, and `v0.1.0`

#### Scenario: A mark taken off
- **WHEN** `v1/NoteWritten.schema.json` held `"x-skippable": true` at `v0.1.0`, and holds all else that it held and no `x-skippable`
- **THEN** the check fails, naming the event `v1.NoteWritten` as changed, and `v0.1.0`

#### Scenario: A mark put on beside a property added
- **WHEN** `v1/NoteWritten.schema.json` holds what it held at `v0.1.0`, a property `summary` more, which its `required` does not name, and `"x-skippable": true` more
- **THEN** the check fails, naming the event `v1.NoteWritten` as changed, and gives no growth of version 1

#### Scenario: A marked event grown
- **WHEN** `v1/NoteWritten.schema.json` held `"x-skippable": true` at `v0.1.0`, and holds what it held and a property `summary` more, which its `required` does not name
- **THEN** the check passes, and gives version 1 as grown by the property `summary` of `v1.NoteWritten`

#### Scenario: A marked event added
- **WHEN** `v1/NoteArchived.schema.json`, which holds `"x-skippable": true`, is in the schema's folder, and `v0.1.0` holds no such file
- **THEN** the check passes, and gives version 1 as grown by the event `v1.NoteArchived`
