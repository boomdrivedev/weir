# resident-test-kit Specification

## Purpose
What a unit test of a tool takes from the resident's skeleton, so that the test starts no process unless it must, waits on no real time, and leaves nothing that runs.

## Requirements

### Requirement: A kit runs a test on a paused clock

A kit SHALL run its test on a tokio runtime of one thread, with tokio's clock paused, and with the edge's clock at the start time that the test's setup gives, else `2026-01-01T00:00:00Z`.

#### Scenario: An hour that passes at once
- **WHEN** a kit's test sleeps for one hour
- **THEN** the sleep returns with no hour of real time, and the kit's clock reads one hour after its start

### Requirement: A kit gives a scratch data folder and state folder that go with it

A kit SHALL give its test a data folder and a state folder of its own, each made new for the test, and SHALL remove both at the kit's end.

#### Scenario: The state folder of a kit
- **WHEN** a kit's test writes a file in the kit's state folder
- **THEN** the file is there for the test, and the folder is gone after the kit's end

#### Scenario: The data folder of a kit
- **WHEN** a kit's test writes a file in the kit's data folder
- **THEN** the file is there for the test, and the folder is gone after the kit's end

### Requirement: A kit's folder goes once nothing writes in it

At its end after a test that returned, a kit SHALL wait for each call that still runs on its blocking pool, at most 5 seconds on the system's clock, before it removes the state folder. Where a call still runs then, the test SHALL fail, saying so. Where the folder does not go, the test SHALL fail, naming each file that is still there by its path in the folder.

#### Scenario: A call that still writes
- **WHEN** a kit's test returns while a call on the blocking pool still writes files in the state folder
- **THEN** each write of the call succeeds, and the folder is then gone

#### Scenario: A call that hangs
- **WHEN** a kit's test returns while a call on the blocking pool waits for what never comes
- **THEN** the kit's end waits 5 seconds, and the test fails, saying that the call still ran

#### Scenario: A file that stays
- **WHEN** a kit's state folder still holds `a-file` and `stores/kit_local/log`
- **THEN** the kit names the two by those paths

### Requirement: A kit opens a store for its test

A kit SHALL open a store of the schema that the test gives, with the store as the cloud speaks it that the test gives beside it, and the kit's own build, the revision `kit` built by `the kit`, with the kit's data folder and state folder, for the drive `local`, through the same opening that a tool takes, so that the store lies in the kit's data folder. The store SHALL never sync, and SHALL shut at the kit's end.

#### Scenario: A test store and a wait on it
- **WHEN** a kit's test opens a store, waits until the note `n1` is written, and commits the event that writes it
- **THEN** the wait returns, and no network is reached

#### Scenario: The kit's store lies in its data folder
- **WHEN** a kit's test opens a store
- **THEN** the store's folder is `stores/kit_local/` of the kit's data folder, and the kit's state folder holds no `stores/kit_local/`

#### Scenario: The kit's store names the kit's build
- **WHEN** a kit's test opens a store
- **THEN** the store's tables hold `build` with no row, whose column `name` has the default `revision kit, built by the kit`

#### Scenario: A commit from inside a core call
- **WHEN** a core call of a kit's test commits an event to a store, and the store's leader holds the event before the store's session follows
- **THEN** the commit returns once the session has followed, though the paused clock stands still until the core call ends

### Requirement: A kit fakes the child call with a script

A kit SHALL give a fake of the child call that answers each call by the program, the arguments and the answer that the test scripts. The fake SHALL start no process, and SHALL keep each call for the test to read. A call that the test did not script SHALL fail, naming the program and its arguments.

#### Scenario: A scripted call
- **WHEN** a test scripts `git rev-parse HEAD` to exit 0 with `abc` on its output, and the code under test calls `git rev-parse HEAD`
- **THEN** the call gets exit 0 and `abc`, no process starts, and the kit holds the one call

#### Scenario: A call the test did not script
- **WHEN** the code under test calls `git fetch`, which the test did not script
- **THEN** the call fails, naming `git` and `fetch`

### Requirement: A kit's real child is the tool's child, and ends with the kit

A kit SHALL give its test the same child call that a resident takes, with its records in the kit's state folder. At the kit's end, weir SHALL end each group that the kit's children still hold, whether the test passed, failed or panicked.

#### Scenario: A test that forgets its child
- **WHEN** a kit's test starts `sh`, which starts `sleep` in its group, and the test ends without ending the child
- **THEN** at the kit's end `sh` and `sleep` are both killed, and `children/` holds no record

#### Scenario: A test that panics
- **WHEN** a kit's test starts a child and then panics
- **THEN** the child's group ends, and the test fails with its own panic

### Requirement: A kit stops each server with the server's own command

A kit SHALL take, with each server that a test starts, the command that stops the server. At the kit's end, weir SHALL run each such command through the child call, and then SHALL end each group that is left. Where the kit's end runs past the test's limit, the kit SHALL run, as it does after a panic, each stop command that its end did not start.

#### Scenario: A server that leaves its group
- **WHEN** a kit's test starts a server that moves into a session of its own, and gives the kit the server's stop command
- **THEN** at the kit's end the kit runs the stop command, and the server has ended

#### Scenario: A stop command that hangs
- **WHEN** a kit's test with a limit of 1 second gives the kit two stop commands, the first of which never ends, and returns
- **THEN** the test fails at its limit, and the kit runs the second stop command

### Requirement: The paused clock stands still while a real child runs

While a kit's real child runs, the kit's clock SHALL move only when the test moves it. A grace that weir gives a real child SHALL pass only when the test moves the clock past it.

#### Scenario: A grace moved by the test
- **WHEN** a kit's test ends a real child that ignores `SIGTERM`
- **THEN** weir sends no `SIGKILL` until the test moves the clock past the child's grace, and then the child's group ends

### Requirement: No real child of a test runs past its limit

Each real child that a kit starts SHALL carry the shorter of its call's limit and the kit's limit of 10 minutes. The kit SHALL measure it on the system's clock, not on the test's paused clock. At that limit, the kit SHALL kill the child's group, the call SHALL answer that the child was stopped at its limit, and the test SHALL fail, naming the child's word and the limit. No test SHALL assert a speed from the limit.

#### Scenario: A real child that never ends
- **WHEN** a kit's test starts a real child `sleep 600` with a limit of 1 second, and awaits its end
- **THEN** the child's group ends at the limit, the await returns, and the test fails, naming the child's word and its limit

#### Scenario: A call whose limit is longer than the kit's
- **WHEN** the kit is told of a child whose call's limit is 30 days, and of one whose limit is 1 second
- **THEN** it holds the first to 10 minutes and the second to 1 second

### Requirement: No test runs past its limit

A kit's test SHALL carry a limit: its setup's, else 10 minutes. The kit SHALL measure the limit on the system's clock. The kit's end after the test SHALL run under the same limit. Where the test, or the kit's end, still runs at its limit, the kit SHALL end as it ends after a panic, and the test SHALL fail, naming the limit. No test SHALL assert a speed from the limit.

#### Scenario: A test that awaits what nothing sends
- **WHEN** a kit's test with a limit of 1 second awaits a channel that nothing sends on, and starts no child
- **THEN** the test fails at its limit, naming the limit, and the kit's state folder is gone

#### Scenario: A kit's end that waits on a task that ignores its stop
- **WHEN** a kit's test with a limit of 1 second starts a task on the kit's tasks that ignores its stop, and returns
- **THEN** the test fails at its limit, naming the limit, and the kit's state folder is gone

### Requirement: A test that blocks its thread ends at its limit

Where the runtime of a kit's test does not answer the test's limit within 2 seconds, as where the test blocks the kit's one thread, weir SHALL end each kit that is live in the test's process as a kit ends after a panic: it SHALL run each of the kit's stop commands that has not run, kill the kit's children's groups and remove the kit's state folder. weir SHALL then end the test's process, failed, naming the limit.

#### Scenario: A test that blocks its thread
- **WHEN** a kit's test with a limit of 1 second blocks the kit's one thread
- **THEN** the test's process ends, failed, naming the limit

#### Scenario: A test that blocks its thread beside another kit
- **WHEN** a kit's test with a limit of 1 second blocks the kit's one thread, while another kit's test in the same process holds a server in a session of its own and a child `sh` that starts `sleep` in its group
- **THEN** the other kit runs the server's stop command and the server ends, `sh` and `sleep` are killed, the state folders of both kits are gone, and the test's process ends, failed, naming the limit

### Requirement: No kit starts a child that outlives a blocked test's process

Where weir ends the kits of a test's process whose test blocks its thread, weir SHALL run every kit's stop commands before it kills any kit's groups, and a kit that starts once weir begins to end the kits SHALL wait for the process's end and start nothing. weir SHALL close each kit's children to new records before it reads the kit's records, so that a child started while they are closed fails at its record and runs no process, and SHALL remove no record before it kills its group.

#### Scenario: Kits that start as a blocked test's process ends
- **WHEN** a kit's test with a limit of 1 second blocks the kit's one thread, while a kit listed before it in the same process starts a child `sh` that starts `sleep` in its group as another kit's server's stop command runs, and a kit starts then
- **THEN** `sh` and `sleep` are killed, the server ends, the kit that started then starts no child, the state folders of the kits listed are gone, and the test's process ends, failed, naming the limit

#### Scenario: A start once a kit's children close
- **WHEN** weir closes a listed kit's children to new records as it ends the kits of a blocked test's process, and the kit's test then starts a child `touch`
- **THEN** the start fails at its record, `touch` does not run, and once weir has killed the kit's groups, the kit's state folder is gone

### Requirement: A kit serves a fake cloud of a store

The kit SHALL serve a fake cloud for a test on 127.0.0.1. It speaks LiveStore's sync as the cloud's object does, writes events of its own that no client pushed, and answers the head key's address and the snapshot ask with a head that a test seed signs over its log under the domain `example.dev`. It SHALL give the attachment that syncs an opening with it, and reach no other network.

#### Scenario: A copy of a fake cloud's own events
- **WHEN** a test's fake cloud writes two events of its own, and a ledger copy that the kit attaches to it takes its head
- **THEN** the copy's log holds the two events, each with the fake cloud's client and session, and the copy takes the head at size 2

### Requirement: A kit's fake cloud takes what a host says of itself

The kit's fake cloud SHALL take a host's facts in the header of an upgrade and by the call, and answer who is connected. It SHALL record, by each client's token, the facts of each upgrade and each change, and count the asks. A test SHALL be able to have a client's facts refused with a refusal of its own and to fail a number of a client's changes. The fake SHALL refuse facts that do not read, and facts of more than 2,048 bytes, as the cloud does.

#### Scenario: A test that refuses a host's facts
- **WHEN** a test has the fake cloud refuse a client's facts with `host` and words of its own
- **THEN** the client's upgrade and its change are each answered 400 with that refusal, and the fake keeps the facts of both

### Requirement: A kit's fake cloud lets a test move a store's connection

A test SHALL be able to have the fake cloud's attachment for a drive's store, to say which hosts the fake answers as connected, to close a client's sockets, and to act while a client's upgrade is on its way.

#### Scenario: A test that closes a socket
- **WHEN** a test closes the sockets of a connected store
- **THEN** the store connects again, and the fake records a second upgrade

### Requirement: A kit runs a tool's queues with fake acts

A kit SHALL open the same queues that a resident opens, on the kit's tasks and paused clock, with acts whose replies the test scripts by the act's id: an outcome, a failure among them, after a time, a panic, or a reply that is held until the test lets it go. The fake SHALL start no process and SHALL keep each run and each effect. A run that the test did not script SHALL fail the test, naming the act.

#### Scenario: A slow act
- **WHEN** a test scripts a reply after 20 seconds for an act with a timeout of 30
- **THEN** the act's end comes once the clock has moved 20 seconds, with no real wait

#### Scenario: A late act
- **WHEN** a test holds an act's reply, waits until the run has begun, makes another request, and lets the reply go
- **THEN** the function gets the request first and the act's end after it

#### Scenario: An act the test did not script
- **WHEN** the code under test begins the act `push-3`, which the test did not script
- **THEN** the test fails, naming `push-3`

### Requirement: A kit kills a tool's queues at a point

A kit SHALL kill a tool's queues at the point that the test names: before a decision's commit, before an act's run, before the commit of an act's end, or before news is read. A kill SHALL drop each task where it is, with no grace and no answer. The fake's effects and the store's events SHALL stay for the queues that open next. A kit SHALL let a test wait until its queues have no message and no act left.

#### Scenario: A kill before an act runs
- **WHEN** a test kills the queues before an act's run, and opens them again
- **THEN** the store holds the event that begins the act, the fake holds no run from before the kill, and the function gets the act as unfinished

#### Scenario: Queues that are idle
- **WHEN** a test waits until its queues are idle while an act with a reply after 20 seconds runs
- **THEN** the wait returns only once the act's end is in the store

### Requirement: The kit writes what a store's sync brings
The kit SHALL give a test `brought`, which writes events into an open store as the store's sync writes what the cloud sends: with no check, since the cloud took each event from its writer. It exists under the feature `kit` alone, so no tool's program holds it. The events SHALL have the store's own client. A test that needs another writer uses the fake cloud's `Cloud::write`.

#### Scenario: An event that a sync brings
- **WHEN** a test gives `brought` an event with a path in a field of words, which the store's commit refuses
- **THEN** the store holds the event, with the store's own client as its writer

#### Scenario: A store that is shut
- **WHEN** a test gives `brought` an event for a store that is shut
- **THEN** it gives the words that say so, and writes nothing

### Requirement: A kit opens a store with what a tool says of its fields

A kit SHALL let a test open its store with the same words that a tool gives at its own opening: the fields that may hold a path, the fields that hold an identifier, the fields that hold a name out of a repository, the fields of words that somebody wrote for others, the folders that it knows, and the tool's own check. A store that a test opens without them SHALL have none.

#### Scenario: A tool's fields in the kit
- **WHEN** a kit's test opens a store with a field named for a path, and commits an event with a path in that field and then one with a path in another
- **THEN** the store takes the first and refuses the second, naming its field
