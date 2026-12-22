# Spec Delta

## ADDED Requirements

### Requirement: A tip gives its commit's time

A tip SHALL give the time of the commit it stands at, its committer's date as git holds it, to the second and with its offset, with no call to the remote.

#### Scenario: A write's time read back
- **WHEN** a write whose clock reads `2026-12-15T10:00:00Z` lands, and the branch is read at its commit
- **THEN** the tip's time is `2026-12-15T10:00:00Z`, and the remote is not called by the read

#### Scenario: A commit made at another offset
- **WHEN** a branch's tip is a commit whose committer's date git holds as `2026-12-15T11:00:00+01:00`
- **THEN** the tip's time is `2026-12-15T11:00:00+01:00`, the instant of `2026-12-15T10:00:00Z`
