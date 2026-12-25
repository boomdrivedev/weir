# Verify

The work was read at `c1d15a5c0`, and `8b3f5bcb3` adds one test and its
paragraph of the design. Both are against `bolt/weir-gives-each-tool-its-queues`.

**Outcome: the work falls short of one requirement, so the change is not
archived.** The checks and OpenSpec's own validation pass.

## The checks

At `c1d15a5c0`, `sluice exec bolt/weir-gives-each-tool-its-queues`, run once with no command:
exit 0, `passed: 100 tasks (99 replayed)`, `recorded already under their keys
for c1d15a5`. The gate runs once more on the commit of this report, and its
outcome is in the stage's words, since a line here would move the head.

## OpenSpec

- `openspec instructions apply --change weir-resident-gives-each-tool-its-queues --json`:
  `all_done`, 32 of 32 tasks complete.
- `openspec validate weir-resident-gives-each-tool-its-queues --strict`:
  `Change 'weir-resident-gives-each-tool-its-queues' is valid`.
- `openspec archive` was not run.

## What falls short

`resident-queues`, "A decision that another writer overtook is made again":

> It SHALL hand its message to the function again, before every later message,
> on the state that the order left.

A later message can be decided before the overtaken ones. Design decision 3
says the same as the spec: weir "puts the message back at its place before all
later ones".

**Cause.** `Engine::confirms` (`crates/weir-resident/src/queues/confirm.rs`)
puts an overtaken message back only after it has waited for the order, waited
for the tables to follow and asked `Records::applied` on the blocking pool. It
does so for one turn at a time. Nothing holds the thing's queue meanwhile, so
`Engine::queue` (`engine.rs`) takes any message that is there. The place that
`At` keeps sorts only the messages that are in the queue already. The other
writer's own event, which `follow.rs` queues as `Message::Stored` at that same
moment, is such a later message each time.

**Seen.** A probe in a scratch clone, not committed, ran 20 rounds. In each,
the object held the push, `a: count` and `a: claim` were decided, another
host's event was ordered first, and a third request, `a: withdraw`, came once
that event was in the tables. What the function got after the fall:

| Rounds | Order |
|---|---|
| 15 | stored theirs-1, withdraw, count, claim |
| 4 | count, claim, stored theirs-1, withdraw |
| 1 | count, claim, withdraw, stored theirs-1 |

In 15 of 20 the third request went ahead of the two that came before it.

**Why the tests pass.** `another_writers_event_comes_first` in
`crates/weir-resident/src/tests/queues/overtaken.rs` drops each `stored`
message before it compares the order, and makes no later request.

**What would meet it.** Once the order has passed over a turn of a thing, no
later message of that thing is decided until each overtaken one is back in its
place. A test makes a later request as the other writer's event arrives, and
compares the whole order, `stored` included.

## A turn that meets an unconfirmed commit

A turn of a thing whose events stand on sync looks again until the tables and
the store's leader hold the same events (`Engine::looks`, `engine.rs`). No test
forced this. `a_refusal_that_rests_on_an_unconfirmed_commit` in
`crates/weir-resident/src/tests/queues/rests.rs` now does, with the helpers
that the tests had, `hold_database` among them, and nothing new in the kit. It
holds the leader's database while a claim is committed, so the tables hold the
claim and the leader does not, and then asks for a second claim.

- With the second look taken out once, that test alone failed, with
  `the claim is missed`: the refusal came before the claim stood. The other
  five tests of `rests` passed.
- With it put back, all six pass, and `engine.rs` is as it was.

The test holds the commit under way, and does not wait the 30 seconds after
which it answers `Unheld`. The tables and the leader differ in the same way in
both. Design decision 3 names the case.

## The other requirements

By reading the code and its tests, I found no other requirement that the work
does not meet. Each scenario of the four specs has a test of its name, and
the tests ran in the checks above. This was a reading: only the requirement
above was probed.
