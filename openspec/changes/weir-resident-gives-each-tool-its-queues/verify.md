# Verify

The work was read at `ad62d9783` against `bolt/weir-gives-each-tool-its-queues`
at `b3a12ed`.

**Outcome: a thing's queue can stop, so the change is not archived.** The
checks and OpenSpec's own validation pass.

## The checks

`sluice exec bolt/weir-gives-each-tool-its-queues`, run once with no command:
exit 0, `passed: 100 tasks (99 replayed)`, `recorded already under their keys
for ad62d97`. It left out the three `weir:dist-*` tasks, which run only in the
pool `forge`.

## OpenSpec

- `openspec instructions apply --change weir-resident-gives-each-tool-its-queues --json`:
  `all_done`, 33 of 33 tasks complete.
- `openspec validate weir-resident-gives-each-tool-its-queues --strict`:
  `Change 'weir-resident-gives-each-tool-its-queues' is valid`.
- `openspec archive` was not run.

## What falls short

Overtaken news that comes back while later news waits does not wake its queue.
The queue then sleeps, with every message that it holds, until a message that
is not news comes. All later news is swallowed. Three requirements of
`resident-queues` are not met:

- "A decision that another writer overtook is made again": the message is not
  handed to the function again.
- "News wakes a queue and carries no fact": later news wakes nothing.
- "Another writer's event wakes its thing's queue": the other host's event
  waits in the same queue and is not handed over.

**Cause.** `Engine::enqueue_in` (`crates/weir-resident/src/queues/engine.rs`)
returns at `if is_news && inbox.news` before `inbox.moved.notify_one()`.
`Engine::confirms` (`confirm.rs`) has just taken the overtaken turn off the list
of those that wait, and calls `State::moved` only where a turn stands. So where
later news was put back and set `inbox.news`, nothing tells the queue's task that
the turn it sleeps for is gone.

**Seen.** A probe in a scratch clone, not committed, ran once in each form:

1. The object holds the push. The store holds an event of `a` from before the
   queues opened, as after a restart.
2. The queues open. The start's news of `a` gives a read, which waits, as it
   rests on that event.
3. Another host's event comes first, and the tables pass over ours.
4. In the second form alone, news of `a` comes.
5. The object takes the push.

| | With no later news | With later news |
|---|---|---|
| The function gets the news again | yes | no, in 5 seconds |
| The read runs | yes | no |
| One more piece of news | is decided | no decision, in 5 more seconds |
| `stored theirs-1` | is handed over | only once a request came |
| `Queues::waiting()` | empty | empty, so nothing shows the stop |

A request of `a` then woke the queue, and the function got `stored theirs-1`,
`news` and `count`.

**Why the tests pass.** `later_messages_while_the_overtaken_ones_wait` sends
later news, but the messages that fell there are requests, whose return always
wakes the queue. No test has overtaken news with later news behind it.

**What would meet it.** Each turn that leaves the list of those that wait wakes
its thing's queue, also where its message is news that later news stands for. A
test holds the second form above.

## The other requirements

By reading the code and its tests, I found no other requirement that the work
does not meet. The order that the last report found wrong is now held:
`a_later_request_as_another_writers_event_arrives` compares the whole order of
60 things, `stored` included, and is among the checks that passed. Each scenario
of the four specs has a test. This was a reading: only the case above was probed.
