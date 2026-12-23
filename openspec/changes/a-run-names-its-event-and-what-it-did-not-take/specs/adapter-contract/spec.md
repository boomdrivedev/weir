# Spec Delta

## ADDED Requirements

### Requirement: A run can be handed the number of its news

A run of an adapter whose declaration names `news` MAY be handed the number of the event, of the store that `news` names, that it runs for. Its environment SHALL then name `CAPTURE_NEWS` too, whose value is that number in decimal digits, and its command line SHALL be the same as without it. A run that is handed no number, or whose declaration names no `news`, SHALL name no `CAPTURE_NEWS`.

#### Scenario: A run for an event of the news
- **WHEN** a run of `versions`, whose declaration names the news of `notes` and the secret `VERSIONS_TOKEN`, is formed with raw place `/r/1`, cursor `c9` and the event 4190
- **THEN** its command line is `versions capture --raw-dir /r/1 --cursor c9`, its environment names `CAPTURE_CONFIG`, `CAPTURE_NEWS` and `VERSIONS_TOKEN`, and the value of `CAPTURE_NEWS` is `4190`

#### Scenario: A run on its schedule
- **WHEN** a run of the same declaration is formed with no event
- **THEN** its environment names `CAPTURE_CONFIG` and `VERSIONS_TOKEN` alone, and it gives no value of `CAPTURE_NEWS`

#### Scenario: An event for an adapter that names no news
- **WHEN** a run is formed with the event 4190 from a declaration that names no `news`
- **THEN** it is the same run as one formed with no event

### Requirement: A completion can list what the run did not take

A completion MAY hold `not_taken`, a list of each version that the run found and did not take, each entry with `version`, `repository`, the repository that it was not taken for, and `why`, each a string. The entries SHALL be kept in their order and apart from `failed`. A completion with no `not_taken` SHALL read as one with an empty list, and an empty list SHALL be left out when a completion is written. A `not_taken` of another shape SHALL be refused as malformed, naming the field.

#### Scenario: A completion that lists a version not taken
- **WHEN** the line `{"done": {"listed": 2, "failed": [], "not_taken": [{"version": "flake 0.66.3", "repository": "acme/crew", "why": "all that is new in it came of acme/crew"}]}}` is read
- **THEN** the completion read holds that one version with its repository and its reason, and no failure

#### Scenario: One version not taken for two repositories
- **WHEN** a completion's `not_taken` names `flake 0.66.3` for `acme/crew` and then for `acme/site`, each with its reason
- **THEN** the completion read holds the two entries, in that order

#### Scenario: A completion that lists none
- **WHEN** the line `{"done": {"listed": 14, "failed": []}}` is read and the completion written again
- **THEN** it reads with nothing not taken, and the line written holds no `not_taken`

#### Scenario: A written completion reads back the same
- **WHEN** a completion with one failure and two versions not taken is written and the result read
- **THEN** the written form is one line, and the completion read equals the one written

#### Scenario: A list out of its form
- **WHEN** a completion's `not_taken` is `{}`, `["flake 0.66.3"]`, or a list of one entry that lacks its `version`, its `repository` or its `why`, or whose `why` is `3`
- **THEN** each is refused as malformed, naming `done.not_taken`, `done.not_taken[0]`, `done.not_taken[0].version`, `done.not_taken[0].repository`, `done.not_taken[0].why` and `done.not_taken[0].why`, in that order

## MODIFIED Requirements

### Requirement: A declaration can name the store whose news runs its adapter

An adapter's declaration MAY hold `news`, the name of the tool's store whose news runs the adapter: 1 to 32 lowercase letters and digits, starting with a letter. A declaration that leaves it out SHALL be read with none. A `news` that is not such a name SHALL refuse the declaration, naming `adapter.<name>.news`. The field SHALL change nothing of the command line or the environment of a run that is handed no number of its news.

#### Scenario: A declaration that names a store
- **WHEN** `[adapter.versions]` with `command = ["versions", "capture"]`, `config = "config.schema.json"`, `secrets = []` and `news = "notes"` is read
- **THEN** the declaration of `versions` holds the news of `notes`

#### Scenario: A declaration that names no store
- **WHEN** a declaration with `command`, `config` and `secrets` and no `news` is read
- **THEN** it is read, with no news

#### Scenario: A news out of its form
- **WHEN** `[adapter.x]` holds, beside its three fields, `news` as `""`, `"Notes"`, `"notes_local"`, `"7notes"`, a name of 33 letters, `["notes"]` or `true`
- **THEN** each is refused, naming `adapter.x.news`

#### Scenario: A run of an adapter with news
- **WHEN** a run that is handed no number of its news is formed from each of two declarations that differ only in their `news`
- **THEN** the two runs have the same command line and the same environment
