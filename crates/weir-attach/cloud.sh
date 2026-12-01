#!/bin/sh
# The proof of weir-attach against the cloud, run locally. It serves the
# cloud's local stage from a checkout of the cloud by the command that
# WEIR_ATTACH_SERVE holds, runs the crate's ignored tests of
# tests/cloud.rs against it, and on exit, whether they passed or not, ends
# the server by the command that WEIR_ATTACH_STOP holds and removes its
# scratch folder.
#
#   WEIR_ATTACH_CLOUD_TREE=<checkout> WEIR_ATTACH_WORD=<word> \
#     WEIR_ATTACH_SCHEME=<scheme> WEIR_ATTACH_SERVE=<command> \
#     WEIR_ATTACH_STOP=<command> sh crates/weir-attach/cloud.sh
#
# Each command runs in the checkout, with WEIR_ATTACH_PORT, a port free
# on this machine that the stage serves on, and WEIR_ATTACH_SCRATCH, a
# folder the command may write in. The serve command returns once the
# stage answers. The checkout's tools, and the calls' word and scheme, come
# from the environment, so the script names neither. `attach:cloud` runs
# it.
set -eu

say() {
  echo "cloud: $*" >&2
}

missing=
[ -n "${WEIR_ATTACH_CLOUD_TREE:-}" ] || missing="$missing WEIR_ATTACH_CLOUD_TREE"
[ -n "${WEIR_ATTACH_WORD:-}" ] || missing="$missing WEIR_ATTACH_WORD"
[ -n "${WEIR_ATTACH_SCHEME:-}" ] || missing="$missing WEIR_ATTACH_SCHEME"
[ -n "${WEIR_ATTACH_SERVE:-}" ] || missing="$missing WEIR_ATTACH_SERVE"
[ -n "${WEIR_ATTACH_STOP:-}" ] || missing="$missing WEIR_ATTACH_STOP"
if [ -n "$missing" ]; then
  say "${missing# } not set: the script takes a checkout of the cloud, the calls' word and scheme, and the commands that serve and stop the cloud's local stage"
  exit 2
fi
tree=$(cd "$WEIR_ATTACH_CLOUD_TREE" && pwd -P)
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
WEIR_ATTACH_PORT=$port
WEIR_ATTACH_SCRATCH=$scratch
export WEIR_ATTACH_PORT WEIR_ATTACH_SCRATCH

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
  in_tree "$WEIR_ATTACH_STOP" || true
  rm -rf "$scratch"
}
trap stop EXIT
trap 'exit 130' INT TERM

say "serving the cloud of $tree at http://localhost:$port"
in_tree "$WEIR_ATTACH_SERVE"

cd "$root"
WEIR_ATTACH_ORIGIN=http://localhost:$port \
  cargo test -p weir-attach --test cloud -- --ignored
