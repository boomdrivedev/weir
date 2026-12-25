# Verify

The work was read at `862c4a95b` against `bolt/weir-gives-each-tool-its-queues`
at `b3a12ed`.

**Outcome: the checks pass and the work meets the four specs, so the change can
be archived.**

## The checks

`sluice exec bolt/weir-gives-each-tool-its-queues`, run once with no command:
exit 0, `passed: 100 tasks (99 replayed)`, `recorded already under their keys
for 862c4a9`. So nearly all of it is earlier passing runs of the same inputs,
replayed. It left out the three `weir:dist-*` tasks, which run only in the pool
`forge`.

## OpenSpec

- `openspec instructions apply --change weir-resident-gives-each-tool-its-queues --json`:
  `all_done`, 38 of 38 tasks complete.
- `openspec validate weir-resident-gives-each-tool-its-queues --strict`:
  `Change 'weir-resident-gives-each-tool-its-queues' is valid`.

## The requirements

I read the queues' code, the kit, the restart cases and their tests against each
requirement. This was a reading: I ran no probe of my own. Each scenario of the
four specs has a test that bears its name.

- **A queue that could sleep for ever.** Each way off the list of the turns that
  wait goes through `State::takes_off`, which wakes the thing's queue.
  `overtaken_news_with_later_news_behind_it` holds the case.
- **The other finds of `report.md`.** The stop of a turn that waits for the
  leader, the end that falls after a restart, and the state read as events are
  taken back each have their mend in the code and a test.
- **Any order.** `any_order_of_events_pushes_and_restarts` compares 200 seeds with
  a plain model in the gate. The 6,000 seeds that `report.md` names were not run
  again.

## Seen, and not a fault against the specs

A request that begins an act which is under way or unfinished is refused at once
(`Engine::reserve`, `queues/engine.rs`), also where the event that began the act
still waits for the order and can fall. The caller then hears `Failed`, and can
ask again. The spec has such a decision refused, and its wait for the order is
written for a decision that itself has no event. No scenario joins the two.
