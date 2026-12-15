# Spec Delta

## ADDED Requirements

### Requirement: A runner fetches the copy before a case's first write

A runner of a case with a remote SHALL fetch the case's branch into the writer's copy one time, after it seeds the case's start and before it lands the writes that the case lands after the fetch, so that the case's first write reads the start from its copy.

#### Scenario: The copy holds the start
- **WHEN** the case `lands-on-the-tip-read` is run against the crate
- **THEN** its write is formed on the start's commit, which the copy holds, and lands on its first try

### Requirement: Only a case with a remote lands writes after the fetch

A case SHALL name the writes another machine lands after the copy's fetch only where the branch has a remote. A case with no remote that names them SHALL fail the read, naming the case and the field.

#### Scenario: Writes after the fetch with no remote
- **WHEN** a case with no remote names a write that another machine lands after the copy's fetch
- **THEN** reading the case fails, naming the case and that field

### Requirement: The pack holds a write on a copy behind its remote

The pack SHALL hold the case `a-copy-behind-the-remote`: another machine's write lands on the remote after the copy's fetch, and the case's write is tried on the copy's tip, refused, fetched and formed again on the new tip, where it lands (44, 79).

#### Scenario: A write on a copy behind its remote
- **WHEN** the case `a-copy-behind-the-remote` is run against the crate
- **THEN** its write is tried twice, first on the start and then on the other machine's commit, and lands there, and the last tip holds both writes

## MODIFIED Requirements

### Requirement: A case says the writes, their order and what must come of them

A case SHALL give, in data alone, whether the branch has a remote, its files before the case, the writes another machine lands after the copy's fetch, the writes asked for in order with who asked and what each does, the writes another machine lands between a write's read and its move, the lock standing before the case, the bound, and what must come out: each write's outcome and tries, each commit's message, and the files at the last tip (65).

#### Scenario: A case read
- **WHEN** a case under `pack/branch/` is read
- **THEN** every field it holds is one the case format names, and a field it does not name fails the read naming the case and the field
