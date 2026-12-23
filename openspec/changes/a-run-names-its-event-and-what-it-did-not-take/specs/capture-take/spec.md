# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: The report is written and read as weir-report/1`
- TO: `### Requirement: The report is written and read as weir-report/2`

## ADDED Requirements

### Requirement: An item not taken is reported apart from what failed

Taking a run's lines SHALL report each item that the completion lists as not taken, with its key, its reason, and its repository and its version where it has them, in the completion's order, and never among the failures. What a run did not take SHALL change neither whether the run is complete nor the cursor kept, so a host has no cause in it to run the source again.

#### Scenario: A run that took nothing and says why
- **WHEN** a run's lines hold the cursor `c2` and a completion with no failure and `release/acme/2.1` not taken for `example/site`, and the adapter exits reporting success
- **THEN** the run is complete, `c2` is kept, the report names no failure, and it names `release/acme/2.1`, `example/site` and the reason as not taken

#### Scenario: A failure beside an item not taken
- **WHEN** a run's completion lists one failure and one item not taken
- **THEN** the report names the failure alone as failed, and the item alone as not taken

#### Scenario: A run that says nothing of what it left
- **WHEN** a run's completion holds no `not_taken`
- **THEN** the report names nothing as not taken, and is otherwise what it is without the list

## MODIFIED Requirements

### Requirement: The report is written and read as weir-report/2

A report of a run, an intake or an import SHALL be written as one JSON object on one line naming `"format": "weir-report/2"` (23, 76; C.7; core.22). The same object SHALL read back into the report it was written from, and an object naming another format, or lacking a field, SHALL be refused naming why.

#### Scenario: A run's report written and read back
- **WHEN** a run's report holds two keys taken, one held, a refusal of line 3 for key `moves/x`, a listing of fourteen with one failure, one item not taken, the cursor `c2` kept, and complete
- **THEN** it is written as one line naming `weir-report/2`, and reading that line gives the same report

#### Scenario: Another format
- **WHEN** the object `{"format": "weir-report/1", ...}` is read
- **THEN** it is refused, naming the format

#### Scenario: A report that lacks what was not taken
- **WHEN** an object naming `weir-report/2` holds every field but `not_taken`, and then one whose first entry of `not_taken` has no `why`
- **THEN** each is refused, naming `not_taken` and `not_taken[0].why`

### Requirement: A report holds what came of its run, intake or import

A report SHALL hold the keys taken in the order of their lines, the count held, each refusal with its line, its key where it had one and its reason, the listing's count where a completion was read, each failure the completion named with its `what` and `why`, each item it named as not taken as the completion gave it, an empty list where it named none, the cursor kept where one was, and whether the run was complete (23, 76; C.7).

#### Scenario: A run's report written and read back
- **WHEN** a run's report holds two keys taken, one held, a refusal of line 3 for key `moves/x`, a listing of fourteen with one failure, one item not taken, the cursor `c2` kept, and complete
- **THEN** it is written as one line naming `weir-report/2`, and reading that line gives the same report

#### Scenario: A report of a run that left nothing
- **WHEN** a report names nothing as not taken
- **THEN** it is written with `not_taken` as an empty list
