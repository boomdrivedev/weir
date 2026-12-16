# Design

## Context

See proposal.md for why. The design rests on these claims in Boom:

- `weir-checks-and-publishes-each-schema-set@56adb9f3c08e`, outcome
  points 5 and 6: the publish's commit names the control-plane version
  and the digest of the version's index, and
  `weir schema published --json` answers with the index digest that a
  branch's head names and the time of the head's commit.
- `each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@26d07c049b26`,
  outcome points 3 and 4: each set's commit names the version and the
  index digest, and the `schemas-beta` and `schemas-stable` adapters
  run `weir schema publish` with the index digest that timber gives
  them and read with `weir schema published --json`.
- `schema-set@aecb6cd5b86c`, the term, says that the commit names the
  archive's digest, and one repository. The two decisions above,
  accepted after it, name the index digest and
  `boomdrivedev/cloud-schemas` too. This design follows the decisions.
  `schema-set@5a9e1e375202` is proposed, with the decision of
  `26d07c049b26` as its cause, to say the same.
- `timber-meets-each-system-through-an-adapter@37fa4db00dde`, timber's:
  an adapter's read is a run whose answer is a JSON document, and the
  definition names a JSON pointer to the index digest and one to the
  time, which timber reads as text.
- `weir-branch-reads-its-copy-and-a-write-fetches-only-after-a-refused-push@8131d8964f96`,
  `a-write-lands-only-on-the-tip-it-was-checked-on@e41e5b1843b6`,
  `every-writes-commit-names-what-it-did-and-who-asked@98c77ef7adac`:
  how the commands read and write a branch.
- `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`,
  `no-crate-keeps-state-or-outlives-its-call@8a23b0c8daa1`,
  `no-record-of-weirs-holds-a-secret@7e353b9f1b8d`.
- For the tests: `logic-is-tested-as-units-and-few-tests-run-the-binary@85a7e3da7f26`,
  `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`,
  `weirs-test-code-names-no-tool-either@eefaa714b65f`,
  `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`.

Where weir stands:

- `weir-schema`'s `set.rs` writes the first line
  `publish the schema set of <version> from the archive <digest>`, and
  `published` reads the version and the digest back from it.
  `PublishAsk.digest` and `Publication.digest` carry the digest.
- `weir`'s `main.rs` takes the digest as `--digest`, and
  `weir schema published` prints the version alone.
- `weir-branch`'s `Tip` gives its commit and its message, each read
  from the copy with no call. It gives no time. Each write dates its
  commit's author and committer by the write's clock.
- On 2026-12-15, `boomdrivedev/schemas` holds `main` alone, and the
  `beta` and `stable` branches of `boomdrivedev/cloud-schemas` each
  hold GitHub's `Initial commit` alone. No commit names a publish's
  first line.

## Goals / Non-Goals

**Goals:**

- A publish's commit names the index digest, under that name, in its
  message and in the command's option.
- One answer of `weir schema published --json` holds what timber's read
  takes: the index digest and the time the branch got the set.

**Non-Goals:**

- The cloud's `schemas` adapter definition, its pointers and its
  installations: the cloud's change.
- The growth of a stable version, the set compare and the beta check:
  this change leaves them as they stand.
- A check of a digest's form: weir takes the index digest as one word,
  as timber gives it.

## Decisions

1. **The first line names the index.** The write's `what` is
   `publish the schema set of <version> from the index <digest>`, and
   weir-branch adds `Asked-by: <who>` as for every write. The read of a
   head matches that line, and gives the two words.
   - Not taken: the old line, with the index digest in the place of the
     archive's. The words would name one digest as another.
   - Not taken: a trailer `Index: <digest>`. weir-branch's message
     holds `what` and `Asked-by` alone, and a trailer changes it for
     every write.

2. **The read takes the new line alone.** A head whose first line names
   an archive is no publish's, and the read fails, naming the commit.
   No branch of either schema repository holds a publish's commit, so
   no set is left that the read cannot name.
   - Not taken: reading both lines. weir would keep a line that no
     commit holds, and two meanings of one digest.

3. **`--index <digest>` replaces `--digest <digest>`.** The option says
   which digest it takes, as timber's `TIMBER_INDEX` does. No caller
   passes `--digest` yet. `--digest` is no option of the command, so it
   prints the usage and exits 2, as any option the command does not
   take.
   - Not taken: `--digest` kept. The confusion of the archive's digest
     and the index's came from that word.
   - Not taken: both options. One meaning has one word.

4. **The library names the index.** `PublishAsk.index` and
   `Publication.index` take the place of `digest`. A refused ask names
   the field `index`. `Publication` gains `at`, the head's time, an
   `OffsetDateTime`.

5. **A tip gives its commit's time.** `Tip::time()` reads the commit
   with `git cat-file commit`, as `Tip::message` does, and parses the
   `committer` header: the seconds since the epoch and the offset after
   the last `>`. It gives an `OffsetDateTime` at that offset. A header
   that is missing or does not parse fails at `Step::Read`, naming the
   commit. It makes no call to the remote.
   - Not taken: the author's date. For weir's writes the two are the
     clock's, and the committer's date is when the commit was made
     onto the branch, also for a commit made elsewhere.
   - Not taken: `git log -1 --format=%cI`. It reads the same header
     through another format, and `cat-file` is how a tip reads its
     commit.

6. **The answer's time is the head commit's time.** The publish makes
   the head's commit when the installation's apply runs, so its time
   is when the branch got the set. A publish that finds the set already
   held makes no commit, and the time stays the commit's that first
   held it. `weir schema published --json` writes it in UTC, in RFC
   3339, to the second, as git keeps it.
   - Not taken: the time of the read. timber would read a new time at
     each read, and the installation would never have converged.
   - Not taken: a file of times in the tree. A set's commit holds
     exactly the set.

7. **The answer is one JSON object, keys `version`, `index`, `commit`
   and `at`.** It is one line, and its keys are in `serde_json`'s
   order. Where the remote holds no such branch, each value is null, so
   a caller of `--json` always reads one document. Where the head is no
   publish's, standard output stays empty, the commit is named on
   standard error, and the command exits 1, as without `--json`. The
   cloud's adapter names the pointers `/index` and `/at`.
   - Not taken: keys under a tool's name, such as `timber.index`. weir
     names no tool, and the adapter's definition holds the pointers.
   - Not taken: nothing on standard output for a missing branch. A
     reader of JSON would read no document, where null names no set.

8. **`--json` is a flag of `weir schema published` alone.** The command
   takes it once, anywhere among its options. Given twice, or to
   `weir schema compare` or `weir schema publish`, it prints the usage
   and exits 2. Without `--json`, `weir schema published` prints the
   version, as it does now.

9. **The tests follow the claims for tests.** `weir-branch`'s
   `tests/git/read.rs` holds a tip's time, a write's and a commit's
   made at another offset. `weir-schema`'s `tests/sets.rs` holds the
   message's line and the read of a head, with its time, through a
   fixed clock. `weir`'s `src/tests/schema.rs` runs the binary for the
   option `--index` and the three answers of `--json`. The refusal of
   `--digest` and of `--json` where it is not taken are rows of
   `set_commands_usage`, the table of the commands' usage.

## Risks / Trade-offs

- [A caller that passes `--digest` stops working] → No caller passes
  it: the cloud's adapter is written against this change, and the
  usage names `--index`.
- [A commit made by another tool on a schema branch fails the read] →
  It fails as before this change, naming the commit, and the
  installation's read says so, so no wrong digest reaches timber.
- [The committer's date is what its maker's clock said] → weir's
  commits take the clock of the machine that publishes, the same clock
  that dates the installation's apply.

## Migration Plan

No set is published yet, so no branch carries the old line. The cloud's
change calls the commands as this change gives them.
