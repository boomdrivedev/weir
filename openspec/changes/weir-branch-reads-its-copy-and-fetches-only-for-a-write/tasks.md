# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. The crate is `crates/weir-branch`, the moon
project `branch`. Its `test-files` task runs `cargo test -p weir-branch`
with what follows `--`: `--lib <filter>` runs the crate's unit tests,
those in `src/`, and `--test git <filter>` runs the tests under
`tests/git/`, each module declared in `tests/git/main.rs`. Each test is
named for its scenario in snake case. Each doc comment says its point or
names the claims it rests on, by the names design.md gives
(`a-code-comment-says-its-point-or-names-a-claim`). No code, doc, test
or case names a tool of the family
(`weirs-test-code-names-no-tool-either`). Where a task's words differ
from design.md, design.md holds.

## 1. The fetch into the copy

- [x] 1.1 `Step` holds `Fetch`, shown as `fetch`. `keeper.rs` holds
  `Remote`, with `new`, `with_halt` and `branch`, and `Remote::fetch`,
  which runs the keeper's one fetch: one try of `git fetch --quiet
  --prune --no-tags --no-write-fetch-head` through `Git::reach`, with a
  pattern refspec `+refs/heads/<x>*:refs/weir/<x>*` for each name and
  each prefix, after it makes the copy with `git init --bare` where the
  copy is missing. A fetch of no name and no prefix runs no git and
  makes no copy. A failed, stopped or halted fetch fails at
  `Step::Fetch` (design decisions 2 and 3). `lib.rs` exports `Remote`.
  `Remote`, `Remote::fetch` and `Step::Fetch` have docs that say what
  the copy holds after a fetch. `tests/git/common.rs` holds the counted
  remote of design decision 6, which gives the calls it took, each
  `upload-pack` or `receive-pack`. A new module `tests/git/copy.rs`
  holds "Several branches and a prefix in one call", "A named branch
  the remote lacks", "A branch the fetch does not cover" and "A fetch
  of nothing", each reading the copy's refs with `common::refs`. True
  when `devenv shell -- moon run branch:test-files -- --test git copy::`
  passes.
- [x] 1.2 A fetch refuses, before git runs and at `Step::Fetch`, a name
  that `check_name` refuses, a prefix that is not such a name followed
  by one `/`, and an address that `check_url` refuses, each refusal
  naming what it refuses and never a password. A new module
  `src/tests/fetch.rs`, declared in `src/tests/mod.rs`, holds one table
  test, `names_and_prefixes_git_cannot_be_handed`, with one case for
  each refusal of the scenario "Names and prefixes git cannot be
  handed", each answer compared with its expected words as text, and
  each case's copy folder found not made
  (`wrong-input-is-one-table-of-cases-for-each-input`). True when
  `devenv shell -- moon run branch:test-files -- --lib tests::fetch::`
  passes.
- [x] 1.3 `src/silent.rs` gives the silent remote as a `Remote` too, at
  its 300 ms limit and given a halt. `keeper.rs`'s tests hold "A remote
  that never answers a fetch", which now fetches the branch through
  `Remote::fetch` and fails at `Step::Fetch`, "A halt ends a fetch its
  remote never answers", which now fetches, and "A fetch begun with its
  halt set reaches no remote", in place of
  `a_read_begun_with_its_halt_set_reaches_no_remote`. True when
  `devenv shell -- moon run branch:test-files -- --lib keeper::tests::`
  passes.

## 2. The read of the copy and its listing

- [x] 2.1 `read` of a branch on a remote runs `rev-parse` on the copy's
  `refs/weir/<name>` and calls no remote; a copy whose folder holds no
  `HEAD` file reads as no tip and is not made. The listing
  `git ls-remote` is gone from the crate (design decision 1). `read`'s
  doc and `keeper.rs`'s module doc say that a read gives the tip that
  the last fetch brought, and a copy that no fetch made reads as no
  tip. `keeper.rs`'s tests hold "A read makes no call": the silent
  remote's copy holds a commit at `refs/weir/inbox`, the read gives it,
  and the remote was never called. In `tests/git/read.rs`,
  `a_tip_read_stays_readable` fetches the remote's branch through
  `Remote::fetch` before each read of it; `a_branch_that_does_not_exist`
  finds no copy made; "A copy behind its remote" and "A copy that no
  fetch has made" take the place of
  `a_remote_read_fetches_into_the_cache_made_when_missing`; and
  `a_repository_that_is_not_one_fails_the_read` fails the remote's read
  at `Step::Read` through a copy folder whose `HEAD` file is no
  repository's. In `tests/git/environment.rs`, the remote branch is
  fetched through `Remote::fetch`, under the redirecting variables,
  before it is read. True when
  `devenv shell -- moon run branch:test-files -- --test git read::`,
  `devenv shell -- moon run branch:test-files -- --test git environment::`
  and
  `devenv shell -- moon run branch:test-files -- --lib keeper::tests::a_read_makes_no_call`
  pass.
- [ ] 2.2 `Remote::branches` gives, in name order, each branch of the
  copy under a prefix, through `git for-each-ref` on the copy, with no
  call to the remote; a copy whose folder holds no `HEAD` file lists
  none and runs no git; a prefix that 1.2 refuses is refused at
  `Step::Read` (design decision 3). Its doc says what it lists.
  `tests/git/copy.rs` holds "The branches under a prefix", which counts
  one call, the fetch's, "A copy that no fetch has made", and "A branch
  deleted on the remote", which lists the prefix and reads
  `l/runner/two` from the copy. True when
  `devenv shell -- moon run branch:test-files -- --test git copy::`
  passes.

## 3. The write

- [ ] 3.1 `write` makes the copy where it is missing, takes the lock,
  reads the copy's tip, and pushes each try with the tip read as the
  lease. After a refused push, a branch on a remote fetches that branch
  alone through the keeper's one fetch, then reads the copy; a failed
  fetch fails the write as `WriteError::Failed` at `Step::Fetch`. The
  rest of the loop stands as it is (design decision 4). Each test under
  `tests/git/land.rs`, `lock.rs` and `write.rs` that seeds a remote's
  branch and then writes it from a copy fetches the branch into that
  copy first through `Remote::fetch`, so its tries and its asserts stand
  as they were. A new module `tests/git/calls.rs` holds "A write on a
  copy at the remote's tip", "A write on a copy behind its remote", "A
  first write on a copy that no fetch has made" and "Two writes in turn
  from one copy", each counting the calls that its writes make with the
  counted remote. True when
  `devenv shell -- moon run branch:test-files -- --test git calls::`,
  `devenv shell -- moon run branch:test-files -- --test git land::`,
  `devenv shell -- moon run branch:test-files -- --test git lock::` and
  `devenv shell -- moon run branch:test-files -- --test git write::`
  pass.
- [ ] 3.2 `src/silent.rs` gains a form of the silent remote whose
  script runs `git-receive-pack` on a bare repository in the test's
  folder, whose `inbox` the copy does not hold, for a push, and never
  answers a fetch (design decision 6). `write.rs`'s tests hold "A write
  whose fetch is never answered" and "A write halted while it fetches
  frees its lock", over that form, each finding the write failed at
  `Step::Fetch` with `git fetch`'s words, the writers' lock gone and
  the fetch's process gone. `a_write_whose_remote_never_answers` now
  finds the write failed at `Step::Move` with `git push`'s words, and
  `a_write_halted_while_it_reads_lets_its_lock_go` becomes
  `a_write_halted_while_it_pushes_frees_its_lock`, which finds the same
  for a halted push. True when
  `devenv shell -- moon run branch:test-files -- --lib write::tests::`
  passes.
- [ ] 3.3 The crate doc of `src/lib.rs`, the module doc of `src/write.rs`
  and `write`'s doc say that a read gives the copy's tip with no call,
  that one fetch brings named branches and prefixes into the copy, and
  that a write fetches only after a refused push, naming
  `sluice-host-alone-fetches-and-only-when-an-act-asks` and
  `a-write-lands-only-on-the-tip-it-was-checked-on`. `src/git.rs`'s docs
  name the fetch and the push as the calls that reach a remote, and no
  listing. `Cargo.toml`'s `description` says that the protocol reads
  its copy and fetches it in one call. True when
  `devenv shell -- moon run branch:lint branch:format root:lint-toml`
  and
  `devenv shell -- moon run branch:test-files -- --lib tests::names::`
  pass.

## 4. The pack's cases

- [ ] 4.1 The case format holds `after_fetch`, an array of writes, each
  with `who`, `what` and one of `add` and `append`, read by
  `src/tests/pack.rs` and by `tests/git/pack.rs`. A case with no remote
  that holds it fails the read, naming the case and `after_fetch`
  (design decision 5). `src/tests/pack.rs` holds "Writes after the fetch
  with no remote". True when
  `devenv shell -- moon run branch:test-files -- --lib tests::pack::`
  passes.
- [ ] 4.2 `tests/git/pack.rs`'s runner fetches a remote case's `inbox`
  into the writer's copy through `Remote::fetch` after it seeds the
  start, then lands each `after_fetch` write with git's plumbing, then
  asks for the writes, and its module doc says so.
  `pack/branch/a-copy-behind-the-remote/case.toml` holds the case of
  design decision 5, citing 44 and 79, and `src/tests/pack.rs`'s
  `NAMED` holds it. `tests/git/pack.rs` holds "The copy holds the
  start", in place of `a_remote_case`, and "A write on a copy behind
  its remote", which runs that case. True when
  `devenv shell -- moon run branch:test-files -- --test git pack::` and
  `devenv shell -- moon run branch:test-files -- --lib tests::pack::the_cases_named`
  pass.
