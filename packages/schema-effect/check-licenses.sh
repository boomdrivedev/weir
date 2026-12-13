#!/bin/sh
# The licence of each package that weir-schema's emitter bundles, which
# schema-effect:lint-licenses runs: each package of the project's
# `dependencies`, and each package they take, as pnpm installed them,
# against the list of licences deny.toml holds for the crates
# (a-tools-dependencies-leave-its-license-free). The emitter's bundle,
# which weir-schema carries into the weir binary, holds their code. The
# devDependencies are tools that the build runs and the bundle does not
# hold, and biome.json keeps the emitter's source from importing one.
#
# A package passes when its licence is on the list, is an OR with a side
# on the list, or is an AND with each side on the list. A package with no
# licence, with a licence off the list, or with an expression of another
# form, fails, named with its licence. deny.toml's exceptions name crates
# alone, so no package takes one.
#
# It reads the project in the folder `$1`, the emitter's own where none is
# given, and prints each failure as one line, check-licenses: <licence>:
# <package>@<version>, ...
set -eu

here=$(cd "$(dirname "$0")" && pwd)
project=${1:-$here}
allow=$(taplo get -f "$here/../../deny.toml" -o json licenses.allow)
listed=$(cd "$project" && pnpm licenses list --prod --json)

off=$(printf '%s\n' "$listed" | jq -r --argjson allow "$allow" '
  def free:
    ltrimstr("(") | rtrimstr(")")
    | if test("[()]") or test(" WITH ") then false
      elif test(" AND ") then
        if test(" OR ") then false else all(split(" AND ")[]; IN($allow[])) end
      else any(split(" OR ")[]; IN($allow[]))
      end;
  to_entries[]
  | select(.key | free | not)
  | "\(.key): \([.value[] | "\(.name)@\(.versions | join(", "))"] | join(", "))"
')

if [ -n "$off" ]; then
  printf '%s\n' "$off" | sed 's/^/check-licenses: /' >&2
  exit 1
fi
count=$(printf '%s\n' "$listed" | jq '[.[][]] | length')
echo "check-licenses: each package the emitter bundles ($count) has a licence on deny.toml's list"
