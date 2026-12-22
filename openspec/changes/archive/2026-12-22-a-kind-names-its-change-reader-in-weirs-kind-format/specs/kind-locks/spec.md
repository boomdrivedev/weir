# Spec Delta

## ADDED Requirements

### Requirement: A lock records nothing of a kind's change reader
A lock SHALL record a kind that names a change reader as it records any
kind, by its identity and its package's content hash, with no entry and
no key for the plugin named. The check SHALL answer from the identity and
the hash alone, so a plugin's name changed in a package's `kind.toml` is
a package at another hash, and which version of the plugin a host holds
is never the lock's
(a-package-holds-one-kind-whole-and-refers-to-nothing-outside-itself).

#### Scenario: A locked kind that names its change reader
- **WHEN** a lock records `acme/propose@1` at the hash of a package whose kind declares `change_reader = "openspec"`, and the package is checked against it
- **THEN** the check says it is recorded, and the lock spelled again holds one entry, its `kind` and its `hash` alone

#### Scenario: A change reader changed in a locked package
- **WHEN** the package held at `acme/propose@1` declares `change_reader = "speckit"` in place of `openspec`
- **THEN** the check refuses it, naming `acme/propose@1`, the lock's hash and the package's
