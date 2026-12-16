# resident-versions Specification

## Purpose
How weir-resident compares a tool's versions, keeps the newest version that has run as the tool's resident, refuses the start of an older tool's resident, tells a client to take over from the resident or to use it as it is, and answers a client's ask to take over or to end.

## Requirements

### Requirement: A version orders by SemVer precedence

weir SHALL read a version as SemVer 2.0.0 with no build metadata: three release numbers and, where a `-` follows them, a prerelease. weir SHALL compare two versions by SemVer precedence, a prerelease older than its release. Any other text, and a version that is not given, SHALL be no version, which is older than every version and neither older nor newer than no version.

#### Scenario: Numbers compared in order
- **WHEN** weir compares `0.9.0` with `0.10.0`
- **THEN** `0.9.0` is the older

#### Scenario: A bolt's prerelease
- **WHEN** weir compares `0.31.0-bolt.reads-its-store.2` with `0.30.2`, with `0.31.0-bolt.reads-its-store.1` and with `0.31.0`
- **THEN** `0.31.0-bolt.reads-its-store.2` is newer than `0.30.2` and `0.31.0-bolt.reads-its-store.1`, and older than `0.31.0`

#### Scenario: Every pair of versions
- **WHEN** weir compares two versions made of any three numbers each, with any prerelease or none
- **THEN** the order of the versions is their SemVer precedence, and a version written out and read again is the same version

#### Scenario: No version against every version
- **WHEN** weir compares no version with any version, and with no version
- **THEN** no version is older than each version, and neither older nor newer than no version

#### Scenario: Texts that are no version
- **WHEN** weir reads `dev`, an empty text, `0.52`, `0.52.0.1`, `0..52`, `+0.52.0`, `v0.52.0`, `00.52.0`, `0.52.0-`, `0.52.0-01`, `0.52.0+build.1` and `0.52.0-rc.1`
- **THEN** each but `0.52.0-rc.1` is no version, older than `0.52.0`, and `0.52.0-rc.1` is a version older than `0.52.0`, compared as one table of cases

### Requirement: The newest record is raised as a run starts and never lowered

As a resident's run of a version starts, weir SHALL write `resident/newest` in the tool's state folder, with `format: weir-newest/1`, the resident's version and its executable, where the record names an older version or is not there. weir SHALL never lower the record, and SHALL write it whole, so that a reader never reads a part of it. A run of no version SHALL write no record.

#### Scenario: A newer run raises the record
- **WHEN** a run of `0.39.0` starts, ends, and a run of `0.40.0` starts
- **THEN** `resident/newest` names `0.40.0` and the executable of the `0.40.0` run

#### Scenario: A prerelease and its release
- **WHEN** a run of `0.30.2` starts and ends, a run of `0.31.0-bolt.reads-its-store.2` starts and ends, and a run of `0.31.0` starts
- **THEN** `resident/newest` names `0.31.0-bolt.reads-its-store.2` after the second run starts, and `0.31.0` after the third

#### Scenario: A run of no version
- **WHEN** no record is there, and a run of no version starts
- **THEN** the run starts, and no record is there

#### Scenario: Any order of runs
- **WHEN** runs of any versions, prereleases among them, or of no version, start and end one after another, in any order, with no record removed
- **THEN** each start that is refused is of a version older than the record, or of no version while the record is there, and the record names the newest of their versions

### Requirement: A tool older than the record starts no resident

Where the record names a version newer than the run's own, or the run gives no version, weir SHALL refuse the run's start. The refusal SHALL name the run's version, or that it gives none, the record's version, its executable where the record names one, and the record's file, which a person removes to run the older tool on purpose. weir SHALL write the refusal as one line to the resident's log, and SHALL change no file of the state folder.

#### Scenario: An older run is refused
- **WHEN** the record names `0.39.0` and the executable `/opt/tool/0.39.0/bin/tool`, and a run of `0.37.0` starts
- **THEN** the start is refused, naming `0.37.0`, `0.39.0`, `/opt/tool/0.39.0/bin/tool` and the record's file, the log holds one line that says the run starts no resident with those words, and the record still names `0.39.0`

#### Scenario: A run of no version is refused
- **WHEN** the record names `0.39.0` and the executable `/opt/tool/0.39.0/bin/tool`, and a run of no version starts
- **THEN** the start is refused, naming that the run gives no version, `0.39.0`, `/opt/tool/0.39.0/bin/tool` and the record's file, the log holds one line that says the run starts no resident with those words, and the record still names `0.39.0`

#### Scenario: A prerelease after its release is refused
- **WHEN** the record names `0.31.0`, and a run of `0.31.0-bolt.reads-its-store.2` starts
- **THEN** the start is refused, naming `0.31.0-bolt.reads-its-store.2`, `0.31.0` and the record's file, and the record still names `0.31.0`

#### Scenario: A person removes the record
- **WHEN** the record names `0.39.0`, a person removes it, and a run of `0.37.0` starts
- **THEN** the run starts, and the record names `0.37.0`

### Requirement: A record that does not read refuses the start

Where `resident/newest` is there and does not read, weir SHALL refuse the run's start, naming the file, what is wrong with it, and that a person removes the file to start a resident. A record does not read where its first field is not its format, where its format is not `weir-newest/1`, or where it names no version.

#### Scenario: Each record that does not read
- **WHEN** a run starts, and `resident/newest` holds no field, or a first field that is not `format`, or `format: weir-newest/2`, or no `version`, or `version: dev`
- **THEN** each start is refused with words that name the file and what is wrong with it, compared as one table of cases

### Requirement: A client newer than the resident asks to take over

Given the client's version, the version of the resident that answers it, and the record, weir SHALL tell the client to ask the resident, one time, to take over from it, where the client's version is newer than the resident's and not older than the record. weir SHALL tell every other client, a client of no version among them, to use the resident as it is.

#### Scenario: A newer client
- **WHEN** a client of `0.40.0` meets a resident of `0.39.0`, and the record names `0.39.0`
- **THEN** weir tells the client to ask the resident to take over

#### Scenario: Other clients that take over
- **WHEN** a client meets a resident: `0.31.0-bolt.reads-its-store.2` meets `0.30.2` while the record names `0.30.2`; `0.31.0` meets `0.31.0-bolt.reads-its-store.2` while the record names it; or `0.40.0` meets a resident of no version while no record is there
- **THEN** weir tells each client to ask the resident to take over

#### Scenario: Clients that use the resident as it is
- **WHEN** a client meets a resident, the record naming the resident's version, or none for a resident of no version: `0.37.0` meets `0.39.0`; `0.39.0` meets `0.39.0`; no version meets `0.39.0`; no version meets a resident of no version; `0.31.0-bolt.reads-its-store.2` meets `0.31.0`; or `0.39.0` meets `0.38.0` while the record names `0.40.0`
- **THEN** weir tells each client to use the resident as it is

### Requirement: A client older than the record starts no resident

Where no resident answers a client, weir SHALL tell the client to start one, unless the client's version is older than the record, the client gives no version and the record is there, or the record does not read. Then weir SHALL tell the client to start none, with the words of the refusal that the run's start gives.

#### Scenario: No resident answers a client of the newest version
- **WHEN** no resident answers a client of `0.39.0`, and the record names `0.39.0`
- **THEN** weir tells the client to start a resident

#### Scenario: No resident answers an older client
- **WHEN** no resident answers a client of `0.37.0`, and the record names `0.39.0`
- **THEN** weir tells the client to start none, with words that name `0.37.0`, `0.39.0` and the record's file

#### Scenario: No resident answers a client of no version
- **WHEN** no resident answers a client of no version, once where no record is there and once where the record names `0.39.0`
- **THEN** weir tells the first client to start a resident, and the second to start none, with words that name that the client gives no version, `0.39.0` and the record's file

### Requirement: A resident lets only a newer client take over

weir SHALL answer a client's ask to take over with the take-over by the client's version, as why the resident ends, only where the client's version is newer than the resident's and not older than the record. weir SHALL refuse every other ask to take over, naming that the client gives no version, or the client's version and the version that the client must be newer than.

#### Scenario: A newer client takes over
- **WHEN** a client of `0.40.0` asks a resident of `0.39.0` to take over, and the record names `0.39.0`
- **THEN** weir answers with the take-over by `0.40.0`

#### Scenario: A client of a version takes over from a resident of no version
- **WHEN** no record is there, a run of no version starts, and a client of `0.40.0` asks it to take over
- **THEN** weir answers with the take-over by `0.40.0`

#### Scenario: Asks to take over that are refused
- **WHEN** a client of `0.38.0` or of `0.39.0` asks a resident of `0.39.0` to take over
- **THEN** weir refuses each ask, naming the client's version and `0.39.0`

#### Scenario: A client of no version asks to take over
- **WHEN** a client of no version asks a resident of `0.39.0`, and a resident of no version, to take over
- **THEN** weir refuses each ask, naming that the client gives no version

### Requirement: A resident refuses an end that an older client asks for

weir SHALL answer a client's ask to end with the client's ask, its version and its process id, as why the resident ends, where the client gives a version that is not older than the resident's or the record's. weir SHALL refuse every other ask to end: a client of no version's, naming that the client gives no version and its process id, and an older client's, naming its version, its process id and the newer version.

#### Scenario: An older client asks a newer resident to end
- **WHEN** a client of `0.37.0` with the process id `4242` asks a resident of `0.39.0` to end
- **THEN** weir refuses the ask, naming `0.37.0`, `4242` and `0.39.0`

#### Scenario: A client of no version asks to end
- **WHEN** a client of no version, with the process id `4242`, asks a resident of `0.39.0`, and a resident of no version, to end
- **THEN** weir refuses each ask, naming that the client gives no version, and `4242`

#### Scenario: Clients whose ask to end passes
- **WHEN** a client of `0.39.0` or of `0.40.0`, with the process id `4242`, asks a resident of `0.39.0` to end, and the record names `0.39.0`; or a client of `0.40.0` asks a resident of no version to end
- **THEN** weir answers each with the client's ask, its version and `4242`

### Requirement: An older client never ends a newer resident

For every client whose version is older than the resident's, and for every client of no version, weir SHALL tell the client to use the resident as it is, and SHALL refuse its ask to take over and its ask to end, whatever the record names.

#### Scenario: Every older client
- **WHEN** a client of any version, prereleases among them, meets a resident of any newer version, with any record or none
- **THEN** weir tells the client to use the resident as it is, and refuses its ask to take over and its ask to end

#### Scenario: Every client of no version
- **WHEN** a client of no version meets a resident of any version or of no version, with any record or none
- **THEN** weir tells the client to use the resident as it is, and refuses its ask to take over and its ask to end
