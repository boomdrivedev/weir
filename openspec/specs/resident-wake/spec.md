# resident-wake Specification

## Purpose
How a command of a tool starts the tool's resident where none answers, so that a resident that serves the user's whole computer belongs to the computer, whoever woke it, and holds nothing of the one who did.

## Requirements

### Requirement: A resident of the computer is given only what it needs

weir SHALL build the environment of a resident of the whole computer up from none. It SHALL give, of its waker's variables, the home, the user, the path, the language, the temporary folder, the XDG folders, on macOS the user's text encoding, and those that the resident's tool names, and no other. A file that the waker inherited open SHALL NOT pass to the resident.

#### Scenario: A resident woken from within a run
- **WHEN** a run with a mark, a port, a made-up key and an inherited open file wakes a resident whose tool names one variable that the run has
- **THEN** the resident holds the named variable, and neither the mark, the port, the key nor the file

#### Scenario: A named variable that the waker lacks
- **WHEN** a tool names a variable that the waker does not have
- **THEN** the resident is given no such variable

### Requirement: A resident of the computer outlives its waker

weir SHALL start a resident of the whole computer in a session of its own, in the user's home folder, or in the tool's state folder where there is no home folder, with its output and its errors after what its log holds. weir SHALL wait for no answer of the resident.

#### Scenario: A waker whose session ends
- **WHEN** a command wakes a resident, and the command's group and session are killed
- **THEN** the resident runs on and answers

### Requirement: A resident of the computer has a scope of its own on Linux

On Linux, where the user's service manager runs, weir SHALL start a resident of the whole computer in a scope of its own, waiting at most 5 seconds for it. Where no such manager runs, or it gives no scope, weir SHALL start the resident without one, and the wake's answer SHALL say so and why.

#### Scenario: A service manager that runs
- **WHEN** a command on Linux wakes a resident, and the user's service manager runs
- **THEN** the resident's cgroup is the scope that the answer names

#### Scenario: No service manager
- **WHEN** a command on Linux wakes a resident, and no service manager of the user runs
- **THEN** the resident runs in a session of its own, and the answer says that no service manager of the user runs

#### Scenario: A service manager that gives no scope
- **WHEN** a command on Linux wakes a resident, and the user's service manager does not answer
- **THEN** the resident runs in a session of its own, and the answer says that it has no scope and why

### Requirement: A resident of a run keeps all of the run

A tool SHALL say with each wake whether the resident serves the whole computer or one run, and weir SHALL NOT guess it from a path. weir SHALL give a resident of a run the run's whole environment, and leave it in the run's session with the files that the run holds open, in a process group of its own.

#### Scenario: A sealed resident
- **WHEN** a run with a mark, a port and a made-up key wakes a resident of the run
- **THEN** the resident holds the mark, the port and the key, in the run's session

### Requirement: A resident's log says who woke it and what it was given

Before it starts a resident, weir SHALL write one line to the resident's log, in the form of each line that weir writes there: `woken by `, the name of the waker's program with no folder, `, given ` and the names of the variables that the resident is given. The line SHALL hold no value of a variable. weir SHALL make a log that is not there for its user alone.

#### Scenario: The line of a wake
- **WHEN** the program `tool` wakes the resident `tool host`, which is given `HOME` and `SERVICE_API_KEY`
- **THEN** the log's next line ends with `tool host: woken by tool, given HOME, SERVICE_API_KEY`, and holds neither value

### Requirement: A resident that cannot start is named

Where the resident's program is no file by its whole path, its log does not open or takes no line, or its program does not start, the wake SHALL fail and name the path. weir SHALL make no state folder.

#### Scenario: A program that is not there
- **WHEN** a tool wakes a resident whose program is not there
- **THEN** the wake fails, naming the program, and makes no log
