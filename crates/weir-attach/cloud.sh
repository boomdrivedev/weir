#!/bin/sh
# Tests weir-attach against the real cloud, run on this machine. It starts
# the cloud's local stage from a checkout of the cloud with the command in
# WEIR_ATTACH_SERVE, runs the crate's ignored tests in tests/cloud.rs
# against it, and on exit, pass or fail, stops the server with the command
# in WEIR_ATTACH_STOP and removes its scratch folder.
#
#   WEIR_ATTACH_CLOUD_TREE=<checkout> WEIR_ATTACH_WORD=<statement-prefix> \
#     WEIR_ATTACH_SCHEME=<auth-scheme> WEIR_ATTACH_SERVE=<command> \
#     WEIR_ATTACH_STOP=<command> sh crates/weir-attach/cloud.sh
#
# Each command runs in the checkout with two variables set:
# WEIR_ATTACH_PORT, a free port on this machine for the stage to serve on,
# and WEIR_ATTACH_SCRATCH, a folder the command may write in. The serve
# command returns once the stage answers, and the stage it serves keeps
# nothing of an earlier run. packages/make-drives then makes a drive for
# each test on it, by the checkout's own signer. The checkout's tools and the
# call labels (the statement prefix and the auth scheme) come from the
# environment, so the script names neither. The task `attach:cloud` runs
# this script.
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

# A free port on this machine. The stage must serve on exactly this port.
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

# Runs the command `$1` in the checkout, with moon's variables unset: the
# task that runs this script sets them for weir's workspace, and the
# checkout's own moon would otherwise take them as its own.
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

# One drive for each ignored test.
count=$(grep -c '^#\[ignore' "$root/crates/weir-attach/tests/cloud.rs")
WEIR_ATTACH_DRIVES=$(node "$root/packages/make-drives/src/main.ts" "$tree" "http://localhost:$port" "$count")
export WEIR_ATTACH_DRIVES

cd "$root"
WEIR_ATTACH_ORIGIN=http://localhost:$port \
  cargo test -p weir-attach --test cloud -- --ignored
