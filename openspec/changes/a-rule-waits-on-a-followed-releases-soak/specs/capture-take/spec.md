## MODIFIED Requirements

### Requirement: Take given a policy reads it in the capture's write

A take given a policy, a people list and the machine's time zone SHALL read the policy for an own excerpt's signal over its capture's stated and joined facts and its soaks, and for a capture with no own excerpt as it lands, at the taken-at time, and SHALL hand the inbox with the capture the first answering rule's move, a join with the rule's priority and the item name for the taken-at time or a drop with its reason, or, where that rule holds later, its wait (125, 126, 128; core.60).

#### Scenario: A patch release joins its rule's item
- **WHEN** a take given C.9's policy at 2026-11-12T10:05:00Z, in UTC, takes a release's offer with an own excerpt stating `level` as `"patch"`
- **THEN** the inbox is handed the capture, its own signal and `point-releases`' move, a join at low priority naming `point-releases-20261112T103000Z`

#### Scenario: A signal no rule matches stays unmoved
- **WHEN** a take given C.9's policy takes a release's offer with an own excerpt stating `level` as `"major"`
- **THEN** the inbox is handed the capture and its own signal, and no rule's move

#### Scenario: A take given no policy
- **WHEN** a take given no policy takes a meeting's offer titled `Daily stand-up` with no excerpt
- **THEN** the inbox is handed the capture, unread, with no signal and no rule's move

#### Scenario: A release whose soak has not passed waits
- **WHEN** a take at 2026-12-16T09:00:00Z, given a policy whose one rule, `after-production`, is `{ installation = "production", soak_time = "2d" }`, takes a release's offer with an own excerpt stating the soak of `production` from 2026-12-15T09:00:00Z
- **THEN** the inbox is handed the capture, not unread, its own signal, no rule's move, and `after-production`'s wait on `<key>#1` until `2026-12-17T09:00:00Z`

### Requirement: A capture a rule matches as it lands is its own signal

A capture with no own excerpt that a rule matches, or waits on, as it lands SHALL be handed with its own signal, `<key>#1`: its excerpt and assertion its title as offered, or its key where the offer gave none, uncut; asserted by its source; at `title`; with no nature, subjects or argument. It SHALL NOT be unread. A capture no rule matches or waits on as it lands SHALL be unread (19, 127; core.13, core.16).

#### Scenario: A stand-up dropped as it lands
- **WHEN** a take given C.9's policy takes a meeting's offer titled `Daily stand-up`, with no excerpt, stating its length and three attendees
- **THEN** the inbox is handed the capture, not unread, the own signal whose excerpt and assertion are `Daily stand-up`, asserted by `meeting`, with no nature, and `stand-ups`' drop with the reason `a stand-up` (S27)

#### Scenario: A capture with no title is its own signal by its key
- **WHEN** a policy's rule drops every capture of source `deploy`, and a deploy's offer with no title and no excerpt is taken under the key `deploy/web/42`
- **THEN** its own signal's excerpt and assertion are `deploy/web/42`

#### Scenario: A rule on a read fact charges a reader
- **WHEN** a take given a policy whose one rule matches `says` is `request` takes a meeting's offer with no excerpt
- **THEN** the inbox is handed the capture, unread, with no signal and no rule's move

#### Scenario: A capture a rule waits on as it lands
- **WHEN** a take at 2026-12-16T09:00:00Z, given a policy whose one rule, `after-production`, is `{ installation = "production", soak_time = "2d" }`, takes an offer titled `x 1.4.1`, with no excerpt, stating the soak of `production` from 2026-12-15T09:00:00Z
- **THEN** the inbox is handed the capture, not unread, the own signal whose excerpt and assertion are `x 1.4.1`, with no nature, no rule's move, and `after-production`'s wait on `<key>#1` until `2026-12-17T09:00:00Z`

## ADDED Requirements

### Requirement: A capture's soaks are kept at rest one field per installation

A capture's record SHALL hold each soak its offer stated as one `soak` field, `<start> <installation>`, the start in RFC 3339 in UTC and the installation's name as a JSON string, in the order of the names, after `unread` and before its facts, and SHALL read back the soaks it was written with. A `soak` field not of that shape SHALL refuse the record naming `soak` (a-soak-names-an-installation-and-a-duration-in-timber-and-weir).

#### Scenario: Soaks at rest in their names' order
- **WHEN** an offer states the soak of `staging east` from 2026-12-13T04:00:00-05:00 and of `production` from 2026-12-14T09:00:00Z
- **THEN** its record holds `soak: 2026-12-14T09:00:00Z "production"` then `soak: 2026-12-13T09:00:00Z "staging east"`, passes `recfix`, and reads back with those soaks

#### Scenario: A soak field out of shape
- **WHEN** a record's field reads `soak: production 2026-12-14T09:00:00Z`, `soak: 2026-12-14T09:00:00Z production` or `soak: 2026-12-14T09:00:00Z ""`
- **THEN** each record is refused, naming `soak`

### Requirement: A capture that answers a wait is read by its rule alone

A capture whose offer names a wait SHALL be handed with no own signal, not unread, its record naming `wait_rule` and `wait_signal`. A take given a policy SHALL read the named rule alone at the taken-at time, and hand its move of the waiting signal where it holds now, its new wait on that signal where it holds later, and its drop of that signal with the reason `` the wait ended: `<rule>` no longer holds on `<key>` `` where it holds at no time; else no move and no wait.

#### Scenario: The soak a signal waited on has passed
- **WHEN** a take at 2026-12-17T09:05:00Z, given a policy whose rules are `the-rest`, `{ all = [] }` dropping, then `after-production`, `{ installation = "production", soak_time = "2d" }` launching at low priority, takes an offer naming the wait of `release/x/1.4.1#1` on `after-production`, stating the soak of `production` from 2026-12-15T09:00:00Z
- **THEN** the inbox is handed the capture, not unread, with no signal, its record naming `wait_rule: after-production` and `wait_signal: release/x/1.4.1#1`, and `after-production`'s join of `release/x/1.4.1#1` at low priority naming `after-production-20261217T090500Z`

#### Scenario: A new soak has not passed
- **WHEN** the same take is given the same offer stating the soak of `production` from 2026-12-16T12:00:00Z
- **THEN** the inbox is handed the capture with no signal, no rule's move, and `after-production`'s wait on `release/x/1.4.1#1` until `2026-12-18T12:00:00Z`

#### Scenario: The soak a signal waited on ended
- **WHEN** the same take is given the same offer, under the key `release/x/1.4.1/again`, stating no soak of `production`
- **THEN** the inbox is handed the capture with no signal and `after-production`'s drop of `release/x/1.4.1#1`, its reason `` the wait ended: `after-production` no longer holds on `release/x/1.4.1/again` ``, and no wait

#### Scenario: A wait on a rule the policy no longer holds
- **WHEN** the same take is given an offer naming the wait of `release/x/1.4.1#1` on `gone`
- **THEN** the inbox is handed the capture, not unread, with no signal, no rule's move and no wait
