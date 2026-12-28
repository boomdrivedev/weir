# policy Specification

## Purpose
`weir-policy`'s policy: a keeper's rules read and checked whole; a
rule's match over facts and a capture's age; the policy read for a
signal and for a capture as it lands; and a rule's item's name (122 to
129; C.9; record 0011; core.58, core.60).

## Requirements

### Requirement: A policy is read whole and refused naming the field

A policy SHALL be read from its settings document's `[[rules]]`, in order, each rule with its name, its condition under `match`, exactly one of `kind`, with a `repository` or none, `person` and `drop`, a `priority` for a launch or a person's turn and none for a drop, and a `window` or none, not with a drop. A rule that breaks this, a rule named twice or a key that no rule has SHALL refuse the policy naming the field.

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
- **WHEN** a rule holds `level = "patch"`, `repositories = "pinning"` or `to = "project.managers"` beside its `match`
- **THEN** each policy is refused, naming `rules[0].level`, `rules[0].repositories` and `rules[0].to`, in that order

#### Scenario: A match on a project's managers
- **WHEN** a rule's `match` is `{ "project.managers" = { exists = true } }`
- **THEN** the policy is refused, naming `rules[0].match."project.managers"`

#### Scenario: A match of a form 123 does not name
- **WHEN** a rule's `match` is `{ level = { above = 3 } }`
- **THEN** the policy is refused, naming `rules[0].match.level.above`, its reason naming `contains` and `exists`

#### Scenario: A rule with no condition
- **WHEN** a rule gives a name and a drop, and no `match`
- **THEN** the policy is refused, naming `rules[0].match`

#### Scenario: A key close to one that a rule has
- **WHEN** a rule gives `mach = { level = "patch" }`
- **THEN** the policy is refused, naming `rules[0].mach`, its reason saying to write `match`

#### Scenario: A value spelled as a TOML date
- **WHEN** a rule's `match` is `{ due = 2026-11-14 }`, a TOML date
- **THEN** the policy is refused, naming `rules[0].match.due`, its reason saying to write `"2026-11-14"`

### Requirement: A rule's match reads facts, the capture's age and its soaks alone

A rule's match SHALL read facts, the capture's age with `older`, and its soaks alone, and no signal's words and no raw material. A fact of several values SHALL hold a test when any value does; `contains` SHALL compare a text value with its case evened; `older` SHALL hold when the age is past its span, strictly (a-rule-reads-facts-and-age-alone-and-its-drive-owners-set-its-outcome).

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
- **WHEN** one rule's `match` is `{ all = [] }` and another's `{ any = [] }`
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
- **WHEN** an offer states `priority` as `"urgent"`, and the rule it matches is `{ priority = "urgent" }` at low priority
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
- **WHEN** a policy's first rule is `{ not = { says = { exists = true } } }`, and its second matches the capture's title
- **THEN** reading it for the capture as it lands gives the second, and reading it for the capture's own signal gives the first

#### Scenario: A rule on a speaker's joined fact is passed over
- **WHEN** a policy's one rule is `{ any = [{ "speaker.client" = true }, { source = "meeting" }] }`, and a meeting lands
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

### Requirement: A rule's item's name is no secret

weir's search for a secret, as `clean-words` says, SHALL find none in the name of a rule's item, however long its rule's name is, unless it finds one in the rule's name itself.

#### Scenario: A long rule's name
- **WHEN** a test makes the names of items for rules whose names have 1 to 80 characters, and each form of such a name for a rule's name of 4096 characters, and hands each to the search
- **THEN** weir finds no secret in any of them, and cleans none of them

#### Scenario: Any rule's name
- **WHEN** a property test makes the names of the items of any rule, an issuer's prefix among the parts of its name, at any time
- **THEN** weir finds in each what it finds in the rule's name alone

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
- **THEN** `{ level = "major", installation = "production", soak_time = "7d" }` holds at no time

#### Scenario: The capture's older never waits
- **WHEN** a capture's event time is 2026-12-14T09:00:00Z, it states the soak of `production` from that time, and the time given is 2026-12-16T09:00:00Z
- **THEN** `{ older = "30d", installation = "production", soak_time = "1d" }` holds at no time

#### Scenario: Not around a soak is read now
- **WHEN** a capture states the soak of `production` from 2026-12-14T09:00:00Z, and the time given is 2026-12-16T09:00:00Z
- **THEN** `{ not = ... }` of a soak of `production` of `"7d"` holds now, and of `"1d"` holds at no time

### Requirement: A soak's form is read whole and refused naming the field

A soak SHALL be read from `installation`, a text that is not empty, beside `soak_time`, a length of time, and the other keys of its table SHALL hold together with it. An `installation` beside `soak_time` that is not such a text SHALL refuse the policy naming `<at>.installation`, and a `soak_time` that is not a length of time, or has no `installation` beside it, naming `<at>.soak_time` (a-soak-names-an-installation-and-a-duration-in-timber-and-weir).

#### Scenario: A soak read
- **WHEN** a rule's `match` is `{ installation = "production", soak_time = "2d" }`
- **THEN** it reads as a soak of `production` of two days

#### Scenario: A soak beside a fact
- **WHEN** a rule's `match` is `{ level = "patch", installation = "production", soak_time = "1d" }`, and a capture states `level` as `"patch"` and a soak of `production` that started an hour before the time given
- **THEN** the rule holds 23 hours after the time given, and for a capture that states `level` as `"major"` at no time

#### Scenario: An installation with no soak time is a fact
- **WHEN** a rule's `match` is `{ installation = "production" }`, and a capture states the fact `installation` as `"production"` and no soak
- **THEN** the match holds now

#### Scenario: A soak out of its form
- **WHEN** a rule's `match` is `{ installation = "production", soak_time = "2x" }`, `{ installation = "production", soak_time = 48 }`, `{ soak_time = "1d" }`, `{ installation = "", soak_time = "1d" }`, `{ installation = 3, soak_time = "1d" }` or `{ installation = ["production-us", "production-eu"], soak_time = "1d" }`
- **THEN** each policy is refused, the first three naming `rules[0].match.soak_time` and the last three `rules[0].match.installation`

#### Scenario: A soak out of its form under any
- **WHEN** a rule's `match` is `{ any = [{ installation = "production", soak_time = "1x" }] }`
- **THEN** the policy is refused, naming `rules[0].match.any[0].soak_time`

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

### Requirement: A condition names each fact as its key

A condition SHALL be a table that names each fact as a key, its value the test: a value, which holds where the fact has it; a list, which holds where the fact has any of its values; `{ contains = "<text>" }`; or `{ exists = true }` or `{ exists = false }`. `all` and `any`, each a list of conditions, and `not`, one condition, SHALL combine to any depth and stand beside facts. Several keys of one table SHALL hold together (every-condition-is-a-match-in-one-form).

#### Scenario: A daily stand-up
- **WHEN** the condition `{ source = "wispr", title = { contains = "Daily stand-up" } }` is read over facts alone, and over a capture of source `wispr`
- **THEN** it holds where the title is `Daily stand-up, web`, and not where it is `Retro`, nor for another source

#### Scenario: A small version, one day after it reached production
- **WHEN** the rule `acme-patches`, whose `match` is `{ level = ["patch", "minor"], installation = "production", soak_time = "1d" }`, `kind` is `update` and `priority` is `low`, is read for a capture that states `level` as `"minor"` and the soak of `production`
- **THEN** it holds from one day after that soak's start, and at no time where `level` is `"major"`

#### Scenario: A client's ask, or an executive's
- **WHEN** the rule `asks`, whose `match` is `{ says = "request", any = [{ "speaker.role" = "executive" }, { "speaker.client" = true }] }`, is read over a signal's facts
- **THEN** it holds for a request of an executive and for one of a client, and not for a request of any other speaker, nor for a decision of an executive

#### Scenario: Several keys hold together
- **WHEN** a table of several keys, any of facts, `all`, `any` and `not`, is read over any facts
- **THEN** it holds exactly where a table of each one of its keys alone holds

### Requirement: No condition is read in another form

A rule's condition under `when`, and a table that names a fact by `fact` or tests one by `is` or `in`, SHALL be refused, and never read as facts of those names. The refusal of `when` SHALL name `match`. The refusal of a table that holds a fact's name under `fact` and one test SHALL give the same condition in the form of `match` (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format).

#### Scenario: A condition under when
- **WHEN** a rule gives `when = { fact = "level", in = ["patch", "minor"] }`, with a `match` beside it or none
- **THEN** the policy is refused, naming `rules[0].when`, its reason saying to write the condition under `match`

#### Scenario: A fact named by the key fact
- **WHEN** a rule's `match` is `{ fact = "level", in = ["patch", "minor"] }`, `{ fact = "speaker.role", is = "executive" }`, `{ fact = "advisories", exists = true }` or `{ fact = "title", contains = "stand-up" }`
- **THEN** each policy is refused, naming `rules[0].match.fact`, its reason giving `level = ["patch", "minor"]`, `"speaker.role" = "executive"`, `advisories = { exists = true }` and `title = { contains = "stand-up" }`, in that order

#### Scenario: A test with no fact
- **WHEN** a rule's `match` is `{ all = [{ is = "patch" }] }`
- **THEN** the policy is refused, naming `rules[0].match.all[0].is`

### Requirement: A refusal of a condition says what to write in its place

A condition out of its form SHALL be refused naming the path of the wrong key from the settings' top, each list counted from 0 and each key that TOML quotes in its quotes. The reason SHALL say what to write in its place, and SHALL name the closest word that the reader knows, where one is close. The first refusal SHALL be the same each time that a condition is read (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).

#### Scenario: A test misspelled
- **WHEN** a rule's `match` is `{ title = { contain = "stand-up" } }`
- **THEN** the policy is refused, naming `rules[0].match.title.contain`, its reason saying to write `contains`

#### Scenario: A test written as a key
- **WHEN** a rule's `match` is `{ contains = "stand-up" }`, or `{ level = { in = ["patch"] } }`
- **THEN** the policy is refused, naming `rules[0].match.contains`, its reason giving `title = { contains = "stand-up" }`, and naming `rules[0].match.level.in`, its reason giving `level = ["patch"]`

#### Scenario: A fact's name misspelled
- **WHEN** a rule's `match` is `{ Level = "patch" }`, or `{ any = [{ "speaker.rol" = "executive" }] }`
- **THEN** the policy is refused, naming `rules[0].match.Level`, its reason saying to write `level`, and naming `rules[0].match.any[0]."speaker.rol"`, its reason saying to write `"speaker.role"`

#### Scenario: A name with a dot and no quotes
- **WHEN** a rule's `match` is `{ speaker.role = "executive" }`
- **THEN** the policy is refused, naming `rules[0].match.speaker.role`, its reason giving `"speaker.role" = "executive"`

#### Scenario: A table with nothing in it
- **WHEN** a rule's `match` is `{}`, or `{ level = {} }`
- **THEN** the policy is refused, naming `rules[0].match`, its reason giving `{ all = [] }` as the condition that holds for everything, and naming `rules[0].match.level`

#### Scenario: A value of the wrong shape
- **WHEN** a rule's `match` is `"level"`, `{ any = { level = "patch" } }`, `{ not = "patch" }`, `{ level = ["patch", { contains = "min" }] }`, `{ level = { exists = "yes" } }` or `{ title = { contains = 1 } }`
- **THEN** each policy is refused, naming `rules[0].match`, `rules[0].match.any`, `rules[0].match.not`, `rules[0].match.level[1]`, `rules[0].match.level.exists` and `rules[0].match.title.contains`, in that order

### Requirement: An age and a soak are read in an inbox's rules alone

One reader SHALL read each condition, at the path that its caller gives, and the caller SHALL say whether the condition is an inbox's rule. In any other condition, `older` and `soak_time` SHALL be refused at any depth, naming the key and saying that only an inbox's rule reads it, and `installation` SHALL be a fact (a-rule-reads-facts-and-age-alone-and-its-drive-owners-set-its-outcome, every-condition-is-a-match-in-one-form).

#### Scenario: An age outside an inbox's rule
- **WHEN** the condition `{ any = [{ older = "1d" }] }` is read at `gates[0].match` over facts alone
- **THEN** it is refused, naming `gates[0].match.any[0].older`

#### Scenario: A soak outside an inbox's rule
- **WHEN** the condition `{ installation = "production", soak_time = "1d" }` is read at `gates[0].match` over facts alone
- **THEN** it is refused, naming `gates[0].match.soak_time`

#### Scenario: Conditions on an event and on words
- **WHEN** `{ event = "deploy.failed", installation = ["staging", "production"] }`, `{ from = "work", kind = ["fix", "chore"] }` and `{ any = [{ repository = "infra" }, { from = "drive" }] }` are each read over facts alone
- **THEN** each reads, and the first holds for a failed deploy of `staging` and not for one of `preview`
