# Proposal

## New names

- `weir-git-tree`: the crate that a tool's build script calls to name the build by its files.
- The tree id: the id that git gives the whole of a checkout's tracked files, as they are on disk.
- `source-tree.sh`: the crate's script that prints the same id for a flake's source, inside a Nix build.
- `<TOOL>_TREE`: the variable that hands a build the tree id where the build has no git, such as `WEIR_TREE`.
- `weir-command`: the crate that holds the `weir` command line's code, so that the `weir` program holds only its build's id.

## Why

Two commits that hold the same files must give one build, and a program must say which files it was built from (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@ba6c7cf445c1`). Today each tool names a commit, by a build script of its own, and each commit compiles that tool's library and links its tests again with no line of code changed.

## What Changes

- weir gives one crate, `weir-git-tree`, that names a build by its files: the tree id that the build is given, else the one that git gives, else `unknown`, and never a commit. Changed files that are not committed count.
- The crate writes nothing in the checkout. It depends on no other package, so a tool takes it at the newest weir and leaves the rest of weir where it is.
- The crate holds `source-tree.sh`, with which a tool's Nix package gets the same id for its flake's source. It adds no input to the tool's flake.
- One test holds the two ids equal for one set of files, and one test holds that a program's bytes name no commit.
- **BREAKING**: `weir --version` says `weir <version>, tree <id>, built by <compiler> for <target>`, where the version is the one that its installer wrote in `weir.version` beside it. With no such file it says `weir tree <id>, built by …`. It said `weir revision <commit>, built by …`.
- **BREAKING**: a build of weir takes `WEIR_TREE` in place of `WEIR_REVISION`.
- `dist.sh` packs a `weir` only where its line names a tree id.
- The code of the `weir` command line moves to the library `weir-command`. A commit compiles the program's last small part again, and no library and no test of one. An edit of a document that is not committed compiles nothing.

## Capabilities

### New Capabilities

- `git-tree`: the tree id of a checkout and of a flake's source, what a build script gives its program from it, and when it runs again.

### Modified Capabilities

- `weir-command`: the version line names the installed version, the tree and the build, and the program alone holds the build's id.
- `command-archives`: an archive's binary names its tree.

## Impact

- New crates `crates/weir-git-tree` and `crates/weir-command`, each a moon project of its own. `crates/weir` keeps `main.rs`, `build.rs`, `dist.sh` and its cases.
- Whoever reads the line of `weir --version`, or gives a build `WEIR_REVISION`, changes with it. In this repository that is `dist.sh` alone.
- No other tool changes here. Each takes the crate in a change of its own; design.md says what that costs.
