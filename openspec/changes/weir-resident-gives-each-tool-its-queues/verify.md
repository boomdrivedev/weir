# Verify

Read at `c1d15a5c0`, against `bolt/weir-gives-each-tool-its-queues`.

**Outcome: the work falls short of one requirement, so the change is not
archived.** The checks and OpenSpec's own validation pass.

## The checks

`sluice exec bolt/weir-gives-each-tool-its-queues`, run once with no command:
exit 0, `passed: 100 tasks (99 replayed)`, `recorded already under their keys
for c1d15a5`.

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

## The other requirements

By reading the code and its tests, I found no other requirement that the work
does not meet. Each scenario of the four specs has a test of its name, and
the tests ran in the checks above. This was a reading: only the requirement
above was probed.
