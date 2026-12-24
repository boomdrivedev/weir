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

A completion MAY hold `not_taken`, a list of each item that the run found and did not take. An entry SHALL hold `key`, the key that an offer of the item has, and `why`, and MAY hold `repository`, the one that it was not taken for, and `version`, each a string. The entries SHALL be kept in their order, apart from `failed`. A completion without the list SHALL read as one with an empty list, and an empty list SHALL be left out when written.

#### Scenario: A completion that lists an item not taken
- **WHEN** the line `{"done": {"listed": 2, "failed": [], "not_taken": [{"key": "release/acme/2.1", "repository": "example/site", "version": "2.1", "why": "all that is new in it came of example/site"}]}}` is read
- **THEN** the completion read holds that one item with its key, its repository, its version and its reason, and no failure

#### Scenario: One item not taken for two repositories
- **WHEN** a completion's `not_taken` names `release/acme/2.1` for `example/site` and then for `example/api`, each with its reason
- **THEN** the completion read holds the two entries, in that order

#### Scenario: An item with no repository and no version
- **WHEN** a completion's `not_taken` holds `{"key": "meeting/wispr/m-1", "why": "it was canceled"}`
- **THEN** the completion read holds the item with neither, and a completion written from it names neither

#### Scenario: A completion that lists none
- **WHEN** the line `{"done": {"listed": 14, "failed": []}}` is read and the completion written again
- **THEN** it reads with nothing not taken, and the line written holds no `not_taken`

#### Scenario: A written completion reads back the same
- **WHEN** a completion with one failure and two items not taken is written and the result read
- **THEN** the written form is one line, and the completion read equals the one written

#### Scenario: A host of the last published reader
- **WHEN** the reader of weir v0.2.2, the one in the last published host, reads a completion with a listing of two, one failure and one item not taken
- **THEN** it reads the same completion as from the line without `not_taken`: a listing of two and the one failure

### Requirement: A list of what was not taken out of its form is refused

A completion whose `not_taken` is not a list of objects, or whose entry lacks its `key` or its `why`, holds a key that the key rule refuses, or holds a part that is not a string, SHALL be refused as malformed, naming the field, as a completion whose `failed` is out of its form is.

#### Scenario: A list out of its form
- **WHEN** a completion's `not_taken` is `{}` or `["release/acme/2.1"]`, or its one entry lacks its `key`, has the key `moves/x`, lacks its `why`, or has `3` as its `repository` or its `version`
- **THEN** each is refused as malformed, naming `done.not_taken`, `done.not_taken[0]`, `done.not_taken[0].key`, `done.not_taken[0].key`, `done.not_taken[0].why`, `done.not_taken[0].repository` and `done.not_taken[0].version`, in that order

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
