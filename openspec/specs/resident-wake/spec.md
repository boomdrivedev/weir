# resident-wake Specification

## Purpose
How a command of a tool starts the tool's resident where none answers, so that a resident that serves the user's whole computer belongs to the computer, whoever woke it, and holds nothing of the one who did.

## Requirements

### Requirement: A resident of the computer is given only what it needs

weir SHALL build the environment of a resident of the whole computer up from none. It SHALL give, of its waker's variables, the home, the user, the language, on macOS the user's text encoding, and those that the resident's tool names, and no other. A file that the waker holds open SHALL NOT pass to the resident.

#### Scenario: A resident woken from within a run
- **WHEN** a run with a mark, a port, a made-up key and an inherited open file wakes a resident whose tool names one variable that the run has
- **THEN** the resident holds the named variable, and neither the mark, the port, the key nor the file

#### Scenario: A named variable that the waker lacks
- **WHEN** a tool names a variable that the waker does not have
- **THEN** the resident is given no such variable

### Requirement: A resident's path is that of the user's session

weir SHALL give a resident of the whole computer no `PATH` of its waker's, also where the resident's tool names it. It SHALL give the `PATH` that the service manager says for the user's session: launchd for the domain of the job, and the user's systemd on Linux. Where neither says one, it SHALL give the fixed list of folders. weir SHALL look for the service manager's own programs in that list, and SHALL start the resident's program by its whole path alone.

#### Scenario: A waker with a program of its checkout
- **WHEN** a run whose `PATH` begins with a folder of its checkout wakes a resident
- **THEN** the resident finds no program of that folder by its name

#### Scenario: A session that says a path
- **WHEN** launchd shows a `PATH` for the domain of the job
- **THEN** the job holds that `PATH`

#### Scenario: A session that says none
- **WHEN** launchd shows no `PATH` for the domain of the job, or the user has no service manager
- **THEN** the resident's `PATH` is the fixed list

### Requirement: The fixed list of folders

The list SHALL be, in this order, `.local/bin`, `.nix-profile/bin` and `.local/state/nix/profile/bin` of the account's home, `/etc/profiles/per-user/<user>/bin`, `/run/wrappers/bin`, `/run/current-system/sw/bin`, `/nix/var/nix/profiles/default/bin`, `/opt/homebrew/bin`, `/opt/homebrew/sbin`, `/home/linuxbrew/.linuxbrew/bin`, `/usr/local/bin`, `/usr/bin`, `/bin`, `/usr/sbin` and `/sbin`. The home SHALL be the system's word, not `HOME`.

#### Scenario: A computer with Nix and one with Homebrew
- **WHEN** a resident with the fixed list starts `git` by its name
- **THEN** it finds the one of the user's Nix profile, or Homebrew's, before the system's

#### Scenario: A waker with a home of its own
- **WHEN** a run whose `HOME` is a folder of its own wakes a resident
- **THEN** no folder of the resident's `PATH` lies in that home

### Requirement: An XDG folder goes along only where the tool names it

weir SHALL give a resident of the whole computer a variable whose name begins with `XDG_` and ends with `_HOME`, `_DIR` or `_DIRS` only where its tool names it, and each folder of its value is a whole path in no folder of a run. A folder of a run SHALL be the waker's temporary folder, the user's, `/tmp`, `/var/tmp`, or a linked worktree of git. On Linux `XDG_RUNTIME_DIR` SHALL else be the system's own for the user.

#### Scenario: A folder that no tool names
- **WHEN** a waker has `XDG_CONFIG_HOME`, and the resident's tool does not name it
- **THEN** the resident is given no `XDG_CONFIG_HOME` of the waker's

#### Scenario: A folder of a run
- **WHEN** a tool names `XDG_STATE_HOME`, and the waker's lies in a linked worktree
- **THEN** the resident is given no `XDG_STATE_HOME` of the waker's

#### Scenario: A folder of the user's
- **WHEN** a tool names `XDG_CONFIG_HOME`, and the waker's lies in the user's home folder and in no folder of a run
- **THEN** the resident is given it

### Requirement: A resident of the computer is given no key

weir SHALL refuse to wake a resident of the whole computer where a variable that its tool names, or one of the program's arguments, holds a private key, a token, a long run of mixed characters, 32 hexadecimal digits in a row, or an address with a password, and SHALL name the variable or the argument's place and never its value. The two forms of a long run SHALL pass in an absolute path.

#### Scenario: A named variable that holds a key
- **WHEN** a tool names the variable `TOOL_KEY`, whose value is a token
- **THEN** the wake fails, naming `TOOL_KEY` and not its value, and starts no resident

#### Scenario: An argument that holds a key
- **WHEN** a tool wakes a resident whose second argument is `--token=` and 40 hexadecimal digits
- **THEN** the wake fails, naming the argument 2 and not its value

### Requirement: A resident's temporary folder is the user's own

weir SHALL give a resident of the whole computer no temporary folder of its waker's, also where the resident's tool names its variable, since a run's folder goes with the run. On macOS weir SHALL give it the folder that the system gives the user, and elsewhere none, so that a program takes the system's.

#### Scenario: A waker with a scratch of its own
- **WHEN** a run whose `TMPDIR` is its own scratch wakes a resident
- **THEN** the resident's `TMPDIR` is the user's own on macOS, and is not set elsewhere

### Requirement: A resident of the computer outlives its waker

weir SHALL start a resident of the whole computer in a process group of its own, outside its waker's session, in the user's home folder, or in the tool's state folder where there is no home folder, with its output and its errors after what its log holds. weir SHALL wait for no answer of the resident.

#### Scenario: A waker whose session ends
- **WHEN** a command wakes a resident, and the command's group and session are killed
- **THEN** the resident runs on and answers

### Requirement: The service manager starts a resident of the computer

weir SHALL have the user's service manager start a resident of the whole computer, so that it never descends from its waker: launchd on a Mac, in the domain `gui/<uid>`, or in `user/<uid>` only where the user has no `gui/<uid>`, and the user's systemd on Linux.

#### Scenario: A service manager that answers
- **WHEN** a command wakes a resident, and the user's service manager takes it
- **THEN** the answer names the resident's job, and the resident's parent is not the command

#### Scenario: A waker with process ids of its own
- **WHEN** a command in a Linux sandbox that sees none of the computer's processes wakes a resident and asks whether it runs
- **THEN** the service manager's word counts, and the answer is that it runs

### Requirement: A wake's job is for one start and leaves nothing

Each ask SHALL end within 5 seconds, and all of one wake within 30. A look, an ask that changes nothing, that does not end in time SHALL be asked once more. The job SHALL be loaded for this one start, from no folder that is read at a sign-in, and SHALL start the resident no second time. The service manager SHALL drop the job as the resident ends. A file that weir writes for it SHALL be gone as the wake returns, and one that a killed wake left SHALL be gone after the next.

#### Scenario: What a wake leaves
- **WHEN** a wake has returned
- **THEN** no file that weir wrote for the service manager is in the tool's state folder

#### Scenario: One slow answer
- **WHEN** a look at the service manager does not end within 5 seconds, and the same look then answers
- **THEN** the wake goes on with that answer

#### Scenario: A resident that has ended
- **WHEN** a resident that launchd started ends
- **THEN** launchd holds no job of it, and nothing can start it again but a wake

### Requirement: A tool says whether its resident's children outlive it

A tool SHALL say with each wake whether the processes that its resident started outlive it. Where they do, weir SHALL have the service manager leave them as the resident ends, by `KillMode=process` on Linux and `AbandonProcessGroup` on a Mac. Else the service manager SHALL end them: on Linux each process of the job, and on a Mac those of the resident's own group.

#### Scenario: A resident that starts terminals
- **WHEN** a tool wakes a resident whose children outlive it, the resident starts a terminal, and the resident ends
- **THEN** the terminal runs on

### Requirement: Two wakes at once are one resident

The job's label SHALL be one for each resident's name and state folder. Where the job runs, a wake SHALL answer with its process and start none. Where it stands and has ended, a wake SHALL load it anew, with the program that the wake gives.

A wake that waits for another's end SHALL wait longer than that one can take.

#### Scenario: Two commands at once
- **WHEN** two commands wake the resident of one state folder at once, and the service manager takes it
- **THEN** both answers name one process

#### Scenario: A resident that has ended
- **WHEN** a resident has ended, and a command wakes it
- **THEN** a new process starts under the same label

### Requirement: A wake waits until launchd has cleared the last job

launchd refuses a job while it still ends the last one of its label, in the words of a refusal for good. So on a Mac weir SHALL look at the label first. Where a job there ends, or launchd takes it away, the wake SHALL NOT answer with it, and SHALL wait within its bound until launchd shows none. Then weir SHALL load the new job once, and SHALL answer a load that launchd refuses with the refusal.

#### Scenario: A last job that is still cleared away
- **WHEN** launchd shows the last job as `SIGTERMed`, and a command wakes the resident
- **THEN** the wake loads the new job once launchd shows none, and answers with the new resident

#### Scenario: A last job that launchd is slow to take away
- **WHEN** a wake asks launchd to take an ended job away, and launchctl says `Operation now in progress` or does not end in time
- **THEN** the wake loads the new job once launchd shows none, and does not answer with a refusal before

#### Scenario: A refusal with no job there
- **WHEN** launchd shows no job at the label and refuses the load
- **THEN** the wake loads the job no second time, starts no resident, and answers with the refusal

### Requirement: A resident that ends is no answer to a wake

As a resident's run ends, or before that as its tool says that it ends, weir SHALL name its process in `resident/ending`, with `format: weir-ending/1`, its process id and its start, until the next run starts. A wake of a resident of the whole computer SHALL wait for that process to go and then start the next, and SHALL NOT answer with it. Where it still runs after 30 seconds, the wake SHALL fail, naming its process id.

#### Scenario: A resident that drains
- **WHEN** a resident has closed its socket and still finishes its work, and a command wakes the resident
- **THEN** the wake starts a new resident once the old one's process is gone

#### Scenario: A restart in place
- **WHEN** a resident ends its run and starts the next one in the same process
- **THEN** `resident/ending` is gone, and a wake answers with that process

#### Scenario: Another process with the number
- **WHEN** `resident/ending` names a process id that a process with another start has now
- **THEN** a wake waits for nothing

### Requirement: A tool says that its resident ends before the socket shuts

A tool SHALL be able to have weir name its resident's process in `resident/ending` by a call of its own, before the resident shuts its socket and finishes its work. The call SHALL write no line to the log and SHALL leave the run's mark, and the run SHALL end as any other after it.

#### Scenario: A resident that shuts its socket first
- **WHEN** a tool says that its resident ends, and the resident then shuts its socket and works on for 10 seconds
- **THEN** `resident/ending` names its process for the whole of that time, and a wake waits for the process to go

#### Scenario: A resident killed as it finishes its work
- **WHEN** a tool says that its resident ends, and the resident is killed before its run ends
- **THEN** the next start writes that the last run ended with no line

### Requirement: A resident of a user with no service manager says so

Where the user has no service manager, as in a container, weir SHALL start the resident of the whole computer as the waker's child, in a session of its own, and the wake's answer SHALL say so and why. weir SHALL start it so in no other case.

#### Scenario: No service manager
- **WHEN** a command of a user with no service manager wakes a resident
- **THEN** the resident runs, and the answer says that no service manager started it, and why

### Requirement: Only a missing socket means no service manager

On Linux weir SHALL take the user to have no service manager only where the path of the user's systemd's socket is missing. Where something lies at that path and takes no connection, as the `/dev/null` that a sandbox lays over it, weir SHALL answer with a refusal and start no resident.

#### Scenario: A sandbox that hides the socket
- **WHEN** a command wakes a resident in a sandbox that lays `/dev/null` over `systemd/private`
- **THEN** no resident starts, and the answer is a refusal that names the socket

### Requirement: A service manager that refuses has no resident start

Where the user's service manager is there and refuses, as launchd refuses each command in a sandbox, weir SHALL start no resident, and SHALL answer with the refusal and its words, apart from a failure and from an absent service manager. Where asking the service manager fails or does not end in time, and a look not at the second try either, the wake SHALL fail, take its job away and start no other resident.

#### Scenario: A command in a sandbox
- **WHEN** a command wakes a resident, and the service manager refuses its job
- **THEN** no resident starts, and the answer is a refusal that holds the service manager's words

#### Scenario: A service manager's program that does not start
- **WHEN** a command wakes a resident, and the program that asks the service manager does not start
- **THEN** no resident starts, and the wake fails, naming the program

#### Scenario: A resident's program that cannot be run
- **WHEN** the service manager takes a job, and the system refuses to run the resident's program
- **THEN** the wake fails, and no job is left

### Requirement: A resident of a run keeps all of the run

A tool SHALL say with each wake whether the resident serves the whole computer or one run, and weir SHALL NOT guess it from a path. weir SHALL give a resident of a run the run's whole environment, and leave it in the run's session with the files that the run holds open, in a process group of its own.

#### Scenario: A sealed resident
- **WHEN** a run with a mark, a port and a made-up key wakes a resident of the run
- **THEN** the resident holds the mark, the port and the key, in the run's session

### Requirement: A resident's log says who woke it and what it was given

Before it starts a resident, weir SHALL write one line to the resident's log, in the form of each line that weir writes there: `woken by `, the name of the waker's program with no folder, `, given ` and the names of the variables that the resident is given, then, where the service manager gives each of its services others, `, and by the service manager ` and their names. The line SHALL hold no value of a variable. weir SHALL make a log that is not there for its user alone.

#### Scenario: The line of a wake
- **WHEN** the program `tool` wakes the resident `tool host`, which is given `HOME` and `SERVICE_API_KEY`
- **THEN** the log's next line ends with `tool host: woken by tool, given HOME, SERVICE_API_KEY`, and holds neither value

### Requirement: The log says that no resident started

Where the service manager does not start a resident whose wake the log names, weir SHALL write `started no resident: ` and why as the next line.

#### Scenario: A job that is refused
- **WHEN** the line of a wake is written, and the service manager then refuses the job
- **THEN** the log's next line says that no resident started, with the service manager's words

### Requirement: A resident that cannot start is named

Where the resident's program is no file by its whole path, its log does not open or takes no line, or its program does not start, the wake SHALL fail and name the path. weir SHALL make no state folder.

#### Scenario: A program that is not there
- **WHEN** a tool wakes a resident whose program is not there
- **THEN** the wake fails, naming the program, and makes no log
