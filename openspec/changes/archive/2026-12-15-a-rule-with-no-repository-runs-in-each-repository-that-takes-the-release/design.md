# Design

## Context

See proposal.md for why. `boom query --path` gives no claim of its own
for the files this change touches: `crates/weir-policy` (`policy.rs`,
its tests and `tests/c9.toml`), `crates/weir-capture` (`take.rs` and
its tests) and `crates/weir-signals` (`write.rs` and its tests). So the
claims that bind them are weir's own. The design rests on these:

- What a rule launches, and where:
  `a-releases-work-runs-in-each-repository-that-takes-it@f5578cb5e5dd`
  (a rule whose kind names no repository launches it, for a release, in
  each repository of the release's `offered_to`; one that matches a
  capture with no `offered_to` launches nowhere, and the Inbox shows the
  capture with no move; `repositories = "pinning"` and `to` are no
  fields of a rule, refused naming the field) and
  `a-rule-reads-facts-and-age-alone-and-its-keeper-sets-its-outcome@e1e5b22e3383`
  (a fact can name only where the keeper's outcome reaches; a rule whose
  kind runs in each repository a release is offered to does not break
  it).
- Where the family takes it, each claim binding another repository:
  `a-releases-capture-names-each-repository-that-takes-it@7daf5dab4c01`
  (a release's source states `offered_to`),
  `a-repository-says-which-packages-it-takes-and-the-drives-rules-say-when@1d73eb509de9`
  (a repository's own settings say what it takes, and the drive's rules
  say when), `a-rules-item-sends-a-place-to-each-repository-that-takes-its-releases@648daf2493b7`
  (the host that sends a rule's item sends one place for each
  repository its signals' `offered_to` names, each with only the
  releases offered to it) and
  `a-reports-issue-reaches-each-member-of-its-teams-as-a-card@8cbd84a1d7fe`
  (who reads of the work is a report's teams, never a rule's).
- The policy and the facts:
  `weir-policy-alone-reads-the-facts-the-people-list-and-the-policy@9132c4045635`,
  `weir-policy-holds-the-facts-and-the-policy-and-a-rules-move-is-formed-at-the-tip-its-write-lands-on@ac5a8cfabc02`,
  `a-fact-is-a-name-with-values-of-one-of-three-sorts@93b10da81c9e`,
  `weir-resolves-no-kind-name-and-checks-no-agent-setting@87440f32ff7a`
  and `a-settings-names-are-settled-on-its-draft-documentation@0a38fb85ae53`:
  a rule's `repository` changes what it does, so its draft
  documentation is below.
- The take and the inbox:
  `take-reads-the-policy-in-the-captures-write@83390e999508`,
  `a-capture-its-own-signal-and-a-rules-move-land-in-one-write@52c1b4ad9c93`,
  `an-offer-is-taken-only-whole@381bdf28641b`,
  `a-signal-has-at-most-one-standing-move@4dd8e4dbb8e9`,
  `a-batch-is-written-whole-and-an-unmoved-signal-is-never-deleted@54d50142e95a`
  and `two-hosts-given-the-same-lines-write-the-same-records@ac171ea57693`.
- The code: `no-crate-keeps-state-or-outlives-its-call@8a23b0c8daa1`,
  `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`
  and `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`.
- The tests: `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`,
  `a-rule-over-every-input-is-one-property-test@e907c4f925b9`,
  `logic-is-tested-as-units-and-few-tests-run-the-binary@85a7e3da7f26`
  and `weirs-test-code-names-no-tool-either@eefaa714b65f`.

The design departs from no claim.
`take-reads-the-policy-in-the-captures-write@83390e999508` says that a
signal no rule matches or waits on stays unmoved, and that a rule's move
is a join or a drop. A signal whose rule launches nowhere stays unmoved
too, by the decision above, which binds weir; the invariant names no
move that this breaks, so no new version of it is proposed.

Where weir stands:

- `Outcome::Launch { kind, repository }` holds a repository always.
  `read_outcome` refuses `kind` with no `repository`, naming
  `rules[<n>].repository`, an empty `repository`, and a `repository`
  beside `person` or `drop`.
- A rule's field that the profile does not name is refused naming it,
  so `to` and `repositories` are refused already. A fact's name with a
  `.` is a joined fact only as `attendee.` or `speaker.` with one of
  five names, so `project.managers` is refused already. weir keeps no
  project.
- `take` reads the policy, and `rule_move` makes a join for a launch or
  a person's turn and a drop for a drop. The capture with no own
  excerpt is its own signal where the take hands a move or a wait.
- `weir-signals` refuses an own signal of no nature that comes with no
  rule's move, naming `signal`. Its read of the inbox takes such a
  signal of a capture not unread, with or without a move.

## Goals / Non-Goals

**Goals:**

- A rule with `kind` and no `repository`, read and checked whole.
- One function, in weir-policy, that gives where a rule's launch runs
  for a capture's stated facts, which the take and each host call.
- A take whose rule launches nowhere writes the capture, its own signal
  and no move.

**Non-Goals:**

- Sending a rule's item, one place for each repository: that is the
  host's, which reads each signal's repositories from weir-policy.
- Stating `offered_to`: that is the release's source's.
- Which persons read of the work: no rule of weir's names one.

## Decisions

1. **The outcome's repository is optional.** `Outcome::Launch` keeps
   its two fields, and `repository` becomes `Option<String>`: none is a
   rule that launches, for a release, in each repository the release
   is offered to. `read_outcome` reads `kind` with no `repository` as
   that launch, and still refuses an empty `repository`, naming it, and
   a `repository` beside `person` or `drop`. Not taken: a variant of its
   own for a launch with no repository, which makes each caller that
   reads a launch match two variants for one outcome; a text that
   stands for "each repository", the made-up word that the person
   rejected.

2. **weir-policy alone gives where a launch runs.**
   `Outcome::repositories(&self, stated: &Facts) -> Vec<String>`: a
   launch that names a repository runs there alone, whatever the facts
   state; one that names none runs in each text value of the fact
   `offered_to` that is not empty, once each, in the order stated; a
   person's turn and a drop run in no repository. It reads the
   capture's stated facts, since `offered_to` is stated by the source.
   The take calls it, and so does the host that sends a rule's item, for
   each signal of the item, so no host reads `offered_to` itself
   (`weir-policy-alone-reads-the-facts-the-people-list-and-the-policy`).
   A value that is not a text, such as a number, names no repository
   and is passed over, since weir gives a stated fact no type by its
   name but `source` and `title`. Not taken: each host reading
   `offered_to`, which makes two readers of one fact.

3. **A launch that runs nowhere makes no move.** Where the take would
   hand a rule's move, as a capture lands or as it answers a wait, and
   the rule's launch runs in no repository for the capture's stated
   facts, the take hands no move, and the signal stays unmoved, as the
   decision says the Inbox shows it. The rule is still the one the
   reading gives: no rule after it reads the capture, since a rule is
   chosen by its place in the policy's order
   (`a-rule-reads-facts-and-age-alone-and-its-keeper-sets-its-outcome`).
   A rule's wait is handed as for any rule: the source states
   `offered_to` again when it offers the capture that answers the wait,
   and the launch's repositories are read then, so a repository that
   takes the release by that time gets its work. Where the waiting rule
   holds at no time, its drop is handed as it is now. Not taken: the
   join written and its item sent nowhere, which shows a move that
   launches nothing; the reading passed on to the next rule, which
   chooses a rule by its outcome.

4. **The capture is still its own signal.** A capture with no own
   excerpt that a rule matches as it lands is its own signal, not
   unread, whether or not the rule's move is made: the take makes the
   own signal where the reading gives a rule, not where it hands a move
   or a wait. A capture that a rule matched has exactly one signal and
   is never unread
   (`a-capture-its-own-signal-and-a-rules-move-land-in-one-write`), and
   a reading charged for it breaks
   `take-reads-the-policy-in-the-captures-write`.

5. **The inbox takes a rule's own signal with no move.** `weir-signals`
   no longer refuses an own signal of no nature that comes with no
   rule's move. The take is the one maker of an own signal of no
   nature, and it now makes one with no move. Every other check of a
   rule's own signal stays: `<key>#1`, its capture's title or key,
   asserted by its source, at `title`, with no subjects, argument or
   cut. The inbox's read takes such a signal already. Not taken: a
   field on what the take hands that names the rule that matched, so
   the inbox can check it, which the inbox's layout would keep nowhere.

6. **No `to`, no `repositories`, no project's managers.** Each is
   refused already: `to` and `repositories` as fields the profile does
   not name, and `project.managers` as a fact's name of no sort. The
   change writes each into the policy spec's scenarios and adds each as
   a case of the tests that read them, with no code.

7. **A release that no repository takes states no `offered_to`.** A
   fact holds one value or several, and an offer's fact of no value is
   refused, naming it (the facts spec, "A fact of no value"; `an-offer-is-taken-only-whole`).
   `a-releases-capture-names-each-repository-that-takes-it` says such
   a release is captured "with an empty `offered_to`"; in weir's form
   of a fact, that is the fact left out, which the decision calls a
   capture with no `offered_to`. weir owns the form of a fact, and the
   release's source cites it: its adapter leaves `offered_to` out for
   a release that no repository takes, in its own change. Not taken:
   weir reading `[]` as a fact not stated, which changes the capture
   contract for every source and passes over a source's fact that
   lost its values.

8. **Tests.** The refusals are cases of the read tests that exist, one
   table for each input. That a named repository runs alone whatever
   the facts state holds for every `offered_to`, so it is one property
   test that generates them. The take's scenarios are unit tests
   through the fakes of a host's inbox and bank. No test or doc names a
   tool of the family: repositories, kinds and rules are plain
   examples, such as `acme/web-app`, `update` and `updates`.

## Risks / Trade-offs

- [A rule with no repository matches captures that are no releases,
  such as meetings, which state no `offered_to`] → Each such capture
  stands unmoved in the Inbox, its own signal written. The draft
  documentation says a rule with no repository is for releases, and a
  keeper narrows its `when`, such as by `source`.
- [A caller of `weir-policy` matches `Outcome::Launch`'s repository as
  a text] → The change is breaking, and the proposal says so. Each
  caller takes the new field in its own change.
- [A signal whose rule launches nowhere is never moved by that rule] →
  It stays unmoved, and an unmoved signal is never deleted
  (`a-batch-is-written-whole-and-an-unmoved-signal-is-never-deleted`);
  a person moves it.

## Migration Plan

None. A policy whose launches each name a repository reads as it did,
and gives the same moves.

## Draft documentation

This is the setting as a keeper reads it, for the person to review
before the change builds on it. Once settled, it is the documentation
of `Outcome::Launch`.

### Where a rule's kind launches

`repository` names the repository where a rule's kind launches. A rule
with `kind` and no `repository` launches, for a release, in each
repository that the release is offered to.

| key | value | default |
|---|---|---|
| `repository` | the repository the kind launches in, as a launch names it | none: for a release, the kind launches in each repository the release is offered to |

- A release's capture states `offered_to`: each repository of the drive
  whose own settings take the release and that uses an older version
  of it. A rule with no `repository` launches its kind in each of them,
  once each, in the order the capture states them.
- A rule with a `repository` launches there alone, whatever the
  capture states.
- A capture that states no `offered_to`, such as a release that no
  repository takes, or a capture that is no release, is matched as
  usual, and the rule makes no move of it: it stands in the Inbox with
  no move. A rule that waits for a soak still waits; when it holds, it
  reads `offered_to` again.
- A rule names no person. The teams that read of the drive's work are
  named by the drive's reports. A rule holds no `to` and no
  `repositories`, and a policy that holds one is refused, naming it.

Example: a release with an advisory updates each repository that takes
it at once, and patches and minors gather each Monday morning.

```toml
[[rules]]
name     = "security-updates"
when     = { fact = "advisories", exists = true }
kind     = "update"
priority = "high"

[[rules]]
name     = "routine-updates"
when     = { fact = "level", in = ["patch", "minor"] }
kind     = "update"
priority = "low"
window   = "0 9 * * 1"
```
