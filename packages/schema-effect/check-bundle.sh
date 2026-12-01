#!/bin/sh
# The emitter's bundle, crates/weir-schema/emitter/emit.mjs, which
# weir-schema carries, is what the project's bundle script writes from the
# emitter at the versions the lock pins (design 8): it bundles into a
# scratch folder and fails where the result differs from the committed
# file. `pnpm run bundle` writes the committed file again.
set -eu
cd "$(dirname "$0")"
committed=../../crates/weir-schema/emitter/emit.mjs
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
BUNDLE_OUT="$scratch/emit.mjs" pnpm run --silent bundle
if ! cmp -s "$scratch/emit.mjs" "$committed"; then
  echo "check-bundle: $committed differs from a fresh bundle of the emitter: pnpm run bundle writes it again" >&2
  exit 1
fi
echo "check-bundle: $committed is a fresh bundle of the emitter"
