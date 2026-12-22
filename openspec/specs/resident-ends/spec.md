# resident-ends Specification

## Purpose
The one line that weir-resident writes to a resident's log before the resident ends, naming why it ends, the form of each line that it writes there, and the line that a start writes for a last run that ended with no line.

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
