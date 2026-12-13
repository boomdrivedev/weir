# Spec Delta

## MODIFIED Requirements

### Requirement: A write is one commit on the tip read, touching no working copy

A write SHALL be exactly one commit whose one parent is the tip read (none when the branch has no tip), whose tree is that tip's tree with the write's files added or replaced and nothing else changed, or, for a whole write, exactly the write's files, made through a temporary index in a git directory with no working tree (45, 47; C.3 step 3; core.27).

#### Scenario: Only the write's files change
- **WHEN** a write replaces `inbox/moves/moves.rec` on a tip holding fifty other files
- **THEN** the commit's parent is the tip, its tree differs from the tip's in that file alone, and no working tree on the writer's machine has changed

#### Scenario: A whole write holds only its own files
- **WHEN** a whole write gives `sets/a.json` and `sets/b.json` on a tip holding `sets/a.json`, `sets/old.json` and `LICENSE`
- **THEN** the commit's parent is the tip, its tree holds exactly `sets/a.json` and `sets/b.json` with the write's texts, and no working tree on the writer's machine has changed

## ADDED Requirements

### Requirement: A whole write is formed and landed as every write

A whole write SHALL take from its caller, handed the tip read, the files of the whole new tree, nothing to write, or a refusal, and SHALL be checked, landed, replayed on a moved branch, bounded and failed as every write is. A path of its files that stands where another of its paths needs a folder SHALL refuse it, naming the path, and the branch SHALL not move.

#### Scenario: A whole write on a moved branch
- **WHEN** a whole write is formed on the copy's tip A, another machine has moved the remote's branch to B, and the caller forms it again on B
- **THEN** the push from A is refused, the write is formed again on B and lands on B, and its tree holds exactly the files formed on B

#### Scenario: A whole write whose paths collide
- **WHEN** a whole write gives `sets/a` and `sets/a/b.json`
- **THEN** the write is refused naming `sets/a`, no commit is made, and the branch stands where it was

#### Scenario: A whole write with nothing to write
- **WHEN** a whole write's caller, handed the tip, gives back nothing to write
- **THEN** no commit is made, the branch stands where it was, and the write is reported as having written nothing

### Requirement: A tip gives its commit's message

A tip SHALL give the message of the commit it stands at, as git holds it, with no call to the remote.

#### Scenario: A write's message read back
- **WHEN** a write asked for by `a test` to `add a record` lands, and the branch is read at its commit
- **THEN** the tip's message is `add a record`, a blank line, and `Asked-by: a test`

### Requirement: A branch's history is read from its copy

Reading a branch's history SHALL give each commit that its tip reaches, once each and the tip first, each as a tip whose files read as they stood at it. A branch on a remote SHALL be read from its copy with no call to the remote, and a branch with no tip SHALL give no commit.

#### Scenario: Three writes
- **WHEN** three writes land on a branch on a remote, its copy is current, and its history is read
- **THEN** the history gives the three commits, the last write's first, each tip's files reading as they stood at it, and the remote is not called by the read

#### Scenario: A branch that does not exist
- **WHEN** the history of a branch the copy does not hold is read
- **THEN** it gives no commit, and makes no call to the remote
