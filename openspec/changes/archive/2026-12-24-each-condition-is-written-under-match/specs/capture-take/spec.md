# Spec Delta

## MODIFIED Requirements

### Requirement: A launch that runs in no repository makes no move

Where a rule a take reads holds now and its launch runs in no repository for the capture's stated facts, the take SHALL hand no move of it, in place of the move the other requirements give, and the signal it would move SHALL stay unmoved. A capture with no own excerpt that such a rule matches as it lands SHALL still be handed with its own signal, not unread. A rule's wait SHALL be handed as for any rule (a-releases-work-runs-in-each-repository-that-takes-it).

#### Scenario: A release offered to no repository as it lands
- **WHEN** a take at 2026-11-12T10:05:00Z, given a policy whose one rule, `updates`, is `{ level = ["patch", "minor"] }` launching `update` at low priority and naming no repository, takes a release's offer with an own excerpt stating `level` as `"patch"` and no `offered_to`
- **THEN** the inbox is handed the capture, not unread, its own signal, no rule's move and no wait

#### Scenario: A capture with no excerpt offered to no repository
- **WHEN** the same take takes an offer titled `x 1.4.1`, with no excerpt, stating `level` as `"patch"` and no `offered_to`
- **THEN** the inbox is handed the capture, not unread, the own signal whose excerpt and assertion are `x 1.4.1`, with no nature, no rule's move and no wait

#### Scenario: A release offered to repositories joins its rule's item
- **WHEN** the same take takes a release's offer with an own excerpt stating `level` as `"patch"` and `offered_to` as `["acme/web-app", "acme/infra"]`
- **THEN** the inbox is handed the capture, its own signal and `updates`' join of `<key>#1` at low priority naming `updates-20261112T100500Z`

#### Scenario: A rule that names no repository waits
- **WHEN** a take at 2026-12-16T09:00:00Z, given a policy whose one rule, `after-production`, is `{ installation = "production", soak_time = "2d" }` launching `update` at low priority and naming no repository, takes a release's offer with an own excerpt stating the soak of `production` from 2026-12-15T09:00:00Z and no `offered_to`
- **THEN** the inbox is handed the capture, not unread, its own signal, no rule's move, and `after-production`'s wait on `<key>#1` until `2026-12-17T09:00:00Z`

#### Scenario: A wait answered for a release offered to no repository
- **WHEN** a take at 2026-12-17T09:05:00Z, given the same policy, takes an offer naming the wait of `release/x/1.4.1#1` on `after-production`, stating the soak of `production` from 2026-12-15T09:00:00Z and no `offered_to`
- **THEN** the inbox is handed the capture, not unread, with no signal, no rule's move and no wait
