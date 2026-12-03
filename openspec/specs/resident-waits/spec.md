# resident-waits Specification

## Purpose
A tool's wait on a fact about one thing in its store, such as a place or a branch: what wakes the wait, and what never wakes it.

## Requirements

### Requirement: A wait follows the rows of one thing

A tool SHALL name the thing that a wait follows by a query of its open store that reads the thing's rows. weir SHALL keep the query's last result for the wait. weir SHALL wake the wait when a commit to the store changes that result, whether the tool committed it or the store's sync brought it.

#### Scenario: A commit about the thing wakes its wait
- **WHEN** a wait follows the note `n1` of a test store, and the tool commits an event that changes `n1`'s row
- **THEN** the wait wakes once, and gives `n1`'s new row

#### Scenario: A commit about another thing does not wake the wait
- **WHEN** a wait follows the note `n1`, and the tool commits an event that changes only the note `n2`
- **THEN** the wait does not wake before its minute

### Requirement: A read of the store never wakes a wait

weir SHALL NOT wake a wait on a read of the store, by the tool, by another wait or by the wait's own read at its minute.

#### Scenario: Reads with no commit
- **WHEN** a wait follows the note `n1`, and the tool reads every table of the store 100 times with no commit
- **THEN** the wait does not wake before its minute

#### Scenario: Two waits on one thing
- **WHEN** two waits follow the note `n1`, and the first wakes at its minute and reads `n1`'s row
- **THEN** the second wait does not wake for that read

### Requirement: A wait wakes once a minute where no commit wakes it

Where no commit wakes a wait for 60 seconds, weir SHALL read the thing's rows once, keep the result, and wake the wait, so that the tool asks again. A commit SHALL start the minute again.

#### Scenario: An idle hour
- **WHEN** a wait follows the note `n1` on a paused clock, and no event is committed for 60 minutes
- **THEN** the wait wakes 60 times, and no more

### Requirement: A commit between the tool's read and its wait still wakes the wait

weir SHALL let the tool mark a wait's result seen before the tool reads what it needs. A commit that changes the thing's rows after that mark SHALL wake the wait at once, though the commit came before the tool began to wait.

#### Scenario: A commit during the tool's read
- **WHEN** the tool marks the wait on `n1` seen, a commit changes `n1`'s row, and the tool then waits
- **THEN** the wait returns at once with `n1`'s new row

### Requirement: A wait for a fact returns once the fact holds

A tool SHALL give a wait a test of the thing's rows that gives an answer where the fact holds. weir SHALL run the test on the rows at the start and at each wake, and SHALL return the first answer that it gives.

#### Scenario: The fact holds at the start
- **WHEN** the tool waits until the note `n1` is archived, and `n1` is already archived
- **THEN** the wait returns at once, and starts no timer

#### Scenario: The fact holds after a commit
- **WHEN** the tool waits until `n1` is archived, and then commits the event that archives it
- **THEN** the wait returns with the answer once the commit is held

### Requirement: A wait ends with the tool's stop and with its store

weir SHALL end a wait where the stop token that the tool gave is cancelled, saying that the wait stopped. weir SHALL end a wait where its store shuts, saying that the store is shut.

#### Scenario: The tool stops
- **WHEN** the tool cancels the stop token of a wait on `n1` that has no answer
- **THEN** the wait ends at once, saying that it stopped

#### Scenario: The store shuts
- **WHEN** the tool shuts the store while a wait on `n1` waits
- **THEN** the wait ends, saying that the store is shut
