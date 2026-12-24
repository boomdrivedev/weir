# policy Specification

## Purpose
`weir-policy`'s policy: a keeper's rules read and checked whole; a
rule's match over facts and a capture's age; the policy read for a
signal and for a capture as it lands; and a rule's item's name (122 to
129; C.9; record 0011; core.58, core.60).

## Requirements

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

### Requirement: A rule's match reads facts, the capture's age and its soaks alone

A match SHALL combine, by `all`, `any` and `not`, a fact compared with `is`, `in`, `exists` or `contains`, the capture's age with `older`, and a soak of an installation. A fact of several values SHALL hold a comparison when any value does; `contains` SHALL compare a text value with its case evened; `older` SHALL hold when the age is past its span, strictly. A match SHALL read no signal's words and no raw material (123; record 0011; core.58).

#### Scenario: Any value of a fact holds a comparison
- **WHEN** a rule matches `attendee.client` is true, and of two attendees one joins a client and one an org that is not
- **THEN** the match holds

#### Scenario: Contains evens case
- **WHEN** a rule matches `title` contains `stand-up`, and the capture's title is `Daily Stand-up`
- **THEN** the match holds

#### Scenario: Exists false on a fact not stated
- **WHEN** a rule matches `level` exists false, and the capture states no `level`
- **THEN** the match holds

#### Scenario: Older than a span
- **WHEN** a capture's event time is two hours before the time given
- **THEN** `older = "1h"` holds and `older = "2h"` does not

#### Scenario: An empty all holds and an empty any does not
- **WHEN** one rule's `when` is `{ all = [] }` and another's `{ any = [] }`
- **THEN** the first holds over any facts, and the second over none

### Requirement: Reading a policy gives the first rule whose match holds

Reading a policy for a signal SHALL give the first rule, in the policy's order, whose match holds over the signal's stated, joined and read facts and its soaks at the time given, or holds at a later time, with that time, or none; no rule after it SHALL be read. A rule's outcome, priority and window SHALL be its own, whatever the facts say. The same policy, people list, facts, soaks and time SHALL give the same answer, and reading SHALL change nothing (124, 125; I10; core.58).

#### Scenario: The first rule in order
- **WHEN** two rules of a policy match a signal
- **THEN** reading the policy gives the first of them

#### Scenario: No rule matches
- **WHEN** no rule of a policy matches a signal
- **THEN** reading the policy gives none

#### Scenario: A fact's own priority is matched like any other
- **WHEN** an offer states `priority` as `"urgent"`, and the rule it matches is `{ fact = "priority", is = "urgent" }` at low priority
- **THEN** reading the policy gives that rule, whose priority is low

#### Scenario: A speaker two persons name matches no rule
- **WHEN** a rule matches `speaker.role` is `executive`, and a signal's speaker is a name two persons of the people list hold
- **THEN** reading the policy for the signal gives none (S29)

#### Scenario: A rule that waits stops the reading
- **WHEN** a policy's first rule, `after-production`, is `{ installation = "production", soak_time = "2d" }`, its second, `the-rest`, is `{ all = [] }`, and a signal's capture states the soak of `production` from 2026-12-15T09:00:00Z, read at 2026-12-16T09:00:00Z
- **THEN** reading the policy gives `after-production`, waiting until 2026-12-17T09:00:00Z, and not `the-rest`

#### Scenario: A rule that holds at no time is passed over
- **WHEN** the same policy is read for a signal whose capture states no soak of `production`
- **THEN** reading the policy gives `the-rest`, which holds now

### Requirement: A capture as it lands is read by rules on stated facts alone

Reading a policy for a capture as it lands SHALL pass over every rule whose match names a read fact, or a fact joined from one, at any depth, and SHALL give the first of the others whose match holds over the capture's stated facts, those joined from them and its soaks, now or at a later time, with that time, or none (125; core.60).

#### Scenario: A rule on a read fact is passed over as a capture lands
- **WHEN** a policy's first rule is `{ not = { fact = "says", exists = true } }`, and its second matches the capture's title
- **THEN** reading it for the capture as it lands gives the second, and reading it for the capture's own signal gives the first

#### Scenario: A rule on a speaker's joined fact is passed over
- **WHEN** a policy's one rule is `{ any = [{ fact = "speaker.client", is = true }, { fact = "source", is = "meeting" }] }`, and a meeting lands
- **THEN** reading the policy for the capture as it lands gives none

#### Scenario: A rule on a soak waits as a capture lands
- **WHEN** a policy's one rule is `{ installation = "production", soak_time = "2d" }`, and a capture lands at 2026-12-16T09:00:00Z stating the soak of `production` from 2026-12-15T09:00:00Z
- **THEN** reading the policy for the capture as it lands gives that rule, waiting until 2026-12-17T09:00:00Z

### Requirement: A rule's item is named for its rule and its window's close

A rule's item SHALL be named `<rule>-<time>`, the time the first its window names after the item's making, read in the time zone given, or its making where the rule has no window or its window names no later time, written in UTC as `YYYYMMDDTHHMMSSZ` (128, 129; C.5, C.9; record 0011; core.60).

#### Scenario: An item named for its window's next time
- **WHEN** `point-releases`, its window `*/30 * * * *`, makes an item at 2026-11-12T10:05:00Z, read in UTC
- **THEN** the item's name is `point-releases-20261112T103000Z`

#### Scenario: An item of a rule with no window is named for its making
- **WHEN** `a-clients-ask`, which has no window, makes an item at 2026-11-12T10:05:07Z
- **THEN** the item's name is `a-clients-ask-20261112T100507Z`

#### Scenario: A window read in the machine's zone
- **WHEN** a rule whose window is `0 9 * * *` makes an item at 2026-11-12T15:00:00Z, read in America/New_York
- **THEN** the item's name ends `-20261113T140000Z`, 09:00 there the next morning

#### Scenario: A window that names no later time
- **WHEN** a rule whose window is `0 0 30 2 *` makes an item at 2026-11-12T10:05:07Z
- **THEN** the item's name ends `-20261112T100507Z`, its making

### Requirement: A soak holds once its soak time has passed since its start

A soak, `{ installation = "<name>", soak_time = "<span>" }`, SHALL hold from the start of that installation's soak, as the capture states it, plus its span, that time included. It SHALL hold now where that time is at or before the time given, and at that time where it is later. A soak of an installation whose soak the capture does not state SHALL hold at no time (a-soak-names-an-installation-and-a-duration-in-timber-and-weir).

#### Scenario: A soak past its time
- **WHEN** a capture states the soak of `production` from 2026-12-14T09:00:00Z, and the time given is 2026-12-16T09:00:00Z
- **THEN** a soak of `production` of `"1d"` holds now, and one of `"2d"` holds now, at its time exactly

#### Scenario: A soak not yet past its time
- **WHEN** a capture states the soak of `production` from 2026-12-14T09:00:00Z, and the time given is 2026-12-16T09:00:00Z
- **THEN** a soak of `production` of `"49h"` holds at 2026-12-16T10:00:00Z

#### Scenario: A start spelled with another offset
- **WHEN** a capture states the soak of `production` from 2026-12-14T04:00:00-05:00, and the time given is 2026-12-16T09:00:00Z
- **THEN** a soak of `production` of `"2d"` holds now, and one of `"49h"` holds at 2026-12-16T10:00:00Z

#### Scenario: An installation with no soak
- **WHEN** a capture states the soak of `staging` and no soak of `production`
- **THEN** a soak of `production` of `"0m"` holds at no time, and `{ not = { installation = "production", soak_time = "0m" } }` holds now

### Requirement: A match answers when it holds

A match SHALL answer that it holds now, at a later time, or at no time. A fact's test and the capture's `older` SHALL hold now or at no time. `all` SHALL hold at no time where a part does, and else at the latest time of its parts; `any` SHALL hold now where a part does, and else at the earliest time of its parts, or at no time; `not` SHALL hold now where its match does not hold now, and at no time otherwise (a-rules-soak-waits-as-a-row-in-millpond).

#### Scenario: Two soaks under all wait for the later
- **WHEN** a capture states the soak of `production-us` from 2026-12-14T09:00:00Z and of `production-eu` from 2026-12-15T09:00:00Z, and the time given is 2026-12-16T09:00:00Z
- **THEN** `{ all = [...] }` of a soak of each of `"7d"` holds at 2026-12-22T09:00:00Z

#### Scenario: Two soaks under any wait for the earlier
- **WHEN** the same capture and time
- **THEN** `{ any = [...] }` of a soak of each of `"7d"` holds at 2026-12-21T09:00:00Z

#### Scenario: A fact that does not hold ends the wait of an all
- **WHEN** a capture states `level` as `"patch"` and the soak of `production` from 2026-12-14T09:00:00Z, and the time given is 2026-12-16T09:00:00Z
- **THEN** `{ all = [{ fact = "level", is = "major" }, { installation = "production", soak_time = "7d" }] }` holds at no time

#### Scenario: The capture's older never waits
- **WHEN** a capture's event time is 2026-12-14T09:00:00Z, it states the soak of `production` from that time, and the time given is 2026-12-16T09:00:00Z
- **THEN** `{ all = [{ older = "30d" }, { installation = "production", soak_time = "1d" }] }` holds at no time

#### Scenario: Not around a soak is read now
- **WHEN** a capture states the soak of `production` from 2026-12-14T09:00:00Z, and the time given is 2026-12-16T09:00:00Z
- **THEN** `{ not = ... }` of a soak of `production` of `"7d"` holds now, and of `"1d"` holds at no time

### Requirement: A soak's form is read whole and refused naming the field

A soak SHALL be read from a table of exactly `installation`, a text that is not empty, and `soak_time`, a length of time. An `installation` that is not such a text SHALL refuse the policy naming `<at>.installation`, a `soak_time` that is not a length of time naming `<at>.soak_time`, and a table of one of the two keys without the other, or of a third key, naming `<at>`.

#### Scenario: A soak read
- **WHEN** a rule's `when` is `{ installation = "production", soak_time = "2d" }`
- **THEN** it reads as a soak of `production` of two days

#### Scenario: A soak out of its form
- **WHEN** a rule's `when` is `{ installation = "production", soak_time = "2x" }`, `{ installation = "production", soak_time = 48 }`, `{ installation = "", soak_time = "1d" }`, `{ installation = 3, soak_time = "1d" }`, `{ installation = "production" }` or `{ installation = "production", soak_time = "1d", fact = "level" }`
- **THEN** each policy is refused, naming `rules[0].when.soak_time`, `rules[0].when.soak_time`, `rules[0].when.installation`, `rules[0].when.installation`, `rules[0].when` and `rules[0].when`, in that order

#### Scenario: A soak out of its form under any
- **WHEN** a rule's `when` is `{ any = [{ installation = "production", soak_time = "1x" }] }`
- **THEN** the policy is refused, naming `rules[0].when.any[0].soak_time`

### Requirement: A capture that answers a wait is read by its waiting rule alone

Reading a policy for a capture that answers a wait SHALL read only the rule the capture names, over its stated facts, those joined from them and its soaks, with no read fact, at the time given, and SHALL answer that the rule holds now, at a later time or at no time; a policy that holds no rule of that name SHALL give none (a-rules-soak-waits-as-a-row-in-millpond).

#### Scenario: The waiting rule holds
- **WHEN** a policy's first rule, `the-rest`, is `{ all = [] }`, its second, `after-production`, is `{ installation = "production", soak_time = "2d" }`, and a capture that names `after-production` states the soak of `production` from 2026-12-15T09:00:00Z, read at 2026-12-17T09:00:00Z
- **THEN** reading the policy for it gives `after-production`, holding now

#### Scenario: The waiting rule holds at no time
- **WHEN** the same policy is read for a capture that names `after-production` and states no soak of `production`
- **THEN** reading the policy for it gives `after-production`, holding at no time, and `the-rest` is not read

#### Scenario: A rule the policy no longer holds
- **WHEN** the same policy is read for a capture that names `gone`
- **THEN** reading the policy for it gives none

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

### Requirement: An age and a soak time are lengths of time

A match's `older` and `soak_time` SHALL each be a string holding a length of time, a whole number and one unit, `s`, `m`, `h`, `d` or `w`. Any other value SHALL refuse the policy naming the key, with what to write in its place (a-length-of-time-is-a-whole-number-and-one-unit).

#### Scenario: Each unit in a match
- **WHEN** one policy's rules give `older` as `"90s"`, `"30m"`, `"48h"`, `"2d"` and `"1w"`, and another's give `soak_time` so
- **THEN** each reads as the time it names

#### Scenario: A length of time in another form
- **WHEN** a rule gives `older = "1h30m"`, and another policy's rule `soak_time = 48`
- **THEN** each policy is refused, the first naming `older` with `90m` to write, and the second naming `soak_time` with `48h` among the forms to write, in quotes
