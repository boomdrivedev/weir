# Verify

The work was read at `a2ad1faee` against
`bolt/weir-checks-each-event-before-a-store-takes-it` at `a4e18ab84`.

**Outcome: the checks pass and the work meets the ten specs, so the change can
be archived.**

## Written in this stage

The planner gave this stage one last piece of code, which `a2ad1faee` holds: a
pending delivery names its writer, the docs say what a confirmation takes, a
test holds the order in which a rebase puts another writer's record before the
confirmed one, and `brought` says whose client its events have. So the reader of
that commit is also its writer, and nobody else has read it.

## The checks

The layers `check-static`, `check-fast` and `check-openspec`, over the tasks
that the change affects since `a4e18ab84`, were run on the Mac Studio by
`mac-run`, on `a2ad1faee` itself: exit 0, 118 tasks completed, 69 of them from
moon's cache. Their output counts 2738 tests passed and none failed.

- The run was moon's own, by its tags, under `sluice exec main`. It was not
  `sluice exec <bolt>` with no command, so sluice recorded no verdict of it for
  the merge queue. A first run of that form, on `8654010d1`, was stopped when
  the last piece of code came, and gave no result.
- The three `weir:dist-*` tasks run only in the pool `forge`, and were not run.
- 16 tests are marked as ignored. Those of `weir-attach` and `weir-resident`
  need the cloud in its local stage.

## OpenSpec

- `openspec instructions apply --change only-a-checked-event-reaches-a-store --json`:
  `all_done`, 39 of 39 tasks complete.
- `openspec validate only-a-checked-event-reaches-a-store --strict`:
  `Change 'only-a-checked-event-reaches-a-store' is valid`.

## The requirements

I read the code and its tests against each requirement. This was a reading, with
no probe of my own. The specs have 108 scenarios. 104 have a test of their name.
The other four are held so:

| Scenario | Held by |
|---|---|
| A program outside weir | the program in the doc of `check` that builds, and the four beside it marked `compile_fail` |
| A path behind a mark | the table `words_that_hold_a_path` |
| A slash behind a mark | the table `words_that_hold_no_path` |
| An event too large of a version not spoken | a row of the table `the_events_refused` |

- **No way past the check.** Each write of `weir-resident` takes a
  `CheckedEvents`, which the check alone makes for one store. `store()` and
  `leader()` are private to the crate. The kit's `brought` alone writes unchecked.
- **All or none.** A turn checks the events for both stores, and then takes the
  acts' ids, before the first write.
- **A repeat.** It is answered from the tables, and only once the leader holds
  the events. `any_order_of_repeats_and_kills` holds it over any order.
- **One position for each writer.** `pending`, `confirm`, `deliver` and `prune`
  all ask the one `Log::confirmed`.

## Seen, and not a fault against the specs

- A log of two writers that was confirmed by the newest delivery alone, as the
  rule before this change had it, gives the other writer's deliveries as pending
  again. They are handed over a second time, and none is lost.
- Where a rebase puts a second writer's record of a confirmed key first, an
  earlier delivery that was confirmed through that key alone comes back. A
  caller that confirms each delivery it handed over meets neither.
