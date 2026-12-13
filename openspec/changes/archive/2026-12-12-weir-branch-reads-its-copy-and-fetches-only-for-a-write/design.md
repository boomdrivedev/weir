# Design

## Context

See proposal.md for why. Today `keeper::read` fetches one branch into the
bare cache's `refs/weir/<name>` with an exact refspec, and runs
`git ls-remote --exit-code` where the fetch fails, to tell a missing
branch from a failure. `write` holds the machine's lock, reads through
the same fetch, forms, commits, and pushes with `--force-with-lease` on
the tip read. A refused push reads again through the fetch and replays
up to the bound. A landed push sets the cache's `refs/weir/<name>` to the
write's commit. Each call that reaches the remote runs through
`Git::reach`, one try to `weir-bounded`'s limit or the caller's halt.

The cache the caller names is the copy that the family's decision speaks
of: this design calls it the copy, and keeps the field and parameter
name `cache`.

The claims this design relies on, as `boom query --path` gives them for
`crates/weir-branch/src/keeper.rs`, `src/write.rs`, `src/lib.rs`,
`src/silent.rs`, the tests under `tests/git/` and `pack/branch/`:

- `sluice-host-alone-fetches-and-only-when-an-act-asks@8b34f363a28c`:
  a read uses the copy, and only an act fetches. The brief cites its
  version `34b95f7bcec1`, which `8b34f363a28c` amends; nothing that
  weir-branch does differs between them.
- `a-host-fetches-only-for-an-act-even-under-load@19964faff924`: "a
  push of the host's own write, and the fetch that a refused lease of
  that write makes" break no budget. This design makes that the only
  fetch a write makes.
- `a-write-lands-only-on-the-tip-it-was-checked-on@e41e5b1843b6`,
  `a-write-is-one-commit-pushed-with-its-expected-tip@6f82592c8c4f`:
  the tip read is the copy's tip; the push names it as the expected old
  value; a refused push replays the write, checks and all, on the new
  tip.
- `the-replay-bound-counts-replays-so-a-write-is-tried-six-times-by-default@493fe7cf1a98`:
  the bound is unchanged.
- `the-writers-lock-keeps-one-machines-writers-in-turn@77a1c720e090`:
  the lock still lies in the copy and is held from the read to the move.
- `no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit@a058456263de`,
  `weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote@9ed3e27c7f2f`:
  the fetch and the push stay one try each through `Git::reach`. Both
  claims list the `git ls-remote` among weir-branch's calls; that call
  goes, and the rule holds for the calls that stay.
- `no-crate-keeps-state-or-outlives-its-call@8a23b0c8daa1`: the copy is
  the caller's folder, as the cache is today. weir-branch keeps no time
  of a fetch.
- `no-record-of-weirs-holds-a-secret@7e353b9f1b8d`: a fetch refuses an
  address that holds a password, as a write does.
- `weirs-test-code-names-no-tool-either@eefaa714b65f`: no code, doc or
  test names a tool of the family; the branches in tests are `inbox`,
  `l/main` and `l/runner/<n>`.
- `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`: the
  fetch's refusals are one table test.
- `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`:
  the tests that run git stay in `tests/git/` and in the units that
  already run the silent remote.
- `every-pack-case-is-one-folder-under-its-shape-and-cites-what-it-exercises@5445f048e0cd`:
  the new case is one folder that cites 44 and 79.
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`: the
  docs name the claims above by name.

This design departs from no claim. Its own choices are proposed to Boom
as the decision
`weir-branch-reads-its-copy-and-a-write-fetches-only-after-a-refused-push`.

## Goals / Non-Goals

**Goals:**

- No read of weir-branch calls the remote.
- A reader brings every branch it reads into the copy with one call.
- A write calls the remote once where its copy is current, and fetches
  only after a refused push.

**Non-Goals:**

- The age of the copy. A caller that shows it records when its own
  fetch began; weir-branch keeps no time between calls.
- When a caller fetches. Each tool's acts decide that, under
  `sluice-host-alone-fetches-and-only-when-an-act-asks`.
- A move of any tool to the new API. Each tool moves when it moves its
  pin of weir (`a-tools-flake-takes-each-git-dependency-from-its-lock`).
- A rename of `cache` to `copy` in the API.

## Decisions

### 1. A read is a look at the copy's ref

`read` of a branch on a remote runs `rev-parse --verify --quiet
refs/weir/<name>` in the copy and runs no call that reaches the remote.
Where the copy's folder holds no `HEAD` file, no fetch has made it: the
read gives no tip and makes nothing. A branch with no remote reads as
before.

- Not taken: a read that fetches where the copy lacks the branch. The
  read cannot tell a branch the remote lacks from one no fetch brought,
  so it would fetch at every read of a missing branch.

### 2. One fetch with a pattern refspec for each name and each prefix

`fetch` runs one try of

```console
git --git-dir <copy> fetch --quiet --prune --no-tags --no-write-fetch-head \
  -- <url> +refs/heads/<name>*:refs/weir/<name>* ... +refs/heads/<prefix>*:refs/weir/<prefix>* ...
```

through `Git::reach`, after it makes the copy with `git init --bare`
where it is missing. A name and a prefix each become a pattern refspec.
git's `*` matches the empty string, so `l/main*` matches `l/main`. A
pattern that matches nothing on the remote fails no fetch, and
`--prune` removes each ref under `refs/weir/` that a pattern matches and
the remote no longer holds. Refs that no pattern of the fetch matches
stay. git 2.54 shows each of these on a bare repository.

- Not taken: an exact refspec for a name, `+refs/heads/<name>:refs/weir/<name>`.
  git fails the whole fetch with "couldn't find remote ref" where the
  remote lacks one name, on the command line and in a configured
  refspec alike. A fallback that lists the remote, or fetches again
  without the name, makes two calls or more.
- Not taken: one listing, then one fetch of what it found. Two calls at
  each fetch.
- Not taken: a fetch of every branch, `+refs/heads/*:refs/weir/*`. One
  call, but it brings each branch that no reader of the copy reads.
- Not taken: a local delete, after the fetch, of a branch that a name's
  pattern brought and no one named. Another reader of the same copy may
  have named it, and would then read no tip.

The cost: a name brings each branch whose name begins with it, such as
`l/main-old` for `l/main`. The spec allows this with a MAY. Each branch
it brings is the remote's own, at the remote's tip.

A fetch handed no name and no prefix runs no git and makes no copy. A
name passes `check_name`; a prefix is a name that passes `check_name`
followed by one `/`; the address passes `check_url`. A refusal comes
before any git runs, at the fetch step.

### 3. A remote and its copy as one value

```rust
pub struct Remote { cache: PathBuf, url: String, limit: Duration, halt: Halt }

impl Remote {
    pub fn new(cache: impl Into<PathBuf>, url: impl Into<String>) -> Remote;
    pub fn with_halt(self, halt: Halt) -> Remote;
    pub fn branch(&self, name: impl Into<String>) -> Branch; // carries the halt and limit
    pub fn fetch(&self, names: &[&str], prefixes: &[&str]) -> Result<(), Failure>;
    pub fn branches(&self, prefix: &str) -> Result<Vec<String>, Failure>;
}
```

`Branch::remote(name, cache, url)` stays, and equals
`Remote::new(cache, url).branch(name)`. The write's fetch after a
refused push and `Remote::fetch` share one function of the keeper, so
there is one fetch. `Step` gains `Fetch`, shown as `fetch`: a fetch that
git refuses, stops or halts fails at it, inside a write too, as
`WriteError::Failed { step: Step::Fetch, .. }`. A refused listing fails
at `Step::Read`.

`branches` runs `git for-each-ref --format=%(refname) refs/weir/<prefix>`
in the copy. A prefix ends with `/`, so git's match from the start up
to a slash gives each ref under it, in refname order. It strips
`refs/weir/` and gives the names. A copy with no `HEAD` lists none and
runs no git.

- Not taken: free functions `fetch(cache, url, halt, names, prefixes)`.
  A reader holds the remote once, and its halt with it, as it holds a
  `Branch` today.

### 4. A write reads the copy and fetches only after a refused push

`write` makes the copy's folder where it is missing, takes the lock in
it, makes the copy with `git init --bare` where it is missing, and reads
the copy's tip. The copy is made under the lock: where two writers of
one machine run `git init` in one folder at once, one of them fails on
the template files the other copied. Each try forms, checks, commits and pushes with that tip
as the lease. On `Moved::Refused`, a branch on a remote fetches that
branch alone (decision 2, one name), then reads the copy. Where the tip
read then equals the lease, the write fails at the move step with the
push's words, as today. Past the bound it is `KeptMoving`. Otherwise it
replays on the new tip. A branch with no remote reads its repository
again, as today. A landed push still sets `refs/weir/<name>` to the
write's commit.

- Not taken: a fetch before each write. It calls the remote for each
  write whose copy is current, which a writer that fetched at its act
  already made current.
- Not taken: a fetch where the copy holds no ref of the branch. A copy
  that no fetch made, and a branch that the remote lacks, look alike;
  the push's lease tells them apart in the one call the write makes.

### 5. The pack's cases fetch the copy

A case with a remote is run so: seed the start, fetch `inbox` into the
writer's copy with `Remote::fetch`, land each `[[after_fetch]]` write
with git's plumbing, then ask for the writes. `after_fetch` is an array
of `{ who, what, add | append }`, as a meanwhile write without its try.
A case with no remote that holds it is refused, naming the case and
`after_fetch`. Both readers of the cases, `src/tests/pack.rs` and
`tests/git/pack.rs`, take the field. The case
`a-copy-behind-the-remote` lands `inbox/items/item-1/item.rec` by
`curation@two` after the fetch, then asks `host@one` to take
`release/acme/v1`: landed, tried twice, two commits.

The eleven cases keep their tries: each is one write, and its copy holds
the start as the old read's fetch did.

### 6. The tests count the calls with a remote of their own

`tests/git/common.rs` gains a counted remote: the stage's bare remote,
reached at `ssh://counted.invalid/remote.git` through a copy whose
`core.sshCommand` is a script in the test's folder and whose
`ssh.variant` is `simple`. The script appends `upload-pack` or
`receive-pack` to a file for each call, then runs that command on the
stage's bare remote. A test reads the file to count the calls of each
kind. The silent remote, `src/silent.rs`, gains a form whose script
runs `git-receive-pack` on a bare repository of the test's folder for a
push and sleeps for a fetch, so a write's push is refused at once and
its fetch is never answered.

The tests that seed a remote and then read it or write it from an empty
copy fetch the branch first, through `Remote::fetch`, as a caller does
at its act.

## Risks / Trade-offs

- [A copy behind its remote spends one replay of the bound] → One fetch
  makes the copy current, so it spends one replay at most. The default
  bound is 5, and a caller fetches at its act before it writes where it
  reads first.
- [A caller that never fetches reads no tip] → The docs of `read` and
  `Remote` say that the copy holds what the last fetch brought, and a
  copy that no fetch made reads as no tip.
- [A name brings branches that extend it] → Each is the remote's own
  branch at its tip; `--prune` keeps it in step at each fetch of the
  name.
- [Two processes fetch one copy and read it at once] → git updates each
  ref whole, so a read sees each ref before or after a fetch.
- [The API breaks for a tool that takes weir-branch] → The tool pins
  weir by revision, and moves to `Remote::fetch` and the copy's read
  when it moves its pin.

## Migration Plan

None in weir. A tool that reads a branch on a remote fetches the
branches it reads at its act, with one `Remote::fetch`, and reads them
from the copy; a tool that lists a prefix with `git ls-remote` lists the
copy with `Remote::branches` after that fetch.
