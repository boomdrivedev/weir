# resident-children Specification

## Purpose
The one call through which a tool starts each process: the child's process group, its record in the tool's state folder, its end, the tool's limit on its children, and the end of leftover groups when a resident starts.

## Requirements

### Requirement: Each child runs in a process group of its own

weir SHALL start each process that a tool gives it as the leader of a new process group, whose id is the child's pid. Each process that the child starts and that does not leave the group SHALL be in that group.

#### Scenario: A child and the process it starts
- **WHEN** a tool starts `sh`, which starts `sleep` and waits on it
- **THEN** `sh` and `sleep` are both in the process group whose id is the pid of `sh`

### Requirement: A child dropped ends with its whole group

Where a tool drops a child that runs, weir SHALL kill the child's whole process group at once. Where the task that owns a child drops before the child's leader is waited on, as where a resident's runtime drops its tasks with no stop, weir SHALL kill the child's whole process group.

#### Scenario: A dropped child with a grandchild
- **WHEN** a tool drops a child `sh` that runs, whose `sleep` runs in its group
- **THEN** `sh` and `sleep` both end, and the child's record goes

#### Scenario: An owner task dropped with no stop
- **WHEN** a resident's runtime drops the task that owns a child `sh`, whose `sleep` runs in its group, with no stop
- **THEN** `sh` and `sleep` both end

### Requirement: A child that its owner ends is given its grace

Where a tool ends a child, weir SHALL send `SIGTERM` to the child's group, wait for the leader for the child's grace, then send `SIGKILL` to the group, and wait at most 5 seconds more for the leader. The grace SHALL be the one the tool gave at the start, else 2 seconds.

#### Scenario: A child that ends on SIGTERM
- **WHEN** a tool ends a child that exits 0 on `SIGTERM`
- **THEN** the child ends with exit 0 within its grace, and weir sends no `SIGKILL`

#### Scenario: A child that ignores SIGTERM
- **WHEN** a tool ends a child that ignores `SIGTERM`, and the child's grace passes
- **THEN** weir kills the child's group, and gives the child's end by `SIGKILL`

### Requirement: What is left of a group ends with its leader

Where a child's leader ends by itself, weir SHALL kill each process that is left in the child's group before it gives the child's exit, and SHALL then remove the child's record.

#### Scenario: A leader that leaves a process behind
- **WHEN** a child `sh` starts `sleep` in the background and exits 0
- **THEN** weir gives exit 0, `sleep` is killed, and the child's record is gone

### Requirement: Each child is recorded before it does its work

The child SHALL write its record `children/<pid>` in the tool's state folder between its fork and its exec. The record SHALL hold `format: weir-child/1`, the owner's pid, the owner's start time and the word that the tool gave for the child. A child whose record cannot be written SHALL NOT start, and its start SHALL fail, naming the folder. weir SHALL make `children/` in a state folder that stands, and SHALL never make the state folder itself.

#### Scenario: The record of a child that runs
- **WHEN** a tool starts a child `git` that runs
- **THEN** `children/<pid>` holds the owner's pid, the owner's start time and the word `git`

#### Scenario: A folder that takes no record
- **WHEN** a tool starts a child and its `children/` folder cannot be written
- **THEN** the start fails, naming the folder, and no process runs the child's program

#### Scenario: A state folder that is gone
- **WHEN** a tool takes its children, or a process with no runtime takes its child call, in a state folder that is not there
- **THEN** the call fails, and no folder is made

### Requirement: Each child ends when its owner stops

Where a resident cancels its stop token, weir SHALL end each child that it owns, each with its grace, and the resident's wait on its tasks SHALL return only once each child's leader is waited on and each record is gone. After the cancel, weir SHALL refuse each new start.

#### Scenario: A stop with two children
- **WHEN** a resident with two children that run cancels its stop token and waits on its tasks
- **THEN** the wait returns once both groups have ended, and `children/` holds no record

#### Scenario: A start after the stop
- **WHEN** a tool starts a child after its resident's stop token is cancelled
- **THEN** the start fails, saying that the resident stops, and no process starts

### Requirement: The tool's limit holds its children

weir SHALL run at most as many children at one time as the limit that the tool gives, the runs that read the host's key, and on macOS keep or read a tool's secret, apart. A start beyond the limit SHALL wait until a child ends, until the call's own limit passes, or until the stop token is cancelled.

#### Scenario: A third child under a limit of two
- **WHEN** a tool with a limit of 2 starts three children that each wait for a word on their input
- **THEN** two run, and the third starts only once one of the two ends

### Requirement: A resident ends the groups that are left over when it starts

When a resident owns its children, before its first child starts, weir SHALL read each record in `children/`. weir SHALL kill the group of each record whose owner no longer runs and whose leader runs and started within 2 seconds of the record's write, and SHALL remove each such record. weir SHALL remove, and SHALL NOT signal, each record whose leader no longer runs or started at another time.

#### Scenario: A group that a killed resident left
- **WHEN** a resident starts, and `children/` holds the record of a child that runs, whose owner was killed
- **THEN** weir kills the child's group, and removes its record

#### Scenario: A pid that the system gave to another process
- **WHEN** a resident starts, and a record names a pid whose process started more than 2 seconds after the record's write
- **THEN** weir removes the record, and sends no signal to that pid

#### Scenario: The record of an owner that still runs
- **WHEN** a resident starts, and a record names an owner that runs and is not this resident
- **THEN** weir leaves the record and its group as they are

### Requirement: A process that does not read is not taken for ended

A read of one process SHALL answer that it runs, with its start time, that it is gone, or that it does not read. weir SHALL take an owner for ended only where it is gone, a process that waits to be reaped among them, or where its pid has another start time. Where a record's owner or leader does not read, weir SHALL send no signal and SHALL keep the record for the next sweep.

#### Scenario: An owner or a leader that does not read
- **WHEN** a resident starts, and the system does not answer for the owner that a record names, or for its leader once its owner has ended
- **THEN** weir sends no signal, and keeps the record

### Requirement: A process is read by its pid alone

To read one process, weir SHALL ask the system for that process and SHALL list no others. Where a resident's own start time does not read, weir SHALL fail the resident's start, saying so.

#### Scenario: A read while many processes start
- **WHEN** a resident starts on a Mac while so many processes start that the system's list of them fills the room made for it
- **THEN** the resident's own start time reads, and the resident starts

### Requirement: A child of an earlier image is owned again

Where a resident replaces its own image in place and owns its children again, weir SHALL wait again on each child that its records name with this process as the owner and that still runs. weir SHALL end each such child at the stop as it ends its other children.

#### Scenario: A child across an image's replacement
- **WHEN** a resident starts a child, replaces its image in place, and owns its children again
- **THEN** weir waits on the child, removes its record when it ends, and ends it at the resident's stop

### Requirement: A synchronous call runs its child on the resident's edge

A call of a tool's core on the resident's blocking pool SHALL run a child to its end through the same call, and get its exit, its output and its errors. The child SHALL run on the resident's edge, as a child of the resident, with its group, its record, its limit and its end at the stop. The call SHALL get its answer though core calls that wait fill the blocking pool, and SHALL answer once the child's group has ended, though a process that left the group keeps a copy of the child's output.

#### Scenario: A core call that runs a child
- **WHEN** a call on the blocking pool runs `git --version` through the resident's children
- **THEN** the call gets the exit 0 and the output of `git`, and `children/` held its record while it ran

#### Scenario: A core call on a blocking pool of one thread
- **WHEN** a resident's blocking pool holds one thread, and a core call on it runs `sh` through the resident's children
- **THEN** the call gets the exit 0 and the output of `sh`

#### Scenario: A process that left the group keeps the output
- **WHEN** a call runs a child that starts a process in a session of its own, which keeps the child's output, and the child exits 0
- **THEN** the call answers with the exit 0 once the child's group has ended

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

### Requirement: A process with no runtime ends its child with its grace

Where a process with no runtime ends a child, weir SHALL send `SIGTERM` to the child's group, wait for the leader for the call's grace, then send `SIGKILL` to the group, and wait at most 5 seconds more for the leader. Once the leader ends, weir SHALL kill what is left of the group, remove the child's record and give the leader's exit. The grace SHALL be the call's own, else 2 seconds.

#### Scenario: A child of a process with no runtime that ends on SIGTERM
- **WHEN** a process with no runtime ends a child `sh` with a grace of 10 seconds, which exits 7 half a second after `SIGTERM`
- **THEN** the end gives exit 7, and the child's record is gone

#### Scenario: A child of a process with no runtime that ignores SIGTERM
- **WHEN** a process with no runtime ends a child `sh` with a grace of 200 milliseconds, which ignores `SIGTERM` and whose `sleep` ignores it too
- **THEN** the end gives the child's end by `SIGKILL`, `sleep` is killed, and the child's record is gone

### Requirement: A resident counts its live children

weir SHALL give a resident the count of its live children as a watch. The count SHALL move when a child starts and when a child's group ends, and only then. A child of an earlier image that the resident owns again SHALL count.

#### Scenario: A count that follows the children
- **WHEN** a resident starts two children, then ends one, then the other
- **THEN** the count moves from 0 to 1 and to 2, then to 1, and a wait for 0 returns once the second has ended

#### Scenario: A child of an earlier image counts
- **WHEN** a resident owns again a child of an earlier image that runs, and then stops
- **THEN** the count is 1 while the child runs, and 0 once the stop has ended it

#### Scenario: A count that moves only when the number changes
- **WHEN** the groups held gain a group, gain the same group again, lose a group that they do not hold, then lose the group
- **THEN** the count moves to 1 at the first gain and to 0 at the loss, and moves at no other change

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

weir SHALL run a child that reads the host's key, or that on macOS keeps or reads a tool's secret, beside the tool's limit on its children: the run SHALL wait for no place and SHALL take none, so that a tool whose children fill its limit still reads its key. The run SHALL have its group, its record, its limit, its halt and its end at the stop, as each child has.

#### Scenario: A key read while every place is taken
- **WHEN** a tool with a limit of one child runs one, and reads its key
- **THEN** the read gives the key while the first child still runs
