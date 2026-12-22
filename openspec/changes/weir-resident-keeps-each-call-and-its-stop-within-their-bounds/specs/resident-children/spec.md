# Spec Delta

## ADDED Requirements

### Requirement: Each child call has a limit

weir SHALL take no child call that names no limit, in a resident or in a process with no runtime. The limit SHALL count from when the call is made, so that a wait for a place under the tool's limit counts inside it. At the limit, weir SHALL end the child with its grace and say it stopped at its limit. A call whose limit passes before it has a place SHALL start no process and SHALL say so.

#### Scenario: A child that runs past its limit
- **WHEN** a resident runs `sleep 600` to its end with a limit of 5 seconds, and 5 seconds pass
- **THEN** the call answers that the child was stopped at its limit, and its record is gone

#### Scenario: A call that finds no place within its limit
- **WHEN** a tool with a limit of one child runs one, runs a second call to its end with a limit of 5 seconds, and 5 seconds pass
- **THEN** the second call answers that it stopped at its limit with no exit, no process ran for it, and the first child still runs

#### Scenario: A start that finds no place within its limit
- **WHEN** a tool with a limit of one child runs one, starts a second with a limit of 5 seconds, and 5 seconds pass
- **THEN** the start fails, naming the child's word and `5s`, and no process ran for it

#### Scenario: A wait for a place counts inside the limit
- **WHEN** a call with a limit of 5 seconds waits 3 seconds for its place and then runs `sleep 600`, and 2 more seconds pass
- **THEN** the call answers that the child was stopped at its limit

### Requirement: A call run to its end ends at its caller's halt

A call that runs a child to its end SHALL take its caller's halt, in a resident, in a process with no runtime and in the kit's scripted fake. Once the halt is set, weir SHALL end the child with its grace and say it halted, and a call that waits for a place SHALL stop waiting. A call begun with its halt set SHALL start no process and SHALL say it halted with no exit.

#### Scenario: A halt during a resident's call
- **WHEN** a core call runs `sh`, which prints `begun` and sleeps, through its resident's children, and its halt is set once `sh` has begun
- **THEN** the call answers that the child was halted, with the output `begun`, and the child's record is gone

#### Scenario: A halt during a call of a process with no runtime
- **WHEN** a process with no runtime runs `sh`, which writes a file and sleeps, and sets the call's halt from another thread once the file is there
- **THEN** the call answers that the child was halted, and the child's record is gone

#### Scenario: A halt during the wait for a place
- **WHEN** a tool with a limit of one child runs one, and a second call's halt is set while it waits for its place
- **THEN** the second call answers that it halted with no exit, and no process ran for it

#### Scenario: A call begun with its halt set
- **WHEN** a call is run with its halt already set through a resident's children, through the call of a process with no runtime, and through a kit's scripted fake
- **THEN** each answers that it halted with no exit, and no process starts

### Requirement: A wait of a process with no runtime ends at the call's limit

A wait of a process with no runtime on a child that it started SHALL take the caller's halt, and SHALL end the child with its grace at the call's limit or at the halt, whichever comes first. The exit SHALL say what stopped the child, where anything did.

#### Scenario: A wait that reaches the call's limit
- **WHEN** a process with no runtime starts `sleep 600` with a limit of 300 milliseconds, and waits on it
- **THEN** the wait answers that the child was stopped at its limit, and the child's record is gone

#### Scenario: A wait that is halted
- **WHEN** a process with no runtime starts `sleep 600`, waits on it, and sets the wait's halt from another thread
- **THEN** the wait answers that the child was halted, and the child's record is gone

### Requirement: The run of a credential's read takes no place

weir SHALL run a child that reads the host's key beside the tool's limit on its children: the run SHALL wait for no place and SHALL take none, so that a tool whose children fill its limit still reads its key. The run SHALL have its group, its record, its limit, its halt and its end at the stop, as each child has.

#### Scenario: A key read while every place is taken
- **WHEN** a tool with a limit of one child runs one, and reads its key
- **THEN** the read gives the key while the first child still runs

## MODIFIED Requirements

### Requirement: The tool's limit holds its children

weir SHALL run at most as many children at one time as the limit that the tool gives, the runs that read the host's key apart. A start beyond the limit SHALL wait until a child ends, until the call's own limit passes, or until the stop token is cancelled.

#### Scenario: A third child under a limit of two
- **WHEN** a tool with a limit of 2 starts three children that each wait for a word on their input
- **THEN** two run, and the third starts only once one of the two ends

### Requirement: A process with no runtime starts its children the same way

A process of a tool that has no tokio runtime SHALL start each child through the same call, in a process group of its own, with its record under the owner that the process names, and with its group killed where the process drops it. A call that it runs to its end SHALL run to its own limit or its caller's halt, and SHALL be given its own grace.

#### Scenario: A child of a process with no runtime
- **WHEN** a process with no runtime starts `sh`, which starts `sleep`, and then drops the child
- **THEN** the child's record named its owner while it ran, and `sh` and `sleep` both end when it is dropped

#### Scenario: A call with a grace of its own
- **WHEN** a process with no runtime runs a call with a limit of 300 milliseconds and a grace of 10 seconds, whose `sh` prints `graced` and exits 0 2.5 seconds after `SIGTERM`
- **THEN** the call answers that the child was stopped at its limit, with the exit 0 and the output `graced`

### Requirement: A process with no runtime looks at its child with no wait

weir SHALL give a process with no runtime a look at its child that does not wait. The look SHALL answer whether the child's leader has ended. Once it has, the look SHALL kill what is left of the group at once, remove the record, and give the leader's exit, as each later look, wait or end SHALL. A look past the call's limit SHALL ask the group to end, and a look past the grace after that SHALL kill it.

#### Scenario: A look before and after the leader ends
- **WHEN** a process with no runtime starts `sh`, which starts `sleep` in the background, waits for its input to close and exits 3, and looks at it before and after its input closes
- **THEN** the first look answers that `sh` runs and its record is there, and a later look gives exit 3, `sleep` is killed, the child's record is gone, and a wait then gives exit 3

#### Scenario: Looks past the call's limit
- **WHEN** a process with no runtime starts `sh`, which ignores `SIGTERM`, with a limit of 300 milliseconds and a grace of 200 milliseconds, and looks at it until a look gives its exit
- **THEN** the exit is by `SIGKILL` and says that the child was stopped at its limit, and the child's record is gone
