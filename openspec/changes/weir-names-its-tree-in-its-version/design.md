# Design

## Context

See proposal.md for why. Each tool's program has a build script that asks git for the commit of HEAD, and a Nix package that hands it the flake's revision. Most of the tools hold the answer as a constant of their library. weir's own program does the same in `crates/weir/build.rs`, with its whole command line in one binary crate.

This design relies on these claims:

- `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@ba6c7cf445c1`: a program names the root tree of its checkout and its build, and its bytes hold no commit and no version.
- `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`: weir owns the one way to work the id out.
- `a-tool-reads-its-version-from-the-package-that-installed-it@cce86692bd49`: `<tool>.version` beside the executable, read as the tool runs.
- `no-file-of-a-tree-carries-a-version@1d042e055386`: the crates name no version, so Cargo shows them as `0.0.0`.
- `a-stores-build-is-a-digest-of-the-code-that-fills-its-tables@ea34c670557c`: a host tool names its stores' tables by its root tree and build. The value that a program hands its library serves there too.
- `a-test-tasks-key-changes-only-with-what-its-tests-read@97cf1ca4d38d`: no test reads this repository's HEAD, which is no input of its task.
- `a-gate-test-asserts-no-real-time-bound@c64dd66adb0a` and `a-change-times-its-gain-in-speed-before-and-after-in-one-run@18e37f501bf2`: the gain is timed here, and no test asserts a time.
- `each-part-is-a-moon-project@561ca40fb85c`, `logic-is-tested-as-units-and-few-tests-run-the-binary@719ad2373a73`, `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d` and `weirs-test-code-names-no-tool-either@eefaa714b65f`: the form of the crates and their tests.

It departs from one sentence. `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree` lists "a binary that prints a version" among what breaks it. `weir --version` prints the version that its installer wrote beside it, as the person approved for this work. The rule's reason holds: the bytes know no version, and one build stays the same whatever version it takes. The claim's sentence needs a new version that says so.

## Goals / Non-Goals

**Goals:**

- One id from a build script and from a Nix package, for one set of files.
- The least that a tool must add, in its manifest, its lock and its flake.
- A commit that compiles only a program's last small part, and an edit of a document that compiles nothing.

**Non-Goals:**

- A change in any other tool.
- A shared reader of `<tool>.version`. Where a tool reads its version is the tool's own, as today.
- A flake of weir's.
- Submodules and a flake's source that leaves tracked files out, by `export-ignore` or as a folder below the root. No tool has either.

## Decisions

### The crate is `weir-git-tree`, and a build script calls one function

git calls the whole of a commit's files its tree, and a developer knows the word. `weir-tree` is taken by the tree of a store's log.

```rust
// crates/<tool>/build.rs, whole
fn main() {
    weir_git_tree::stamp("WEIR", &["Cargo.toml", "Cargo.lock", "crates", "pack"]);
}
```

`stamp` gives the program `WEIR_TREE` and `WEIR_BUILD`, and tells Cargo what to watch. The paths are git pathspecs from the checkout's root, so a tool with documents among its code adds `:(exclude)*.md`. A tool whose build script does more, such as naming a folder to its tests, calls `stamp` beside it. The build line, `<rustc -V> for <target>`, is the same in each tool's script today, so it comes along.

- Not taken: only a function that gives the id. Each tool would keep its own copy of the lines for Cargo, which is where the speed is won or lost.

### The id comes from a copy of the checkout's index

1. Copy the checkout's index to a scratch folder under `OUT_DIR`, and give the copy the time of the original.
2. With `GIT_INDEX_FILE` naming the copy, `GIT_OBJECT_DIRECTORY` an empty scratch folder and `GIT_ALTERNATE_OBJECT_DIRECTORIES` the checkout's objects, run `git add --update` at the checkout's root, then `git write-tree`.

`write-tree` writes objects, so a copy of the index alone would still write into the checkout's git folder. The copy keeps the original's time because git trusts a file's size and time only where the file is older than the index: a newer copy would hide a change of the same length made in the same second. The copied index also holds what git knows of each unchanged file, so git reads only the changed ones. The two steps take about 0.04 s of processor time on weir's 2,193 files.

Git runs with the variables that name another checkout removed, and with the user's own configuration, since the checkout was written under it.

- Not taken: `git rev-parse HEAD^{tree}`, which misses each change that is not committed.
- Not taken: `git stash create`, which writes objects into the checkout and makes a commit.
- Not taken: working the id out in Rust. git does it already, and a second copy of its rules would drift.

### A Nix package runs a file of the crate, `source-tree.sh`

A tool's package adds this, and nothing else:

```nix
nativeBuildInputs = [ gitMinimal ];
preBuild = ''
  WEIR_TREE=$(sh "$cargoDeps/weir-git-tree-0.0.0/source-tree.sh" ${self})
  export WEIR_TREE
'';
```

`$cargoDeps` is the folder of vendored crates that `buildRustPackage` makes from `cargoLock`, which every tool's package uses. The crate is in it whole, at the revision that `Cargo.lock` names. So the build script and the script for Nix always come from one revision, with no second pin. `self` is the flake's whole source, also where the package builds from a part of it. The flake's source holds the tracked files alone, so the script adds each with `--force`, also one that `.gitignore` names. This was tried in Nix's sandbox with nixpkgs' `importCargoLock`, and gave the id that the checkout gave, with a changed file and a new one not added.

A function written in Nix must be read while Nix evaluates, before any crate is fetched. Each way to get one there costs a tool more:

| Way | What a tool adds |
|---|---|
| a file of the crate, run in the build (chosen) | `gitMinimal` and the three lines above |
| weir as an input with `flake = false` | the input, its entry in `flake.lock`, a second revision to keep equal to `Cargo.lock`'s, and the same in each flake that builds the tool's package from its source |
| `import` from the crate that Nix fetches | a build during evaluation, which `nix flake show` refuses and which needs a builder of each system that is evaluated |
| `builtins.fetchGit` at `Cargo.lock`'s revision | a clone of weir at each host's first evaluation, where most tools fetch by a file of hashes instead |

So the function is a script, and its argument is the flake's source.

### What it costs a tool to take this crate at the newest weir

Cargo takes one repository at two revisions as two sources, and builds from both. Tried with one crate of weir at an older revision and this one at a newer:

- `Cargo.toml`: one line under `[build-dependencies]`, with the newest revision.
- `Cargo.lock`: one line in the program's list of dependencies, and one entry of three lines. The crate has no dependency, so nothing follows it in, and its tests' packages stay out.
- The file of hashes for Nix: one entry, `weir-git-tree-0.0.0`, with its own revision and hash.
- A second fetch of weir's source, 17 MB on disk, for Cargo and for Nix.

A later move of the rest of weir to the same revision makes the two sources one again.

### Only the program's own crate holds the id

Cargo runs a build script for a package, and compiles every target of the package again once the script has run: its library, its program and each of its tests. So the id costs what its package holds. The rule for each tool has three parts:

1. The program is a package of its own that holds `main.rs` and `build.rs`. `main.rs` hands the id and the build to the library as values.
2. No library reads the id from its build, and no library's build script watches HEAD.
3. A test that asks the library for the id gives it one of its own.

A tool whose program and library share a package moves the program to a new one, and keeps the program's name. Cargo gives a test the path of a program only in the program's own package. So tests that start the program stay with the library and start an example of it, whose `main` hands the library a fixed id.

weir does this first. Its command line moves whole to `weir-command`, and `crates/weir` keeps `main.rs`, `build.rs`, `dist.sh` and one test, with `test = false` on the program:

```rust
fn main() -> ExitCode {
    weir_command::main(weir_command::Build {
        tree: env!("WEIR_TREE"),
        built_by: env!("WEIR_BUILD"),
    })
}
```

- Not taken: a file beside the program that holds the id, read as it runs. A copy of the program would lose its name, and the rule has the bytes hold it.
- Not taken: a build script that watches nothing and an id worked out as the program runs. The program would name the checkout's files now, and not those that it was built from.

### When the build script runs again

| What happens | The script | What compiles |
|---|---|---|
| an edit of a document, not committed | does not run | nothing |
| an edit of a file under the paths that `stamp` is given | runs | what the edit touches, and the program's last part, which links again in any case |
| a commit, a checkout or a reset | runs | the program's last part |
| `<NAME>_TREE` given another value | runs | the program's last part |

A move of HEAD is one file: git writes a line to HEAD's log at each. Where a checkout keeps no log, the script watches `HEAD` and the folder `refs`. Today's scripts watch the file of the branch, which is missing where git holds the branch packed, and a build that watches a missing file runs its script every time.

A program names the files as they were when its script last ran. One that was built before the last edit of a document names the tree without that edit, until the next commit or edit of code. A new file joins the id once it is added, at the next such run. A program built after its last commit, as each archive is, names the commit's tree.

A build that is found again by the files that its task reads names the tree that it was built from. So an archive after a commit of documents alone names the tree before it. That is what the rule asks, since it names the checkout that built it.

### The gain, measured

A throwaway prototype of this design, outside the place, was built in turns with the head that this change starts from, three rounds in one run. Each round gave the same counts. The tests are all those of weir's command line, built by `cargo test --no-run` and not run.

| | Before: compiled, linked | After: compiled, linked | Processor time before | After |
|---|---|---|---|---|
| a document edited, not committed: the program | 0, 0 | 0, 0 | about 0.2 s | about 0.2 s |
| a document edited, not committed: the tests | 0, 0 | 0, 0 | about 0.2 s | about 0.2 s |
| a commit of a document alone: the program | 1, 1 | 1, 1 | about 1.5 s | about 1.3 s |
| a commit of a document alone: the tests | 4, 4 | 3, 3 | about 4.3 s | about 1.9 s |

The counts are what a busy computer does not change. The processor time is the user's and the system's together, by `/usr/bin/time -l`, and it is rough: the computer was busy, with a load of about 70.

Before, the four are the program, the tests of its whole command line, the tests that start it and the example host. After, the three all belong to `crates/weir`: the program of a few lines, its one test, and an empty test program that Cargo makes of `main.rs`. No library and no test of one is compiled. The manifest sets `test = false` for the program, which the prototype did not, so the last of the three should go too.

weir gains little on its program, since its other crates were packages of their own already. A tool whose library shares a package with its program compiles that whole library, and links each of that package's tests, at each commit today.

### The version line

`weir 0.31.0, tree <id>, built by <compiler> for <target>` where `weir.version` stands beside the executable, and `weir tree <id>, built by …` where it does not. The library reads the file through every link, and takes its one line where `weir_resident::version::Version` reads it, by `semver` and with no build metadata, so weir reads a version in one way. The command line depends on that crate already. A file that gives no version is the same as none, as the claim has it.

`dist.sh` builds where no installer has been, so its line has no version. It asks for 40 hexadecimal digits, since `weir tree unknown` would pass a check of the first words, and names no files.

### The tests

- One test holds the two ids equal. `nix flake prefetch` copies a scratch checkout as a flake's source into a store in the test's own folder, with `--store local?root=<folder>`. So it needs no daemon, which the gate's sandbox denies, and no network. One such copy took about 0.1 s of processor time, and the script less. It takes three copies: an executable file, a link and an ignored file that git tracks are in the checkout at each.
- One test holds that a program's bytes name no commit. It compiles a program of a few lines with one call of `rustc`, at a scratch checkout with fixed dates, so its commit is the same at each run. A test of weir's own program would read HEAD, which is no input of its task. A short id of a new commit would also stand in a large program by chance, now and then.

## Risks / Trade-offs

- [A development build names a tree without the last edit of a document] → Its code is the same. The next commit names it.
- [A tracked file that a program reads lies outside the paths that `stamp` is given] → The id is late until the next commit. weir gives the paths of its component, which hold every file that it is built from.
- [Each Nix build of a tool runs again at a change of any tracked file] → That is the accepted rule's own cost, and Cargo's builds are spared it.
- [nixpkgs changes the layout of `$cargoDeps`] → The package's build fails at the missing file, and gives no wrong id.
- [Whoever reads `weir revision`] → `dist.sh` is the one reader in this repository, and it moves in this change.

## Migration Plan

The crate lands with weir's own use of it. Each tool then takes it in a change of its own: the program's package first, which can land alone, then `stamp` and the package's lines for Nix. Going back is a revert, since nothing is stored.
