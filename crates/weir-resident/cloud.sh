#!/bin/sh
# The proof of weir-resident against the cloud's Worker, run locally (design
# 12). It serves the Worker in its local stage from a checkout of the
# cloud by the cloud's own preview task, which needs no credential and
# makes nothing in a cloud, runs the crate's ignored tests of tests/cloud.rs
# against it, and on exit, whether they passed or not, ends the server by
# the stop script the preview wrote and removes its scratch folder.
#
#   WEIR_RESIDENT_CLOUD_TREE=<checkout> WEIR_RESIDENT_WORD=<word> \
#     WEIR_RESIDENT_SCHEME=<scheme> sh crates/weir-resident/cloud.sh
#
# The calls' word and scheme come from the environment, so the script names
# no tool. `resident:cloud` runs it.
set -eu

say() {
  echo "cloud: $*" >&2
}

missing=
[ -n "${WEIR_RESIDENT_CLOUD_TREE:-}" ] || missing="$missing WEIR_RESIDENT_CLOUD_TREE"
[ -n "${WEIR_RESIDENT_WORD:-}" ] || missing="$missing WEIR_RESIDENT_WORD"
[ -n "${WEIR_RESIDENT_SCHEME:-}" ] || missing="$missing WEIR_RESIDENT_SCHEME"
if [ -n "$missing" ]; then
  say "${missing# } not set: the script takes a checkout of the cloud and the calls' word and scheme"
  exit 2
fi
tree=$(cd "$WEIR_RESIDENT_CLOUD_TREE" && pwd -P)
root=$(cd "$(dirname "$0")/../.." && pwd -P)

# A port free on this machine, which the preview holds strictly.
port=$(node -e '
const server = require("node:net").createServer();
server.listen(0, "127.0.0.1", () => {
  console.log(server.address().port);
  server.close();
});
')

scratch=$(mktemp -d)
stop() {
  if [ -f "$scratch/preview/stop" ]; then
    sh "$scratch/preview/stop" || true
  fi
  rm -rf "$scratch"
}
trap stop EXIT
trap 'exit 130' INT TERM

say "serving the Worker of $tree at http://localhost:$port"
(
  cd "$tree"
  # The task that runs this script sets moon's variables of weir's
  # workspace, which the checkout's own moon would read as its own.
  for name in $(env | sed -n 's/^\(MOON_[A-Za-z0-9_]*\)=.*/\1/p'); do
    unset "$name"
  done
  SLUICE_TMP=$scratch SLUICE_PORT_CONTROL_PLANE=$port ALCHEMY_TELEMETRY_DISABLED=1 \
    devenv shell -- moon run control-plane:preview
)

cd "$root"
WEIR_RESIDENT_ORIGIN=http://localhost:$port \
  cargo test -p weir-resident --test cloud -- --ignored
