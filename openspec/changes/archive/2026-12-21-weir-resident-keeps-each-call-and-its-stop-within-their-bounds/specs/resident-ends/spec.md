# Spec Delta

## ADDED Requirements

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
