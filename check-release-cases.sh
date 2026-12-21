#!/bin/sh
# root:release-cases: check-release.sh's answer over each case of
# release-cases/, one folder for each kind of answer it gives, the inputs
# that hold and each kind of break, compared byte for byte with the
# case's said.txt (`wrong-input-is-one-table-of-cases-for-each-input`).
# A case's input is its timber.toml, its sluice.toml, the gate's policy,
# and its folder workflows, each whole: the case no-policy leaves out
# timber's policy, the case no-gate-policy the gate's, and the cases of
# the folder leave out or add a file. A case that does not try the gate's
# policy holds the tree's .config/sluice.toml by a link, a case of a
# policy holds the tree's folder .github/workflows by a link, and a case
# of timber.yml or sluice.yml holds the tree's other two workflows by a
# link each, so its answer holds no break of what it does not try. Its
# answer is what check-release.sh prints over the three from the
# workspace's root, standard output and standard error as one stream,
# then a line exit <n>. So no expected words stand in this code.
#
#   sh check-release-cases.sh          compares each answer with said.txt
#   sh check-release-cases.sh --write  writes each said.txt from the answer
#
# Each case whose answer differs is one line, release-cases: <case>:
# <what>, with the difference beneath it. It exits 1 where any differs or
# where it finds no case, and says how many cases hold otherwise.
set -u
cd "$(dirname "$0")" || exit 1

write=false
case $# in
0) ;;
1)
  [ "$1" = --write ] || {
    echo "release-cases: usage: sh check-release-cases.sh [--write]" >&2
    exit 2
  }
  write=true
  ;;
*)
  echo "release-cases: usage: sh check-release-cases.sh [--write]" >&2
  exit 2
  ;;
esac

scratch=$(mktemp -d "${SLUICE_TMP:-${TMPDIR:-/tmp}}/weir-release-cases.XXXXXX")
trap 'rm -rf "$scratch"' EXIT

cases=0
status=0
for dir in release-cases/*/; do
  [ -d "$dir" ] || continue
  name=$(basename "$dir")
  cases=$((cases + 1))
  answer=$scratch/$name
  code=0
  sh check-release.sh "release-cases/$name/timber.toml" "release-cases/$name/workflows" "release-cases/$name/sluice.toml" >"$answer" 2>&1 || code=$?
  echo "exit $code" >>"$answer"
  said=release-cases/$name/said.txt
  if $write; then
    cp "$answer" "$said"
  elif [ ! -f "$said" ]; then
    echo "release-cases: $name: it has no said.txt; sh check-release-cases.sh --write writes it" >&2
    sed 's/^/  /' "$answer" >&2
    status=1
  elif ! cmp -s "$said" "$answer"; then
    echo "release-cases: $name: check-release.sh's answer differs from said.txt" >&2
    diff -u "$said" "$answer" | sed 's/^/  /' >&2
    status=1
  fi
done

if [ "$cases" -eq 0 ]; then
  echo "release-cases: release-cases/ holds no case" >&2
  exit 1
fi
if $write; then
  echo "release-cases: wrote said.txt for each of $cases cases; read each before committing it"
elif [ "$status" -eq 0 ]; then
  echo "release-cases: check-release.sh's answer holds in each of $cases cases"
fi
exit $status
