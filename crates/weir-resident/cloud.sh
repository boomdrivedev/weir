#!/bin/sh
# The proof of weir-resident against the cloud, run locally (store-sync, "A
# note reaches a second host through the store's object"). It serves the
# cloud's local stage from a checkout of the cloud by the command that
# WEIR_RESIDENT_SERVE holds, runs the crate's ignored tests of
# tests/cloud.rs against it, and on exit, whether they passed or not, ends
# the server by the command that WEIR_RESIDENT_STOP holds and removes its
# scratch folder.
#
#   WEIR_RESIDENT_CLOUD_TREE=<checkout> \
#     WEIR_RESIDENT_WORD=<statement-prefix> \
#     WEIR_RESIDENT_SCHEME=<auth-scheme> \
#     WEIR_RESIDENT_SERVE=<command> WEIR_RESIDENT_STOP=<command> \
#     sh crates/weir-resident/cloud.sh
#
# Each command runs in the checkout, with WEIR_RESIDENT_PORT, a port free
# on this machine that the stage serves on, and WEIR_RESIDENT_SCRATCH, a
# folder the command may write in. The serve command returns once the
# stage answers, and the stage it serves keeps nothing of an earlier run.
# packages/make-drives then makes a drive for each test on it, by the
# checkout's own signer. The checkout's tools and the call labels (the statement
# prefix and the auth scheme) come from the environment, so the script
# names neither. The task `resident:cloud` runs this script.
#
# Two tests have a store written by an earlier weir, from before host.toml
# listed a drive's stores. The script takes that revision's tree from this
# repository's history, builds
# tests/old_weir/writer.rs there as an example of its weir-resident, in
# target/old-weir, and names the program in WEIR_RESIDENT_OLD_WRITER.
set -eu

say() {
  echo "cloud: $*" >&2
}

missing=
[ -n "${WEIR_RESIDENT_CLOUD_TREE:-}" ] || missing="$missing WEIR_RESIDENT_CLOUD_TREE"
[ -n "${WEIR_RESIDENT_WORD:-}" ] || missing="$missing WEIR_RESIDENT_WORD"
[ -n "${WEIR_RESIDENT_SCHEME:-}" ] || missing="$missing WEIR_RESIDENT_SCHEME"
[ -n "${WEIR_RESIDENT_SERVE:-}" ] || missing="$missing WEIR_RESIDENT_SERVE"
[ -n "${WEIR_RESIDENT_STOP:-}" ] || missing="$missing WEIR_RESIDENT_STOP"
if [ -n "$missing" ]; then
  say "${missing# } not set: the script takes a checkout of the cloud, the calls' word and scheme, and the commands that serve and stop the cloud's local stage"
  exit 2
fi
tree=$(cd "$WEIR_RESIDENT_CLOUD_TREE" && pwd -P)
root=$(cd "$(dirname "$0")/../.." && pwd -P)

# A port free on this machine, which the stage holds strictly.
port=$(node -e '
const server = require("node:net").createServer();
server.listen(0, "127.0.0.1", () => {
  console.log(server.address().port);
  server.close();
});
')

scratch=$(mktemp -d)
WEIR_RESIDENT_PORT=$port
WEIR_RESIDENT_SCRATCH=$scratch
export WEIR_RESIDENT_PORT WEIR_RESIDENT_SCRATCH

# Runs the command `$1` in the checkout. The task that runs this script
# sets moon's variables of weir's workspace, which the checkout's own moon
# would read as its own.
in_tree() {
  (
    cd "$tree"
    for name in $(env | sed -n 's/^\(MOON_[A-Za-z0-9_]*\)=.*/\1/p'); do
      unset "$name"
    done
    sh -c "$1"
  )
}

stop() {
  in_tree "$WEIR_RESIDENT_STOP" || true
  rm -rf "$scratch"
}
trap stop EXIT
trap 'exit 130' INT TERM

# The last revision of weir that hosts ran before the lists.
old=e11092127c0bb0e299916b708240f92cf3fd63b6
say "building the writer of weir at $old"
mkdir "$scratch/old-weir"
git -C "$root" archive -o "$scratch/old-weir.tar" "$old"
tar -x -f "$scratch/old-weir.tar" -C "$scratch/old-weir"
mkdir -p "$scratch/old-weir/crates/weir-resident/examples"
cp "$root/crates/weir-resident/tests/old_weir/writer.rs" \
  "$scratch/old-weir/crates/weir-resident/examples/old-weir-writer.rs"
# That tree names no toolchain for rustup, so it builds with this one's.
cp "$root/rust-toolchain.toml" "$scratch/old-weir/"
(
  cd "$scratch/old-weir"
  CARGO_TARGET_DIR="$root/target/old-weir" \
    cargo build --quiet --locked -p weir-resident --example old-weir-writer
)
WEIR_RESIDENT_OLD_WRITER=$root/target/old-weir/debug/examples/old-weir-writer
export WEIR_RESIDENT_OLD_WRITER

say "serving the cloud of $tree at http://localhost:$port"
in_tree "$WEIR_RESIDENT_SERVE"

# One drive for each ignored test.
count=$(grep -c '^#\[ignore' "$root/crates/weir-resident/tests/cloud.rs")
WEIR_RESIDENT_DRIVES=$(node "$root/packages/make-drives/src/main.ts" "$tree" "http://localhost:$port" "$count")
export WEIR_RESIDENT_DRIVES

cd "$root"
WEIR_RESIDENT_ORIGIN=http://localhost:$port \
  cargo test -p weir-resident --test cloud -- --ignored
