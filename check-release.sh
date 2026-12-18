#!/bin/sh
# Holds timber's policy for weir, <policy>, .config/timber.toml beside this
# script unless given, and weir's workflows, <workflows>, the folder
# .github/workflows beside it unless given, to the spec versioning. timber
# reads the policy at a landed revision of main
# (`the-policy-is-read-from-a-landed-revision`) and versions only the
# components it declares (`a-version-belongs-to-a-declared-component`), so
# the file that lands says which landings make a version of weir, under
# which tag, which bump and which signer:
#   the component  one, named weir, that packs no output, outputs = [],
#                  with the prefix v and no key but name, outputs, paths
#                  and prefix, and no top-level outputs, projections or
#                  build, each of which declares an output;
#   its paths      Cargo.lock, Cargo.toml, crates/** and pack/**, in any
#                  order: what a build of weir reads of its tree;
#   the bump       [version] gives features_always_bump_minor = true and
#                  breaking_always_bump_major = false, and no other key;
#   the signer     [signers.main] gives the workflow timber of
#                  boomdrivedev/weir on refs/heads/main and the kinds
#                  provenance and promotion, in any order, and no other
#                  key, and [acceptance] requires a provenance that main
#                  signed, and no other claim, so the job that runs
#                  timber's action signs each version and each move, and
#                  only its versions count
#                  (`timber-signs-in-a-ci-job-by-its-workflow-identity`).
# It holds no other top-level key and no other signer. The folder holds
# sluice.yml, sluice-pr.yml and timber.yml, the pool's two and timber's
# one, and no other file
# (`sluice-runs-in-a-workflow-by-its-own-action@e0bc9dd12448`,
# `every-merge-and-each-deploy-runs-one-timber-workflow@9bd399a55c1e`).
# timber.yml is the one job whose one step is timber's action
# (`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action@f003ba29d660`):
# its steps use boomdrivedev/timber-action@v1 and nothing else, no step
# runs a command, and it gives the four permissions and the three inputs
# of the action. `timber init actions` writes it, and sluice's own setup
# writes the pool's two, so this check reads no more of them.
# It reads the policy as JSON by taplo and holds the JSON by jq, the
# releases devenv.nix pins (`tools-at-their-pinned-versions`). It reads
# timber.yml's lines by awk, each without its comment, since no tool
# the shell pins reads YAML. Each break is one line on standard error,
# release: <file>: <what>, naming the file as it was given, and it exits
# 1 where it finds any; otherwise it says on standard output what the
# policy declares and what the workflows run.
set -u
if [ $# -eq 0 ]; then
  cd "$(dirname "$0")" || exit 1
fi
policy=${1:-.config/timber.toml}
workflows=${2:-.github/workflows}
workflow=$workflows/timber.yml

scratch=$(mktemp -d "${SLUICE_TMP:-${TMPDIR:-/tmp}}/weir-release.XXXXXX")
trap 'rm -rf "$scratch"' EXIT

status=0
# Each line of $2, a file of findings, as a break of the file $1.
found() {
  [ -s "$2" ] || return 0
  while IFS= read -r line; do
    echo "release: $1: $line" >&2
  done <"$2"
  status=1
}

# The policy's breaks, one a line.
program=$(
  cat <<'EOF'
def toml:
  if type == "array" then "[" + (map(toml) | join(", ")) + "]"
  elif type == "object" then "{ " + (to_entries | map("\(.key) = \(.value | toml)") | join(", ")) + " }"
  else tojson end;
def listed: if length < 2 then .[0] // "" else (.[:-1] | join(", ")) + " and " + .[-1] end;
def reads: {
  "Cargo.lock": "the lock of the workspace, whose crates the cloud vendors to build weir",
  "Cargo.toml": "the manifest of the workspace, which Cargo reads for what each crate takes of the workspace",
  "crates/**": "the folder of each member of the workspace",
  "pack/**": "the conformance pack, which weir-pack's build script builds into the crate"
};
def wants: {name: "weir", outputs: [], paths: (reads | keys), prefix: "v"};
def bump: {features_always_bump_minor: true, breaking_always_bump_major: false};
def signer: {
  workflow: "https://github.com/boomdrivedev/weir/.github/workflows/timber.yml@refs/heads/main",
  kinds: ["provenance", "promotion"]
};
def acceptance: {require: [{kind: "provenance", signers: ["main"]}]};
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
def signers:
  "[signers.main] with workflow = \(signer.workflow | toml) and kinds = \(signer.kinds | toml)" as $main
  | if (.signers | type) != "object" or (.signers | has("main") | not) then
      "it gives no [signers.main], where it must give \($main), so timber would sign the publish and the follow as no signer that the policy names"
    elif (.signers.main | type) != "object" then
      "it gives signers.main = \(.signers.main | toml), where it must give \($main)"
    else .signers.main
      | holds("[signers.main]"; "workflow"; signer.workflow),
        (if has("kinds") and (.kinds | type) == "array" and (.kinds | sort) == (signer.kinds | sort) then empty
         else holds("[signers.main]"; "kinds"; signer.kinds) end),
        unknown("[signers.main]"; signer | keys)
    end;
def accepts:
  "[acceptance] with require = \(acceptance.require | toml)" as $want
  | if has("acceptance") | not then
      "it gives no [acceptance], where it must give \($want), so a version that main did not sign would count"
    elif (.acceptance | type) != "object" then
      "it gives acceptance = \(.acceptance | toml), where it must give \($want)"
    else .acceptance
      | holds("[acceptance]"; "require"; acceptance.require),
        unknown("[acceptance]"; acceptance | keys)
    end;
component, version, outputs, signers, accepts
EOF
)

if [ ! -f "$policy" ]; then
  echo "there is none, so timber would take the whole tree as one component, repository, under its given rule" >"$scratch/found"
  found "$policy" "$scratch/found"
elif ! taplo --colors never get -f "$policy" -o json >"$scratch/policy.json" 2>"$scratch/said"; then
  # taplo's words of where and why, from its first error: the line and
  # column, and what it expected there. The path it names is left out.
  where=$(sed -n 's/.*:\([0-9][0-9]*:[0-9][0-9]*\)$/\1/p' "$scratch/said" | head -n 1)
  why=$(sed -n 's/.*\^ \(.*\)$/\1/p' "$scratch/said" | head -n 1)
  [ -n "$why" ] || why=$(sed -n 's/^error: //p' "$scratch/said" | head -n 1)
  [ -n "$why" ] || why=$(sed -n 's/.*error=//p' "$scratch/said" | head -n 1)
  echo "it cannot be read as TOML: invalid TOML${where:+ at $where}${why:+, $why}" >"$scratch/found"
  found "$policy" "$scratch/found"
elif ! jq -r "$program" "$scratch/policy.json" >"$scratch/found" 2>"$scratch/said"; then
  echo "jq could not hold it: $(head -n 1 "$scratch/said")" >"$scratch/found"
  found "$policy" "$scratch/found"
else
  found "$policy" "$scratch/found"
fi

# The folder's breaks: each of the three workflows it holds that is not
# there, and each other file, one a line.
{
  [ -f "$workflows/sluice.yml" ] ||
    echo "$workflows/sluice.yml: there is none, so no run of the pool's is dispatched or signed, where the folder holds sluice.yml, sluice-pr.yml and timber.yml"
  [ -f "$workflows/sluice-pr.yml" ] ||
    echo "$workflows/sluice-pr.yml: there is none, so no pull request's head runs on the pool, where the folder holds sluice.yml, sluice-pr.yml and timber.yml"
} >"$scratch/files"
if [ -d "$workflows" ]; then
  for file in "$workflows"/* "$workflows"/.[!.]*; do
    [ -e "$file" ] || [ -L "$file" ] || continue
    case ${file##*/} in
    sluice.yml | sluice-pr.yml | timber.yml) ;;
    *) echo "$file: it is no workflow of the pool's or timber's, where the folder holds sluice.yml, sluice-pr.yml and timber.yml alone" ;;
    esac
  done >>"$scratch/files"
fi
while IFS= read -r line; do
  echo "release: $line" >&2
  status=1
done <"$scratch/files"

# timber.yml's breaks, one a line. Each line is read without its comment,
# its indent and the dash of a list item, so `uses:` and `run:` are the
# keys of a step, and each other line is matched whole.
steps=$(
  cat <<'EOF'
BEGIN {
  action = "boomdrivedev/timber-action@v1"
  need[1] = "contents: write"
  why[1] = "which lets timber push the version's tag"
  need[2] = "deployments: write"
  why[2] = "which lets timber's action record each apply on GitHub"
  need[3] = "id-token: write"
  why[3] = "which lets timber reach the drive's store and sign as main"
  need[4] = "packages: write"
  why[4] = "which lets the job's own token push to GitHub's registry"
  need[5] = "registry: ${{ vars.TIMBER_REGISTRY }}"
  why[5] = "the registry of timber's store, the input that the action's current major requires"
  need[6] = "drive: ${{ vars.TIMBER_DRIVE }}"
  why[6] = "the drive that a push publishes to, the action's input"
  need[7] = "credentials: ${{ secrets.TIMBER_CREDENTIALS }}"
  why[7] = "the credentials of the dispatch's installation, the action's input"
}
/^[[:space:]]*#/ { next }
{
  line = $0
  sub(/[[:space:]]+#.*$/, "", line)
  sub(/^[[:space:]]+/, "", line)
  sub(/[[:space:]]+$/, "", line)
  sub(/^-[[:space:]]+/, "", line)
  seen[line] = 1
}
line ~ /^uses:/ {
  used = line
  sub(/^uses:[[:space:]]*/, "", used)
  gsub(/^["']|["']$/, "", used)
  uses[++n] = used
}
line ~ /^run:/ {
  print "line " NR " runs a command, " line ", where the action alone installs timber, writes its settings and runs its publish, its follow and its apply"
}
END {
  if (n == 0) {
    print "no step uses an action, where its one step uses " action
  } else if (n != 1 || uses[1] != action) {
    list = uses[1]
    for (i = 2; i <= n; i++) list = list (i == n ? " and " : ", ") uses[i]
    print "its steps use " list ", where its one step uses " action
  }
  for (i = 1; i <= 7; i++) {
    if (!(need[i] in seen)) print "it holds no line " need[i] ", " why[i]
  }
}
EOF
)

if [ ! -f "$workflow" ]; then
  echo "there is none, so nothing runs timber's publish of weir and main, the signer that the policy names, signs nothing, where the folder holds sluice.yml, sluice-pr.yml and timber.yml" >"$scratch/found"
else
  awk "$steps" "$workflow" >"$scratch/found"
fi
found "$workflow" "$scratch/found"

[ "$status" -ne 0 ] || echo "release: $policy declares weir as one component that packs no output, over Cargo.lock, Cargo.toml, crates/** and pack/**, with the prefix v, and gives the family's bump: a feature bumps the minor version, and a breaking change bumps the minor version while the major version is 0. Its signer main is the workflow timber on main, of provenance and promotion, and it requires main's provenance; $workflows holds sluice.yml, sluice-pr.yml and timber.yml alone, and timber.yml runs boomdrivedev/timber-action@v1 as its one step, with the registry, the drive and the credentials as its inputs"
exit $status
