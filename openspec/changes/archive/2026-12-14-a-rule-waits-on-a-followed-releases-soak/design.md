# Design

## Context

See proposal.md for why. `boom query --path` gives no claim of its own
for the files this change touches: `crates/weir-policy` (`policy.rs`,
`reading.rs`, `fact.rs`, `lib.rs`, its tests and its `Cargo.toml`),
`crates/weir-capture` (`line.rs`, `capture.rs`, `take.rs`, `lib.rs` and
its tests) and `crates/weir-signals` (`write.rs` and its tests). So the
claims that bind them are weir's own. The design rests on these:

- The soak, as the family names it:
  `soak@8dc7f78bd4a9`, `installation@f721298b59c3`,
  `a-soak-names-an-installation-and-a-duration-in-timber-and-weir@c2ed5f85839f`
  (a rule's soak is `{ installation = "production", soak_time = "2d" }`,
  several installations are several soaks under `all`, and no fact's
  name holds an installation's name),
  `a-soak-counts-the-versions-after-it@9e5381c9d3d0` (timber reads the
  start of each soak; weir never judges a report), and
  `a-follow-carries-where-the-publisher-runs-each-version@ebf2411b90c9`
  (the follow carries the start of each soak for each installation that
  the publisher shows its followers).
- The wait: `a-rules-soak-waits-as-a-row-in-millpond@e248caaace2b`
  (weir answers the time the rule holds at, writes no row and reads no
  clock after the take; the capture read again names the rule; weir
  reads only that rule for it, and joins, drops or waits again) and
  `due@53b2cf0e2df0`.
- The policy: `weir-policy-alone-reads-the-facts-the-people-list-and-the-policy@9132c4045635`,
  `a-fact-is-a-name-with-values-of-one-of-three-sorts@93b10da81c9e`,
  `weir-policy-holds-the-facts-and-the-policy-and-a-rules-move-is-formed-at-the-tip-its-write-lands-on@ac5a8cfabc02`,
  `an-event-time-is-the-time-at-the-source@0b96eff638dd` and
  `a-settings-names-are-settled-on-its-draft-documentation@0a38fb85ae53`:
  the soak is a form of a rule's `when`, so its draft documentation is
  below.
- The take and the capture contract: `an-offer-is-taken-only-whole@381bdf28641b`,
  `an-inbox-holds-one-capture-per-key@bb634907f01f`,
  `a-signal-has-at-most-one-standing-move@4dd8e4dbb8e9`,
  `two-hosts-given-the-same-lines-write-the-same-records@ac171ea57693`,
  `every-record-names-its-format-and-major@3f35f0f82cd3` and
  `records-are-recutils-at-rest-and-json-in-flight@6cd01331cb88`.
- The inbox: `every-tools-records-for-a-drive-are-its-livestore-store@97ca19913d11`.
- The code: `no-crate-keeps-state-or-outlives-its-call@8a23b0c8daa1`,
  `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`,
  `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`.
- The tests: `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`,
  `a-rule-over-every-input-is-one-property-test@e907c4f925b9`,
  `logic-is-tested-as-units-and-few-tests-run-the-binary@85a7e3da7f26`,
  `weirs-test-code-names-no-tool-either@eefaa714b65f`.

The design departs from three accepted invariants of weir, each for the
decision `a-rules-soak-waits-as-a-row-in-millpond`, which binds weir.
Each has a new version proposed in Boom with that decision as its
cause:

- `a-rule-reads-facts-and-age-alone-and-its-keeper-sets-its-outcome@2d93d11c56d2`
  says a rule reads facts and its capture's age alone, and that a rule
  chosen by anything but its place in the policy's order breaks it. A
  soak reads the capture's soaks, which are no facts (decision 1), and a
  capture that answers a wait is read by the rule it names alone
  (decision 6).
- `take-reads-the-policy-in-the-captures-write@6e61d7a40a87` says a
  rule's move is a join or a drop. A rule may also wait, and a capture
  that answers a wait moves the signal that waits, not its own.
- `a-capture-its-own-signal-and-a-rules-move-land-in-one-write@2245bba80870`
  says every capture with no own signal and no rule's match is unread. A
  capture that answers a wait has no signal of its own, and no reader
  reads it, so it is not unread.

Where weir stands:

- `Match::holds(facts, age)` answers yes or no. `Stated::age` reads the
  event time with `jiff`'s `Timestamp` parse. `Stated::with_own_fields`
  adds `source`, `title` and `event_at` to the facts.
- `Policy::for_signal` and `Policy::for_capture` give the first rule
  whose match holds, or none. `take` hands its move in `Taken`, always
  of `<key>#1`.
- A capture with no own signal is written unread. `weir-signals` refuses
  a rule's move with no own signal, and an own signal of no nature with
  no rule's move.
- An offer's field that the contract does not name is ignored, and so
  is a field of the capture's record that the format does not name.

## Goals / Non-Goals

**Goals:**

- One form of a soak in a rule, read against the start that the capture
  states and the time the caller gives.
- A match that answers when it holds, so a rule that waits says until
  when, and the take hands that wait in the capture's write.
- One reading of the one rule that a capture names, which moves, waits
  again or drops the signal that waits.

**Non-Goals:**

- Judging a soak from reports: timber reads each start, and the follow
  carries it. weir compares a start with the time given.
- Keeping a wait, timing it, or reading a source again: the host does,
  in its own store.
- A wait on the capture's `older`. The capture's age is read at the
  take, and a source such as a meeting is never read again.
- A rule that compares two soaks, or a soak with a fact's time.

## Decisions

1. **A capture's soaks are a part of the offer beside its facts.** An
   offer's `soaks` is an object: each key an installation's name, each
   value the start of that installation's soak of the version, an
   RFC 3339 date-time with its offset. An installation that runs no
   version at or after this one, or whose soak ended with no report
   since, is left out. weir-policy reads them, as it reads the facts.
   - Not taken: a fact for each installation, as `production_since`. A
     fact's name would hold an installation's name, which the decision
     rules out.
   - Not taken: a fact whose values pair an installation with a time,
     as `"production 2026-12-14T09:00:00Z"`. A fact's value is one text,
     number, flag or date, and a match on it would parse its words.
   - Not taken: an object as a fact's value. It changes the forms of
     value that every reader of the facts at rest reads.
   - An installation's name is any text that is not empty: the
     publisher names its installations, and a target can hold many.

2. **A capture's soaks at rest are one `soak` field for each
   installation.** The field is `<start> <installation as JSON>`: the
   start in RFC 3339 in UTC, one blank, and the name as a JSON string,
   in the order of the names. The record keeps them, so a later reading
   of a signal reads the same soaks. The format stays `weir-capture/1`,
   since a reader ignores a field the format does not name.
   - Not taken: the start as offered, as the event time is kept. A
     start spelled with a blank would make the field ambiguous; the
     instant is what a soak reads.
   - Not taken: the name first, as `fact` writes it. A name can hold a
     blank.

3. **A soak in a rule is `{ installation = "<name>", soak_time =
   "<span>" }`.** It takes `Span::parse`'s span, as the capture's
   `older` does. It holds at its start plus its span, and from that
   time on: at a time equal to that, it holds. A soak whose
   installation the capture's soaks do not name holds at no time.
   - Not taken: strictly after, as the capture's `older` holds. The
     host offers the version again at the time weir answers; a soak
     that did not hold then would wait again for the same time.
   - The read refuses `installation` that is not a text or is empty,
     naming `<at>.installation`, and `soak_time` that is not a span,
     naming `<at>.soak_time`. A table with one of the two keys and not
     the other, or a third key, is no match of a known form, naming
     `<at>`.

4. **A match answers when it holds: now, at a later time, or at no
   time.** A fact's test and the capture's `older` hold now or at no
   time. A soak holds now where its time is at or before the time
   given, at its time where that is later, and at no time where it has
   no start. `all` holds at no time where any part does, and otherwise
   at the latest time of its parts. `any` holds now where a part does,
   and otherwise at the earliest time of its parts, or at no time.
   `not` holds now where its match does not hold now, and at no time
   otherwise. `Match::holds(facts, soaks, now)` gives the answer. The
   capture's `older` reads the `event_at` fact that both readings add,
   so `Stated::age` goes and no caller hands an age and a time out of
   step.
   - Not taken: a soak refused under `not`. `{ not = { installation =
     "staging", soak_time = "0m" } }` asks that staging runs no version
     at or after this one, and reads well at the take.

5. **A reading gives the first rule that holds now or later.**
   `Policy::for_signal` and `Policy::for_capture` give the first rule,
   in the policy's order, whose match holds now or at a later time, as
   an answer: the rule moves, or it waits until its time. A rule after a
   rule that waits is not read.
   - Not taken: the first rule that holds now, past a rule that waits.
     A later rule, such as a drop of every other release, would take
     each release before its soak passed, and the rule in front would
     never hold.

6. **An offer names the wait it answers, and only that rule reads
   it.** An offer's `wait` is an object of `rule`, a rule's name as a
   policy spells it, and `signal`, the signal that waits, `<key>#<n>`.
   `Policy::for_wait` reads the one rule of that name over the
   capture's stated facts, the facts joined from them and its soaks,
   with no read fact, and answers as decision 4 does, or gives none
   where the policy holds no rule of that name. An offer that names a
   wait and holds an own excerpt is refused, naming `excerpt`: the
   signal that waits is its signal.
   - Not taken: weir parses the key, which names the rule, the release
     and the soak's start. A key is the source's, and the wait needs
     the signal too.
   - Not taken: the host tells the take which rule a capture answers. A
     take reads many lines, and the line is what names its capture's
     wait.

7. **The take hands a wait, and the answer to a wait.** `Taken` gains
   `rule_wait`, the rule, the signal and the time, in RFC 3339 in UTC.
   `RuleMove` gains the signal it moves.
   - A capture whose reading waits has its own signal, as a capture
     that a rule matches has: its excerpt's, or a rule's own signal of
     its title. The take hands the wait on `<key>#1` and no move, and
     the capture is not unread.
   - A capture that answers a wait has no own signal and is not unread.
     Its record names the wait it answers, `wait_rule` and
     `wait_signal`, after `unread` and before its `soak` fields. Where the named rule holds now, the take hands its
     move of the waiting signal: a join into its item, named for the
     taken-at time, or its drop. Where it holds later, the take hands a
     new wait on the waiting signal. Where it holds at no time, the take
     hands a drop of the waiting signal by that rule, its reason
     `` the wait ended: `<rule>` no longer holds on `<key>` ``, the key
     the capture's own. Where the policy holds no rule of that name, or
     the take has no policy, the take hands no move and no wait, and
     the signal that waits stays as it stands.
   - Not taken: the capture that answers a wait as its own signal, the
     one its rule moves. The signal that waits would stay unmoved, and
     curation would count the release twice.
   - Not taken: the capture that answers a wait written unread. A
     reader would be charged with a capture that its rule has read.

8. **The inbox's layout keeps no wait.** `weir-signals`' `take`
   refuses a capture handed with a rule's wait, naming `wait`, and one
   that answers a wait, naming `wait_signal`, and writes nothing for it.
   It refuses a rule's move of any signal but `<key>#1`, naming
   `signal`. Each tool's records for a drive are its own store, which
   keeps the wait as a row.
   - Not taken: the capture and its own signal written, the wait left
     out. The signal would stand unmoved while it waits, and curation
     would count it.
   - Not taken: a record of the wait in the inbox's layout. No tool
     keeps a drive's records in the layout, and the decision puts the
     row in the host's store.

9. **The spellings stay in one place.** weir-policy holds the soaks in
   flight and at rest, as it holds the facts, and gives the spelling of
   a rule's name, which `weir-capture` reads `wait.rule` by. A soak's
   start and a capture's event time are read by one parse, weir-policy's
   public `instant`, which `weir-capture` reads `event_at` by. It takes
   an RFC 3339 date-time with its offset alone, through `time`'s
   `Rfc3339`, so a start refuses each text that `event_at` refuses.
   - Not taken: jiff's own parse of a timestamp, which takes the wider
     ISO 8601 grammar, such as a time with no seconds, an offset with no
     colon or a bracketed zone, and reads a leap second as the second
     before it.

10. **Tests.** `src/tests/matching.rs` of weir-policy holds each
    scenario of a soak's answer as a unit, and one property test that
    generates a start, its offset, a span and the time given, and finds
    that a soak holds now exactly where the time given is at or past
    the start plus the span, and holds at that time otherwise. The
    crate takes `proptest` from the workspace among its
    dev-dependencies. The refusals of the soak's form and of the soaks
    in flight are each one table of cases. `weir-capture`'s tests take
    the offer's `soaks` and `wait`, the record's new fields, and each
    answer to a wait through the fakes of the host's inbox and bank.
    The tests' installations, rules and keys are plain examples, and
    name no tool and no source.

## Risks / Trade-offs

- [A soak is read at the take. A version that no installation the rule
  names runs at the take holds at no time, and waits on nothing.] → The
  draft documentation says so. Offering the version again, once the
  publisher runs it, is the source's, in its own change.
- [A rule that waits stops the reading, so a later rule does not take
  the capture while it waits.] → That is the order the keeper wrote:
  the rule in front holds once its soak passes.
- [A rule that the keeper removes or renames while a signal waits on it
  moves nothing.] → The signal that waits stays unmoved, and curation
  sees it once the host lets the wait go.
- [The inbox's layout refuses a capture whose rule waits.] → A host that
  keeps its inbox in the layout and names a soak in a rule sees the
  refusal in its report, with its reason.
- [The signatures of `Match::holds`, `Policy::for_signal`,
  `Policy::for_capture`, `Stated`, `Taken` and `RuleMove` change.] → The
  family's hosts read a policy and take lines through these, and each
  takes the new forms in its own change.

## Migration Plan

None. A policy written before this change reads as it did, and gives
the same rules. A record of `weir-capture/1` with no `soak` field reads
as a capture with no soaks.

## Draft documentation

This is the form as a keeper reads it, for the person to review before
the change builds on it. Once settled, it is the documentation of
`Match::Soak` and of the crate.

### A soak

`{ installation = "<name>", soak_time = "<span>" }` holds once the
installation has run the version, or a later one, for the span, with
no failed apply and no move back.

| key | value | default |
|---|---|---|
| `installation` | the name of one installation of the publisher, as the publisher names it | none: a soak names one |
| `soak_time` | a span: a whole number and `m`, `h` or `d`, as `"30m"`, `"48h"` or `"2d"`; a day is twenty-four hours | none: a soak gives one |

- The publisher's follow states when each soak started, for each
  installation that it shows its followers. A soak holds at that start
  plus its `soak_time`, and from then on.
- A rule is read when its capture is taken. Where the soak has not
  passed then, the rule makes no move yet: it waits until the time it
  holds at, and the version is read again then. The rule alone reads
  it again. Where the soak holds then, the rule moves the signal. Where
  the soak ended, by a failed apply or a move back, the rule drops the
  signal and says so. Where a new soak started, the rule waits again.
- A rule that waits stops the reading: no rule after it reads the
  capture.
- An installation that runs no version at or after this one when the
  capture is taken has no soak, and the rule does not hold.
- Several installations are several soaks under `all`, and the rule
  waits for the last of them. Under `any`, it waits for the first.
- Under `not`, a soak is read when the capture is taken, and never
  waits.

Example: update patches and minors a day after production runs them,
and majors a week after both production installations run them.

```toml
[[rules]]
name = "patches-after-production"
when = { all = [
  { fact = "level", in = ["patch", "minor"] },
  { installation = "production", soak_time = "1d" },
] }
kind = "update"
repository = "acme/web"
priority = "low"

[[rules]]
name = "majors-after-production"
when = { all = [
  { fact = "level", is = "major" },
  { installation = "production-us", soak_time = "7d" },
  { installation = "production-eu", soak_time = "7d" },
] }
kind = "update"
repository = "acme/web"
priority = "normal"
```
