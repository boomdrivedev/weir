#!/bin/sh
# Holds timber's policy for weir, <policy>, .config/timber.toml beside this
# script unless given, to the spec versioning. timber reads the policy at
# a landed revision of main (`the-policy-is-read-from-a-landed-revision`)
# and versions only the components it declares
# (`a-version-belongs-to-a-declared-component`), so the file that lands
# says which landings make a version of weir, under which tag and which
# bump:
#   the component  one, named weir, that packs no output, outputs = [],
#                  with the prefix v and no key but name, outputs, paths
#                  and prefix, and no top-level outputs, projections or
#                  build, each of which declares an output;
#   its paths      Cargo.lock, Cargo.toml, crates/** and pack/**, in any
#                  order: what a build of weir reads of its tree;
#   the bump       [version] gives features_always_bump_minor = true and
#                  breaking_always_bump_major = false, and no other key.
# It holds no other top-level key, so the signer and the acceptance that
# come with main's job need no change here. It reads the policy as JSON by
# taplo and holds the JSON by jq, the releases devenv.nix pins
# (`tools-at-their-pinned-versions`). Each break is one line on standard
# error, release: <policy>: <what>, naming the policy as it was given, and
# it exits 1 where it finds any; otherwise it says on standard output what
# the policy declares.
set -u
if [ $# -eq 0 ]; then
  cd "$(dirname "$0")" || exit 1
  policy=.config/timber.toml
else
  policy=$1
fi

scratch=$(mktemp -d "${SLUICE_TMP:-${TMPDIR:-/tmp}}/weir-release.XXXXXX")
trap 'rm -rf "$scratch"' EXIT

if [ ! -f "$policy" ]; then
  echo "release: $policy: there is none, so timber would take the whole tree as one component, repository, under its given rule" >&2
  exit 1
fi

# taplo's words of where and why, from its first error: the line and
# column, and what it expected there. The path it names is left out.
if ! taplo --colors never get -f "$policy" -o json >"$scratch/policy.json" 2>"$scratch/said"; then
  where=$(sed -n 's/.*:\([0-9][0-9]*:[0-9][0-9]*\)$/\1/p' "$scratch/said" | head -n 1)
  why=$(sed -n 's/.*\^ \(.*\)$/\1/p' "$scratch/said" | head -n 1)
  [ -n "$why" ] || why=$(sed -n 's/^error: //p' "$scratch/said" | head -n 1)
  [ -n "$why" ] || why=$(sed -n 's/.*error=//p' "$scratch/said" | head -n 1)
  echo "release: $policy: it cannot be read as TOML: invalid TOML${where:+ at $where}${why:+, $why}" >&2
  exit 1
fi

# The policy's breaks, one a line.
program=$(
  cat <<'EOF'
def toml: if type == "array" then "[" + (map(toml) | join(", ")) + "]" else tojson end;
def listed: if length < 2 then .[0] // "" else (.[:-1] | join(", ")) + " and " + .[-1] end;
def reads: {
  "Cargo.lock": "the lock of the workspace, whose crates the cloud vendors to build weir",
  "Cargo.toml": "the manifest of the workspace, which Cargo reads for what each crate takes of the workspace",
  "crates/**": "the folder of each member of the workspace",
  "pack/**": "the conformance pack, which weir-pack's build script builds into the crate"
};
def wants: {name: "weir", outputs: [], paths: (reads | keys), prefix: "v"};
def bump: {features_always_bump_minor: true, breaking_always_bump_major: false};
def holds($what; $key; $want):
  if has($key) | not then "\($what) gives no \($key), where it must give \($key) = \($want | toml)"
  elif .[$key] != $want then "\($what) gives \($key) = \(.[$key] | toml), where it must give \($key) = \($want | toml)"
  else empty end;
def unknown($what; $known):
  (keys - $known)[] | "\($what) gives \(.), a key that the policy does not give";
def paths:
  if (has("paths") | not) or (.paths | type) != "array" then holds("the component"; "paths"; wants.paths)
  else .paths as $p
    | ((reads | keys) - $p | .[] | "the component's paths leave out \(tojson), \(reads[.])"),
      ($p - (reads | keys) | unique | .[] | "the component's paths add \(toml), which no build of weir reads")
  end;
def component:
  if has("component") | not then
    "it declares no component, so timber would take the whole tree as one component, repository, under its given rule, where it declares one, \"weir\""
  elif (.component | type) != "array" then
    "it gives component = \(.component | toml), where it declares one [[component]], \"weir\""
  elif (.component | length) != 1 then
    "it declares \(.component | length) components, \(.component | map(if type == "object" and has("name") then .name | toml else "one with no name" end) | listed), where it declares one, \"weir\""
  elif (.component[0] | type) != "object" then
    "it gives component = \(.component | toml), where it declares one [[component]], \"weir\""
  else .component[0]
    | holds("the component"; "name"; wants.name),
      holds("the component"; "outputs"; wants.outputs),
      paths,
      holds("the component"; "prefix"; wants.prefix),
      unknown("the component"; wants | keys)
  end;
def version:
  if has("version") | not then
    "it gives no [version], where it must give [version] with features_always_bump_minor = true and breaking_always_bump_major = false"
  elif (.version | type) != "object" then
    "it gives version = \(.version | toml), where it must give [version] with features_always_bump_minor = true and breaking_always_bump_major = false"
  else .version
    | holds("[version]"; "features_always_bump_minor"; bump.features_always_bump_minor),
      holds("[version]"; "breaking_always_bump_major"; bump.breaking_always_bump_major),
      unknown("[version]"; bump | keys)
  end;
def outputs:
  ("build", "outputs", "projections") as $key
  | select(has($key))
  | "it gives \($key), a key that the policy does not give: it declares an output, and weir packs none";
component, version, outputs
EOF
)

if ! jq -r "$program" "$scratch/policy.json" >"$scratch/found" 2>"$scratch/said"; then
  echo "release: $policy: jq could not hold it: $(head -n 1 "$scratch/said")" >&2
  exit 1
fi
if [ -s "$scratch/found" ]; then
  while IFS= read -r line; do
    echo "release: $policy: $line" >&2
  done <"$scratch/found"
  exit 1
fi
echo "release: $policy declares weir as one component that packs no output, over Cargo.lock, Cargo.toml, crates/** and pack/**, with the prefix v, and gives the family's bump: a feature bumps the minor version, and a breaking change bumps the minor version while the major version is 0"
