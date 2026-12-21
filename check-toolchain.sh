#!/bin/sh
# Every Rust tool the gate runs is the build .prototools pins, node and
# pnpm the releases it pins, and cargo-deny the release devenv.nix pins, on
# every host (tools-at-their-pinned-versions). Each pin is read from the
# one file that names it: rustc, cargo, clippy-driver and rustfmt on PATH
# must each be the Rust build, and node, pnpm and cargo-deny on PATH each
# its release. rust-toolchain.toml names the same Rust, with its target
# wasm32-unknown-unknown and the Linux archives' two musl targets, and zig
# and cargo-zigbuild, which build those archives, are the releases
# .prototools lists. A tool missing, or found in another toolchain, a
# runner's rustup default or the host's own node say, fails here, named
# with what was found, rather than holding the tree to another version's
# rules.
set -eu

fail() {
  echo "check-toolchain: $*" >&2
  exit 1
}

pin=$(sed -n 's/^rust *= *"\(.*\)"$/\1/p' .prototools)
[ -n "$pin" ] || fail ".prototools pins no rust"
# rust-toolchain.toml, which rustup reads anywhere in the tree, names the
# same release.
channel=$(sed -n 's/^channel *= *"\(.*\)"$/\1/p' rust-toolchain.toml)
[ "$channel" = "$pin" ] || fail "rust-toolchain.toml names ${channel:-no channel}, where .prototools pins $pin"

# A tool the pinned toolchain lacks, with the component that brings it.
missing() {
  fail "$1 is missing: add it to the pinned toolchain, rustup component add --toolchain $pin $2"
}

# Where PATH finds a tool, or missing.
on_path() {
  command -v "$1" 2>/dev/null || missing "$1" "$2"
}

rustc_path=$(on_path rustc rustc)
rustc=$(rustc -vV 2>/dev/null) || missing rustc rustc
release=$(printf '%s\n' "$rustc" | sed -n 's/^release: //p')
[ "$release" = "$pin" ] || fail "rustc at $rustc_path is ${release:-no release}, not $pin"

# The pinned toolchain's own tools lie beside its rustc: one it lacks is
# missing, whatever a later PATH entry offers in its place.
bin="$(rustc --print sysroot)/bin"
for tool in cargo:cargo clippy-driver:clippy rustfmt:rustfmt; do
  [ -x "$bin/${tool%%:*}" ] || missing "${tool%%:*}" "${tool#*:}"
done

cargo_path=$(on_path cargo cargo)
release=$(cargo -vV 2>/dev/null | sed -n 's/^release: //p')
[ "$release" = "$pin" ] || fail "cargo at $cargo_path is ${release:-no release}, not $pin"

# clippy-driver and rustfmt carry the commit of the rustc they ship with.
commit=$(printf '%s\n' "$rustc" | sed -n 's/^commit-hash: \(.\{9\}\).*/\1/p')
same() {
  path=$(on_path "$1" "$2")
  version=$("$1" --version 2>/dev/null) || missing "$1" "$2"
  case $version in
  *"($commit"*) ;;
  *) fail "$1 at $path is $version, not $pin's" ;;
  esac
}
same clippy-driver clippy
same rustfmt rustfmt
echo "rustc, cargo, clippy-driver and rustfmt are $pin"

# The pinned Rust builds weir-drive-id for wasm32-unknown-unknown, where
# Rollway's brief crate checks a drive's id in the cloud
# (rollway-composes-each-planning-brief-in-one-crate-that-the-host-and-the-cloud-run),
# and weir-tree, whose tree timber's page and Boom's judge run there.
rustup target list --installed | grep -qx wasm32-unknown-unknown ||
  fail "the pinned Rust $pin has no target wasm32-unknown-unknown: run rustup toolchain install"
echo "rust $pin has the target wasm32-unknown-unknown"

# The Linux archives are static, against musl (crates/weir/dist.sh):
# rust-toolchain.toml lists both targets, so rustup installs them beside
# the toolchain, on the pool's runner that builds an archive as on a host.
# The list is read from its key to its closing bracket, on one line or on
# the several taplo gives it.
targets=$(sed -n '/^targets *=/,/\]/p' rust-toolchain.toml)
for target in x86_64-unknown-linux-musl aarch64-unknown-linux-musl; do
  case $targets in
  *"\"$target\""*) ;;
  *) fail "rust-toolchain.toml lists no target $target, which a Linux archive is built for" ;;
  esac
done
echo "rust-toolchain.toml lists the Linux archives' musl targets"

# zig and cargo-zigbuild, which link the Linux archives on a host and on
# the pool alike, are the releases .prototools lists
# (the-linux-archives-build-with-zig-from-the-trees-pins). The
# cargo-zigbuild asked is the one `cargo zigbuild` runs: cargo finds a
# subcommand in its home's bin before PATH, so a host's own there would
# stand in for the listed one.
listed() {
  sed -n "s/^$1 *= *\"\(.*\)\"\$/\1/p" .prototools
}
zig=$(listed zig)
[ -n "$zig" ] || fail ".prototools lists no zig"
found=$(command -v zig 2>/dev/null) || fail "zig is missing from PATH, not $zig"
said=$(zig version 2>&1) || fail "zig at $found did not answer zig version: $said"
[ "$said" = "$zig" ] || fail "zig at $found is $said, where .prototools lists $zig"
zigbuild=$(listed '"cargo:cargo-zigbuild"')
[ -n "$zigbuild" ] || fail ".prototools lists no cargo-zigbuild"
found=${CARGO_HOME:-$HOME/.cargo}/bin/cargo-zigbuild
[ -e "$found" ] || found=$(command -v cargo-zigbuild 2>/dev/null) ||
  fail "cargo-zigbuild is missing from cargo's home and PATH, not $zigbuild"
said=$("$found" --version 2>&1) || fail "cargo-zigbuild at $found did not answer --version: $said"
[ "$said" = "cargo-zigbuild $zigbuild" ] ||
  fail "cargo-zigbuild at $found is ${said#cargo-zigbuild }, where .prototools lists $zigbuild"
echo "zig is $zig and cargo-zigbuild is $zigbuild"

# node and pnpm, each the release .prototools pins: missing, or another
# release, fails naming what PATH found.
release() {
  want=$(sed -n "s/^$1 *= *\"\(.*\)\"$/\1/p" .prototools)
  [ -n "$want" ] || fail ".prototools pins no $1"
  found=$(command -v "$1" 2>/dev/null) || fail "$1 is missing from PATH, not $want"
  said=$("$1" --version 2>&1) || fail "$1 at $found did not say its version: $said"
  [ "${said#v}" = "$want" ] || fail "$1 at $found is $said, not $want"
  echo "$1 is $want"
}
release node
release pnpm

# cargo-deny, which root:lint-licenses runs, the release devenv.nix pins:
# moon puts ~/.cargo/bin first on a task's PATH, where a host's own
# cargo-deny would be found before the shell's.
want=$(sed -n 's/^ *cargoDenyVersion = "\(.*\)";$/\1/p' devenv.nix)
[ -n "$want" ] || fail "devenv.nix pins no cargo-deny"
found=$(command -v cargo-deny 2>/dev/null) || fail "cargo-deny is missing from PATH, not $want"
said=$(cargo deny --version 2>&1) || fail "cargo-deny at $found did not say its version: $said"
[ "$said" = "cargo-deny $want" ] || fail "cargo-deny at $found is $said, not $want"
echo "cargo-deny is $want"
