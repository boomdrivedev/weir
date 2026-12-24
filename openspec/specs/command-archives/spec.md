# command-archives Specification

## Purpose
The archive of the `weir` command line for each Linux system that the family's jobs run on and for a Mac: how it is built, the tools it is built with, the checks that each archive passes, the cases that hold its script and the moon task that makes it.

## Requirements

### Requirement: An archive of weir for each system

`sh crates/weir/dist.sh <system>`, for `x86_64-linux`, `aarch64-linux` or `aarch64-darwin`, SHALL build `weir` with `--release --locked` for the system's target, `x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl` or `aarch64-apple-darwin`, in the folder that `CARGO_TARGET_DIR` names, and pack the one binary `weir`, and no other file, into `crates/weir/dist/weir-<system>.tar.gz`. It SHALL refuse any other system with its usage, exit 2 and pack nothing.

#### Scenario: An x86_64 Linux archive

- **WHEN** `weir:dist-cases` runs `dist.sh x86_64-linux` over the case `an-x86_64-linux-archive`, on a host that `uname` names `Linux x86_64`
- **THEN** its answer holds the one cargo command, `cargo zigbuild --release --locked -p weir --target x86_64-unknown-linux-musl`, an archive that holds `weir` alone and the line that names the archive and the binary's tree, and exits 0

#### Scenario: An arm64 Linux archive

- **WHEN** `weir:dist-cases` runs `dist.sh aarch64-linux` over the case `an-aarch64-linux-archive`, on a host that `uname` names `Linux aarch64`
- **THEN** its answer holds the one cargo command, `cargo zigbuild --release --locked -p weir --target aarch64-unknown-linux-musl`, and an archive that holds `weir` alone, and exits 0

#### Scenario: A macOS archive

- **WHEN** `weir:dist-cases` runs `dist.sh aarch64-darwin` over the case `an-aarch64-darwin-archive`, on a host that `uname` names `Darwin arm64`
- **THEN** its answer holds the one cargo command, `cargo zigbuild --release --locked -p weir --target aarch64-apple-darwin`, and an archive that holds `weir` alone, and exits 0

#### Scenario: A system it does not build

- **WHEN** `weir:dist-cases` runs `dist.sh x86_64-darwin` over the case `a-system-it-does-not-build`
- **THEN** its answer is the usage, which names `x86_64-linux`, `aarch64-linux` and `aarch64-darwin`, with no cargo command and no archive, and exits 2

### Requirement: An archive is built on its own system alone

`dist.sh` SHALL build the archive for a system only on a host of that system, as `uname -s` and `uname -m` name it. On a host of another system it SHALL fail, naming both systems, before it runs any cargo, and pack nothing.

#### Scenario: A host of another system

- **WHEN** `weir:dist-cases` runs `dist.sh x86_64-linux` over the case `a-host-of-another-system`, on a host that `uname` names `Darwin arm64`
- **THEN** its answer names `x86_64-linux` and `aarch64-darwin`, holds no cargo command and no archive, and exits 1

#### Scenario: A macOS archive on a Linux host

- **WHEN** `weir:dist-cases` runs `dist.sh aarch64-darwin` over the case `a-macos-archive-on-a-linux-host`, on a host that `uname` names `Linux x86_64`
- **THEN** its answer names `aarch64-darwin` and `x86_64-linux`, holds no cargo command and no archive, and exits 1

### Requirement: The archives build with the zig and cargo-zigbuild that .prototools lists

`dist.sh` SHALL build each archive with `cargo zigbuild`, given the zig that `zig env` names. Before it builds, it SHALL fail, naming both releases, running no cargo and packing nothing, unless `.prototools` lists zig and cargo-zigbuild, and the zig and the cargo-zigbuild that `cargo zigbuild` would run, the one in cargo's home before the one on `PATH`, are the listed releases (`the-linux-archives-build-with-zig-from-the-trees-pins@ec57965d6bd8`).

#### Scenario: The zig that cargo-zigbuild is given

- **WHEN** `weir:dist-cases` runs `dist.sh x86_64-linux` over the case `an-x86_64-linux-archive`
- **THEN** its answer says that cargo ran with `CARGO_ZIGBUILD_ZIG_PATH` naming the zig that `zig env` names

#### Scenario: A zig other than the one listed

- **WHEN** `weir:dist-cases` runs `dist.sh x86_64-linux` over the case `a-zig-other-than-the-one-listed`, whose zig answers `0.16.0` where `.prototools` lists `0.17.1`
- **THEN** its answer names both releases, holds no cargo command and no archive, and exits 1

#### Scenario: A cargo-zigbuild in cargo's home other than the one listed

- **WHEN** `weir:dist-cases` runs `dist.sh x86_64-linux` over the case `a-cargo-zigbuild-other-than-the-one-listed`, whose cargo's home holds cargo-zigbuild `0.23.0` and whose `PATH` holds the listed `0.24.1`
- **THEN** its answer names `0.23.0` and `0.24.1`, holds no cargo command and no archive, and exits 1

#### Scenario: No zig listed

- **WHEN** `weir:dist-cases` runs `dist.sh x86_64-linux` over the case `no-zig-listed`, whose `.prototools` lists no zig
- **THEN** its answer says that `.prototools` lists no zig, holds no cargo command and no archive, and exits 1

### Requirement: Each kind of answer of dist.sh is one case

`weir:dist-cases` SHALL run `dist.sh` over each case of `crates/weir/dist-cases/`, in a scratch tree with stand-ins for `uname`, `zig`, `cargo`, `cargo-zigbuild`, `readelf` and `otool` that the case's `case.toml` sets, and SHALL compare each answer, the script's output, each command a stand-in ran, the archive's files and the exit, with the case's `said.txt` byte for byte, failing where any differs or where it finds no case (`wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`).

#### Scenario: Every case holds

- **WHEN** `weir:dist-cases` runs over the tree's `dist.sh` and its cases
- **THEN** it passes, saying how many cases hold

#### Scenario: A case whose answer differs

- **WHEN** a case's `said.txt` differs from the answer that `dist.sh` gives over it
- **THEN** `weir:dist-cases` names the case, shows the difference and exits 1

### Requirement: A moon task builds each archive

`weir:dist-x86_64-linux`, `weir:dist-aarch64-linux` and `weir:dist-aarch64-darwin` SHALL each run `sh crates/weir/dist.sh <system>` from the workspace's root with `CARGO_TARGET_DIR` set to `target/dist`, declare `crates/weir/dist/weir-<system>.tar.gz` as their one output, and take as inputs only files under the paths of weir's component, so each landing that changes a version builds the archives again (`a-components-paths-hold-every-file-its-release-is-built-from@bffd7b8b4ee9`).

#### Scenario: The pool builds an archive

- **WHEN** the pool runs `weir:dist-x86_64-linux` for a candidate on a `linux-x64` runner
- **THEN** the task passes, and moon keeps `crates/weir/dist/weir-x86_64-linux.tar.gz` as its output

#### Scenario: The pool's Mac builds the macOS archive

- **WHEN** the pool runs `weir:dist-aarch64-darwin` for a candidate on a `pool-macos-arm64` runner, GitHub's `macos-15`
- **THEN** the task passes, and moon keeps `crates/weir/dist/weir-aarch64-darwin.tar.gz` as its output

### Requirement: The toolchain pins the archives' tools

`.prototools` SHALL list zig `0.17.1` and cargo-zigbuild `0.24.1`, the releases that sluice and timber list, and `rust-toolchain.toml` SHALL name the channel that `.prototools` pins for `rust` and list the targets `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`; the target `aarch64-apple-darwin` is the building Mac's own, which rustup installs with the toolchain (`tools-at-their-pinned-versions@274efe1244ff`).

#### Scenario: A pool installs the pins

- **WHEN** a pool set up by proto alone installs what `.prototools` lists, and runs `weir:dist-x86_64-linux`
- **THEN** `dist.sh` finds zig `0.17.1` and cargo-zigbuild `0.24.1`, and rustup the musl targets that `rust-toolchain.toml` lists

### Requirement: Each archive's binary names its tree and needs no library but its system's

`dist.sh` SHALL fail, packing nothing, where the `weir` it built answers `--version` with a line that does not begin `weir tree ` and a tree id of 40 hexadecimal digits, where a Linux binary's program headers ask for a program interpreter, or where a macOS binary links a library outside `/usr/lib` and `/System`. So each binary names its tree, and needs no library but its system's (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@ba6c7cf445c1`).

#### Scenario: A binary linked dynamically

- **WHEN** `weir:dist-cases` runs `dist.sh x86_64-linux` over the case `a-binary-linked-dynamically`, whose `readelf` shows an `INTERP` header
- **THEN** its answer says that `weir` for `x86_64-linux` is linked dynamically, holds no archive, and exits 1

#### Scenario: A macOS binary that links outside the system

- **WHEN** `weir:dist-cases` runs `dist.sh aarch64-darwin` over the case `a-macos-binary-that-links-outside-the-system`, whose `otool` shows a library under `/nix/store` and one under `/opt/homebrew` beside the system's own
- **THEN** its answer names the two libraries, holds no archive, and exits 1

#### Scenario: A binary that names no tree

- **WHEN** `weir:dist-cases` runs `dist.sh x86_64-linux` over the case `a-binary-that-names-no-tree`, whose built `weir` answers `weir 0.1.0`
- **THEN** its answer names that line, holds no archive, and exits 1

#### Scenario: A binary built outside a checkout

- **WHEN** `weir:dist-cases` runs `dist.sh x86_64-linux` over the case `a-binary-whose-tree-is-unknown`, whose built `weir` answers `weir tree unknown, built by dist-cases`
- **THEN** its answer names that line, holds no archive, and exits 1
