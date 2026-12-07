# Verify

The change `weirs-calls-to-the-cloud-retry-under-one-policy`, on
`change/weirs-calls-to-the-cloud-retry-under-one-policy` at `f50a382`,
cut from `bolt/weirs-attach-and-resident-code-reads-plainly`.

Verdict: the whole checks pass, every task is done, the change validates
strictly, and every requirement and scenario of its three specs is met by
the work. The change is ready to archive.

## The whole checks

Each ran once, through the shell, on the branch as it stood.

| check | command | outcome |
|---|---|---|
| `check-static` | `devenv shell -- moon run :#check-static` | passed: 55 tasks, 3 replayed from the cache, exit 0 |
| `check-fast` | `devenv shell -- check-fast` | passed: 77 tasks, 5 replayed from the cache, exit 0 |

The tasks replayed are `schema-effect`'s, which the change does not
touch. Every task of `attach`, `bounded` and `resident`, and every task of
`root`, ran afresh. Among `check-fast`: `root:specs` 46 passed and 0
failed; `root:changes` found one open change, valid under
`openspec validate --strict` and archiving to specs that validate;
`root:changes-cases` held every case. The crates' tests:

| project | passed | failed | ignored |
|---|---|---|---|
| attach | 97 | 0 | 5 |
| bounded | 26 | 0 | 0 |
| resident | 115 | 0 | 3 |

The ignored tests are each crate's `tests/cloud.rs`, which run by hand
against the cloud's local stage, as the design says. No gate runs them,
and this verify did not.

## OpenSpec

- `openspec instructions apply --change weirs-calls-to-the-cloud-retry-under-one-policy --json`:
  state `all_done`, the 13 tasks of groups 1 to 4 each done.
- `openspec validate weirs-calls-to-the-cloud-retry-under-one-policy --strict`:
  the change is valid.

## The specs against the work

Each scenario is held by the test of its name, each of which passed in
`check-fast`.

### host-calls

| requirement | scenario | test |
|---|---|---|
| Each try runs to the family's limit and its caller's halt | A Worker that never answers | `attach` `tests::limit::a_worker_that_never_answers` |
| | A halted call | `tests::limit::a_halted_call` |
| | A halt during a try | `tests::limit::a_halt_during_a_try` |
| | A halt during a wait | `tests::limit::a_halt_during_a_wait` |
| | No Worker at the origin | `tests::limit::no_worker_at_the_origin` |
| The sync token and forge token calls try again under one policy | A busy Worker | `tests::retry::a_busy_worker` |
| | A Worker busy to the end | `tests::retry::a_worker_busy_to_the_end` |
| | The policy's waits | `tests::policy::the_policys_waits`, 1024 draws |
| Each try carries a statement of its own | Two tries, two statements | `tests::retry::two_tries_two_statements` |
| A call waits as long as the cloud's Retry-After names | A wait the cloud names | `tests::retry::a_wait_the_cloud_names` |
| | A wait past the bound | `tests::retry::a_wait_past_the_bound` |
| An answer that refuses the call is never tried again | A refusal tried once | `tests::retry::a_refusal_tried_once` |
| | A server's error tried once | `tests::retry::a_servers_error_tried_once` |
| The attach makes one try | An attach answered 503 | `tests::retry::an_attach_answered_503` |
| Each call runs on its caller's runtime | A call on a runtime of one thread | `tests::calls::a_call_on_a_runtime_of_one_thread` |
| | The crate starts no runtime | `tests::sources::the_crate_starts_no_runtime` |
| An answer is read to 64 KiB | An answer past 64 KiB | `tests::refusals::an_answer_past_64_kib` |

The forms of `Retry-After` are one table, `tests::policy::the_forms_of_retry_after`,
and `Busy` is tried again by a caller, `tests::refusals::a_call_tried_again`.

The code holds what the requirements say beyond their scenarios:

- `src/calls.rs`: the client follows no redirect, takes no proxy, keeps
  no idle connection, and takes rustls on ring with webpki's roots as a
  whole config. Each try's request times out at its limit, and an answer
  is read chunk by chunk to 64 KiB. Each try reads the halt and signs a
  statement of its own at the caller's time with the time the call has
  run added. `when` lets through `Unreached`, `Stopped` and a `Busy` with
  no wait past the bound, `adjust` takes the larger of the draw and
  `Retry-After`, and the call runs against `Halt::wait`. The attach runs
  with no policy, one try.
- `src/policy.rs`: `backon`'s `ExponentialBuilder` with jitter, from one
  second to thirty, four waits and thirty seconds in all.
- `src/error.rs`: `Busy` with its status and a wait past the bound,
  `CallError::Failed` with `tries`, `; the call made <n> tries` where a
  call made more than one, and `is_tried_again` true for `Busy`.

One detail differs in mechanism from task 3.4, not in behaviour: the
tries are counted by a counter the try closure raises as it sends, not by
`backon`'s `notify`. `notify` runs only before a wait, so it would not
count the last try; the counter counts each try sent, as the words
`; the call made <n> tries` need.

### remote-limit

| requirement | scenario | test |
|---|---|---|
| A halt can be awaited | A wait on a halt set later | `bounded` `halt::a_wait_on_a_halt_set_later` |
| | A wait on a halt already set | `halt::a_wait_on_a_halt_already_set` |

`Halt` holds its flag beside tokio's `Notify` in one `Arc`. `wait`
enables its waiter before it reads the flag, and `halt` wakes every
waiter. `weir-bounded` takes tokio with `sync` alone.

### store-sync

| requirement | scenario | test |
|---|---|---|
| A store's ask for its token ends at the store's shut | A store shut during its token's ask | `resident` `tests::sync::a_store_shut_during_its_tokens_ask` |

`Tokens::token` gives a boxed `Send` future, and `headers` awaits it in
the header provider's future with the store's halt and no
`spawn_blocking`.

## Rules read

No line the change adds names a tool that
`weirs-code-names-no-tool-of-the-family-and-no-source` rules out. The
current spec holds no requirement that the change's work breaks: the one
requirement it modifies, "Each try runs to the family's limit and its
caller's halt", is replaced whole by the change's delta.
