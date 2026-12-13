# Design

## Context

See proposal.md for why. The design rests on these claims in Boom:

- `weir-checks-and-publishes-each-schema-set@eb083fbcb6bb`: the three
  commands, their arguments, and where each runs.
- `a-released-schema-version-never-changes@8d7857bc2a2e`,
  `a-schema-version-is-marked-stable-only-with-the-files-it-had-on-beta@4f6cabff6dbc`,
  `schema-set@aecb6cd5b86c`,
  `each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@fb8b3b331320`:
  what a set is, and the two rules that the compare and the beta check
  hold.
- `weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names@6f687898a05f`:
  the stable check's hold of one schema's versions, which the set
  compare reuses for each schema.
- `weir-branch-reads-its-copy-and-a-write-fetches-only-after-a-refused-push@8131d8964f96`,
  `a-write-is-one-commit-pushed-with-its-expected-tip@6f82592c8c4f`,
  `a-write-lands-only-on-the-tip-it-was-checked-on@e41e5b1843b6`,
  `every-writes-commit-names-what-it-did-and-who-asked@98c77ef7adac`:
  how the commands read and write `boomdrivedev/schemas`.
- `no-crate-keeps-state-or-outlives-its-call@8a23b0c8daa1`,
  `no-record-of-weirs-holds-a-secret@7e353b9f1b8d`,
  `no-credential-in-the-repository@a349a974ad13`,
  `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`,
  `no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit@a058456263de`.
- For the tests: `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`,
  `a-rule-over-every-input-is-one-property-test@e907c4f925b9`,
  `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`,
  `weirs-test-code-names-no-tool-either@eefaa714b65f`,
  `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`.

Where weir stands:

- `weir-schema`'s stable check (`stable.rs`) holds one schema's
  versions to a git revision of the local repository. Its `hold`
  compares two trees of one schema, file for file and byte for byte.
- `weir-branch` reads a branch from its copy with no call, fetches
  names and prefixes in one call, and writes one commit whose tree is
  the tip's with files added or replaced. Files are text, by path.
- `boomdrivedev/schemas` holds `main` alone today, laid out
  `<kind>/<name>/v<N>/` with a `marks.json` in each schema and a
  `LICENSE` at the root. The `beta` and `stable` branches do not exist
  yet. The cloud's archive lays out `schemas/` the same way
  (`scripts/schemas.ts`).
- The examples that the person approved with the decision show
  `weir schema compare --stable boomdrivedev/schemas@stable {files}/schemas`,
  `weir schema publish --repository boomdrivedev/schemas --branch {branch} --version {version} {files}/schemas`
  and `weir schema published --repository boomdrivedev/schemas --branch {branch}`.

## Goals / Non-Goals

**Goals:**

- The three commands, built on `weir-schema` and `weir-branch`, each
  tested in Rust with no network.
- One write protocol: a set's commit goes through `weir-branch`, so it
  lands only on the tip it was checked on.

**Non-Goals:**

- `marks.json` and its reading (`published-schema-marks`) stay. They go
  in a change of their own once no published set holds them.
- The cloud's merge-gate task, its pin of the `stable` branch, its
  deploy's adapter and its `schemas` adapter, and the setup of the
  boomdrivedev App's token: the cloud's change.
- timber's adapter keys, and headwater's check of a pin.
- Moving weir's own pin of `boomdrivedev/schemas` to the `stable`
  branch.

## Decisions

1. **The code lies in `weir-schema`.** A new module `set.rs` holds the
   set's read, the compare, the beta check, the publish and the read of
   a head, on `weir-branch`. `weir`'s `main.rs` parses the commands and
   calls it. `weir-schema` takes `weir-branch` and `time` as
   dependencies.
   - Not taken: a crate of its own. The set compare is the stable
     check's hold over each schema of a set, and the decision names
     `weir-schema`.
   - Not taken: the logic in `weir`'s `main.rs`. It holds no rule of its
     own, and its tests run the binary
     (`logic-is-tested-as-units-and-few-tests-run-the-binary`).

2. **A schema is any folder that holds versions.** Walking the set from
   its root, each folder that directly holds a folder `v<N>` with a file
   is a schema, named by its path, and the walk goes into no version's
   folder. `v<N>` is the stable check's own `version_number`.
   - Not taken: the fixed layout `<kind>/<name>` with the kinds
     `stores`, `sockets` and `calls`. weir would hold the cloud's layout
     as a rule, and a new kind in the cloud would need a change of weir.

3. **The set compare reuses `stable::hold` for each schema.** For each
   schema of the stable set, the candidate's tree at the same path (an
   empty tree where it lacks the schema) is held to the stable set's.
   A schema the candidate lacks thus gives one removal for each of its
   versions. Each difference is a `SetChange`: the schema's path, the
   stable check's `Change`, and the stable set's name. Its words follow
   the stable check's, with "the stable set <name>" in place of "the
   stable release <name>". The answer gives each `(schema, version)`
   compared, in path order. A property test generates two sets and
   holds the compare to the spec's rule.

4. **A branch is read through `weir-branch`'s copy.** The compare and
   `published` read the `stable` or `beta` branch's head from the copy;
   the beta check reads the `beta` branch's history from the copy.
   Each read makes no call. Only an act fetches, once: `publish`
   fetches the branch it writes, and `beta` too for `stable`, in one
   call after it checks the set and the ask; the commands `compare` and
   `published` fetch the one branch they read, then read
   (`weir-branch-reads-its-copy-and-a-write-fetches-only-after-a-refused-push`).
   A file at a tip that is not UTF-8 fails the read, since
   `weir-branch`'s files are text. A set's files are JSON, so this
   refuses nothing that the cloud publishes.

5. **`weir-branch` gains a whole write.** `write_whole(branch, ask,
   form)` takes the same `Ask` and the same `form` as `write`, whose
   files are the whole new tree, empty for nothing to write. It shares
   `write`'s tries: the lock, the read of the copy's tip, the lease,
   the fetch after a refused push, the bound, `recfix` for each `.rec`
   file and the path checks. Its commit starts from `read-tree --empty`
   in place of the tip's tree, and `check_places` holds its paths
   against each other alone.
   - Not taken: the adding write with a list of paths to delete. Every
     caller's `Files` would change, and a set's commit would need the
     old set's paths.
   - Not taken: `weir-schema` making the commit with git itself. Two
     write protocols would hold one rule.
   - `a-capture-a-signal-and-a-move-never-change` and `check_places`'s
     rule that a write never removes a file bind records. The whole
     write is for a branch whose every commit is one whole artifact,
     and the writers of records keep `write`.

6. **A tip gives its message, and a branch its history.**
   `Tip::message` reads the commit with `git cat-file commit` and gives
   the bytes after the header, as text. `history(branch)` runs `git
   rev-list --topo-order` from the copy's tip and gives each commit as
   a `Tip`, the tip first; a branch with no tip gives none. Neither
   calls the remote.

7. **A publish is a whole write whose form runs every check.**
   `publish` checks the set and the ask first: a set that holds no
   version, a file that is not UTF-8, a version or a digest that is
   empty, holds a space or a line break, or begins with `-`, and who
   asked as `weir-branch`'s `Ask` checks it. Its `form`, handed each
   tip, gives nothing to write where the tip's first line names the
   same version and digest and its files are the set's. For `stable`
   it runs the set compare against the tip's set and the beta check
   against the copy's `beta` history, and refuses with each line. So a
   moved `stable` is compared again on the tip that the write lands on
   (`a-write-lands-only-on-the-tip-it-was-checked-on`). `beta` only
   grows, so its history read once holds for each try.
   - Not taken: nothing to write where the tree alone is the same. A
     new version with the same files would leave the head naming the
     older version, and `published` would give timber's read that
     version for good.

8. **The message names the version and the digest as given.** The
   write's `what` is `publish the schema set of <version> from the
   archive <digest>`, and `weir-branch` adds `Asked-by: <who>`. The
   read of a head matches that first line and gives the two words.
   weir checks no form of a version or a digest beyond one word, since
   timber names both (`weirs-code-names-no-tool-of-the-family-and-no-source`).
   - Not taken: trailers. `weir-branch`'s message holds `what` and
     `Asked-by` alone, and a trailer would change it for every write.

9. **The commands' arguments.** They follow the approved examples, and
   add `--digest` and `--asked-by` to `publish`: the set's commit names
   the archive's digest (`schema-set`), and every write names who asked
   (`every-writes-commit-names-what-it-did-and-who-asked`). A `<set>`
   that ends with `@beta` or `@stable` is that branch of the repository
   before the last `@`; any other is a folder. A repository
   `<owner>/<name>` is GitHub's, at `https://github.com/<owner>/<name>.git`,
   and one that holds `://` is used as written, which lets the tests
   reach a `file://` or a counted `ssh://` remote. The branch is
   `beta` or `stable` alone.

10. **One temporary copy for each run.** Each command that reads a
    branch makes its `weir-branch` `Remote` on a bare copy in a
    `tempfile` folder under the system's temporary folder, and removes
    the folder as it ends, however it ends. The writers' lock lies in that copy,
    so it orders no two runs; the push's lease does.
    - Not taken: a copy folder the caller names. The deploy and the
      adapter run once and read nothing of it after.
    - Not taken: a copy that weir keeps under the user's cache. A crate
      would keep state (`no-crate-keeps-state-or-outlives-its-call`).

11. **The push reaches GitHub through git's credential helpers.** weir
    takes no token. The cloud's adapter sets up the boomdrivedev App's
    token for git, as a credential helper in the environment it gives
    the command (`no-record-of-weirs-holds-a-secret`,
    `no-credential-in-the-repository`).
    - Not taken: weir reading a token from its environment and handing
      it to git. weir would carry a secret onto git's command line or
      into a config it writes.

12. **Exit status.** Each command exits 0 where it passes or lands, or
    finds the set already held; 1 where it finds a difference, refuses
    a set, a version not held on `beta` or an ask, or its write fails;
    and 2 for its usage, a repository it refuses, a folder it cannot
    read, or a fetch or a read of the copy that fails. The 2 follows
    `weir schema check --stable`, whose unreadable revision exits 2.

13. **Tests.** Units in `weir-schema`'s `src/tests/` hold the set's
    read, the compare, its property test and the publish's refusals of
    its set and its ask, as one table. A seam test,
    `crates/weir-schema/tests/sets.rs`, makes bare repositories and
    holds the publish, the beta check and the read of a head through
    `weir-branch`, with no network, counting the publish's calls with a
    copy whose `core.sshCommand` is a counting script, as
    `weir-branch`'s counted remote does. `weir-branch`'s `tests/git/` hold
    the whole write, the message and the history. `weir`'s
    `src/tests/schema.rs` runs the three commands in its process
    against `file://` remotes, and holds the repositories refused and
    the usage as tables. `tests/cli/schema.rs` runs the built binary
    once with `TMPDIR` set for it alone, to find its temporary folder
    left empty.

14. **moon.** The `schema` project depends on `branch`, and its tasks
    take `crates/weir-branch` and `crates/weir-bounded` among their
    inputs.

## Risks / Trade-offs

- [A commit on `beta` or `stable` that no publish made fails
  `published`.] → It names the commit. The boomdrivedev App alone
  writes the two branches.
- [A branch's tree is exactly the set, so the root's `LICENSE` is on
  `beta` and `stable` only where the archive's `schemas/` holds one.]
  → The design that the person approved makes each commit's tree
  exactly the version's `schemas/`. The cloud's change puts the license
  in `schemas/`.
- [The beta check reads each commit of `beta`, whose history grows with
  each publish.] → One commit for each control-plane version staging
  ran, read from the local copy in one `cat-file --batch` for each
  commit.
- [A folder whose name ends in `@stable` reads as a branch.] → Written
  with a trailing `/`, it reads as a folder.
- [The deploy's compare reaches GitHub.] → The deploy is no gate. The
  merge gate compares with the pinned folder, offline
  (`a-bolts-gate-runs-the-unit-and-seam-tiers-and-mains-gate-adds-the-binary-tier`).

## Migration Plan

weir's API only gains functions, and no existing command changes. The
cloud's change calls the three commands once weir's pin there moves to a
version that holds them. The first publish onto `beta` makes the
branch; the first onto `stable` passes the beta check once `beta` holds
each version.
