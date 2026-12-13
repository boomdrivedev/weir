# Verify: weir-branch-reads-its-copy-and-fetches-only-for-a-write

The work on `change/weir-branch-reads-its-copy-and-fetches-only-for-a-write`,
at `7189341f`, against `bolt/weir-branch-reads-its-copy`. It holds, and
the change is ready to archive.

## The checks

`devenv shell -- sluice exec bolt/weir-branch-reads-its-copy`, run one
time: 12 tasks passed, and their results are recorded under their keys
for `7189341`.

| task | outcome |
|---|---|
| `branch:format`, `branch:lint`, `branch:typecheck` | passed |
| `pack:format`, `pack:lint`, `pack:typecheck` | passed |
| `weir:format`, `weir:lint`, `weir:typecheck` | passed |
| `root:format`, `root:lint-toml`, `root:lint-yaml` | passed |

These are the gate's `check-static` tasks for the projects the change
touches. The stage ran no other suite or layer, so it did not run the
crate's tests. The tests named below were checked by reading them
against their scenarios. The apply stage ticked each task on the
`branch:test-files` run that the task names.

## OpenSpec

- `openspec instructions apply --change weir-branch-reads-its-copy-and-fetches-only-for-a-write --json`:
  `state: all_done`, 10 of 10 tasks done.
- `openspec validate weir-branch-reads-its-copy-and-fetches-only-for-a-write --strict`:
  `Change 'weir-branch-reads-its-copy-and-fetches-only-for-a-write' is valid`.

## The specs against the work

### shared-branch-copy

| requirement | where it holds | scenario's test |
|---|---|---|
| One fetch brings the named branches and every branch under the named prefixes | `keeper::fetch`: one `Git::reach` try of `git fetch --quiet --prune --no-tags --no-write-fetch-head` with a pattern refspec `+refs/heads/<x>*:refs/weir/<x>*` for each name and prefix, after `make_cache` | `copy::several_branches_and_a_prefix_in_one_call` |
| A branch the remote lacks fails no fetch | the fetch uses pattern refspecs, and a pattern that matches nothing fails no fetch | `copy::a_named_branch_the_remote_lacks` |
| A fetch leaves no branch in the copy that the remote no longer holds | `--prune` on refs that a pattern matches | `copy::a_branch_deleted_on_the_remote`, `copy::a_branch_the_fetch_does_not_cover` |
| A fetch of nothing makes no call | returns before `make_cache` and git | `copy::a_fetch_of_nothing` |
| The copy lists its branches under a prefix with no call | `Remote::branches`: `for-each-ref` on the copy, and none where the copy has no `HEAD` | `copy::the_branches_under_a_prefix`, `copy::a_copy_that_no_fetch_has_made` |
| A fetch and a listing refuse what git cannot be handed | `check_name`, `check_prefix` and `check_url` run before git: at `Step::Fetch` for a fetch, `Step::Read` for a listing | `tests::fetch::names_and_prefixes_git_cannot_be_handed` (six cases, each worded, no `s3cret`, no copy made) |

### shared-branch-write

| requirement | where it holds | scenario's test |
|---|---|---|
| A write makes no call before its push | `write` makes the copy's folder, takes the lock, runs `make_cache` under the lock and `read_tip`, none of which reach the remote | `calls::a_write_on_a_copy_at_the_remotes_tip`, `calls::a_write_on_a_copy_behind_its_remote` (calls `receive-pack, upload-pack, receive-pack`), `calls::a_first_write_on_a_copy_that_no_fetch_has_made` |
| A landed write leaves the copy at its commit | `move_to` runs `update-ref refs/weir/<name>` after a push that lands | `calls::two_writes_in_turn_from_one_copy` |
| A stopped fetch fails the write and frees its lock | `fetch_branch` after `Moved::Refused` maps a failure to `WriteError::Failed` at `Step::Fetch`, and the lock is dropped | `write::tests::a_write_whose_fetch_is_never_answered` (over `Silent::taking_pushes`) |
| A fetch or a write ends its tries at its caller's halt | `Remote::with_halt`, and `Remote::branch` carries the halt to the push and the fetch | `keeper::tests::a_halt_ends_a_fetch_its_remote_never_answers`, `keeper::tests::a_fetch_begun_with_its_halt_set_reaches_no_remote` |
| A halted fetch fails the write and frees its lock | as for a stopped fetch | `write::tests::a_write_halted_while_it_fetches_frees_its_lock` (under five seconds) |
| A branch is read at one tip (modified) | `read_tip` runs `rev-parse` on `refs/weir/<name>`. A copy with no `HEAD` reads as no tip and is not made | `read::a_tip_read_stays_readable`, `read::a_branch_that_does_not_exist`, `keeper::tests::a_read_makes_no_call`, `read::a_copy_behind_its_remote`, `read::a_copy_that_no_fetch_has_made` |
| A moved branch has the write formed again on the new tip (modified) | a refused push runs one fetch, then `read_tip`, then forms the write again | `land::two_writes_from_one_tip_both_land_one_after_the_other`, `land::two_machines_take_one_release_at_once`, `land::two_moves_of_one_signal_in_one_second` |
| A push refused while the branch stands still is a failure, not a replay (modified) | the fetched tip equals the lease, so the write fails at `Step::Move` with the push's words | `land::a_remote_that_refuses_every_push` |
| Each call to the remote is one try to its limit (modified) | the fetch and the push alone go through `Git::reach`, and the crate holds no `ls-remote` | `keeper::tests::a_remote_that_never_answers_a_fetch` |
| A stopped call's failure names its call, its remote and its limit (modified) | `Git::reach`'s words, which name `git fetch` or `git push`, unchanged | `git::tests::a_stopped_calls_failure_follows_gits_last_line` (a stopped `git fetch`) |
| A halted call's failure names its call and its remote (modified) | as above | `git::tests::a_halted_calls_failure_follows_gits_last_line` (a halted `git push`) |

The three removed requirements (a stopped read, a halted read, and a
read's tries at a halt) have nothing left to hold them: a read runs no
try. `a_read_begun_with_its_halt_set_reaches_no_remote` and
`a_write_halted_while_it_reads_lets_its_lock_go` have been replaced.

### shared-branch-cases

| requirement | where it holds | scenario's test |
|---|---|---|
| A runner fetches the copy before a case's first write | `tests/git/pack.rs` `run_case`: seeds the start, runs `Remote::fetch(&["inbox"], &[])`, lands each `after_fetch` write, then writes | `pack::the_copy_holds_the_start` |
| Only a case with a remote lands writes after the fetch | both readers refuse `after_fetch` where `remote` is false, naming the case and the field | `tests::pack::writes_after_the_fetch_with_no_remote` |
| The pack holds a write on a copy behind its remote | `pack/branch/a-copy-behind-the-remote/case.toml` cites 44 and 79, and `NAMED` holds it | `pack::a_write_on_a_copy_behind_its_remote` (tried twice, two commits, both writes at the tip) |
| A case says the writes, their order and what must come of them (modified) | `after_fetch` is a field of the case format in both readers, with `deny_unknown_fields` | `tests::pack::a_case_read` |

## Beyond the specs

- No other crate reads a branch on a remote. `weir conform` and the
  `pack-host` example build `Branch::local`, as the proposal says.
- No reader but weir-branch's own reads `pack/branch/`.
- The design's own decision,
  `weir-branch-reads-its-copy-and-a-write-fetches-only-after-a-refused-push`,
  is proposed in Boom at `8131d8964f96` (entry 4633). No version is
  accepted yet. Accepting it is the person's act, and it does not hold
  up the archive.
