# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. The crates are `crates/weir-branch`, the moon
project `branch`; `crates/weir-schema`, the project `schema`; and
`crates/weir`, the project `weir`. Each project's `test-files` task runs
`cargo test -p <crate>` with what follows `--`: for `branch`, `--lib
<filter>` runs the unit tests in `src/` and `--test git <filter>` the
tests under `tests/git/`, each module declared in `tests/git/main.rs`;
for `schema`, `--lib <filter>` runs the unit tests in `src/tests/`, each
module declared in `src/tests/mod.rs`, and `--test sets <filter>` the
seam test `tests/sets.rs`; for `weir`, a filter alone runs the tests of
`src/tests/`, and `--test cli <filter>` the binary's tests under
`tests/cli/`. Each test is named for its scenario in snake case. Each
doc comment says its point or names the claims it rests on, by the names
design.md gives (`a-code-comment-says-its-point-or-names-a-claim`). No
code, doc or test names a tool of the family
(`weirs-test-code-names-no-tool-either`). Where a task's words differ
from design.md, design.md holds.

## 1. weir-branch: the whole write, a tip's message, a branch's history

- [x] 1.1 `commit::make` takes whether the write is whole: a whole
  write's index starts from `read-tree --empty`, so the commit's tree
  holds exactly its files, and `check_places` holds its paths against
  each other alone. `write.rs` gains `write_whole(branch, ask, form)`,
  whose `form` gives the whole new tree, empty for nothing to write,
  and which shares `write`'s tries: the lock, the copy's tip, the
  lease, the fetch after a refused push, the bound, `recfix` and the
  path checks (design decision 5). `lib.rs` exports it. A new module
  `tests/git/whole.rs` holds "A whole write holds only its own files",
  "A whole write on a moved branch", which lands another machine's
  write on the remote after the copy's fetch, "A whole write whose
  paths collide" and "A whole write with nothing to write". True when
  `devenv shell -- moon run branch:test-files -- --test git whole::`
  passes.
- [ ] 1.2 `Tip::message` gives the commit's message as git holds it,
  read with `git cat-file commit` from the tip's git directory, with no
  call to the remote (design decision 6). `tests/git/read.rs` holds "A
  write's message read back". True when
  `devenv shell -- moon run branch:test-files -- --test git read::a_writes_message_read_back`
  passes.
- [ ] 1.3 `keeper.rs` gains `history(branch)`, exported from `lib.rs`:
  each commit that the copy's tip reaches, by `git rev-list
  --topo-order`, the tip first, each a `Tip`; a branch with no tip
  gives none, and no call reaches the remote (design decision 6). A
  new module `tests/git/history.rs` holds "Three writes" and "A branch
  that does not exist", each through the counted remote of
  `tests/git/common.rs`, finding no call made by the read. True when
  `devenv shell -- moon run branch:test-files -- --test git history::`
  passes.
- [ ] 1.4 The crate doc of `src/lib.rs`, the module docs of
  `src/write.rs` and `src/commit.rs`, and the docs of `write_whole`,
  `Tip::message` and `history` say that a whole write's tree holds
  exactly its files, for a branch whose every commit is one whole
  artifact, and that the message and the history are read from the
  copy with no call, naming
  `a-write-is-one-commit-pushed-with-its-expected-tip` and
  `weir-branch-reads-its-copy-and-a-write-fetches-only-after-a-refused-push`.
  `Cargo.toml`'s `description` names the whole write. True when
  `devenv shell -- moon run branch:lint branch:format root:lint-toml`
  passes.

## 2. weir-schema: a set and its compare

- [ ] 2.1 `crates/weir-schema/Cargo.toml` takes `weir-branch = { path =
  "../weir-branch" }` and `time.workspace = true` among its
  dependencies. `crates/weir-schema/moon.yml` gains `dependsOn:
  [branch]`, and its tasks' inputs gain `/crates/weir-branch/**/*` and
  `/crates/weir-bounded/**/*`, its header comment saying why (design
  decision 14). True when
  `devenv shell -- moon run schema:typecheck root:lint-toml root:lint-yaml`
  passes.
- [ ] 2.2 A new module `src/set.rs`, declared in `src/lib.rs`, reads a
  set's schemas from a `Tree`: each folder, outside a version's folder,
  that directly holds a folder `v<N>` with a file, by its path, with
  each such version and the files beneath it, through
  `check::version_number` (design decision 2). `read_set(dir)` reads a
  folder with `read_schema`. A new module `src/tests/set_schemas.rs`
  holds "Schemas at two paths" and "A folder named like a version
  inside a version". True when
  `devenv shell -- moon run schema:test-files -- --lib tests::set_schemas::`
  passes.
- [ ] 2.3 `set.rs` gains `compare_sets(stable, name, candidate)`, which
  holds each schema of `stable` to the candidate's tree at its path
  through `stable::hold`, an empty tree where the candidate lacks the
  schema, and gives a `SetCompare`: each schema and version compared,
  and each `SetChange`, which names the schema, the stable check's
  `Change` and the stable set, as one line in the stable check's words
  with "the stable set <name>" (design decision 3). `lib.rs` exports
  them. A new module `src/tests/set_compare.rs` holds one table test,
  `each_kind_of_difference`, whose cases are "Stable versions kept, new
  versions and schemas added", "A file beside the versions changed",
  "An event changed", "An event added to a stable version", "A stable
  version dropped" and "A stable schema dropped", each answer compared
  with its expected lines and versions as text. True when
  `devenv shell -- moon run schema:test-files -- --lib tests::set_compare::each_kind_of_difference`
  passes.
- [ ] 2.4 `compare_sets` gives its differences, and its versions
  compared, in the order of the schemas' paths, then in `hold`'s order
  within a schema. `src/tests/set_compare.rs` holds "Two schemas
  differ". True when
  `devenv shell -- moon run schema:test-files -- --lib tests::set_compare::two_schemas_differ`
  passes.
- [ ] 2.5 A new module `src/tests/set_property.rs` holds the proptest
  `any_two_sets`: over a generated stable set and a generated candidate,
  some built from the stable set, `compare_sets` gives no difference
  exactly where each version of each schema of the stable set is in the
  candidate as the stable set held it
  (`a-rule-over-every-input-is-one-property-test`). True when
  `devenv shell -- moon run schema:test-files -- --lib tests::set_property::any_two_sets`
  passes.

## 3. weir-schema: a set on a branch, the beta check and the publish

- [ ] 3.1 `set.rs` gains `set_at(branch)`, which reads the set at the
  copy's tip through `weir_branch::read` and `Tip::files("")`, with the
  tip's commit: a branch the copy does not hold gives no commit and an
  empty set, and a file that is not UTF-8 fails, naming the file and
  the tip (design decision 4). A new seam test `tests/sets.rs`, whose
  module doc names the claims it rests on, makes bare repositories in
  temporary folders, lands sets on them through `write_whole`, and
  gives a counted copy whose `core.sshCommand` is a counting script, as
  `crates/weir-branch/tests/git/common.rs` does. It holds, each test
  prefixed `head_`, "A copy behind its remote", finding no call made by
  the read, and "No stable branch". True when
  `devenv shell -- moon run schema:test-files -- --test sets head_`
  passes.
- [ ] 3.2 `set.rs` gains the beta check, over a candidate and the
  `beta` branch's history read through `weir_branch::history`: each
  version of each schema of the candidate passes where some commit
  holds that schema's version with the same files, and each other
  gives one `NotHeld`, naming the schema and the version, as one line
  (design decision 7). `tests/sets.rs` holds, each test prefixed
  `beta_`, "Held by an older beta set", "Held only with other files",
  "A version of a set that beta never held whole" and "No beta
  branch". True when
  `devenv shell -- moon run schema:test-files -- --test sets beta_`
  passes.
- [ ] 3.3 `set.rs` gains `publish(remote, branch, set, ask)`, where the
  branch is `Beta` or `Stable` and the ask holds the version, the
  digest, who asked, the lock's stale age and the clock. It refuses,
  before any call, a set that holds no version, a file that is not
  UTF-8, a version or a digest that is empty, holds a space or a line
  break, or begins with `-`, and who asked as `weir-branch`'s `Ask`
  refuses it (design decision 7). A new module `src/tests/set_ask.rs`
  holds one table test, `each_refusal_of_a_set_or_an_ask`, with one
  case for each refusal, the scenarios "A set that holds no version"
  and "A version that holds a space" among them, each answer compared
  with its expected words as text, and each case's copy folder found
  not made (`wrong-input-is-one-table-of-cases-for-each-input`). True
  when
  `devenv shell -- moon run schema:test-files -- --lib tests::set_ask::each_refusal_of_a_set_or_an_ask`
  passes.
- [ ] 3.4 Once the set and the ask pass, `publish` fetches the branch,
  and `beta` too for `Stable`, through `Remote::fetch` in one call, and
  lands the set through `write_whole` with the `what` `publish the
  schema set of <version> from the archive <digest>`. Its `form` gives
  nothing to write where the tip's message's first line names the same
  version and digest and the tip's files are the set's (design
  decisions 7 and 8). It gives the landed commit, or that the branch
  already holds the set. `tests/sets.rs` holds, each test prefixed
  `publish_`, "A set replaces the set before", "The first set of a
  branch", "A beta version changes", "The same set again" and "The same
  files as another version". True when
  `devenv shell -- moon run schema:test-files -- --test sets publish_`
  passes.
- [ ] 3.5 For `Stable`, `publish`'s `form` runs `compare_sets` against
  `set_at`'s set of the tip it is handed and the beta check, and refuses
  with each line where either fails, so a moved `stable` is compared on
  the tip the write lands on (design decision 7). `tests/sets.rs` holds,
  each test prefixed `stable_`, "A stable version changed", "A version
  that no beta set held", "A stable branch that moved", in which a
  second copy lands a set on the remote after the first copy's fetch,
  and "A publish onto stable through a new copy", which counts a fetch
  then a push. True when
  `devenv shell -- moon run schema:test-files -- --test sets stable_`
  passes.
- [ ] 3.6 `set.rs` gains `published(branch)`, which reads the copy's tip
  and its message: the version and the digest that its first line
  names, none where the copy holds no such branch, or a failure naming
  the commit where the first line is no publish's (design decision 8).
  `tests/sets.rs` holds, each test prefixed `published_`, "After a
  publish", "No branch" and "A commit that no publish made". True when
  `devenv shell -- moon run schema:test-files -- --test sets published_`
  passes.
- [ ] 3.7 The crate doc of `src/lib.rs` and the module doc of
  `src/set.rs` say what a set is, that the compare holds each stable
  version and the beta check each version of a stable set, and that a
  publish is one whole write checked on the tip it lands on, naming
  `weir-checks-and-publishes-each-schema-set`,
  `a-released-schema-version-never-changes`,
  `a-schema-version-is-marked-stable-only-with-the-files-it-had-on-beta`
  and `a-write-lands-only-on-the-tip-it-was-checked-on`. Each new public
  item has its doc. `Cargo.toml`'s `description` names the set's
  compare, its beta check and its publish. True when
  `devenv shell -- moon run schema:lint schema:format root:lint-toml`
  passes.

## 4. The weir command

- [ ] 4.1 `weir schema compare --stable <set> <folder>`, with `<set>` a
  folder: it reads both sets, runs `compare_sets`, writes one line on
  standard output naming the stable set and the number of versions
  compared and exits 0, or writes each difference on standard error and
  exits 1; a folder it cannot read is named and exits 2 (design
  decision 12). `crates/weir/src/tests/schema.rs` holds, each test
  prefixed `compare_`, "Each stable version kept" and "A stable event
  changed". True when
  `devenv shell -- moon run weir:test-files -- tests::schema::compare_`
  passes.
- [ ] 4.2 A repository `<owner>/<name>` reads as
  `https://github.com/<owner>/<name>.git`, one that holds `://` as
  written, and any other is refused with exit 2; a `<set>` ending in
  `@beta` or `@stable` is that branch of the repository before the last
  `@`. Each command that reads a branch builds its `Remote` on a bare
  copy in a `tempfile` folder, removed as the run ends (design
  decisions 9 and 10). `compare` with a branch fetches it, reads it
  with `set_at` and names the stable set by the repository, the branch
  and the commit. `crates/weir/src/tests/schema.rs` holds one table
  test, `repositories_refused`, whose cases are the repositories of
  "Repositories refused", each answer's standard error compared with
  its expected words as text, and the test `githubs_repository`, which
  holds the address `boomdrivedev/schemas` reads as, and, each prefixed
  `compare_`, "The head of a remote's stable branch" and "A remote with
  no stable branch", over `file://` remotes. True when
  `devenv shell -- moon run weir:test-files -- tests::schema::repositories_refused`,
  `devenv shell -- moon run weir:test-files -- tests::schema::githubs_repository`
  and
  `devenv shell -- moon run weir:test-files -- tests::schema::compare_`
  pass.
- [ ] 4.3 `weir schema publish --repository <repository> --branch
  <beta|stable> --version <version> --digest <digest> --asked-by <who>
  <folder>` reads the folder's set and runs `publish` with the clock
  `OffsetDateTime::now_utc` and a lock's stale age of sixty seconds: it
  writes one line on standard output naming the commit and the version,
  or that the branch already holds the version, and exits 0; it writes
  each difference, each version not held on `beta`, or why the set,
  the ask or the write was refused on standard error and exits 1; a
  folder it cannot read and a fetch that fails exit 2 (design
  decisions 9 and 12). `crates/weir/src/tests/schema.rs` holds, each
  test prefixed `publish_`, over `file://` remotes, "A set published to
  beta", "The same set published again", "A stable version changed"
  and "A version that no beta set held". True when
  `devenv shell -- moon run weir:test-files -- tests::schema::publish_`
  passes.
- [ ] 4.4 `weir schema published --repository <repository> --branch
  <beta|stable>` fetches the branch, runs `published`, and writes the
  version and a line break on standard output and exits 0, writes
  nothing and exits 0 where the remote lacks the branch, names the
  commit on standard error and exits 1 where no publish made the head,
  and names a fetch that fails and exits 2.
  `crates/weir/src/tests/schema.rs` holds, each test prefixed
  `published_`, "The version a branch holds", "A branch the remote
  lacks", "A head that no publish made" and "A remote that cannot be
  fetched". True when
  `devenv shell -- moon run weir:test-files -- tests::schema::published_`
  passes.
- [ ] 4.5 The usage names the three commands, each with its options,
  and each command prints it and exits 2 where an option it needs or
  the folder is missing, an option it does not take is given, or the
  branch is neither `beta` nor `stable`, calling no remote.
  `crates/weir/src/tests/schema.rs` holds one table test,
  `set_commands_usage`, whose cases are those of "Options missing or
  not taken" and one for each other missing option, each answer's
  exit and standard error compared with its expected text. True when
  `devenv shell -- moon run weir:test-files -- tests::schema::set_commands_usage`
  passes.
- [ ] 4.6 `crates/weir/tests/cli/schema.rs` holds "A publish leaves its
  temporary folder as it found it": the built binary runs `weir schema
  publish` against a `file://` remote with `TMPDIR` naming an empty
  folder, set for the child alone, once landing a set and once refused,
  and the folder is empty after each run. True when
  `devenv shell -- moon run weir:test-files -- --test cli schema::a_publish_leaves_its_temporary_folder_as_it_found_it`
  passes.
- [ ] 4.7 `crates/weir/src/main.rs`'s crate doc and the docs of the new
  functions say what `compare`, `publish` and `published` do, naming
  `weir-checks-and-publishes-each-schema-set`, and that a push reaches
  the remote through git's credential helpers alone, naming
  `no-record-of-weirs-holds-a-secret`. `crates/weir/Cargo.toml`'s
  `description` names the three commands. True when
  `devenv shell -- moon run weir:lint weir:format root:lint-toml`
  passes.
