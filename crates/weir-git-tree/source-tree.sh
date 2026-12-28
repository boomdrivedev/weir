#!/bin/sh
# The tree id of a flake's source, for a build inside Nix, which has no git
# folder to ask: the id that git gives every file of <folder>, the one that
# this crate gives the checkout that the source was copied from
# (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
#
# A tool's package runs it from the crate that its lock names, which
# buildRustPackage has among the vendored crates, and hands the build the id:
#
#   nativeBuildInputs = [ gitMinimal ];
#   preBuild = ''
#     TOOL_TREE=$(sh "$cargoDeps/weir-git-tree-0.0.0/source-tree.sh" ${self})
#     export TOOL_TREE
#   '';
#
# `self` is the flake's whole source, also where the package builds from a
# part of it. It holds the tracked files alone, so each is added, one that
# .gitignore names too. git's folder, its home and its configuration lie in a
# scratch folder that is removed, so nothing of the host or the user is read
# and nothing is written in <folder>. It fails, and prints no id, where
# <folder> is not there or git fails.
#
# Usage: sh source-tree.sh <folder>
set -eu

[ $# -eq 1 ] || {
  echo "usage: sh source-tree.sh <folder>" >&2
  exit 2
}
[ -d "$1" ] || {
  echo "source-tree: $1 is no folder" >&2
  exit 1
}

scratch=$(mktemp -d "${TMPDIR:-/tmp}/source-tree.XXXXXX")
trap 'rm -rf "$scratch"' EXIT

# git in <folder>, with no variable but these.
ask() {
  env -i PATH="$PATH" HOME="$scratch" LC_ALL=C \
    GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null \
    GIT_DIR="$scratch/git" GIT_WORK_TREE=. \
    git -C "$folder" "$@"
}

folder=$(CDPATH='' cd -- "$1" && pwd -P)
ask init -q -b main --object-format=sha1 --template=
ask add --all --force .
ask write-tree
