## MODIFIED Requirements

### Requirement: A policy is read whole and refused naming the field

A policy SHALL be read from its settings document's `[[rules]]`, in order, each rule with its name, its `when`, exactly one of `kind`, with a `repository` or none, `person` and `drop`, a `priority` for a launch or a person's turn and none for a drop, and a `window` or none, not with a drop. A rule that breaks this or 123, names a rule twice, or holds a field C.9 does not name SHALL refuse the policy naming the field (122; C.9; core.58).

#### Scenario: C.9's policy read
- **WHEN** the settings document of C.9's example is read
- **THEN** the policy holds `stand-ups`, a drop, `point-releases`, a launch of `update` at low priority with a thirty-minute window, and `a-clients-ask`, a person's turn at urgent priority, in that order

#### Scenario: A rule with two outcomes
- **WHEN** a rule holds both `kind` and `drop`
- **THEN** the policy is refused, naming `rules[0].drop`

#### Scenario: A rule named twice
- **WHEN** the second rule takes the first rule's name
- **THEN** the policy is refused, naming `rules[1].name`

#### Scenario: A rule name with an underscore
- **WHEN** a rule is named `point_releases`
- **THEN** the policy is refused, naming `rules[0].name`

#### Scenario: A drop with a priority
- **WHEN** a drop gives `priority = "low"`
- **THEN** the policy is refused, naming `rules[0].priority`

#### Scenario: A launch with no repository
- **WHEN** a rule gives `kind = "update"`, no `repository` and `priority = "low"`
- **THEN** the policy holds it as a launch of `update` that names no repository, at low priority

#### Scenario: A repository out of its place
- **WHEN** one rule gives `kind` with `repository = ""`, and another gives `person` with `repository = "acme/web-app"`
- **THEN** each policy is refused, naming `rules[0].repository`

#### Scenario: A launch with no priority
- **WHEN** a rule gives `kind` and `repository` and no `priority`
- **THEN** the policy is refused, naming `rules[0].priority`

#### Scenario: A window that is not five-field cron
- **WHEN** a rule's `window` is `@hourly`
- **THEN** the policy is refused, naming `rules[0].window`

#### Scenario: A field the profile does not name
- **WHEN** a rule holds `level = "patch"`, `repositories = "pinning"` or `to = "project.managers"` beside its `when`
- **THEN** each policy is refused, naming `rules[0].level`, `rules[0].repositories` and `rules[0].to`, in that order

#### Scenario: A match on a project's managers
- **WHEN** a rule's `when` is `{ fact = "project.managers", exists = true }`
- **THEN** the policy is refused, naming `rules[0].when.fact`

#### Scenario: A match of a form 123 does not name
- **WHEN** a rule's `when` is `{ fact = "level", above = 3 }`
- **THEN** the policy is refused, naming `rules[0].when`

#### Scenario: A value spelled as a TOML date
- **WHEN** a rule's `when` is `{ fact = "due", is = 2026-11-14 }`, a TOML date
- **THEN** the policy is refused, naming `rules[0].when.is`

## ADDED Requirements

### Requirement: A launch runs in its repository or in each repository its release is offered to

A launch's repositories for a capture's stated facts SHALL be the repository its rule names, whatever the facts state; for a rule that names none, each text of the capture's `offered_to` fact that is not empty, once each, in the order stated, and none where it states no such text. A person's turn and a drop SHALL run in no repository (a-releases-work-runs-in-each-repository-that-takes-it).

#### Scenario: A rule that names its repository
- **WHEN** C.9's `point-releases`, which names `~/Code/acme/web-app`, is read for a capture that states `offered_to` as `["acme/infra"]`, or states none
- **THEN** its launch runs in `~/Code/acme/web-app` alone, each time

#### Scenario: A rule that names no repository
- **WHEN** a rule that launches `update` and names no repository is read for a capture that states `offered_to` as `["acme/web-app", "acme/infra", "acme/web-app"]`
- **THEN** its launch runs in `acme/web-app`, then `acme/infra`

#### Scenario: A release offered to no repository
- **WHEN** the same rule is read for a capture that states no `offered_to`, one that states it as `""`, and one that states it as `3`
- **THEN** its launch runs in no repository, each time

#### Scenario: A person's turn and a drop run in no repository
- **WHEN** C.9's `a-clients-ask` and `stand-ups` are read for a capture that states `offered_to` as `["acme/web-app"]`
- **THEN** each runs in no repository
