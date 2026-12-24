# Spec Delta

## ADDED Requirements

### Requirement: A run step's report is compared for what the run did not take

A run step of a host case MAY name each item that the host must report as not taken, with its key, its reason, and its repository and its version where it has them, and SHALL expect none where it names none. `weir conform` SHALL compare the report's list with the step's, and SHALL fail the case where they differ. An intake step or an import step that names one SHALL fail the case's read.

#### Scenario: A host that drops what the run did not take
- **WHEN** a run step expects `release/acme/2.1` not taken for `example/site`, and the host reports nothing as not taken
- **THEN** the case fails, naming what the host reported and what the case expects

#### Scenario: A host that reports it as a failure
- **WHEN** the same step expects no failure, and the host reports the item among the failures
- **THEN** the case fails for the failures and for what was not taken

#### Scenario: A run step that names none
- **WHEN** a host case whose run step names nothing as not taken is read
- **THEN** the step expects none

#### Scenario: An intake step that names one
- **WHEN** an intake step names an item as not taken
- **THEN** reading the case fails, naming the case and `not_taken` as a run's alone

### Requirement: The pack's host cases cover a run that did not take an item

The pack SHALL hold a host case of a run that offers one capture and whose completion lists an item not taken and no failure, which the host must report complete, with its cursor kept.

#### Scenario: The case named
- **WHEN** `weir conform` runs the example host against the pack's host cases
- **THEN** the case `a-run-that-did-not-take-an-item` is among them and passes

## MODIFIED Requirements

### Requirement: The report a host prints is compared with the step's

After each step, `weir conform` SHALL read the last line the host printed on standard output as `weir-report/2`, and SHALL fail the case when it is missing or does not read, or when its keys taken, its count held or its refusals differ from the step's: a refusal is matched by its line and key, and its reason SHALL hold the phrase the step names (15; C.7). A host that exits non-zero and prints no report SHALL fail the case, naming its exit and the last line of its standard error.

#### Scenario: A refusal with another reason
- **WHEN** a step expects line 3 refused for key `moves/x` with a reason holding `first segment`, and the host reports line 3 refused for `moves/x` because `bad key`
- **THEN** the case fails, naming the line, the key, the phrase expected and the reason reported

#### Scenario: A run whose cursor is kept from an incomplete run (S4)
- **WHEN** a run step's adapter offers five captures and exits without its completion, and the host reports the run's last cursor as kept
- **THEN** the case fails, naming the cursor expected, none, and the cursor reported
