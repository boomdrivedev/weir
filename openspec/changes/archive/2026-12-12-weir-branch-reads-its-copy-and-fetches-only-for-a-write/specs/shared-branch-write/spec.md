# Spec Delta

## ADDED Requirements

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
- **WHEN** a write's push is refused because the remote's branch has moved, the remote then never answers the write's fetch, and the remote's limit is 300 ms
- **THEN** the write fails at the fetch step, naming `git fetch`, the remote's address and `300ms`, the machine's writers' lock is freed, and the process the fetch started is gone

### Requirement: A fetch or a write ends its tries at its caller's halt

A remote and a branch SHALL each be given its caller's halt, and each try of a fetch, or of a write's push or fetch, SHALL take that halt beside its limit and end at whichever comes first. A fetch begun with its halt set SHALL run no git. A remote or a branch given no halt SHALL run as before (C.3; record 0008 as amended 2026-11-12; core.53).

#### Scenario: A halt ends a fetch its remote never answers
- **WHEN** a remote takes the call and never answers, its limit is the family's, and its caller's halt is set 300 ms after a fetch of a branch begins
- **THEN** the fetch fails at the fetch step in under five seconds, naming `git fetch`, the remote's address and that its caller asked it stopped, and naming no limit, and the process the call started is gone

#### Scenario: A fetch begun with its halt set reaches no remote
- **WHEN** a fetch of a branch on a remote that never answers is asked with its caller's halt already set
- **THEN** the fetch fails at the fetch step, naming `git fetch` and that its caller asked it stopped, and the remote was never called

### Requirement: A halted fetch fails the write and frees its lock

A fetch that a write makes after a refused push, and that its caller's halt ends, SHALL fail the write at its fetch step, naming the halted fetch, and the machine's writers' lock SHALL be freed as on any failure (49; record 0008 as amended 2026-11-12; core.28, core.53).

#### Scenario: A write halted while it fetches frees its lock
- **WHEN** a write's push is refused because the remote's branch has moved, the remote then never answers the write's fetch, the remote's limit is the family's, and its caller's halt is set 300 ms after the write begins
- **THEN** the write fails at the fetch step in under five seconds, naming the halted fetch, and the machine's writers' lock is freed

## MODIFIED Requirements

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

### Requirement: A push refused while the branch stands still is a failure, not a replay

When a push is refused and a fresh read, on a remote after one fetch of the branch into its copy, finds the branch still at the tip the write was formed against, the protocol SHALL report the write failed with git's words and SHALL not form it again (44).

#### Scenario: A remote that refuses every push
- **WHEN** a write is pushed to a remote that refuses it for a reason other than the branch having moved
- **THEN** the write is reported failed, naming what git said, after one try

### Requirement: Each call to the remote is one try to its limit

The protocol SHALL run each git call that reaches a remote, the fetch into the copy and the push, as one try through `weir-bounded` to `TRY_FOR`, ended at that limit with everything it started (69, C.3 as amended at blueprints ad3a1ae; core.53). No call of the protocol SHALL list the remote's branches. Every git call that reaches no remote SHALL run to its end as before.

#### Scenario: A remote that never answers a fetch
- **WHEN** a remote takes the call and never answers, its limit is 300 ms, and a fetch of a branch is asked
- **THEN** the fetch fails at the fetch step in under five seconds, naming `git fetch`, the remote's address and `300ms`, and the process the call started is gone

### Requirement: A stopped call's failure names its call, its remote and its limit

A stopped call's failure SHALL be git's last line on standard error and `; `, where git wrote one, then `weir-bounded`'s words naming `git fetch` or `git push`, the remote's address and the limit. Its standard output SHALL never be read as an answer (C.3 as amended at blueprints ad3a1ae; core.3, core.53).

#### Scenario: A stopped call's failure follows git's last line
- **WHEN** a stopped fetch's git wrote two lines on standard error, the last `fatal: x`, and then a stopped fetch's git wrote nothing there
- **THEN** the first failure is `fatal: x; ` then the stopped call's words, and the second is the words alone

### Requirement: A halted call's failure names its call and its remote

A halted call's failure SHALL be git's last line on standard error and `; `, where git wrote one, then `weir-bounded`'s words for a halted call naming `git fetch` or `git push` and the remote's address. Its standard output SHALL never be read as an answer (C.3; record 0008 as amended 2026-11-12; core.3, core.53).

#### Scenario: A halted call's failure follows git's last line
- **WHEN** a halted push's git wrote two lines on standard error, the last `fatal: x`, and then a halted push's git wrote nothing there
- **THEN** the first failure is `fatal: x; ` then the halted call's words, and the second is the words alone

## REMOVED Requirements

### Requirement: A stopped read fails the write and lets its lock go

**Reason**: A read of a branch on a remote reads its copy and makes no call, so no read stops at a limit.

**Migration**: A write calls the remote by its push, and by its fetch after a refused push: "A stopped push fails the write and is never replayed" and "A stopped fetch fails the write and frees its lock" hold its failures.

### Requirement: A read or a write ends its tries at its caller's halt

**Reason**: A read makes no try, so a halt has no read to end.

**Migration**: "A fetch or a write ends its tries at its caller's halt" gives a remote and a branch their caller's halt, for each fetch and each push.

### Requirement: A halted read fails the write and lets its lock go

**Reason**: A write's read makes no call, so no halt ends it.

**Migration**: "A halted push fails the write and is never replayed" and "A halted fetch fails the write and frees its lock" hold a halted write's failures.
