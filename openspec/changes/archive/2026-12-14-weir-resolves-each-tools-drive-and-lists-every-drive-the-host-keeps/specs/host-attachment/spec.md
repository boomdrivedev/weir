# Spec Delta

## MODIFIED Requirements

### Requirement: host.toml names the host, its account, the cloud and its drives

`host.toml` SHALL be TOML that holds, in this order, `format = "weir-attachment/1"`, `host_id`, `account_id`, `cloud_origin` and one `[[drives]]` table for each drive, each with `id` and, where given, `name` and `stores`, the names of the stores that the cloud keeps for the drive. It SHALL hold no key, token, code or other secret. The file that weir writes SHALL begin with the line `# Written by the host's attach: attach again to change it.`

#### Scenario: The file of an attached host
- **WHEN** weir writes the attachment of the host `hst-21fe31dfa154a261626bf854046fd227`, its account `acct-1`, the cloud `https://cloud.example` and the drives `atlas` and `boreas`, each with its id
- **THEN** the file begins with the attach's line, then `format`, `host_id`, `account_id` and `cloud_origin` with those values, then two `[[drives]]` tables in that order, and, with no tool's key given, holds no other key

#### Scenario: A drive with no name
- **WHEN** weir writes an attachment whose one drive has an id and no name
- **THEN** its `[[drives]]` table holds `id` alone

#### Scenario: A drive with its stores
- **WHEN** weir writes an attachment whose one drive has an id, the name `atlas` and the stores `notes` and `ledger`
- **THEN** its `[[drives]]` table holds `id`, `name` and `stores = ["notes", "ledger"]`, and reads back as the same attachment

#### Scenario: The attach writes no stores
- **WHEN** weir writes the attachment that an attach answers from the cloud's answer, which gives each drive its id and its name
- **THEN** no `[[drives]]` table of the file holds `stores`

### Requirement: weir reads host.toml whole and refuses a file it cannot read

weir SHALL refuse a `host.toml` that is not TOML, lacks one of its own keys, gives one of them a value of another type, holds in a drive a key other than `id`, `name` and `stores`, gives `stores` that is not an array of text, names a `format` other than `weir-attachment/1`, or gives a `host_id` that is not `hst-` and 32 lowercase hex digits. Each refusal SHALL name the file and the key, and weir SHALL give every refusal of the file at once.

#### Scenario: A key in a drive that weir does not name
- **WHEN** weir reads a `host.toml` whose drive holds `repositories = []` beside `id`
- **THEN** it refuses the file, naming the file and `repositories`

#### Scenario: Stores that are not an array of text
- **WHEN** weir reads a `host.toml` whose drive holds `stores = "notes"` beside `id`
- **THEN** it refuses the file, naming the file and `drives[0].stores`

#### Scenario: A later format
- **WHEN** weir reads a `host.toml` whose `format` is `weir-attachment/2`
- **THEN** it refuses the file, naming the file and `format`

#### Scenario: Two refusals at once
- **WHEN** weir reads a `host.toml` with no `account_id` and a `host_id` of `host-1`
- **THEN** it refuses the file with two refusals, one naming `account_id` and one naming `host_id`

## ADDED Requirements

### Requirement: A drive with no stores holds every store

A drive of `host.toml` SHALL hold each store that its `stores` names, and SHALL hold every store where it gives no `stores`, as each file that the attach writes from the cloud's answer gives none. A drive whose `stores` is empty SHALL hold no store.

#### Scenario: A drive that names its stores
- **WHEN** a drive of `host.toml` gives `stores = ["ledger"]`
- **THEN** it holds the store `ledger`, and does not hold the store `notes`

#### Scenario: A drive that names no stores
- **WHEN** a drive of `host.toml` gives no `stores`
- **THEN** it holds the store `ledger` and the store `notes`

#### Scenario: A drive whose stores are empty
- **WHEN** a drive of `host.toml` gives `stores = []`
- **THEN** it holds no store
