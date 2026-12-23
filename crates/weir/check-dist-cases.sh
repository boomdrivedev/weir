#!/bin/sh
# weir:dist-cases: dist.sh's answer over each case of dist-cases/, one
# folder for each kind of answer it gives, the three archives and each kind
# of refusal, compared byte for byte with the case's said.txt
# (wrong-input-is-one-table-of-cases-for-each-input). It builds nothing:
# each case runs a copy of dist.sh in a scratch tree of its own, with
# stand-ins for the tools it calls first on PATH, as its case.toml sets
# them:
#   system            the system dist.sh is given;
#   host              what `uname -s` and `uname -m` answer, as one line;
#   zig_listed        the zig the tree's .prototools lists, none where the
#                     case leaves it out;
#   zig               the release `zig version` answers, and `zig env`
#                     names the stand-in itself as zig_exe;
#   zigbuild_listed   the cargo-zigbuild .prototools lists, none where the
#                     case leaves it out;
#   zigbuild          the release the cargo-zigbuild on PATH answers;
#   zigbuild_in_home  the release the one in cargo's home answers, none
#                     where the case leaves it out and cargo's home holds
#                     none;
#   version           the line the built weir answers to --version;
#   interpreter       whether readelf shows the built weir's INTERP
#                     header;
#   libraries         the libraries otool shows the built weir to load,
#                     none where the case leaves it out.
# The cargo stand-in logs its arguments and the CARGO_ZIGBUILD_ZIG_PATH it
# was given, and writes a weir that answers the case's line. A case's
# answer is dist.sh's standard output and standard error as one stream,
# then each line cargo logged, then the files of each archive dist.sh
# packed, by tar -tzf, or a line that it packed none, then a line
# exit <n>, with the scratch tree's path written <tree>, so each answer is
# the same on every host. So no expected words stand in this code. It
# reads each case.toml as JSON by taplo and holds it by jq, the releases
# devenv.nix pins (tools-at-their-pinned-versions).
#
#   sh crates/weir/check-dist-cases.sh          compares each answer with said.txt
#   sh crates/weir/check-dist-cases.sh --write  writes each said.txt from the answer
#
# Each case whose answer differs is one line, dist-cases: <case>: <what>,
# with the difference beneath it. It exits 1 where any differs or where it
# finds no case, and says how many cases hold otherwise.
set -u
cd "$(dirname "$0")" || exit 1

write=false
case $# in
0) ;;
1)
  [ "$1" = --write ] || {
    echo "dist-cases: usage: sh crates/weir/check-dist-cases.sh [--write]" >&2
    exit 2
  }
  write=true
  ;;
*)
  echo "dist-cases: usage: sh crates/weir/check-dist-cases.sh [--write]" >&2
  exit 2
  ;;
esac

scratch=$(mktemp -d "${SLUICE_TMP:-${TMPDIR:-/tmp}}/weir-dist-cases.XXXXXX")
trap 'rm -rf "$scratch"' EXIT

# `$1` quoted for the shell, so a stand-in answers it whole.
quote() {
  printf "'%s'" "$(printf '%s' "$1" | sed "s/'/'\\\\''/g")"
}

# Each line of standard input, with the scratch tree's path `$1` written
# <tree>.
untree() {
  awk -v tree="$1" '{
    while ((i = index($0, tree)) > 0) $0 = substr($0, 1, i - 1) "<tree>" substr($0, i + length(tree))
    print
  }'
}

# The value of the key `$1` of the case's case.toml, empty where the case
# leaves it out.
value() {
  jq -r --arg key "$1" 'if has($key) then .[$key] | tostring else "" end' "$json"
}

# A cargo-zigbuild stand-in at `$1` that answers the release `$2`.
zigbuild() {
  cat >"$1" <<EOF
#!/bin/sh
[ "\${1:-}" = --version ] || { echo "cargo-zigbuild stand-in: \$*" >&2 && exit 1; }
echo $(quote "cargo-zigbuild $2")
EOF
  chmod +x "$1"
}

cases=0
status=0
for dir in dist-cases/*/; do
  [ -d "$dir" ] || continue
  name=$(basename "$dir")
  cases=$((cases + 1))
  json=$scratch/$name.json
  answer=$scratch/$name.txt
  if ! taplo --colors never get -f "dist-cases/$name/case.toml" -o json >"$json" 2>"$scratch/said"; then
    echo "dist-cases: $name: its case.toml cannot be read as TOML" >&2
    sed 's/^/  /' "$scratch/said" >&2
    status=1
    continue
  fi
  missing=
  for key in system host zig zigbuild version interpreter; do
    [ -n "$(value "$key")" ] || missing="$missing $key"
  done
  if [ -n "$missing" ]; then
    echo "dist-cases: $name: its case.toml gives no$missing" >&2
    status=1
    continue
  fi
  host=$(value host)
  version=$(value version)

  # The scratch tree: dist.sh where the task runs it, the case's
  # .prototools, the stand-ins, cargo's home and the built weir.
  tree=$scratch/$name
  mkdir -p "$tree/crates/weir" "$tree/bin" "$tree/cargo-home/bin" "$tree/built"
  cp dist.sh "$tree/crates/weir/dist.sh"
  {
    listed=$(value zig_listed)
    [ -z "$listed" ] || printf 'zig = "%s"\n' "$listed"
    listed=$(value zigbuild_listed)
    [ -z "$listed" ] || printf '"cargo:cargo-zigbuild" = "%s"\n' "$listed"
  } >"$tree/.prototools"

  cat >"$tree/bin/uname" <<EOF
#!/bin/sh
case \${1:-} in
-s) echo $(quote "${host% *}") ;;
-m) echo $(quote "${host#* }") ;;
*) echo "uname stand-in: \$*" >&2 && exit 1 ;;
esac
EOF
  zig_exe=$(quote "$tree/bin/zig")
  cat >"$tree/bin/zig" <<EOF
#!/bin/sh
case \${1:-} in
version) echo $(quote "$(value zig)") ;;
env) printf '.{\n    .zig_exe = "%s",\n    .version = "%s",\n}\n' $zig_exe $(quote "$(value zig)") ;;
*) echo "zig stand-in: \$*" >&2 && exit 1 ;;
esac
EOF
  zigbuild "$tree/bin/cargo-zigbuild" "$(value zigbuild)"
  in_home=$(value zigbuild_in_home)
  [ -z "$in_home" ] || zigbuild "$tree/cargo-home/bin/cargo-zigbuild" "$in_home"
  cat >"$tree/bin/cargo" <<EOF
#!/bin/sh
echo "cargo ran: cargo \$*" >>$(quote "$tree/log")
echo "cargo was given CARGO_ZIGBUILD_ZIG_PATH=\${CARGO_ZIGBUILD_ZIG_PATH:-}" >>$(quote "$tree/log")
target=
previous=
for arg; do
  [ "\$previous" != --target ] || target=\$arg
  previous=\$arg
done
mkdir -p "\$CARGO_TARGET_DIR/\$target/release"
cp $(quote "$tree/built/weir") "\$CARGO_TARGET_DIR/\$target/release/weir"
EOF
  cat >"$tree/built/weir" <<EOF
#!/bin/sh
echo $(quote "$version")
EOF
  {
    cat <<'EOF'
#!/bin/sh
[ "${1:-}" = -l ] || { echo "readelf stand-in: $*" >&2 && exit 1; }
echo 'Program Headers:'
echo '  Type           Offset             VirtAddr           PhysAddr'
EOF
    [ "$(value interpreter)" != true ] || cat <<'EOF'
echo '  INTERP         0x00000000000002a8 0x00000000000002a8 0x00000000000002a8'
echo '      [Requesting program interpreter: /lib/ld-musl-x86_64.so.1]'
EOF
    echo "echo '  LOAD           0x0000000000000000 0x0000000000000000 0x0000000000000000'"
  } >"$tree/bin/readelf"
  {
    cat <<'EOF'
#!/bin/sh
[ "${1:-}" = -L ] || { echo "otool stand-in: $*" >&2 && exit 1; }
echo "$2:"
cat <<'LIBRARIES'
EOF
    jq -r '(.libraries // [])[] | "\t\(.) (compatibility version 1.0.0, current version 1.0.0)"' "$json"
    echo LIBRARIES
  } >"$tree/bin/otool"
  chmod +x "$tree/bin/"* "$tree/built/weir"

  code=0
  (
    cd "$tree" &&
      PATH="$tree/bin:$PATH" CARGO_HOME="$tree/cargo-home" CARGO_TARGET_DIR=target/dist \
        sh crates/weir/dist.sh "$(value system)"
  ) >"$scratch/out" 2>&1 || code=$?
  {
    cat "$scratch/out"
    [ ! -f "$tree/log" ] || cat "$tree/log"
    packed=false
    for archive in "$tree"/crates/weir/dist/*; do
      [ -e "$archive" ] || continue
      packed=true
      tar -tzf "$archive" 2>&1 | while IFS= read -r file; do
        echo "archive: ${archive#"$tree"/} holds $file"
      done
    done
    $packed || echo "archive: dist.sh packed none"
    echo "exit $code"
  } | untree "$tree" >"$answer"

  said=dist-cases/$name/said.txt
  if $write; then
    cp "$answer" "$said"
  elif [ ! -f "$said" ]; then
    echo "dist-cases: $name: it has no said.txt; sh crates/weir/check-dist-cases.sh --write writes it" >&2
    sed 's/^/  /' "$answer" >&2
    status=1
  elif ! cmp -s "$said" "$answer"; then
    echo "dist-cases: $name: dist.sh's answer differs from said.txt" >&2
    diff -u "$said" "$answer" | sed 's/^/  /' >&2
    status=1
  fi
done

if [ "$cases" -eq 0 ]; then
  echo "dist-cases: dist-cases/ holds no case" >&2
  exit 1
fi
if $write; then
  echo "dist-cases: wrote said.txt for each of $cases cases; read each before committing it"
elif [ "$status" -eq 0 ]; then
  echo "dist-cases: dist.sh's answer holds in each of $cases cases"
fi
exit $status
