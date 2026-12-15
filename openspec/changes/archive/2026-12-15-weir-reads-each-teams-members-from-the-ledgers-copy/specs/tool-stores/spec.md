## ADDED Requirements

### Requirement: A tool reads the events of its store's log by name

An open store SHALL give each event of its log whose name is one that its tool asks for, in the log's order, with the event's number, name and arguments, and every such event however long the log is. A store that is shut SHALL refuse the read, naming the store.

#### Scenario: Events read by name
- **WHEN** a tool commits `v1.NoteWritten` of `note-1`, `v1.NoteArchived` of `note-1` and `v1.NoteWritten` of `note-2` to `notes_local`, and asks for `v1.NoteWritten`
- **THEN** it reads the two `v1.NoteWritten`, of `note-1` and then of `note-2`, each with its number in the log, the first's lower

#### Scenario: A long log
- **WHEN** a tool commits 250 `v1.NoteWritten` to `notes_local` and asks for `v1.NoteWritten`
- **THEN** it reads all 250, in the order it committed them

#### Scenario: A name that no event holds
- **WHEN** a tool commits `v1.NoteWritten` of `note-1` to `notes_local` and asks for `v1.NoteArchived`
- **THEN** it reads no event

#### Scenario: A store that is shut
- **WHEN** a tool shuts `notes_local` and then asks it for `v1.NoteWritten`
- **THEN** the read is refused, naming `notes_local`
