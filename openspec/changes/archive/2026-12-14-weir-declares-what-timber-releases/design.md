# Design

## Context

See proposal.md for why. Since `weir-is-versioned-by-timbers-publish`,
no manifest of weir's names a version, `weir --version` names the
revision and the build, and `cliff.toml` holds the template of weir's
notes, with no bump and no tag pattern. weir has no tag, no workflow and
no `.config/timber.toml`.

timber reads `.config/timber.toml` at a landed revision of the branch
that it governs (`the-policy-is-read-from-a-landed-revision@eb34397cb996`).
It reads each `[[component]]` with its `name`, `outputs`, `paths` and
`prefix`, each output's projection and build task, and the rule
`[version]` (`a-version-belongs-to-a-declared-component@599ce9146994`).
It derives a version for one component from the commits since the
component's last release tag that touch its paths, and it matches each
path as a glob whose `*` matches `/` too. With no file, the tree is one
component, `repository`, over every path, under timber's given rule:
both bump settings `true`, the initial version `0.1.0` and the
prerelease `pre`.

The other tools declare themselves the same way. boom, flume,
headwater, millpond and Rollway each declare one component that packs
no output, over what the tool's package is built from, with the prefix
`v` and the bump `features_always_bump_minor = true`,
`breaking_always_bump_major = false`. sluice and timber pack archives,
each built by a moon task whose verdict their Actions pool signs.

What the family takes of weir, and what each build reads of its tree:

- Each tool takes weir's crates by git, at one revision of weir for
  every crate, in its `Cargo.toml`. Cargo reads weir's root
  `Cargo.toml`, for what each crate takes from `[workspace.package]`,
  `[workspace.dependencies]` and `[workspace.lints]`, and each crate's
  folder under `crates/`. It reads no lock of weir's.
- `weir-pack`'s build script reads every file under `pack/` and builds
  it into the crate as a table of bytes
  (`a-builds-table-of-fixed-bytes-is-no-state@35765814e0d7`). So a tool
  that takes `weir-pack` builds weir's `pack/` into its binary.
- `weir-schema` carries its emitter as `crates/weir-schema/emitter/emit.mjs`,
  the bundle that `packages/schema-effect` makes and
  `schema-effect:bundle` holds to its source. No build reads
  `packages/`.
- The cloud builds the `weir` command from weir's source at one
  revision, with Nix's `buildRustPackage`, which vendors the crates that
  `Cargo.lock` names. It builds with nixpkgs' Rust, not with
  `.prototools`'s.

No other part of the tree reaches a tool or the cloud: the specs, the
shell, the moon configuration, the TypeScript package, the licenses,
`deny.toml`, `cliff.toml` and the pages at the root.

The claims that bind this change:

- `no-file-of-a-tree-carries-a-version@18dd08b92756`
- `the-policy-is-read-from-a-landed-revision@eb34397cb996`
- `mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`
- `a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`
- `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`
- `a-version-belongs-to-a-declared-component@599ce9146994`
- `each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision@ac0289e9480d`
- `a-builds-table-of-fixed-bytes-is-no-state@35765814e0d7`
- `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`, for
  decision 6
- `a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a`, for decision 5
- `one-task-per-check@1c550fb50c1d`,
  `a-tasks-key-names-only-files-the-commit-holds@3c7bea18acdf`,
  `tools-at-their-pinned-versions@274efe1244ff` and
  `each-tracked-file-has-a-formatter@7bd720a7a6c1`, for the tasks and
  the files that decisions 5 and 6 add
- `no-task-reads-markdown@a25dda6425d7`: the check reads TOML alone
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`, for
  each comment that the change writes

## Goals / Non-Goals

**Goals:**

- timber's publish names, tags and records each version of weir from a
  policy that the tree declares, and from nothing a publisher supplies.
- A landing makes a version of weir where it changes what a tool's
  build or the cloud's build of `weir` reads of weir's tree, and no other
  landing makes one.
- A moon task holds the policy to the spec, with a table of cases for
  each kind of break.

**Non-Goals:**

- Main's workflow, the signer of main's job, `[signers.main]`, and
  `[acceptance]`. The job runs `timber publish` and `timber follow` by
  timber's own action
  (`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`),
  and its change names its identity.
- An installation, any channel's policy, and a dependency channel that
  a tool's pin of weir is held to.
- A change to how a tool or the cloud takes weir. Each still names a
  revision.
- A `[bump]` table or a `tag_pattern` in `cliff.toml`. timber reads the
  bump from the policy alone.

## Decisions

### 1. One component, `weir`, that packs no output

`.config/timber.toml` declares one `[[component]]`, named `weir`, with
`outputs = []`, no `projections`, and no `[build.outputs]`. A version
of weir is a name and a tag on the commit that main landed, as a
version of boom and of millpond is. A tool takes weir's crates at that
commit, and the cloud builds `weir` from it.

- Not taken: an archive of `weir` for each system, packed as `file`, as
  sluice's are. Each needs a moon task that builds it on its own system
  and a pool that signs its verdict, and weir has neither. The cloud
  builds `weir` from source, and no host installs it.
- Not taken: one component for each crate. Every tool takes every crate
  at one revision, and Cargo takes another revision as another crate,
  so the crates move together
  (`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision@ac0289e9480d`).
- Not taken: no `[[component]]`. timber would take the whole tree as
  `repository`, so a landing of the specs or the shell alone would make
  a version, and a breaking change would make weir 1.0.0.

### 2. The paths are what a build of weir reads

```toml
paths = ["Cargo.lock", "Cargo.toml", "crates/**", "pack/**"]
```

These are the files of Context's list: the workspace's manifest and
lock, the folder of every member, and the pack. A path names a folder
whole, so a new crate under `crates/`, or a new case of the pack, needs
no change here.

The paths leave out:

- `.prototools`. It pins the Rust, Node and pnpm of weir's shell. A
  tool builds weir with its own Rust, and the cloud with nixpkgs'.
- `packages/**`, `package.json`, `pnpm-lock.yaml` and
  `pnpm-workspace.yaml`. A build takes the emitter's bundle under
  `crates/`. A change to the emitter's source moves the version when its
  bundle changes.
- `devenv.nix`, `devenv.lock`, `treefmt.nix`, `.moon/`, the moon files at
  the root, `.config/`, `.claude/`, `openspec/`, the check scripts and
  their cases, `cliff.toml`, `deny.toml`, the licenses and the pages at
  the root.

- Not taken: `.prototools` among the paths, as each tool with a flake
  names it. Those flakes read it for their Rust. weir has no flake, and
  no build of weir reads it.
- Not taken: `packages/**` among the paths. A version would carry a
  change to the emitter's tests that no build takes.
- Not taken: the crates' sources alone, such as `crates/*/src/**` and
  `crates/*/build.rs`. A landing of a crate's tests alone would make no
  version, but a file that a crate's build comes to read elsewhere in
  its folder would fall outside the component.

### 3. The prefix is `v`

`prefix = "v"`, as each tool of the family tags its versions. weir has
no tag, so timber's first publish of weir names `v0.1.0`, the rule's
initial version.

### 4. The bump is the family's

```toml
[version]
features_always_bump_minor = true
breaking_always_bump_major = false
```

A feature bumps the minor version, and a breaking change bumps the minor
version while the major version is 0, as each tool of the family takes
it. The table gives no `initial`, so the first version is timber's given
`0.1.0`. It gives no `prerelease`, so a prerelease is timber's given
`pre`. It gives no `prefix`, which only the one component of a policy
with no `[[component]]` takes.

- Not taken: timber's given rule. A change to the public API of a crate
  is a breaking change, and the first would make weir 1.0.0, which no one
  has decided.

### 5. `root:release` holds the policy

`sh check-release.sh [<policy>]` reads the policy, `.config/timber.toml`
beside the script unless given, as JSON through `taplo get -o json`, and
holds the JSON with jq, both the shell's pinned tools
(`tools-at-their-pinned-versions@274efe1244ff`). It holds the policy to
the spec, one finding for each break, each one line,
`release: <policy>: <what>`, on standard error, and exits 1 where it
finds any:

| kind of break | what it says |
|---|---|
| no policy | there is none, so timber would take the whole tree as one component, `repository`, under its given rule |
| not TOML | it cannot be read as TOML, with taplo's own words of where and why |
| not one component | the number of components it declares and their names, where it declares one, `weir` |
| a key that gives another value | the key, the value it gives and the value it must give |
| a key left out | the key, and the value it must give |
| a key that the policy does not give | the key |
| a path left out | the path, and what the build reads under it |
| a path added | the path, which no build of weir reads |

The keys it holds are the component's `name`, `outputs` and `prefix`,
and `[version]`'s two settings. A key that the policy does not give is
a key of the component other than `name`, `outputs`, `paths` and
`prefix`, a key of `[version]` other than its two settings, or a
top-level `outputs`, `projections` or `build`, which declare an output.
It holds no other top-level key, so the change that writes main's job
adds `[signers]` and `[acceptance]` beside these with no change to the
check. It compares the paths as a set, since timber reads no order.
Where it finds nothing, it says on standard output that the policy
declares weir as one component that packs no output, over its four
paths, with the prefix `v` and the family's bump, and exits 0.

`root:release` runs it over the tree, tagged `check-fast`, its inputs
the policy, the script, `/devenv.nix` and `/devenv.lock`. It is no
format, lint or type check, so the gate does not run it
(`one-task-per-check@1c550fb50c1d`).

The check holds what the policy declares, which no code of weir's
holds: which landings make a version, under which name and which bump.
It checks no pattern of the code, so
`a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a` does not rule
it out. weir's specs ask a moon task to prove each scenario, and this
is that task. It reads the file in the worktree, not at a landed
revision: it is not timber, and it reads no policy for a publish.

- Not taken: nix's `builtins.fromTOML`, as headwater's check reads its
  policy. weir's shell pins no nix, and taplo is the TOML reader that
  its shell pins.
- Not taken: the paths read from what a build reads, as headwater's
  check reads `flake.nix`. weir has no flake, and Cargo's build of a
  crate gives no list of the files that it read outside the crate. The
  spec gives the list, and a change that makes a build read another
  file changes the spec.

### 6. `root:release-cases`: one case for each kind of answer

`release-cases/` holds one folder for each kind of answer that
`check-release.sh` gives: the policy that holds, and each kind of
break in decision 5's table, one case each
(`wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`):

| case | its policy |
|---|---|
| `a-policy-that-holds` | the spec's policy |
| `no-policy` | none |
| `a-policy-that-is-not-toml` | a line that is not TOML |
| `two-components` | a second component, `site` |
| `a-key-that-gives-another-value` | the prefix `weir-v` |
| `a-key-left-out` | no `[version]` |
| `a-key-the-policy-does-not-give` | a `[build.outputs."weir.tar.gz"]` |
| `a-path-left-out` | no `pack/**` |
| `a-path-added` | `packages/**` among the paths |

Each folder holds the case's input whole, `timber.toml`, but
`no-policy`, and its answer, `said.txt`: what `check-release.sh` prints
over that file, standard output and standard error as one stream, then
a line `exit <n>`. `sh check-release-cases.sh` runs `check-release.sh`
over each folder's `timber.toml` from the workspace's root, so each
answer names the case's file by its path from the root, and compares
the answer with `said.txt` byte for byte. It prints each case that
differs as one line, `release-cases: <case>: <what>`, with the
difference beneath it, exits 1 where any differs or where it finds no
case, and says how many cases hold otherwise.
`sh check-release-cases.sh --write` writes each `said.txt` from the
answer instead, for a person or an agent to read before committing it.
So no expected words stand in the scripts' code.

`root:release-cases` runs it, tagged `check-fast`, its inputs both
scripts, `/release-cases/**/*`, `/devenv.nix` and `/devenv.lock`.

The answers are compared byte for byte, so no formatter may rewrite
them, and one input is not TOML on purpose:

- `treefmt.nix`'s excludes name `release-cases/*/said.txt` and
  `release-cases/a-policy-that-is-not-toml/timber.toml`, each with its
  reason (`each-tracked-file-has-a-formatter@7bd720a7a6c1`).
- `.taplo.toml` excludes `release-cases/a-policy-that-is-not-toml/timber.toml`,
  so `root:lint-toml` and treefmt's taplo pass over it. taplo honours its
  `exclude` for a file named on its command line too.

Every other case's `timber.toml` is TOML, which taplo formats and
`root:lint-toml` lints.

- Not taken: the cases written into the script as data, each with its
  expected words, as `check-licenses-cases.sh` holds its cases. An
  expected message in a test's code breaks
  `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`.
- Not taken: a case for each key that a break can name, such as one for
  the name and one for the prefix. One case proves each kind.

### 7. The words of the tree name the policy

- `cliff.toml`'s opening comment says, in place of its words that
  timber's version rule gives the bump, the initial version and the
  prefix, that timber's policy, `.config/timber.toml`, gives the bump
  and the prefix of the tag, so this file names neither.
- The README's table of the repository gains a row for
  `.config/timber.toml`, and a short section, Releases, says that a
  landing on `main` that changes `Cargo.toml`, `Cargo.lock`, `crates/`
  or `pack/` is a version of weir, `v<x.y.z>`, which timber's publish
  names and tags on the landed commit.
- `CLAUDE.md`'s check-fast row names timber's policy for weir, held by
  `root:release` with its cases, and its list of the root's tasks names
  `release` and `release-cases`. A paragraph, Releases, says that
  `.config/timber.toml` declares weir as one component with its paths,
  its prefix and its bump, and that a change that makes a build of weir
  read a file outside the paths adds the path to the policy, to the spec
  `versioning` and to the check in the same change.
- The policy's comments say what each table declares and why, naming
  the claims by name, in the form of millpond's and boom's, and say that
  the signer, the acceptance and the installations come with main's job.

### 8. The claim

Decisions 1 to 6 are proposed to Boom as one decision that binds weir,
`weir-is-one-timber-component-over-what-a-build-of-weir-reads@04b8e9d98e5b`,
with this design as its origin and
`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`
as its cause. It waits for the person's accept.

## Risks / Trade-offs

- [A landing of a crate's tests or a crate's `moon.yml` alone makes a
  version, though no build takes anything new] → It is a prerelease
  unless its commits are a feature or a fix, and a prerelease waits for
  the next release. Each tool of the family takes the same cost.
- [A crate's build comes to read a file outside the paths, as
  `weir-pack`'s reads `pack/`] → `CLAUDE.md` says that such a change
  adds the path to the policy, the spec and the check. A folder that is
  named whole needs nothing for a new file in it.
- [The policy names no signer until main's job lands] → Nothing runs
  `timber publish` for weir before that job, which adds `[signers.main]`
  and `[acceptance]`, and the check holds neither.
- [taplo's words in `a-policy-that-is-not-toml`'s answer change with
  taplo's release] → taplo is the release `devenv.lock` pins, and both
  are inputs of `root:release-cases`. A move of the pin that changes
  taplo's words is answered with `--write` in the same change.
- [The check reads the worktree's policy, which a submission can change
  with its spec] → The spec changes only through a change, and timber
  reads the policy at a landed revision alone.

## Migration Plan

The policy binds only once it lands on `main`, and timber reads it from
there. The first landing on `main` after main's job exists is the first
that timber publishes, `v0.1.0`. To roll back, a change removes
`.config/timber.toml`, its check and its cases.
