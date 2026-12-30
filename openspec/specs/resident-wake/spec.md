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

### Requirement: A resident that cannot start is named

Where the resident's program is no file by its whole path, its log does not open, or its program does not start, the wake SHALL fail and name the path. weir SHALL make no state folder.

#### Scenario: A program that is not there
- **WHEN** a tool wakes a resident whose program is not there
- **THEN** the wake fails, naming the program, and makes no log
