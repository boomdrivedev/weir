## RENAMED Requirements

- FROM: `### Requirement: A drive with no stores holds every store`
- TO: `### Requirement: A drive holds the stores that its table lists`

## MODIFIED Requirements

### Requirement: A drive holds the stores that its table lists

A drive of `host.toml` SHALL hold each store that its `stores` names, and no other. A drive whose table gives no `stores`, and a drive whose `stores` is empty, SHALL hold no store.

#### Scenario: A drive that names its stores
- **WHEN** a drive of `host.toml` gives `stores = ["notes"]`
- **THEN** it holds the store `notes`, and does not hold the store `files`

#### Scenario: A drive that names no stores
- **WHEN** a drive of `host.toml` gives no `stores`
- **THEN** it reads as a drive whose stores are empty, and holds neither the store `notes` nor the store `files`

#### Scenario: A drive whose stores are empty
- **WHEN** a drive of `host.toml` gives `stores = []`
- **THEN** it holds no store

### Requirement: host.toml names the host, its account, the cloud, its drives and their stores

`host.toml` SHALL be TOML that holds, in this order, `format = "weir-attachment/1"`, `host_id`, `account_id`, `cloud_origin` and one `[[drives]]` table for each drive, each with `id`, `name` where given, and `stores`, the names of the stores that the cloud keeps for the drive, empty where it keeps none. It SHALL hold no key, token, code or other secret. The file that weir writes SHALL begin with the line `# Written by the host's attach: attach again to change it.`

#### Scenario: The file of an attached host
- **WHEN** weir writes the attachment of the host `hst-21fe31dfa154a261626bf854046fd227`, its account `acct-1`, the cloud `https://cloud.example` and the drives `atlas` and `boreas`, each with its id
- **THEN** the file begins with the attach's line, then `format`, `host_id`, `account_id` and `cloud_origin` with those values, then two `[[drives]]` tables in that order, and, with no tool's key given, holds no other key

#### Scenario: A drive with no name
- **WHEN** weir writes an attachment whose one drive has an id, no name and no store
- **THEN** its `[[drives]]` table holds `id` and `stores = []` alone

#### Scenario: A drive with its stores
- **WHEN** weir writes an attachment whose one drive has an id, the name `atlas` and the stores `notes` and `files`
- **THEN** its `[[drives]]` table holds `id`, `name` and `stores = ["notes", "files"]`, and reads back as the same attachment

#### Scenario: The attach writes each drive's stores
- **WHEN** weir writes the attachment that an attach answers from the cloud's answer, which gives the drive `atlas` the stores `notes` and `files` and the drive `boreas` no store
- **THEN** the `[[drives]]` table of `atlas` holds `stores = ["notes", "files"]`, and the table of `boreas` holds `stores = []`
