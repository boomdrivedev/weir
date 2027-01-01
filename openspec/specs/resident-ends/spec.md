# resident-ends Specification

## Purpose
The one line that weir-resident writes to a resident's log before the resident ends, naming why it ends, the form of each line that it writes there, the line that a start writes for a last run that ended with no line, the end of a resident whose work stands still, and the end of one store of a resident that LiveStore shut by itself.

## Requirements

### Requirement: A resident writes one line before it ends

Where a tool ends its resident's run, weir SHALL write one line to the resident's log that names why the run ends, and SHALL then remove the run's mark. The line SHALL name one of these: idle, with the limit that passed; a take-over, with the version that takes over; a client's ask to end, with the client's version and process id; a signal, with its name; or an error, with its words.

#### Scenario: Each reason to end
- **WHEN** a run ends idle with the limit 600 seconds; by a take-over by `0.40.0`; by a take-over by `0.31.0-bolt.reads-its-store.2`; at the ask of a client of `0.39.0` with the process id `4242`; on `SIGTERM`; or on the error `the store's folder is gone`
- **THEN** the log's last line ends with, in turn, `ends: idle for 600s`, `ends: 0.40.0 takes over`, `ends: 0.31.0-bolt.reads-its-store.2 takes over`, `ends: asked to end by 0.39.0, pid 4242`, `ends: signal SIGTERM` or `ends: error: the store's folder is gone`

#### Scenario: One line for each run
- **WHEN** a run starts and ends idle
- **THEN** the log holds one line, and the state folder holds no mark of a run

### Requirement: Each line of the log starts with its time and the resident's name

Each line that weir writes to a resident's log SHALL be one line: the time of the run's clock in UTC to the second, as `2026-12-12T05:53:31Z`, a space, the resident's name as the tool gives it, a colon and a space, and the line's words. A line break in the words SHALL be written as a space.

#### Scenario: A line's form
- **WHEN** the run's clock reads `2026-12-12T05:53:31.250Z`, the tool names its resident `tool host`, and the run ends on the error `the store's folder` and `is gone` on two lines
- **THEN** the log holds the one line `2026-12-12T05:53:31Z tool host: ends: error: the store's folder is gone`

### Requirement: A run is marked while it runs

As a resident's run starts, and after the record of the newest version is raised, weir SHALL write `resident/run` in the tool's state folder, whole, with `format: weir-run/1`, the run's process id, its version where it has one, and its start time in UTC. weir SHALL make `resident/` in a state folder that stands, and SHALL never make the state folder itself.

#### Scenario: The mark of a run that runs
- **WHEN** a run of `0.39.0` with the process id `4242` starts at `2026-12-12T05:00:00Z`
- **THEN** `resident/run` names `weir-run/1`, `4242`, `0.39.0` and `2026-12-12T05:00:00Z`

#### Scenario: A state folder that is gone
- **WHEN** a run starts in a state folder that is not there
- **THEN** the start fails, naming the folder, and makes no folder

### Requirement: A run may hold many files open

As a resident's run starts, weir SHALL raise the process's soft limit of open files to 65,536, or to its hard limit where that is less, whatever started the resident. weir SHALL never lower it. Where the system refuses, weir SHALL write one line that says so, and the run SHALL go on.

#### Scenario: A resident that launchd started
- **WHEN** a run starts in a process with the soft limit 256 and no hard limit
- **THEN** the process and those that it starts may each hold 65,536 files open

### Requirement: A start says that the last run ended with no line

Where a run starts and the mark of an earlier run is still there, weir SHALL first write one line to the log that says that the last run ended with no line, with the last run's version, process id and start time. Where the mark does not read, the line SHALL say that the last run ended with no line and why its mark does not read.

#### Scenario: A run that was killed
- **WHEN** a run of `0.39.0` with the process id `4242` starts at `2026-12-12T05:00:00Z` and is killed, writing nothing, and a run starts
- **THEN** the start writes the line `the last run, of 0.39.0, pid 4242, started 2026-12-12T05:00:00Z, ended with no line`

#### Scenario: A run that wrote its line
- **WHEN** a run ends by a take-over, and the run of the version that takes over starts, as a restart in place with the same process id
- **THEN** the start writes no line about the last run

#### Scenario: A mark that does not read
- **WHEN** `resident/run` names the format `weir-run/2`, and a run starts
- **THEN** the start writes one line that says that the last run ended with no line and that its mark does not read, naming its format

### Requirement: A resident's stop writes why it ends as it begins

Where a tool stops its resident through the resident's run, weir SHALL write the line of why the run ends and remove the run's mark before it cancels or waits for any task. weir SHALL then stop the resident's tasks within the bound that the tool gives, also where the log did not take the line, and SHALL answer both how the line went and what still runs.

#### Scenario: A stop that waits on a task
- **WHEN** a run stops on `SIGTERM` while a task of the resident waits for a word after its stop token is cancelled
- **THEN** the log's last line ends with `ends: signal SIGTERM` and the run's mark is gone while the stop still waits, and the stop returns once the task has its word

#### Scenario: A resident killed during its stop
- **WHEN** a run stops on `SIGTERM`, is killed while its stop waits, and a run starts
- **THEN** the start writes no line about the last run

#### Scenario: A log that does not take the line
- **WHEN** a run stops, and its log fails each write
- **THEN** the resident's tasks are stopped, and the stop answers that the log did not take the line and that nothing still runs

### Requirement: A resident whose work stands still ends itself

weir SHALL watch a resident from a thread outside the resident's runtime, which marks itself every 5 seconds. Where the runtime made no mark for 60 seconds, or one turn of a queue ran for 60 seconds since its start or since its last step with a bound of its own, weir SHALL write the line of an end on an error, remove the run's mark, and end the process with the exit code 1. The process SHALL wait for nothing but that line, and for the line at most 5 seconds.

#### Scenario: A real process that hangs
- **WHEN** a process runs as the resident `tool host` with a limit of 3 seconds, and each thread of its runtime blocks
- **THEN** the process ends with the exit code 1, its log's one line ends with `tool host: ends: error: the runtime stood still for 3s`, and the state folder holds no mark of a run

### Requirement: The line of a hang names what stood still

The line SHALL name the runtime, or the queue by its thing and the kind of the message whose turn it was. It SHALL show no thing whose name holds a secret. The line SHALL go to the resident's standard error, under the name of its program, where the resident has no run or its log refuses the line, and also where the standard error is a terminal.

#### Scenario: A turn that blocks
- **WHEN** the runtime marks itself, and the decision of a request of the thing `b` runs for 60 seconds
- **THEN** the line ends with ``ends: error: the queue of `b` stood still: its turn of a request ran for 60s``

#### Scenario: A thing whose name holds a secret
- **WHEN** a turn of a thing whose name is an issuer's token stands still
- **THEN** the line names the kind of its message, and does not hold the token

### Requirement: Each resident is watched with no call of its tool

weir SHALL watch the runtime that it builds for a resident, and the runtime of several threads that a resident built itself from the first store that it opens on it while its run goes on. No setting SHALL change the 60 seconds. A test MAY give another limit through the kit.

#### Scenario: A resident that calls nothing of the watch
- **WHEN** a resident starts its run, builds its runtime through weir and calls nothing else, and each thread of the runtime blocks
- **THEN** the resident ends itself

### Requirement: What only takes long is no hang

weir SHALL count the 60 seconds on a clock that stands still while the computer sleeps. Where the watching thread itself wakes more than 5 seconds late, weir SHALL end nothing at that look and SHALL begin the count again. The time of a turn SHALL stand still while it waits for a thread of the blocking pool, as long acts can hold them all. weir SHALL NOT end a resident for an act beside a queue, however long it runs, nor for having nothing to do.

#### Scenario: A sleep and a busy computer
- **WHEN** 55 seconds pass with no mark, and the thread's next look comes 11 seconds later, or an hour later
- **THEN** nothing ends at that look, and the resident ends only once 60 more seconds pass with no mark

#### Scenario: An act of 20 minutes
- **WHEN** an act runs for 20 minutes beside its queue, and for the last 10 of them holds the one thread of the blocking pool while a request of the same thing waits
- **THEN** the resident does not end, and the request is answered once the act lets the thread go

### Requirement: A turn that goes from one bounded step to the next is no hang

Each commit of a turn has a bound of its own, and so has each wait for the store's tables (resident-queues). weir SHALL begin the 60 seconds of a turn again at each look at the thing's state, when a commit of that turn begins, when it gets its store's turn and when the commit ends, held in time or not.

#### Scenario: Commits that together take two minutes
- **WHEN** a turn writes to the host's own store and to its thing's, and each commit waits 28 seconds for its store and ends 35 seconds after that
- **THEN** the resident does not end, and the request gets its events

### Requirement: Calls that hold the whole blocking pool are not found

As the time of a turn stands still while it waits for a thread of the blocking pool, weir does not find calls that hang and hold every thread of the pool while the runtime goes on. weir SHALL NOT end a resident for them.

#### Scenario: Every thread of the pool is held
- **WHEN** an act holds the one thread of the blocking pool, and a turn waits for it for 10 minutes
- **THEN** the resident does not end

### Requirement: A store that LiveStore shut by itself ends alone

Where LiveStore shuts an open store by itself, as where a materializer of it fails, weir SHALL shut that store, SHALL keep it closed until the resident starts again, and SHALL NOT end the resident for it. The resident's other stores SHALL go on. What the store's log holds SHALL be read at the next start.

#### Scenario: One of two stores closes
- **WHEN** a resident holds two stores, each with its queues, and a materializer of the first fails
- **THEN** a request to the second gets its events, and the first, opened again by the next start, holds each event that its log held

### Requirement: A closed store ends its turns and its requests at once

Once weir has shut such a store, each request of its queues that waits, and each new one, SHALL fail at once with words that name the store, LiveStore's cause and that the store stays closed until the resident starts again. weir SHALL try no message of it again.

#### Scenario: Requests to the closed store
- **WHEN** a request waits for its event's place in the cloud's order, the store closes by itself, and a second request comes
- **THEN** both fail with the store, the cause and that it stays closed, and an act of the store that ends then leaves nothing that waits

### Requirement: A closed store of the host ends only what needs it

A turn that has to write to a closed store of the host SHALL fail with the words of that store, as SHALL a repeat of a request that was answered before. A request SHALL end with them, and any other message, the end of an act among them, SHALL stay on the list of what waits with those words. A turn that does not need that store SHALL go on. Where the tool reads the host's store for a thing's state, each turn of the thing needs it.

#### Scenario: A closed store of the host
- **WHEN** the host's own store closes by itself while an act of a thing runs, and the act ends
- **THEN** the end is recorded in the thing's store, a request that writes to the thing's store alone gets its events, and one that writes to the host's store fails with the words of that store

#### Scenario: An act's end in a tool that reads the closed store
- **WHEN** a tool reads the host's store for a thing's state, that store closes by itself while an act of the thing runs, and the act ends
- **THEN** the end is not recorded, and the queues say that the act waits, with the words of that store

#### Scenario: A repeat of an answer from both stores
- **WHEN** a request got an event of each store, the host's own store closes by itself, and the request comes again with the same id
- **THEN** it fails with the words of that store, and does not get the thing's event alone

### Requirement: A closed store has one line in the log

weir SHALL write one line to the resident's log for each store that LiveStore shut by itself, which names the store, the cause and that the store stays closed until the resident starts again. The line SHALL hold no secret and no path of the computer. It SHALL go to the standard error where the line of a hang goes there.

#### Scenario: The line of a real process
- **WHEN** a materializer of the store `kit_local` of the resident `tool host` fails with `the event breaks`
- **THEN** the log holds one line that starts, after its time, with `tool host: the store kit_local is closed, as LiveStore shut it by itself:` and ends with `the event breaks; it stays closed until the resident starts again`, and the process goes on
