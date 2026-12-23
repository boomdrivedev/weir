#!/bin/sh
# Holds timber's policy for weir, <policy>, .config/timber.toml beside this
# script unless given, weir's workflows, <workflows>, the folder
# .github/workflows beside it unless given, and the gate's policy, <gate>,
# .config/sluice.toml beside it unless given, to the spec versioning.
# timber reads the policy at a landed revision of main
# (`the-policy-is-read-from-a-landed-revision`) and versions only the
# components it declares
# (`a-version-belongs-to-a-declared-component@599ce9146994`), so the file
# that lands says which landings make a version of weir, under which tag,
# which bump and which signers, and which files each version carries:
#   the component  one, named weir, whose outputs are
#                  weir-x86_64-linux.tar.gz, weir-aarch64-linux.tar.gz and
#                  weir-aarch64-darwin.tar.gz, each projected as file, its
#                  own bytes, with the prefix v and no key but name,
#                  outputs, paths, prefix and projections;
#   its paths      Cargo.lock, Cargo.toml, crates/**, pack/**,
#                  rust-toolchain.toml and .prototools, in any order: what
#                  a build of weir reads of its tree, the toolchain's pins
#                  among it;
#   the bump       [version] gives features_always_bump_minor = true and
#                  breaking_always_bump_major = false, and no other key;
#   the builds     [build.outputs] names for each archive, and no other
#                  output, its dist task, weir:dist-x86_64-linux,
#                  weir:dist-aarch64-linux or weir:dist-aarch64-darwin,
#                  so a publish takes each archive from the cache entry of
#                  its task's passing verdict and builds nothing
#                  (`a-publish-with-verdicts-asks-the-build-seam-for-nothing@6c7560548546`);
#   the signers    [signers.main] gives the workflow timber of
#                  boomdrivedev/weir on refs/heads/main and the kinds
#                  provenance and promotion, in any order
#                  (`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`),
#                  and [signers.forge] the workflow sluice on
#                  refs/heads/main, the kind verdict and the checks of the
#                  three dist tasks, in any order, each with no other
#                  key, and no other signer;
#   acceptance     [acceptance] requires main's provenance and forge's
#                  verdict of each dist task, and no other claim, so only
#                  a version that main signed and whose archives the pool
#                  built counts
#                  (`the-policy-names-the-artifacts-each-claim-is-asked-of@0aa230145305`);
#   the release    [installations.weir.github], and no other installation,
#                  follows the channel beta by a GitHub Actions job and
#                  makes each version a release on GitHub that holds the
#                  three archives, by the credential weir-releases, the
#                  job's own token, which timber.yml passes by that name.
# It holds no other top-level key. The gate's policy has every branch's
# gate build each archive on its own system: main and bolt/* each require the three dist tasks, send
# each by systems_for to its own system alone, linux-x64, linux-arm64 or
# pool-macos-arm64, the pool's Mac, and trust forge, the pool's signer
# (`a-bolts-merge-builds-the-same-files-as-a-merge-into-main@5ae057099787`);
# [pools.forge] signs as forge, with the runner ubuntu-24.04 for linux-x64,
# ubuntu-24.04-arm for linux-arm64 and macos-15 for pool-macos-arm64; and
# [signers.sessions] claims macos-arm64 alone, so deneb never takes an archive's run. The folder
# holds sluice.yml, sluice-pr.yml and timber.yml, the pool's two and
# timber's one, and no other file
# (`sluice-runs-in-a-workflow-by-its-own-action@e0bc9dd12448`,
# `every-merge-and-each-deploy-runs-one-timber-workflow@9bd399a55c1e`).
# timber.yml is the one job whose one step is timber's action
# (`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action@f003ba29d660`):
# its steps use boomdrivedev/timber-action and nothing else, no step
# runs a command, and it gives the four permissions and the three inputs
# of the action, the credentials with the job's own token as weir-releases.
# sluice.yml's checks job is granted packages: write and runs
# boomdrivedev/timber-action/push given the checkout that sluice's
# action names and the registry, so the cache entry of each archive that a
# run built reaches timber's store
# (`timbers-action-pushes-a-checks-jobs-cache-entries@cc018757fb0c`).
# Each of the two steps names its action by its major version, @v1, or,
# while that version is stuck, by the full hash of its fix build's commit,
# 40 hexadecimal digits, and by nothing else, no branch and no full version
# (`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@d0b19605ecdb`).
# That rule's owner is timber check, and this is a copy of it, which the
# owner's refusal retires
# (`each-family-rule-of-a-release-is-a-refusal-of-the-tool-that-owns-it@adeff1638602`).
# `timber init actions` writes timber.yml, and sluice's own setup writes
# the pool's two, so this check reads no more of them.
# It reads each policy as JSON by taplo and holds the JSON by jq, the
# releases devenv.nix pins (`tools-at-their-pinned-versions`). It reads
# the workflows' lines by awk, each without its comment, since no tool the
# shell pins reads YAML. Each break is one line on standard error,
# release: <file>: <what>, naming the file as it was given, and it exits
# 1 where it finds any; otherwise it says on standard output what the two
# policies declare and what the workflows run.
set -u
if [ $# -eq 0 ]; then
  cd "$(dirname "$0")" || exit 1
fi
policy=${1:-.config/timber.toml}
workflows=${2:-.github/workflows}
gate=${3:-.config/sluice.toml}
workflow=$workflows/timber.yml
pool=$workflows/sluice.yml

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

# The TOML file $1 as JSON in $2. Where taplo cannot read it, its break is
# in $scratch/found: taplo's words of where and why, from its first error,
# the line and column and what it expected there, the path it names left
# out.
json() {
  : >"$scratch/found"
  taplo --colors never get -f "$1" -o json >"$2" 2>"$scratch/said" && return 0
  where=$(sed -n 's/.*:\([0-9][0-9]*:[0-9][0-9]*\)$/\1/p' "$scratch/said" | head -n 1)
  why=$(sed -n 's/.*\^ \(.*\)$/\1/p' "$scratch/said" | head -n 1)
  [ -n "$why" ] || why=$(sed -n 's/^error: //p' "$scratch/said" | head -n 1)
  [ -n "$why" ] || why=$(sed -n 's/.*error=//p' "$scratch/said" | head -n 1)
  echo "it cannot be read as TOML: invalid TOML${where:+ at $where}${why:+, $why}" >"$scratch/found"
  return 1
}

# The breaks of the TOML file $1, read as JSON into $2, by the jq program
# $3, one a line in $scratch/found.
hold() {
  json "$1" "$2" || return 0
  jq -r "$3" "$2" >"$scratch/found" 2>"$scratch/said" ||
    echo "jq could not hold it: $(head -n 1 "$scratch/said")" >"$scratch/found"
}

# What both programs share: a value written as TOML, a list in words, and
# the archives, each with its dist task and the system it is built on.
common=$(
  cat <<'EOF'
def key: if test("^[A-Za-z0-9_-]+$") then . else tojson end;
def toml:
  if type == "array" then "[" + (map(toml) | join(", ")) + "]"
  elif type == "object" then "{ " + (to_entries | map("\(.key | key) = \(.value | toml)") | join(", ")) + " }"
  else tojson end;
def listed: if length < 2 then .[0] // "" else (.[:-1] | join(", ")) + " and " + .[-1] end;
def archives: [
  {output: "weir-x86_64-linux.tar.gz", task: "weir:dist-x86_64-linux", system: "linux-x64", runner: "ubuntu-24.04"},
  {output: "weir-aarch64-linux.tar.gz", task: "weir:dist-aarch64-linux", system: "linux-arm64", runner: "ubuntu-24.04-arm"},
  {output: "weir-aarch64-darwin.tar.gz", task: "weir:dist-aarch64-darwin", system: "pool-macos-arm64", runner: "macos-15"}
];
def holds($what; $key; $want):
  if has($key) | not then "\($what) gives no \($key), where it must give \($key) = \($want | toml)"
  elif .[$key] != $want then "\($what) gives \($key) = \(.[$key] | toml), where it must give \($key) = \($want | toml)"
  else empty end;
def holds_any_order($what; $key; $want):
  if has($key) and (.[$key] | type) == "array" and (.[$key] | sort) == ($want | sort) then empty
  else holds($what; $key; $want) end;
def unknown($what; $known):
  (keys - $known)[] | "\($what) gives \(.), a key that the policy does not give";
EOF
)

# timber's policy's breaks, one a line.
program=$common$(
  cat <<'EOF'

def reads: {
  "Cargo.lock": "the lock of the workspace, whose crates the cloud vendors to build weir",
  "Cargo.toml": "the manifest of the workspace, which Cargo reads for what each crate takes of the workspace",
  "crates/**": "the folder of each member of the workspace",
  "pack/**": "the conformance pack, which weir-pack's build script builds into the crate",
  "rust-toolchain.toml": "the Rust and the musl targets that each archive is built with on the pool",
  ".prototools": "the pins of the Rust, the zig and the cargo-zigbuild that each archive is built with"
};
def wants: {
  name: "weir",
  outputs: (archives | map(.output)),
  paths: (reads | keys),
  prefix: "v",
  projections: (archives | map({key: .output, value: "file"}) | from_entries)
};
def bump: {features_always_bump_minor: true, breaking_always_bump_major: false};
def main: {
  workflow: "https://github.com/boomdrivedev/weir/.github/workflows/timber.yml@refs/heads/main",
  kinds: ["provenance", "promotion"]
};
def forge: {
  workflow: "https://github.com/boomdrivedev/weir/.github/workflows/sluice.yml@refs/heads/main",
  kinds: ["verdict"],
  checks: (archives | map(.task))
};
def claims: [
  {claim: {kind: "provenance", signers: ["main"]}, why: "main's provenance, so a version that main did not sign would count"},
  (archives[] | {claim: {kind: "verdict", check: .task, signers: ["forge"]}, why: "forge's verdict of \(.task), so a version whose \(.output) the pool did not build would count"})
];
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
      holds_any_order("the component"; "outputs"; wants.outputs),
      paths,
      holds("the component"; "prefix"; wants.prefix),
      holds("the component"; "projections"; wants.projections),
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
def build:
  "[build.outputs] naming \(archives | map("\(.task) for \(.output)") | listed)" as $want
  | if has("build") | not then
      "it gives no [build], where it must give \($want), so a publish would build each archive itself"
    elif (.build | type) != "object" or (.build.outputs | type) != "object" then
      "it gives build = \(.build | toml), where it must give \($want)"
    else .build
      | unknown("[build]"; ["outputs"]),
        (.outputs as $outputs
          | (archives[] as $a
              | "[build.outputs.\($a.output | tojson)]" as $what
              | if $outputs | has($a.output) | not then
                  "[build.outputs] names no task for \($a.output), where it names \($a.task)"
                elif ($outputs[$a.output] | type) != "object" then
                  "[build.outputs] gives \($a.output | tojson) = \($outputs[$a.output] | toml), where it must give \($what) with task = \($a.task | tojson)"
                else $outputs[$a.output]
                  | holds($what; "task"; $a.task), unknown($what; ["task"])
                end),
            (($outputs | keys) - (archives | map(.output)) | .[]
              | "[build.outputs] names \(tojson), an output that weir's component does not pack"))
    end;
def signer($name; $want; $why):
  "[signers.\($name)] with \($want | to_entries | map("\(.key) = \(.value | toml)") | join(" and "))" as $whole
  | if (.signers | type) != "object" or (.signers | has($name) | not) then
      "it gives no [signers.\($name)], where it must give \($whole), \($why)"
    elif (.signers[$name] | type) != "object" then
      "it gives signers.\($name) = \(.signers[$name] | toml), where it must give \($whole)"
    else .signers[$name]
      | holds("[signers.\($name)]"; "workflow"; $want.workflow),
        holds_any_order("[signers.\($name)]"; "kinds"; $want.kinds),
        (if $want | has("checks") then holds_any_order("[signers.\($name)]"; "checks"; $want.checks) else empty end),
        unknown("[signers.\($name)]"; $want | keys)
    end;
def signers:
  signer("main"; main; "so timber would sign the publish and the follow as no signer that the policy names"),
  signer("forge"; forge; "so no verdict of the pool's would count toward a version"),
  (if (.signers | type) == "object" then
     (.signers | keys) - ["forge", "main"] | .[] | "it gives [signers.\(key)], a signer that the policy does not name"
   else empty end);
def accepts:
  "[acceptance] with require = \(claims | map(.claim) | toml)" as $want
  | if has("acceptance") | not then
      "it gives no [acceptance], where it must give \($want), so a version that main did not sign, or whose archives the pool did not build, would count"
    elif (.acceptance | type) != "object" then
      "it gives acceptance = \(.acceptance | toml), where it must give \($want)"
    elif (.acceptance.require | type) != "array" then
      .acceptance | holds("[acceptance]"; "require"; claims | map(.claim))
    else .acceptance
      | .require as $require
      | (claims[] | select(.claim as $c | any($require[]; . == $c) | not)
          | "[acceptance] does not require \(.claim | toml), \(.why)"),
        ($require[] | select(. as $c | any(claims[]; .claim == $c) | not)
          | "[acceptance] requires \(toml), a claim that the policy does not require"),
        unknown("[acceptance]"; ["require"])
    end;
def release: {
  channel: "beta",
  runs: {ci: "github-actions"},
  target: {github_release: {credential: "weir-releases", assets: (archives | map(.output))}}
};
def installs:
  "[installations.weir.github]" as $what
  | "\($what) with \(release | to_entries | map("\(.key) = \(.value | toml)") | join(" and "))" as $whole
  | if (.installations | type) != "object" or (.installations.weir | type) != "object" or (.installations.weir | has("github") | not) then
      "it gives no \($what), where it must give \($whole), so no version of weir would become a release on GitHub"
    elif (.installations.weir.github | type) != "object" then
      "it gives installations.weir.github = \(.installations.weir.github | toml), where it must give \($whole)"
    else .installations.weir.github
      | holds($what; "channel"; release.channel),
        holds($what; "runs"; release.runs),
        (if (.target | type) != "object" or (.target.github_release | type) != "object" then holds($what; "target"; release.target)
         else (.target | unknown("\($what)'s target"; ["github_release"])),
           (.target.github_release
             | holds("\($what)'s github_release"; "credential"; release.target.github_release.credential),
               holds_any_order("\($what)'s github_release"; "assets"; release.target.github_release.assets),
               unknown("\($what)'s github_release"; release.target.github_release | keys))
         end),
        unknown($what; release | keys)
    end,
    (if (.installations | type) == "object" then
       .installations | to_entries[] | .key as $component
       | if (.value | type) != "object" then "it gives installations.\($component | key), an installation that the policy does not name"
         else .value | keys[] | select($component != "weir" or . != "github")
           | "it gives [installations.\($component | key).\(key)], an installation that the policy does not name" end
     else empty end);
def top:
  unknown("it"; ["component", "version", "build", "signers", "acceptance", "installations"]);
component, version, build, signers, accepts, installs, top
EOF
)

# The gate's policy's breaks, one a line.
gates=$common$(
  cat <<'EOF'

def branch($name):
  "[branches.\($name | key)]" as $what
  | "[branches.\($name | key).systems_for]" as $systems
  | if (.branches | type) != "object" or (.branches | has($name) | not) then
      "it gives no \($what), so no merge into \($name) builds an archive, where it requires \(archives | map(.task) | listed)"
    else .branches[$name] as $b
      | (archives[] | select(.task as $t | any(($b.require // [])[]; . == $t) | not)
          | "\($what) does not require \(.task), so a merge into \($name) builds no \(.output)"),
        (archives[] as $a
          | ($b.systems_for // {})[$a.task] as $on
          | if $on == [$a.system] then empty
            elif $on == null then "\($systems) sends \($a.task) to no system, where it sends it to \($a.system) alone, the pool's runner of the archive's own system"
            else "\($systems) sends \($a.task) to \($on | toml), where it sends it to \($a.system) alone, the pool's runner of the archive's own system"
            end),
        (if any(($b.trust // [])[]; . == "forge") then empty
         else "\($what) trusts \(($b.trust // []) | toml), where it trusts forge too, so it would not count forge's verdicts of the archives"
         end)
    end;
def pool:
  if (.pools | type) != "object" or (.pools | has("forge") | not) then
    "it gives no [pools.forge], so no runner builds an archive, where it gives the pool that builds each on its own system"
  else .pools.forge as $p
    | ($p | holds("[pools.forge]"; "signer"; "forge")),
      (archives[] as $a
        | ($p.runners // {})[$a.system] as $runner
        | if $runner == $a.runner then empty
          elif $runner == null then "[pools.forge] gives no runner for \($a.system), which \($a.task) runs on, where it gives \($a.system) = \($a.runner | tojson)"
          else "[pools.forge] gives \($a.system) = \($runner | toml), which \($a.task) runs on, where it gives \($a.system) = \($a.runner | tojson)"
          end)
  end;
def sessions:
  if (.signers | type) != "object" or (.signers | has("sessions") | not) then
    "it gives no [signers.sessions], deneb's signer, where it gives one that claims macos-arm64 alone"
  elif (.signers.sessions | type) != "object" then
    "it gives signers.sessions = \(.signers.sessions | toml), where it gives [signers.sessions] that claims macos-arm64 alone"
  elif .signers.sessions.systems == ["macos-arm64"] then empty
  elif .signers.sessions | has("systems") | not then
    "[signers.sessions] names no systems, so it would claim the archives' runs, where it claims macos-arm64 alone"
  else
    "[signers.sessions] gives systems = \(.signers.sessions.systems | toml), so it would claim other runs than deneb's, where it claims macos-arm64 alone"
  end;
branch("main"), branch("bolt/*"), pool, sessions
EOF
)

if [ ! -f "$policy" ]; then
  echo "there is none, so timber would take the whole tree as one component, repository, under its given rule" >"$scratch/found"
else
  hold "$policy" "$scratch/policy.json" "$program"
fi
found "$policy" "$scratch/found"

if [ ! -f "$gate" ]; then
  echo "there is none, so no gate builds an archive, where main and bolt/* each build all three on the pool" >"$scratch/found"
else
  hold "$gate" "$scratch/gate.json" "$gates"
fi
found "$gate" "$scratch/found"

# The folder's breaks: each of the three workflows it holds that is not
# there, and each other file, one a line.
{
  [ -f "$pool" ] ||
    echo "$pool: there is none, so no run of the pool's is dispatched or signed, where the folder holds sluice.yml, sluice-pr.yml and timber.yml"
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

# Each line of a workflow without its comment, its indent and the dash of
# a list item, so `uses:` and `run:` are the keys of a step, and each
# other line is matched whole. used is the action that a `uses:` line
# names, and named says whether it is the given action by @v1 or by a
# commit's full hash.
lines=$(
  cat <<'EOF'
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
}
function named(used, action,   ref) {
  if (index(used, action "@") != 1) return 0
  ref = substr(used, length(action) + 2)
  return ref == "v1" || (length(ref) == 40 && ref ~ /^[0-9a-f]+$/)
}
EOF
)

# timber.yml's breaks, one a line.
steps=$lines$(
  cat <<'EOF'

BEGIN {
  action = "boomdrivedev/timber-action"
  by = action ", by @v1 or by a commit's full hash"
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
  need[7] = "credentials: |"
  why[7] = "the credentials that the action reads, a line each, the action's input"
  need[8] = "${{ secrets.TIMBER_CREDENTIALS }}"
  why[8] = "the credentials of the dispatch's installation, in the action's input credentials"
  need[9] = "weir-releases=${{ github.token }}"
  why[9] = "the job's own token, by the name that weir's release on GitHub reads, in the action's input credentials"
}
line ~ /^uses:/ { uses[++n] = used }
line ~ /^run:/ {
  print "line " NR " runs a command, " line ", where the action alone installs timber, writes its settings and runs its publish, its follow and its apply"
}
END {
  if (n == 0) {
    print "no step uses an action, where its one step uses " by
  } else if (n != 1 || !named(uses[1], action)) {
    list = uses[1]
    for (i = 2; i <= n; i++) list = list (i == n ? " and " : ", ") uses[i]
    print "its steps use " list ", where its one step uses " by
  }
  for (i = 1; i <= 9; i++) {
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

# sluice.yml's breaks, one a line: the checks job's push of each build's
# cache entry. Where it is not there, the folder's break names it.
push=$lines$(
  cat <<'EOF'

BEGIN {
  action = "boomdrivedev/timber-action/push"
  need[2] = "checkout: ${{ steps.sluice.outputs.checkout }}"
  why[2] = "the checkout that the checks ran in, which the push reads its cache entries from"
  need[3] = "registry: ${{ vars.TIMBER_REGISTRY }}"
  why[3] = "the registry of timber's store, which the push writes to"
  need[4] = "packages: write"
  why[4] = "which lets the checks job's own token push to GitHub's registry"
}
line ~ /^uses:/ && index(used, action "@") == 1 {
  pushes = 1
  if (!named(used, action)) print "line " NR " uses " used ", where it names " action " by @v1 or by a commit's full hash"
}
END {
  if (!pushes) print "no step uses " action ", by @v1 or by a commit's full hash, the step that pushes each build's cache entry to timber's store"
  for (i = 2; i <= 4; i++) {
    if (!(need[i] in seen)) print "it holds no line " need[i] ", " why[i]
  }
}
EOF
)

if [ -f "$pool" ]; then
  awk "$push" "$pool" >"$scratch/found"
  found "$pool" "$scratch/found"
fi

[ "$status" -ne 0 ] || echo "release: $policy declares weir as one component of weir-x86_64-linux.tar.gz, weir-aarch64-linux.tar.gz and weir-aarch64-darwin.tar.gz, each packed as its own file, over Cargo.lock, Cargo.toml, crates/**, pack/**, rust-toolchain.toml and .prototools, with the prefix v, and gives the family's bump: a feature bumps the minor version, and a breaking change bumps the minor version while the major version is 0. weir:dist-x86_64-linux, weir:dist-aarch64-linux and weir:dist-aarch64-darwin build the three archives. Its signer main is the workflow timber on main, of provenance and promotion, and its signer forge is the workflow sluice on main, of the verdicts of the three dist tasks; it requires main's provenance and each verdict. Its installation weir.github follows beta and makes each version a release on GitHub that holds the three archives. $gate has main and bolt/* each build the three archives, each on its own system on the pool, which has a runner for linux-x64, linux-arm64 and pool-macos-arm64, and sessions claims macos-arm64 alone. $workflows holds sluice.yml, sluice-pr.yml and timber.yml alone; the pool's run pushes each build's cache entry by boomdrivedev/timber-action/push, and timber.yml runs boomdrivedev/timber-action as its one step, with the registry, the drive and the credentials, the job's own token as weir-releases among them, as its inputs; each names its action by @v1 or by a commit's full hash"
exit $status
