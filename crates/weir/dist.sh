#!/bin/sh
# The archive of the weir command line for <system>, which the family's
# jobs install on GitHub's Linux runners: `weir`, built for the system's
# static musl target, --release --locked, in the target folder the task
# names, and packed into crates/weir/dist/weir-<system>.tar.gz, the task's
# one output, which timber's publish takes from the cache entry the pool
# pushed.
#
# `cargo zigbuild` builds it: zig links the static binary, with the zig and
# the cargo-zigbuild that .prototools lists, on a host and on a pool set
# up by proto alike (the-linux-archives-build-with-zig-from-the-trees-pins).
# Before it builds, it fails unless the zig and the cargo-zigbuild it would
# run are those releases (tools-at-their-pinned-versions), since the pool
# runs this task alone and no other check holds its tools there.
#
# It builds an archive on a host of that system alone: it refuses a host
# of another system, naming both, and packs nothing. It fails unless the
# binary it built names its revision
# (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree) and
# asks for no program interpreter, so each archive is static.
#
# It follows sluice's crates/sluice/dist.sh, which timber's
# crates/timber/dist.sh copies, for the package weir and the two Linux
# systems alone: a fix to one goes to each. It builds no macOS archive:
# no macOS build of timber that timber-action takes can push one's cache
# entry to timber's store, so a version that declared it would be refused.
# The macOS archive comes back, built with `cargo build` and Apple's
# toolchain as sluice's is, when timber publishes that build.
#
# Usage: sh crates/weir/dist.sh x86_64-linux|aarch64-linux
set -eu

fail() {
  echo "dist: $*" >&2
  exit 1
}

system=${1:-}
case $system in
x86_64-linux) target=x86_64-unknown-linux-musl ;;
aarch64-linux) target=aarch64-unknown-linux-musl ;;
*)
  echo "usage: sh crates/weir/dist.sh x86_64-linux|aarch64-linux" >&2
  exit 2
  ;;
esac

# The host's system, as the archives name systems.
case "$(uname -s) $(uname -m)" in
"Darwin arm64") host=aarch64-darwin ;;
"Linux x86_64") host=x86_64-linux ;;
"Linux aarch64" | "Linux arm64") host=aarch64-linux ;;
*) host="$(uname -s) $(uname -m)" ;;
esac
[ "$host" = "$system" ] ||
  fail "the archive for $system is built on $system alone, and this host is $host; it packed nothing"

: "${CARGO_TARGET_DIR:?the task names its target folder}"

# The release .prototools lists for the tool named `$1`, as the file
# writes its name.
listed() {
  sed -n "s/^$1 *= *\"\(.*\)\"\$/\1/p" .prototools
}

# The zig and the cargo-zigbuild, held to the releases .prototools lists.
# cargo-zigbuild runs zig by its own path. Where proto's shim stands for
# zig on PATH, as on the pool, the shim run from a folder outside the tree
# finds no .prototools to read the release from: `zig env`, run here,
# names the listed zig's own file, which cargo-zigbuild is given. It is
# given no Python, since it would take a Python ziglang package before any
# zig. The cargo-zigbuild asked is the one `cargo zigbuild` runs: cargo
# finds a subcommand in its home's bin before PATH, where a host's own may
# stand in for the listed one.
zig_listed=$(listed zig)
zigbuild_listed=$(listed '"cargo:cargo-zigbuild"')
[ -n "$zig_listed" ] || fail ".prototools lists no zig; it packed nothing"
[ -n "$zigbuild_listed" ] || fail ".prototools lists no cargo-zigbuild; it packed nothing"

said=$(zig env 2>&1) || fail "zig did not answer zig env: $said"
zig=$(printf '%s\n' "$said" | sed -n 's/^ *\.zig_exe = "\(.*\)",$/\1/p')
[ -x "$zig" ] || fail "zig env names no zig_exe: $said"
said=$("$zig" version 2>&1) || fail "$zig did not answer zig version: $said"
[ "$said" = "$zig_listed" ] ||
  fail "zig is $said, where .prototools lists $zig_listed: $zig; it packed nothing"
CARGO_ZIGBUILD_ZIG_PATH=$zig
CARGO_ZIGBUILD_PYTHON_PATH=/dev/null/no-python
export CARGO_ZIGBUILD_ZIG_PATH CARGO_ZIGBUILD_PYTHON_PATH

zigbuild=${CARGO_HOME:-$HOME/.cargo}/bin/cargo-zigbuild
[ -e "$zigbuild" ] || zigbuild=cargo-zigbuild
said=$("$zigbuild" --version 2>&1) || fail "$zigbuild did not answer --version: $said"
[ "$said" = "cargo-zigbuild $zigbuild_listed" ] ||
  fail "cargo-zigbuild is ${said#cargo-zigbuild }, where .prototools lists $zigbuild_listed: $zigbuild; it packed nothing"

cargo zigbuild --release --locked -p weir --target "$target"
built=$CARGO_TARGET_DIR/$target/release

line=$("$built/weir" --version)
case $line in
"weir revision "*) ;;
*) fail "the weir it built says $line, where it names its revision; it packed nothing" ;;
esac
if readelf -l "$built/weir" | grep -q 'INTERP'; then
  fail "weir for $system is linked dynamically, where a Linux archive's binary is static; it packed nothing"
fi

mkdir -p crates/weir/dist
tar -czf "crates/weir/dist/weir-$system.tar.gz" -C "$built" weir
echo "dist: crates/weir/dist/weir-$system.tar.gz holds weir: $line"
