# shared-branch-write Specification

## Purpose
How every writer of a shared branch reads it and writes it through the one
protocol, so that no write is lost and no two writes move the branch from
one tip (statement 44 to 48, 50, 78 to 80; C.3).

## Requirements

### Requirement: A branch is read at one tip

Reading a branch SHALL give the commit it stands at, or that it has no tip when the branch does not exist, and every file at that commit SHALL be readable whole from it however the branch moves after (78, 80). A branch on a remote SHALL be read at the tip its copy holds, with no call to the remote, and a copy that no fetch has made SHALL read as no tip. Reading SHALL change nothing on the branch or in the copy (I7).

#### Scenario: A tip read stays readable
- **WHEN** a writer reads a branch at commit A, another write then moves it to B, and, on a remote, a fetch then brings B into the copy
- **THEN** every file at A still reads as it stood at A, and the branch reads at B

#### Scenario: A branch that does not exist
- **WHEN** a writer reads a branch the repository does not hold
- **THEN** the read gives no tip and no files, and the repository holds no new branch

#### Scenario: A read makes no call
- **WHEN** a branch on a remote that never answers is read, and its copy holds the branch at A
- **THEN** the read gives A, and the remote is never called

#### Scenario: A copy behind its remote
- **WHEN** a branch's copy holds it at A, and another machine moves the remote's branch to B
- **THEN** a read gives A, and after a fetch of the branch a read gives B

#### Scenario: A copy that no fetch has made
- **WHEN** a branch on a remote is read before any fetch has made its copy
- **THEN** the read gives no tip, makes no copy and makes no call to the remote

### Requirement: A write is formed against the tip read and checked there

The protocol SHALL hand the write's caller the tip read and its files, and take back the files the write adds or replaces, nothing to write, or a refusal naming why (44, 46). A refusal SHALL be reported naming the tip it was made at, and the branch SHALL not move. Nothing to write SHALL be reported as such, and the branch SHALL not move.

#### Scenario: A check refuses the write at the tip
- **WHEN** a write's caller, handed the tip, refuses because a signal it moves already has a standing move
- **THEN** the write is reported refused with the caller's reason and the tip, no commit is made, and the branch stands where it was

#### Scenario: Nothing to write
- **WHEN** a write's caller finds the key it would take already held at the tip and gives back nothing to write
- **THEN** no commit is made, the branch stands where it was, and the write is reported as having written nothing

### Requirement: Every record file a write changes passes recfix before it lands

Every file ending `.rec` that a write adds or replaces SHALL pass `recfix`, run on the file's new text, before the write is committed; a file it refuses SHALL refuse the write, naming the file and `recfix`'s words, and the branch SHALL not move (46; C.2, C.3 step 2; core.24).

#### Scenario: A record recfix refuses
- **WHEN** a write adds `inbox/moves/moves.rec` holding a line that is no field of a record
- **THEN** the write is refused naming `inbox/moves/moves.rec` and what `recfix` said, and no commit is made

### Requirement: A write is one commit on the tip read, touching no working copy

A write SHALL be exactly one commit whose one parent is the tip read (none when the branch has no tip), whose tree is that tip's tree with the write's files added or replaced and nothing else changed, or, for a whole write, exactly the write's files, made through a temporary index in a git directory with no working tree (45, 47; C.3 step 3; core.27).

#### Scenario: Only the write's files change
- **WHEN** a write replaces `inbox/moves/moves.rec` on a tip holding fifty other files
- **THEN** the commit's parent is the tip, its tree differs from the tip's in that file alone, and no working tree on the writer's machine has changed

#### Scenario: A whole write holds only its own files
- **WHEN** a whole write gives `sets/a.json` and `sets/b.json` on a tip holding `sets/a.json`, `sets/old.json` and `LICENSE`
- **THEN** the commit's parent is the tip, its tree holds exactly `sets/a.json` and `sets/b.json` with the write's texts, and no working tree on the writer's machine has changed

### Requirement: A write lands only while the branch stands at the tip read

The branch SHALL be moved to the write's commit only while it stands at the tip the write was formed against: on a remote by a push naming that tip as the expected old value and never with force, or, for a branch that did not exist, only while it still does not (44, 79; C.3 step 4; core.27).

#### Scenario: The branch stands where it was read
- **WHEN** a writer reads a branch at A and no one moves it before the push
- **THEN** the branch moves to the write's commit, whose parent is A

#### Scenario: The first write makes the branch
- **WHEN** a writer reads a branch that does not exist and writes to it
- **THEN** the branch exists at the write's commit, which has no parent

### Requirement: A moved branch has the write formed again on the new tip

When a move is refused and the branch has moved since the tip read, the protocol SHALL read the new tip, on a remote after one fetch of the branch into its copy, and form the write again there, every check made again on it, then move the branch from that tip (44, 46; C.3 step 5; core.26). Two writers' writes from one tip SHALL never both land on it (45, 80).

#### Scenario: Two writes from one tip both land, one after the other
- **WHEN** two writers read one branch at A, the first lands its write, and the second's push is refused
- **THEN** the second write is formed again on the first's commit and lands there, and the branch holds both writes in two commits

#### Scenario: Two machines take one release at once (S5)
- **WHEN** two writers on two machines read one branch at A and each would add the capture of one key, and the first lands
- **THEN** the second, formed again on the first's commit, finds the key held there and writes nothing, and the branch holds one capture of that key

#### Scenario: Two moves of one signal in one second (S6)
- **WHEN** two writers read one branch at A and each would add a standing move for one signal, and the first lands
- **THEN** the second, formed again on the first's commit, is refused naming the move that stands, and the branch holds one move for that signal

### Requirement: A write is replayed at most the writer's bound, five unless set

The protocol SHALL form a write again on a moved branch at most as many times as the writer's bound, five when the writer sets none, so that a write is tried at most one time more than its bound; then it SHALL report the write refused, naming how many times it was tried and that the branch kept moving, and SHALL never try it again on its own (44; record 0002, ruling 4; core.26).

#### Scenario: A branch that keeps moving
- **WHEN** a writer sets the bound to two, and another write lands between each of its reads and its push
- **THEN** the write is tried three times, reported refused naming the three tries, and the branch holds none of it

#### Scenario: The bound left out
- **WHEN** a writer sets no bound, and another write lands between each of its reads and its push
- **THEN** the write is tried six times and then reported refused

### Requirement: A push refused while the branch stands still is a failure, not a replay

When a push is refused and a fresh read, on a remote after one fetch of the branch into its copy, finds the branch still at the tip the write was formed against, the protocol SHALL report the write failed with git's words and SHALL not form it again (44).

#### Scenario: A remote that refuses every push
- **WHEN** a write is pushed to a remote that refuses it for a reason other than the branch having moved
- **THEN** the write is reported failed, naming what git said, after one try

### Requirement: A branch with no remote takes the same write

A branch kept in a repository on the writer's machine alone SHALL be written through the same steps, its commit made in that repository's git directory through a temporary index, and the branch moved with `update-ref` from the tip read as the expected old value; a branch that has left that tip SHALL refuse the move, and the write SHALL be formed again on the new tip as on a remote (48; C.3; S7; core.27).

#### Scenario: A write formed against the old tip (S7)
- **WHEN** an inbox lies on a branch of a repository with no remote, a writer reads it at A, and another write moves it to B before the first moves it
- **THEN** the move from A is refused, the write is formed again on B and lands there, and both writes stand

### Requirement: Every write names what it did and who asked

Every write SHALL be handed what it does, one line, and who asked for it, and its commit SHALL name both: its message's subject is what it did, and its message ends with a line naming who asked. A write handed an empty or multi-line account of either SHALL be refused before anything is read (50; C.3 step 3; core.29).

#### Scenario: The commit's message
- **WHEN** the operator at one machine asks for a write that takes the capture `release/acme/v1`
- **THEN** the commit's subject is what the writer said it did, and its message names the operator as who asked

#### Scenario: No one named
- **WHEN** a write is asked for with who asked left empty
- **THEN** it is refused naming that field, and nothing is read or written

### Requirement: No credential is passed on a command line

The protocol SHALL refuse a remote whose address holds a password, naming the address without it, so that no secret reaches a command line, a commit or a report; reaching a remote is left to git's own credential helpers (71; core.3).

#### Scenario: A password in the address
- **WHEN** a writer is handed the remote `https://bot:s3cret@example.org/inbox.git`
- **THEN** the write is refused before git runs, and the refusal does not hold `s3cret`

### Requirement: Each call to the remote is one try to its limit

The protocol SHALL run each git call that reaches a remote, the fetch into the copy and the push, as one try through `weir-bounded` to `TRY_FOR`, ended at that limit with everything it started (69, C.3 as amended at blueprints ad3a1ae; core.53). No call of the protocol SHALL list the remote's branches. Every git call that reaches no remote SHALL run to its end as before.

#### Scenario: A remote that never answers a fetch
- **WHEN** a remote takes the call and never answers, its limit is 300 ms counted once the remote has taken the call, and a fetch of a branch is asked
- **THEN** the fetch fails at the fetch step in under five seconds, naming `git fetch`, the remote's address and `300ms`, and the process the call started is gone

### Requirement: A stopped push fails the write and is never replayed

A stopped push SHALL fail the write at its move step. It is no refusal: the protocol SHALL neither read the branch again nor form the write again (44; C.3 as amended at blueprints ad3a1ae; core.26, core.53).

#### Scenario: A remote that never answers a push
- **WHEN** a commit is moved onto a branch whose remote never answers, and the branch's limit is 300 ms counted once the remote has taken the push
- **THEN** the move fails at the move step, naming `git push`, the remote's address and `300ms`, and is not a refusal

### Requirement: A stopped call's failure names its call, its remote and its limit

A stopped call's failure SHALL be git's last line on standard error and `; `, where git wrote one, then `weir-bounded`'s words naming `git fetch` or `git push`, the remote's address and the limit. Its standard output SHALL never be read as an answer (C.3 as amended at blueprints ad3a1ae; core.3, core.53).

#### Scenario: A stopped call's failure follows git's last line
- **WHEN** a stopped fetch's git wrote two lines on standard error, the last `fatal: x`, and then a stopped fetch's git wrote nothing there
- **THEN** the first failure is `fatal: x; ` then the stopped call's words, and the second is the words alone

### Requirement: A halted push fails the write and is never replayed

A halted push SHALL fail the write at its move step. It is no refusal: the protocol SHALL neither read the branch again nor form the write again (44; C.3; record 0008 as amended 2026-11-12; core.26, core.53).

#### Scenario: A halt ends a push its remote never answers
- **WHEN** a commit is moved onto a branch whose remote never answers, the branch's limit is the family's, and its caller's halt is set once the remote has taken the push
- **THEN** the move fails at the move step in under five seconds, naming `git push`, the remote's address and that its caller asked it stopped, it is not a refusal, and the process the call started is gone

### Requirement: A branch with no remote takes no halt

A branch with no remote makes no try, and its calls SHALL run to their end whatever its halt says (48; record 0008 as amended 2026-11-12; core.53).

#### Scenario: A branch with no remote takes no halt
- **WHEN** a write is asked of a branch with no remote, given a halt already set
- **THEN** it lands

### Requirement: A halted call's failure names its call and its remote

A halted call's failure SHALL be git's last line on standard error and `; `, where git wrote one, then `weir-bounded`'s words for a halted call naming `git fetch` or `git push` and the remote's address. Its standard output SHALL never be read as an answer (C.3; record 0008 as amended 2026-11-12; core.3, core.53).

#### Scenario: A halted call's failure follows git's last line
- **WHEN** a halted push's git wrote two lines on standard error, the last `fatal: x`, and then a halted push's git wrote nothing there
- **THEN** the first failure is `fatal: x; ` then the halted call's words, and the second is the words alone

### Requirement: A write makes no call before its push

A write to a branch on a remote SHALL form on the tip that its copy holds and push with that tip as the expected old value, and SHALL make no call to the remote before the push. It SHALL fetch the branch into its copy only after the remote refuses the push. A write that lands on its first try SHALL make one call to the remote, the push.

#### Scenario: A write on a copy at the remote's tip
- **WHEN** a writer's copy holds the branch at A, the remote's branch stands at A, and the writer asks for a write
- **THEN** the write lands on A on its first try, and the remote is called once, by the push

#### Scenario: A write on a copy behind its remote
- **WHEN** a writer's copy holds the branch at A, another machine has moved the remote's branch to B, and the writer asks for a write
- **THEN** the write is formed on A, its push is refused, one fetch brings B into the copy, and the write is formed again on B and lands there: it is tried twice, and the remote is called three times

#### Scenario: A first write on a copy that no fetch has made
- **WHEN** no fetch has made the writer's copy, the remote holds no branch of the name, and the writer asks for a write
- **THEN** the copy is made, the write lands as the branch's first commit on its first try, and the remote is called once, by the push

### Requirement: A landed write leaves the copy at its commit

Once a write lands on a branch on a remote, the writer's copy SHALL hold the branch at the write's commit, so that the next write from that copy forms on it with no fetch.

#### Scenario: Two writes in turn from one copy
- **WHEN** a writer lands a write on a branch whose copy stands at the remote's tip, and then asks for a second write
- **THEN** the second write is formed on the first write's commit, each lands on its first try, and the remote is called twice, by the two pushes

### Requirement: A stopped fetch fails the write and frees its lock

A fetch that a write makes after a refused push, and that stops at its limit, SHALL fail the write at its fetch step, naming the stopped fetch, and the machine's writers' lock SHALL be freed as on any failure (49; core.28, core.53).

#### Scenario: A write whose fetch is never answered
- **WHEN** a write's push is refused because the remote's branch has moved, the remote then never answers the write's fetch, and the remote's limit is 300 ms counted once the remote has taken the fetch
- **THEN** the write fails at the fetch step, naming `git fetch`, the remote's address and `300ms`, the machine's writers' lock is freed, and the process the fetch started is gone

### Requirement: A fetch or a write ends its tries at its caller's halt

A remote and a branch SHALL each be given its caller's halt, and each try of a fetch, or of a write's push or fetch, SHALL take that halt beside its limit and end at whichever comes first. A fetch begun with its halt set SHALL run no git. A remote or a branch given no halt SHALL run as before (C.3; record 0008 as amended 2026-11-12; core.53).

#### Scenario: A halt ends a fetch its remote never answers
- **WHEN** a remote takes the call and never answers, its limit is the family's, and its caller's halt is set once the remote has taken a fetch of a branch
- **THEN** the fetch fails at the fetch step in under five seconds, naming `git fetch`, the remote's address and that its caller asked it stopped, and naming no limit, and the process the call started is gone

#### Scenario: A fetch begun with its halt set reaches no remote
- **WHEN** a fetch of a branch on a remote that never answers is asked with its caller's halt already set
- **THEN** the fetch fails at the fetch step, naming `git fetch` and that its caller asked it stopped, and the remote was never called

### Requirement: A halted fetch fails the write and frees its lock

A fetch that a write makes after a refused push, and that its caller's halt ends, SHALL fail the write at its fetch step, naming the halted fetch, and the machine's writers' lock SHALL be freed as on any failure (49; record 0008 as amended 2026-11-12; core.28, core.53).

#### Scenario: A write halted while it fetches frees its lock
- **WHEN** a write's push is refused because the remote's branch has moved, the remote then never answers the write's fetch, the remote's limit is the family's, and its caller's halt is set once the remote has taken the write's fetch
- **THEN** the write fails at the fetch step in under five seconds, naming the halted fetch, and the machine's writers' lock is freed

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

### Requirement: A tip gives its commit's time

A tip SHALL give the time of the commit it stands at, its committer's date as git holds it, to the second and with its offset, with no call to the remote.

#### Scenario: A write's time read back
- **WHEN** a write whose clock reads `2026-12-15T10:00:00Z` lands, and the branch is read at its commit
- **THEN** the tip's time is `2026-12-15T10:00:00Z`, and the remote is not called by the read

#### Scenario: A commit made at another offset
- **WHEN** a branch's tip is a commit whose committer's date git holds as `2026-12-15T11:00:00+01:00`
- **THEN** the tip's time is `2026-12-15T11:00:00+01:00`, the instant of `2026-12-15T10:00:00Z`
