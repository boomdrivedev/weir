# Spec Delta

## MODIFIED Requirements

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

## REMOVED Requirements

### Requirement: Each archive's binary names its revision and needs no library but its system's
**Reason**: `weir` names its tree in place of a revision.
**Migration**: The requirement "Each archive's binary names its tree and needs no library but its system's" takes its place, with each other check as it was.

## ADDED Requirements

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
