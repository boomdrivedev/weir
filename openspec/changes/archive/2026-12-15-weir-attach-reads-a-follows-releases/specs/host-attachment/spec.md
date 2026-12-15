# Spec Delta

## REMOVED Requirements

### Requirement: host.toml names the host, its account, the cloud and its drives
**Reason**: The attach writes each drive's stores, as the cloud's answer of version 3 gives them, so the requirement's scenario of an attach that writes no stores no longer holds.
**Migration**: The requirement "host.toml names the host, its account, the cloud, its drives and their stores" holds the same text and scenarios, with the scenario of an attach that writes each drive's stores.

## MODIFIED Requirements

### Requirement: A drive with no stores holds every store

A drive of `host.toml` SHALL hold each store that its `stores` names, and SHALL hold every store where it gives no `stores`. A drive whose `stores` is empty SHALL hold no store.

#### Scenario: A drive that names its stores
- **WHEN** a drive of `host.toml` gives `stores = ["ledger"]`
- **THEN** it holds the store `ledger`, and does not hold the store `notes`

#### Scenario: A drive that names no stores
- **WHEN** a drive of `host.toml` gives no `stores`
- **THEN** it holds the store `ledger` and the store `notes`

#### Scenario: A drive whose stores are empty
- **WHEN** a drive of `host.toml` gives `stores = []`
- **THEN** it holds no store

## ADDED Requirements

### Requirement: host.toml names the host, its account, the cloud, its drives and their stores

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

#### Scenario: The attach writes each drive's stores
- **WHEN** weir writes the attachment that an attach answers from the cloud's answer, which gives the drive `atlas` the stores `notes` and `ledger` and the drive `boreas` no store
- **THEN** the `[[drives]]` table of `atlas` holds `stores = ["notes", "ledger"]`, and the table of `boreas` holds `stores = []`
