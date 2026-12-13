# resident-versions Specification

## Purpose
How weir-resident compares a tool's versions, keeps the newest version that has run as the tool's resident, refuses the start of an older tool's resident, tells a client to take over from the resident or to use it as it is, and answers a client's ask to take over or to end.

## Requirements

### Requirement: A version is three release numbers

weir SHALL read a version as three decimal numbers joined by dots, and SHALL compare two versions number by number, in order. Any other text, and a version that is not given, SHALL be no version, which is not older and not newer than any version.

#### Scenario: Numbers compared in order
- **WHEN** weir compares `0.9.0` with `0.10.0`
- **THEN** `0.9.0` is the older

#### Scenario: Every pair of versions
- **WHEN** weir compares two versions made of any three numbers each
- **THEN** the order of the versions is the order of their numbers, and a version written out and read again is the same version

#### Scenario: Texts that are no version
- **WHEN** weir reads `dev`, an empty text, `0.52`, `0.52.0.1`, `0..52`, `+0.52.0` or `0.52.0-rc.1`
- **THEN** each is no version, and none is older or newer than `0.52.0`

### Requirement: The newest record is raised as a run starts and never lowered

As a resident's run starts, weir SHALL write `resident/newest` in the tool's state folder, with `format: weir-newest/1`, the resident's version and its executable, where the record names an older version or is not there. weir SHALL never lower the record, and SHALL write it whole, so that a reader never reads a part of it. A run of no version SHALL leave the record as it is.

#### Scenario: A newer run raises the record
- **WHEN** a run of `0.39.0` starts, ends, and a run of `0.40.0` starts
- **THEN** `resident/newest` names `0.40.0` and the executable of the `0.40.0` run

#### Scenario: A run of no version
- **WHEN** the record names `0.40.0`, and a run of no version starts
- **THEN** the run starts, and the record still names `0.40.0`

#### Scenario: Any order of runs
- **WHEN** runs of any versions start and end one after another, in any order, with no record removed
- **THEN** the record names the newest of their versions

### Requirement: A tool older than the record starts no resident

Where the record names a version newer than the run's own, weir SHALL refuse the run's start. The refusal SHALL name the run's version, the newer version, its executable where the record names one, and the record's file, which a person removes to run the older version on purpose. weir SHALL write the refusal as one line to the resident's log, and SHALL change no file of the state folder.

#### Scenario: An older run is refused
- **WHEN** the record names `0.39.0` and the executable `/opt/tool/0.39.0/bin/tool`, and a run of `0.37.0` starts
- **THEN** the start is refused, naming `0.37.0`, `0.39.0`, `/opt/tool/0.39.0/bin/tool` and the record's file, the log holds one line that says the run starts no resident with those words, and the record still names `0.39.0`

#### Scenario: A person removes the record
- **WHEN** the record names `0.39.0`, a person removes it, and a run of `0.37.0` starts
- **THEN** the run starts, and the record names `0.37.0`

### Requirement: A record that does not read refuses the start

Where `resident/newest` is there and does not read, weir SHALL refuse the run's start, naming the file, what is wrong with it, and that a person removes the file to start a resident. A record does not read where its first field is not its format, where its format is not `weir-newest/1`, or where it names no version.

#### Scenario: Each record that does not read
- **WHEN** a run starts, and `resident/newest` holds no field, or a first field that is not `format`, or `format: weir-newest/2`, or no `version`, or `version: dev`
- **THEN** each start is refused with words that name the file and what is wrong with it, compared as one table of cases

### Requirement: A client newer than the resident asks to take over

Given the client's version, the version of the resident that answers it, and the record, weir SHALL tell the client to ask the resident, one time, to take over from it, where the client's version is newer than the resident's and not older than the record. weir SHALL tell every other client to use the resident as it is.

#### Scenario: A newer client
- **WHEN** a client of `0.40.0` meets a resident of `0.39.0`, and the record names `0.39.0`
- **THEN** weir tells the client to ask the resident to take over

#### Scenario: Clients that use the resident as it is
- **WHEN** a client meets a resident: `0.37.0` meets `0.39.0`; `0.39.0` meets `0.39.0`; no version meets `0.39.0`; `0.40.0` meets a resident of no version; or `0.39.0` meets `0.38.0` while the record names `0.40.0`
- **THEN** weir tells each client to use the resident as it is

### Requirement: A client older than the record starts no resident

Where no resident answers a client, weir SHALL tell the client to start one, unless the client's version is older than the record or the record does not read. Then weir SHALL tell the client to start none, with the words of the refusal that the run's start gives.

#### Scenario: No resident answers a client of the newest version
- **WHEN** no resident answers a client of `0.39.0`, and the record names `0.39.0`
- **THEN** weir tells the client to start a resident

#### Scenario: No resident answers an older client
- **WHEN** no resident answers a client of `0.37.0`, and the record names `0.39.0`
- **THEN** weir tells the client to start none, with words that name `0.37.0`, `0.39.0` and the record's file

### Requirement: A resident lets only a newer client take over

weir SHALL answer a client's ask to take over with the take-over by the client's version, as why the resident ends, only where the client's version is newer than the resident's and not older than the record. weir SHALL refuse every other ask to take over, naming the client's version and the version that the client must be newer than.

#### Scenario: A newer client takes over
- **WHEN** a client of `0.40.0` asks a resident of `0.39.0` to take over, and the record names `0.39.0`
- **THEN** weir answers with the take-over by `0.40.0`

#### Scenario: Asks to take over that are refused
- **WHEN** a client of `0.38.0`, of `0.39.0` or of no version asks a resident of `0.39.0` to take over
- **THEN** weir refuses each ask, naming the client's version and `0.39.0`

### Requirement: A resident refuses an end that an older client asks for

weir SHALL answer a client's ask to end with the client's ask, its version and its process id, as why the resident ends, unless the client's version is older than the resident's or the record. Then weir SHALL refuse the ask, naming the client's version, its process id and the newer version.

#### Scenario: An older client asks a newer resident to end
- **WHEN** a client of `0.37.0` with the process id `4242` asks a resident of `0.39.0` to end
- **THEN** weir refuses the ask, naming `0.37.0`, `4242` and `0.39.0`

#### Scenario: Clients whose ask to end passes
- **WHEN** a client of `0.39.0`, of `0.40.0` or of no version, with the process id `4242`, asks a resident of `0.39.0` to end, and the record names `0.39.0`
- **THEN** weir answers each with the client's ask, its version and `4242`

### Requirement: An older client never ends a newer resident

For every client whose version is older than the resident's, weir SHALL tell the client to use the resident as it is, and SHALL refuse its ask to take over and its ask to end, whatever the record names.

#### Scenario: Every older client
- **WHEN** a client of any version meets a resident of any newer version, with any record or none
- **THEN** weir tells the client to use the resident as it is, and refuses its ask to take over and its ask to end
