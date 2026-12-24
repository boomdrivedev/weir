# Spec Delta

## REMOVED Requirements

### Requirement: weir names its revision and its build, never a version
**Reason**: A build is named by its files and not by its commit, and the line also gives the version that the installer wrote.
**Migration**: Read `tree <id>` where the line said `revision <commit>`, and give a build `WEIR_TREE` in place of `WEIR_REVISION`. `git log --all --format='%H %T'` lists the commits that hold a tree.

## ADDED Requirements

### Requirement: weir names its installed version, its tree and its build

`weir --version` and `weir -V` SHALL print one line, `weir <version>, tree <id>, built by <compiler> for <target>`, and exit 0. `<version>` SHALL be the one that `weir.version` gives in the folder of the executable, read as weir runs and through every link; where none is given the line SHALL be `weir tree <id>, built by <compiler> for <target>`. `<id>` SHALL be the build's tree id, or `unknown`, as the spec `git-tree` gives it from `WEIR_TREE`. The binary itself SHALL hold no version.

#### Scenario: The version line
- **WHEN** `weir --version` runs with no `weir.version` beside it
- **THEN** it prints `weir tree <id>, built by rustc <release> for <target>` and a newline, exits 0, and the line holds no `0.0.0`

#### Scenario: An installed weir
- **WHEN** the file `weir.version` beside the executable holds `0.31.0-bolt.reads-its-store.2` and a newline, and weir is run through a link in another folder
- **THEN** the line begins `weir 0.31.0-bolt.reads-its-store.2, tree <id>, built by `

#### Scenario: A file that gives no version
- **WHEN** `weir.version` is empty, holds `v0.31.0`, holds a version with build metadata, or holds two lines
- **THEN** the line begins `weir tree <id>, built by `

#### Scenario: The short flag
- **WHEN** `weir -V` runs
- **THEN** it prints the line that `weir --version` prints

### Requirement: The weir program alone holds its build's id

The package `weir` SHALL hold the program alone: it takes its tree id and its build from its build script, and hands them as values to the library that holds the command line. No other package of the workspace SHALL depend on `weir-git-tree`, so a commit compiles no library again. A test of the library SHALL give it an id of the test's own.

#### Scenario: Who takes the crate
- **WHEN** the manifest of each crate of the workspace is read
- **THEN** `crates/weir` alone names `weir-git-tree`, as a build dependency

#### Scenario: The library given an id
- **WHEN** the library's version line is asked for with the tree id `4b825dc642cb6eb9a060e54bf8d69288fbee4904` and the build `rustc 0.0.0 for a-test`
- **THEN** it gives `weir tree 4b825dc642cb6eb9a060e54bf8d69288fbee4904, built by rustc 0.0.0 for a-test`
