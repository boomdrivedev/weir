# Spec Delta

## ADDED Requirements

### Requirement: A declaration can name the store whose news runs its adapter

An adapter's declaration MAY hold `news`, the name of the tool's store whose news runs the adapter: 1 to 32 lowercase letters and digits, starting with a letter. A declaration that leaves it out SHALL be read with none. A `news` that is not such a name SHALL refuse the declaration, naming `adapter.<name>.news`. The field SHALL change nothing of the command line or the environment that a run is started with.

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
- **WHEN** a run is formed from two declarations that differ only in their `news`
- **THEN** the two runs have the same command line and the same environment
