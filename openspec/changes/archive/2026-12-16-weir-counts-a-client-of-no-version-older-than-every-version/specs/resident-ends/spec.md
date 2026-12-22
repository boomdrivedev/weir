## MODIFIED Requirements

### Requirement: A resident writes one line before it ends

Where a tool ends its resident's run, weir SHALL write one line to the resident's log that names why the run ends, and SHALL then remove the run's mark. The line SHALL name one of these: idle, with the limit that passed; a take-over, with the version that takes over; a client's ask to end, with the client's version and process id; a signal, with its name; or an error, with its words.

#### Scenario: Each reason to end
- **WHEN** a run ends idle with the limit 600 seconds; by a take-over by `0.40.0`; by a take-over by `0.31.0-bolt.reads-its-store.2`; at the ask of a client of `0.39.0` with the process id `4242`; on `SIGTERM`; or on the error `the store's folder is gone`
- **THEN** the log's last line ends with, in turn, `ends: idle for 600s`, `ends: 0.40.0 takes over`, `ends: 0.31.0-bolt.reads-its-store.2 takes over`, `ends: asked to end by 0.39.0, pid 4242`, `ends: signal SIGTERM` or `ends: error: the store's folder is gone`

#### Scenario: One line for each run
- **WHEN** a run starts and ends idle
- **THEN** the log holds one line, and the state folder holds no mark of a run
