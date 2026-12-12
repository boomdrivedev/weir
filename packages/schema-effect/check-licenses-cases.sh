#!/bin/sh
# The cases of schema-effect:lint-licenses' read of each package's licence,
# which schema-effect:lint-licenses-cases runs: each installs a scratch
# project of its own, `app`, whose package.json takes a local package
# under the licence its case gives, as its case takes it, then runs
# check-licenses.sh over it and reads its exit and its words
# (a-tools-dependencies-leave-its-license-free). It needs no network: each
# package is a folder beside app, installed offline into a store of the
# scratch folder's own. It prints each failure as one line,
# check-licenses-cases: <case>: <what>, exits non-zero where any case
# fails, and says every case holds otherwise.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
scratch=$(mktemp -d "${SLUICE_TMP:-${TMPDIR:-/tmp}}/check-licenses.XXXXXX")
trap 'rm -rf "$scratch"' EXIT
cases=0
failed=0

# A local package `$1` of the case's folder, whose license field is `$2`
# (none where it is empty), taking the local packages `$3`, a JSON object
# of names to specifiers.
package() {
  mkdir -p "$dir/$1"
  if [ -n "$2" ]; then
    printf '{"name":"%s","version":"1.0.0","license":"%s","dependencies":%s}\n' "$1" "$2" "$3"
  else
    printf '{"name":"%s","version":"1.0.0","dependencies":%s}\n' "$1" "$3"
  fi >"$dir/$1/package.json"
}

# The scratch project `app` of a new case, taking the packages `$1` as its
# dependencies and `$2` as its devDependencies, each a JSON object, after
# the case has made those packages with `package`; check-licenses.sh's
# exit and its words over it.
try() {
  mkdir -p "$dir/app"
  printf '{"name":"app","version":"1.0.0","private":true,"dependencies":%s,"devDependencies":%s}\n' "$1" "$2" >"$dir/app/package.json"
  status=0
  out=$(cd "$dir/app" && pnpm install --offline --ignore-workspace --store-dir "$dir/store" 2>&1 </dev/null) || status=$?
  if [ "$status" -ne 0 ]; then
    echo "check-licenses-cases: case $cases: pnpm could not install it"
    printf '%s\n' "$out" | sed 's/^/  /'
    exit 1
  fi
  out=$(sh "$here/check-licenses.sh" "$dir/app" 2>&1 </dev/null) || status=$?
}

# A new case's folder.
case_() {
  cases=$((cases + 1))
  dir=$scratch/$cases
  mkdir -p "$dir"
}

# A failure of the case `$1`, saying `$2`, where the test after them fails.
expect() {
  named=$1
  what=$2
  shift 2
  if ! "$@"; then
    echo "check-licenses-cases: $named: $what"
    printf '%s\n' "$out" | sed 's/^/  /'
    failed=1
  fi
}

# `$1` holds `$2`.
says() {
  case $1 in *"$2"*) ;; *) return 1 ;; esac
}

case_
package dep MIT '{}'
try '{"dep":"file:../dep"}' '{}'
expect "a package under MIT" "the check refused it" [ "$status" -eq 0 ]

case_
package dep '(MIT OR GPL-3.0-only)' '{}'
try '{"dep":"file:../dep"}' '{}'
expect "a package under MIT OR GPL-3.0" "the check refused it" [ "$status" -eq 0 ]

case_
package dep 'MIT AND Zlib' '{}'
try '{"dep":"file:../dep"}' '{}'
expect "a package under MIT AND Zlib" "the check refused it" [ "$status" -eq 0 ]

case_
package dep GPL-3.0-only '{}'
try '{"dep":"file:../dep"}' '{}'
expect "a package under GPL-3.0" "the check passed it" [ "$status" -ne 0 ]
expect "a package under GPL-3.0" "the check named neither the package nor its licence" \
  says "$out" "GPL-3.0-only: dep@"

case_
package dep 'MIT AND GPL-3.0-only' '{}'
try '{"dep":"file:../dep"}' '{}'
expect "a package under MIT AND GPL-3.0" "the check passed it" [ "$status" -ne 0 ]

case_
package dep '' '{}'
try '{"dep":"file:../dep"}' '{}'
expect "a package with no licence" "the check passed it" [ "$status" -ne 0 ]
expect "a package with no licence" "the check did not name the package" \
  says "$out" ": dep@"

case_
package dep MPL-2.0 '{}'
try '{"dep":"file:../dep"}' '{}'
expect "a package under MPL-2.0" "the check passed it" [ "$status" -ne 0 ]
expect "a package under MPL-2.0" "the check did not name MPL-2.0" \
  says "$out" "MPL-2.0: dep@"

case_
package deep GPL-3.0-only '{}'
package dep MIT '{"deep":"file:../deep"}'
try '{"dep":"file:../dep"}' '{}'
expect "a package that a dependency takes" "the check passed it" [ "$status" -ne 0 ]
expect "a package that a dependency takes" "the check did not name it" \
  says "$out" "GPL-3.0-only: deep@"

case_
package tool GPL-3.0-only '{}'
try '{}' '{"tool":"file:../tool"}'
expect "a devDependency under GPL-3.0" "the check refused it" [ "$status" -eq 0 ]

[ "$failed" -eq 0 ] || exit 1
echo "check-licenses-cases: every case holds ($cases cases)"
