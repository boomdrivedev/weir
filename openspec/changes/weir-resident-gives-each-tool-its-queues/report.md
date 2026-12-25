# Report: what can stop a queue

Each way off the list of the turns that wait for the order now goes through
`State::takes_off` (`queues/engine.rs:122`), which wakes the thing's queue. The
test of many orders finds no fault in 6,000 seeds.

Paths are under `crates/weir-resident/src`, and lines are those of the commit
that holds this report.

## Finds

| | Fault at `ad62d9783` | Found by | Mend | Test |
|---|---|---|---|---|
| 1 | Overtaken news that later news stands for left the list and woke nobody, so the queue slept with messages in it | the verify; seeds 142, 173 | `State::takes_off` | `overtaken_news_with_later_news_behind_it` |
| 2 | A turn that waited for the tables and the leader to hold the same events did not end at a stop | reading the waits | `Engine::follows`, `Unread::Stops` | `a_stop_while_a_commit_is_unconfirmed` |
| 3 | After a restart, the look for unfinished acts did not wait for an act's end that had no place yet. Where that end fell, the act was never handed back | seeds 96, 187 | `Engine::hands_over`, and the look waits for what it rests on | `an_end_that_falls_after_a_restart` |
| 4 | A state read while LiveStore took the waiting events back and applied them again lacked events that never fell | seeds 2141, 2981 | `Engine::untorn` | `a_state_read_as_events_are_taken_back`, `a_state_that_stands_on_commit_read_as_events_are_taken_back` |
| 5 | The opening of the queues waited for the tables with no end at a stop | reading the waits | `Engine::follows` | none: the test tools cannot hold the tables behind the leader |

The tests of finds 1 to 4 fail on the queues of `ad62d9783` and pass now.

## The test of many orders

`tests/queues/orders/`, `any_order_of_events_pushes_and_restarts`, on the paused
clock.

| Queues | Seeds | Result |
|---|---|---|
| `ad62d9783` | 0..200, the gate's | 4 fail: finds 1 and 3 |
| `ad62d9783` without its own mend | 0..200 | 91 fail: a later message decided before an overtaken one, the fault of `29683fa78`'s report |
| now | 0..200 | pass, in about 5 seconds |
| now | 0..6000, by hand | pass, in 141 seconds |

The gate's 200 seeds do not find find 4, which depends on how two threads meet.
Its own two tests force it. For the same reason a seed gives the same plan each
time, but not always the same meeting of threads.

Other seeds: `WEIR_RESIDENT_SEEDS=<first>..<end>`.

While the test was written, some seeds failed on the model and not on the queues.
News has no name, so the model took later news for earlier news that had fallen.
The model now follows each piece of news through its runs.

## Each wait and what wakes it

"Stop" is the token of the queues' tasks. "Shut" is the store's `ending` token.

| Wait | Woken by |
|---|---|
| A queue's sleep, `queues/engine.rs:542` | a message, `engine.rs:481`; a turn off the list, `engine.rs:129`; stop |
| `Engine::follows`, `engine.rs:391` | the store's `follows`, below; stop |
| `OpenStore::follows`, `settled.rs:136` | its own clock, each `FOLLOWS_EVERY`; shut |
| `OpenStore::settles`, `settled.rs:112`, `:120` | a change of the leader's sync state; shut. Its callers, `confirm.rs:87` and `act.rs:155`, add stop |
| `Engine::sleeps`, `engine.rs:381`, with its callers in `engine.rs`, `confirm.rs`, `act.rs` and `follow.rs` | the clock; stop |
| Reads on the blocking pool, `engine.rs:343`, `:747`, `:828`, `confirm.rs:152`, `follow.rs:187`, `:213` | the read's end or its panic. The tool's own `Records` and `Decide` run there, and nothing cuts them short |
| A commit, `engine.rs:711`, `:717` | the commit's end, or `HELD_WITHIN`, 30 seconds (`store.rs:190`) |
| The follower's next change, `follow.rs:87` | a change of the leader's sync state, or the leader's end; stop; shut |
| The follower's look, `follow.rs:72` | the look's own waits, above; stop; shut |
| A limit's room, `act.rs:238`, `limit.rs:74` | `Permit`'s drop, `limit.rs:92`; stop |
| An earlier run of an act, `act.rs:130` | the end of that run's tasks; stop |
| An act or its check, `act.rs:268` | its return or panic; its timeout, `act.rs:318`; stop |
| An act after its halt, `act.rs:273`, `:284` | its return; `RETURNS_WITHIN` |
| An act with a timeout past the clock's end, `act.rs:319` | nothing, by intent. The select at `act.rs:268` holds the act's return and the stop beside it |
| A caller's answer, `mod.rs:368` | the answer, `engine.rs:221`; the drop of the message, which gives `Stopped` |
| `Feed::next`, `mod.rs:436` | an event that stands, `engine.rs:1072`; the follower's end, `follow.rs:241` |
| The kit's `idle`, `mod.rs:403`, `engine.rs:1111` | the drop of the last `Token`, `engine.rs:1120` |
| The kit's kill, `mod.rs:418`, `probe.rs:80` | `Probe::kill` |
| A task at the point of a kill, `probe.rs:74` | nothing, by intent. `Probe::until_killed` drops the task |

`Engine::asks_applied` reads the tables without `untorn`. It runs only once the
events that it asks about have their place, and LiveStore takes none of those
back.
