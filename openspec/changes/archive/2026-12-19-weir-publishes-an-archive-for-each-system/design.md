# Design

## Context

See proposal.md for why. Today `.config/timber.toml` declares weir as one
component that packs no output, and `root:release` holds it to the spec
`versioning` through `check-release.sh` and its cases in
`release-cases/`, each case a folder with its policy and its workflows
whole and its answer, `said.txt`
(`wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`).
`.config/sluice.toml` requires `#check-static` and `#check-fast` on main
and `bolt/*`, trusts `sessions` alone, and names a pool `forge` on one
`linux-x64` runner that no gate sends a run to. weir's `--version` line
already names its revision and its build
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@ba6c7cf445c1`).
weir's binary builds from Rust alone: no crate that it takes compiles C.

sluice and timber already publish their Linux archives this way, and
this design follows them: sluice's `crates/sluice/dist.sh`, which
timber's `crates/timber/dist.sh` copies, its `cli:dist-*` tasks, its
`rust-toolchain.toml` and `check-toolchain.sh`, and timber's
`.config/sluice.toml`, `.config/timber.toml` and
`.github/workflows/sluice.yml`.

Two facts of the hosts and the actions bound the design:

- deneb's host runs sluice 0.133.0, which reads every policy of weir's
  branches. It refuses `[pools.forge] setup`: "[pools.forge] names more
  than one kind: github and setup; it names one". It reads `systems`,
  `systems_for` and a `sessions` signer that claims `macos-arm64` alone.
- `boomdrivedev/timber-action@v1` pins timber's fix build
  `timber-9b50b2c`, whose release file names only
  `timber-x86_64-linux.tar.gz` and `timber-aarch64-linux.tar.gz`. So
  `timber-action/push` refuses on a macOS runner ("the release file names
  no SHA-256 of timber-aarch64-darwin.tar.gz"), and deneb cannot push a
  cache entry either: it gets no token for `ghcr.io`.

## Goals / Non-Goals

**Goals:**

- Each version of weir carries `weir-x86_64-linux.tar.gz` and
  `weir-aarch64-linux.tar.gz` in the drive's registry, the bytes that
  the gate built and tested on the pool.
- A merge into a bolt builds the same archives as a merge into main.
- A check on deneb holds every file that says how the archives are made
  and published, and a table of cases holds each kind of its answers.

**Non-Goals:**

- A macOS archive (decision 1).
- A setup named by the pool (decision 2).
- A site, a GitHub release, a docs page or a Boomdrive set for weir:
  weir's archives serve the family's jobs alone.
- A version of a bolt published by timber: `timber.yml` publishes the
  landings of main alone, as it does now.

## Decisions

### 1. Two Linux archives now, and no macOS archive

weir publishes `weir-x86_64-linux.tar.gz` and
`weir-aarch64-linux.tar.gz`. `weir-aarch64-darwin.tar.gz` stays out of
`dist.sh`, the moon tasks, both gates and timber's policy. The planner
chose this, following the person's ruling for sluice of 2026-12-17:
"Publish sluice's Linux archives now; Mac comes back with the cloud's
registry". The family's jobs run on Linux runners.

This departs from
`every-family-tool-has-a-command-line-for-each-system-and-a-site@008d87057759`,
which a tool whose policy declares no archive for a system it runs on
breaks. A publish takes each archive from the cache entry that its
verdict names, and refuses the version, naming the first archive whose
entry the store lacks
(`a-publish-with-verdicts-asks-the-build-seam-for-nothing@6c7560548546`).
A macOS archive's entry cannot reach the store (see Context), so while
the policy declared it, every version of weir would be refused. timber
with no version for a pool's system is stuck for that system
(`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@d0b19605ecdb`),
and its fix is timber's and timber-action's.

The darwin archive comes back when timber publishes a macOS build that
timber-action takes. Then `dist.sh` builds `aarch64-darwin` with `cargo
build` and Apple's toolchain, as sluice's does, the moon project gains
`weir:dist-aarch64-darwin`, both gates require it on a macOS runner of
the pool, and the policy declares it with its verdict.

Not taken: a timber and timber-action change first, then this change
with three archives, which waits on two other repositories; and
`weir:dist-aarch64-darwin` required by both gates with no output
declared, which builds an archive that no version carries.

The site departs from the same claim: weir has no site, as its brief
gives it. The claim's own words leave out a library that no person
installs, and weir's archives serve the family's jobs, not people.

### 2. The pool names no setup

`[pools.forge]` names no `setup`. sluice-action at `1d8f0b5`, which
weir's two pool workflows run, installs proto for a pool that names no
setup (its `unnamedSetup`, the person's choice of 2026-12-17), and
sluice's and timber's pools rely on that. Writing `setup = "proto"`
would make deneb's sluice 0.133.0 refuse every policy of weir's branches,
and stop every gate. The planner chose this.

This departs from `a-pool-names-the-setup-of-its-machines@07e1ef77d719`,
whose point 8 asks every pool to name its setup. The commit that moves
deneb to a sluice that reads the key writes `setup = "proto"` with it.

### 3. `dist.sh`: sluice's script for the `weir` package and the Linux systems

`crates/weir/dist.sh <system>` is sluice's `crates/sluice/dist.sh` for
the package `weir` and its one binary, `weir`, and for the two Linux
systems alone. sluice's script owns how a family archive is built, and
timber's copies it; weir's head comment names sluice's as the one it
follows, so a fix to one goes to each. It:

1. takes `x86_64-linux` or `aarch64-linux`, each with its musl target,
   and answers any other word with its usage and exit 2;
2. refuses a host of another system, by `uname -s` and `uname -m`,
   naming both, before anything runs;
3. requires `CARGO_TARGET_DIR`, which the task sets;
4. reads the zig and the cargo-zigbuild that `.prototools` lists and
   fails, naming both releases, unless `zig env`'s `zig_exe` answers
   that zig's version and the cargo-zigbuild that `cargo zigbuild` runs,
   the one in cargo's home before `PATH`'s, answers that release. It
   gives cargo-zigbuild that zig by `CARGO_ZIGBUILD_ZIG_PATH`, and no
   Python;
5. runs `cargo zigbuild --release --locked -p weir --target <target>`;
6. fails unless the built `weir --version` begins `weir revision`, and
   unless `readelf -l` shows no `INTERP` header, the static check;
7. packs `weir` alone into `crates/weir/dist/weir-<system>.tar.gz` and
   says the archive and the version line.

Not taken: weir owning the family's script, since weir is the family's
shared code. sluice owns it now and timber copies it, so moving the
owner is a change of all three.

### 4. A table of cases for `dist.sh`

`crates/weir/check-dist-cases.sh`, run by `weir:dist-cases`, holds
`dist.sh` to `crates/weir/dist-cases/`, as the root's case scripts hold
theirs. Each case is a folder with `case.toml` and `said.txt`. For each
case the script makes a scratch tree: a copy of `dist.sh` at
`crates/weir/dist.sh`, a `.prototools` that lists the case's zig and
cargo-zigbuild, a stand-in folder first on `PATH`, cargo's home and the
target folder. The stand-ins, written from `case.toml` by the script:

| stand-in | what the case gives it |
|---|---|
| `uname` | the host's `-s` and `-m` |
| `zig` | the release that `zig version` answers; `zig env` names the stand-in itself as `zig_exe` |
| `cargo-zigbuild` | the release that `--version` answers, on `PATH`, and one in cargo's home where the case gives it |
| `cargo` | logs its arguments and `CARGO_ZIGBUILD_ZIG_PATH`, and writes a `weir` that answers the case's version line |
| `readelf` | its program headers, with or without `INTERP` |

`case.toml` gives `system`, `host`, `zig_listed` (none for a case with
no zig listed), `zig`, `zigbuild_listed`, `zigbuild`, `zigbuild_in_home`
(none where cargo's home holds none), `version` and `interpreter`. The
script reads it by taplo. The answer is the script's standard output
and error as one stream, then each line the stand-ins logged, then the
archive's files by `tar -tzf`, or a line that there is none, then
`exit <n>`. The scratch tree's path in any line is written `<tree>`, so
each answer is the same on every host. `--write` writes each
`said.txt`, as `check-release-cases.sh --write` does.

The cases are the nine that the spec `command-archives` names:
`an-x86_64-linux-archive`, `an-aarch64-linux-archive`,
`a-system-it-does-not-build`, `a-host-of-another-system`,
`a-zig-other-than-the-one-listed`,
`a-cargo-zigbuild-other-than-the-one-listed`, `no-zig-listed`,
`a-binary-linked-dynamically` and `a-binary-that-names-no-revision`.

`weir:dist-cases` is tagged `check-fast`: it builds nothing and runs in
a second. Its inputs are `dist.sh`, the case script, the cases,
`/devenv.nix` and `/devenv.lock`. `treefmt.nix` excludes
`crates/weir/dist-cases/*/said.txt`, which the task compares byte for
byte; `case.toml` stays taplo's.

Not taken: a Rust test of the script in `crates/weir/tests`, as sluice's
`tests/dist.rs` is. Its expected words stand in its code, which
`wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d` breaks,
and the crate's tests run units and the binary alone
(`logic-is-tested-as-units-and-few-tests-run-the-binary@85a7e3da7f26`).

### 5. The dist tasks carry no layer

`crates/weir/moon.yml` gains, for each system:

```yaml
dist-x86_64-linux:
  command: 'sh crates/weir/dist.sh x86_64-linux'
  inputs: ['/crates/**/*', '!/crates/weir/dist/**/*', '/pack/**/*', '/Cargo.toml', '/Cargo.lock', '/rust-toolchain.toml', '/.prototools', '@group(ignored)']
  outputs: ['dist/weir-x86_64-linux.tar.gz']
  env: {CARGO_TARGET_DIR: 'target/dist'}
  options: {runFromWorkspaceRoot: true}
```

The inputs are the component's paths
(`a-components-paths-hold-every-file-its-release-is-built-from@bffd7b8b4ee9`),
so `/devenv.nix` and `/devenv.lock`, which the pool never reads, are not
among them; a crate's check tasks keep theirs. Neither task is tagged:
each gate requires both by name, and no layer may run them on deneb,
where `dist.sh` refuses the host. `crates/weir/dist/` joins `.gitignore`
and, as `!/crates/weir/dist/**`, the group `ignored` in
`.moon/tasks/all.yml`
(`every-gate-task-leaves-out-what-git-ignores`).

### 6. The toolchain's pins

`.prototools` lists `zig = "0.17.1"` and
`"cargo:cargo-zigbuild" = "0.24.1"`, sluice's and timber's releases, so
every family archive links with one zig
(`the-linux-archives-build-with-zig-from-the-trees-pins@ec57965d6bd8`).
proto's own Zig plugin checks zig against ziglang.org's index, and its
cargo backend installs cargo-zigbuild from crates.io. devenv's
`weir:proto:install` installs both on entering the shell.

`rust-toolchain.toml` gives `channel = "1.99.1"`,
`components = ["clippy", "rustfmt"]`,
`targets = ["x86_64-unknown-linux-musl", "aarch64-unknown-linux-musl"]`
and `profile = "minimal"`, as sluice's does. On the pool, rustup adds
each target at the first cargo in the tree; on a host the shell's
`RUSTUP_TOOLCHAIN` names the same release. `.prototools`' comment on
Rust's one pin says that `rust-toolchain.toml` names it too, held to it.

`check-toolchain.sh` adds sluice's three checks: `rust-toolchain.toml`'s
channel is `.prototools`' `rust`, it lists both musl targets, and the
zig and the cargo-zigbuild that `cargo zigbuild` would run are the
listed releases (`tools-at-their-pinned-versions@274efe1244ff`).
`root:toolchain` takes `/rust-toolchain.toml` among its inputs.

### 7. The gate's policy

`.config/sluice.toml` becomes, besides its comments:

```toml
[tests]
runner = "moon"
toolchain = ["devenv", "print-dev-env"]

[signers.sessions]
ssh = "deneb ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIHGx/Ip3yodP/Rg3DdMAjJXoYuBmMxTLpPrka3ei69M/ sluice deneb"
systems = ["macos-arm64"]

[branches."bolt/*"]
required = ["#check-static", "#check-fast", "weir:dist-x86_64-linux", "weir:dist-aarch64-linux"]
systems = ["macos-arm64"]
trust = ["sessions", "forge"]
parallel = 4
batch = false
flaky = "fail"
timeout = "20m"
remote = "origin"

[branches."bolt/*".systems_for]
"weir:dist-x86_64-linux" = ["linux-x64"]
"weir:dist-aarch64-linux" = ["linux-arm64"]

[branches.main]
required = ["#check-static", "#check-fast", "weir:dist-x86_64-linux", "weir:dist-aarch64-linux"]
systems = ["macos-arm64"]
trust = ["sessions", "forge"]
parallel = 2
batch = false
flaky = "fail"
timeout = "20m"
remote = "origin"

[branches.main.pull_requests]
reviews = 0

[branches.main.systems_for]
"weir:dist-x86_64-linux" = ["linux-x64"]
"weir:dist-aarch64-linux" = ["linux-arm64"]

[systems]
macos-arm64 = { os = "macos", arch = "aarch64" }
linux-x64 = { os = "linux", arch = "x86_64" }
linux-arm64 = { os = "linux", arch = "aarch64" }

[signers.forge]
github = { workflow = ".github/workflows/sluice.yml", ref = "refs/heads/main" }

[pools.forge]
github = { workflow = ".github/workflows/sluice.yml" }
signer = "forge"
runners = { linux-x64 = "ubuntu-24.04", linux-arm64 = "ubuntu-24.04-arm" }
```

deneb's sluice 0.133.0 reads this policy. `#check-static` and
`#check-fast` run on deneb, `macos-arm64`, as now. Each dist task goes to
the pool alone, since `sessions` claims `macos-arm64` alone, and both
branches count `forge`'s verdicts
(`a-bolts-merge-builds-the-same-files-as-a-merge-into-main@5ae057099787`).

Both branches' `timeout` is `20m`, timber's: a pool run installs proto's
pins, cargo-zigbuild built from crates.io among them, and then builds
weir with `--release` from a cold cache. Not taken: `10m`, which such a
run can pass.

### 8. The pool's workflows

`.github/workflows/sluice.yml`'s run job is granted `packages: write`
beside `contents: read`, and between its two `# sluice:` lines runs:

```yaml
- uses: boomdrivedev/timber-action/push@v1
  if: ${{ !cancelled() && steps.sluice.outputs.checkout != '' }}
  with:
    checkout: ${{ steps.sluice.outputs.checkout }}
    registry: ${{ vars.TIMBER_REGISTRY }}
```

with the comment that sluice's and timber's give it
(`timbers-action-pushes-a-checks-jobs-cache-entries@cc018757fb0c`,
`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action@f003ba29d660`).
Its sign-head matrix is `[linux-arm64, linux-x64]`, and `sluice-pr.yml`'s
matrix includes `{system: linux-arm64, runner: ubuntu-24.04-arm}` beside
`linux-x64`, the pool's runners, as `sluice init actions` writes them.
The run job's comment on its action says that the action installs proto
because the pool names no setup (decision 2).

### 9. timber's policy

`.config/timber.toml` becomes, besides its comments:

```toml
[[component]]
name = "weir"
outputs = ["weir-x86_64-linux.tar.gz", "weir-aarch64-linux.tar.gz"]
paths = ["Cargo.lock", "Cargo.toml", "crates/**", "pack/**", "rust-toolchain.toml", ".prototools"]
prefix = "v"
projections = { "weir-x86_64-linux.tar.gz" = "file", "weir-aarch64-linux.tar.gz" = "file" }

[version]
features_always_bump_minor = true
breaking_always_bump_major = false

[build.outputs."weir-x86_64-linux.tar.gz"]
task = "weir:dist-x86_64-linux"

[build.outputs."weir-aarch64-linux.tar.gz"]
task = "weir:dist-aarch64-linux"

[signers.forge]
workflow = "https://github.com/boomdrivedev/weir/.github/workflows/sluice.yml@refs/heads/main"
kinds = ["verdict"]
checks = ["weir:dist-x86_64-linux", "weir:dist-aarch64-linux"]

[signers.main]
workflow = "https://github.com/boomdrivedev/weir/.github/workflows/timber.yml@refs/heads/main"
kinds = ["provenance", "promotion"]

[acceptance]
require = [
  { kind = "provenance", signers = ["main"] },
  { kind = "verdict", check = "weir:dist-x86_64-linux", signers = ["forge"] },
  { kind = "verdict", check = "weir:dist-aarch64-linux", signers = ["forge"] },
]
```

deneb's timber reads it: `timber policy` over this file answers main's
provenance and each task's verdict by `forge`, "of built artifacts
alone" (`the-policy-names-the-artifacts-each-claim-is-asked-of@0aa230145305`).
Each archive is packed as `file`, its own bytes, as sluice's and
timber's are. No `[installations]` follows a channel: weir has no GitHub
release, is in no Boomdrive set and has no docs page. The head comment
says what a version carries, and that the darwin archive comes back
with timber's macOS build (decision 1).

### 10. `check-release.sh` holds the gate and the push

`check-release.sh` takes a third argument, the gate's policy,
`.config/sluice.toml` beside it unless given, read by taplo and jq as
the timber policy is. Each break is one line, as now:

| input | what it holds |
|---|---|
| timber's policy | the component of decision 9, its keys and its paths; `[build.outputs]` names each archive's task and no other output; `[signers.forge]` and `[signers.main]` and no other signer; `[acceptance]` requires main's provenance and `forge`'s verdict of each task; no top-level key but `component`, `version`, `build`, `signers` and `acceptance` |
| the gate's policy | there is one; main and `bolt/*` each require both tasks, send each by `systems_for` to its system alone and trust `forge`; `[pools.forge]` signs as `forge` with a runner for each system; `[signers.sessions]` claims `macos-arm64` alone |
| `sluice.yml` | where it is there, the lines `uses: boomdrivedev/timber-action/push@v1`, `checkout: ${{ steps.sluice.outputs.checkout }}`, `registry: ${{ vars.TIMBER_REGISTRY }}` and `packages: write`, read by awk as `timber.yml`'s are |

The folder's check and `timber.yml`'s stay. Where `sluice.yml` is not
there, the folder's break names it, and the push adds no line. The pass
line says what the two policies declare and what the workflows run.

The root's `release` and `release-cases` take `/.config/sluice.toml`
among their inputs. `check-release-cases.sh` gives each case's
`sluice.toml` as the third argument. Each case that does not try the
gate holds `sluice.toml` as a link to `../../.config/sluice.toml`, as
it links the tree's workflows, and each case of timber's policy holds
the policy of decision 9 with its one break. The case
`a-key-the-policy-does-not-give` holds `[installations.weir.github]`.
The new cases are the eleven that the spec `versioning` adds:
`an-output-left-out`, `an-output-of-another-task`, `no-verdict-signer`,
`a-verdict-left-out`, `no-gate-policy`, `a-bolt-that-builds-no-archive`,
`an-archive-on-another-system`, `a-gate-that-trusts-no-pool`,
`a-pool-with-no-runner-for-an-archive`,
`a-host-that-claims-the-archives` and `a-pool-run-that-pushes-nothing`.
A case of the gate holds its own `sluice.toml`, the tree's with its one
break, and a case of `sluice.yml` its own `workflows/sluice.yml` beside
links to the tree's other two.

### 11. The words of the tree

`CLAUDE.md`'s "Checks" names `weir:dist-cases` among the fast layer's
tasks; its "Releases" says that the component packs the two Linux
archives, built by their dist tasks and accepted on `forge`'s verdicts,
over the paths of decision 9; its "The workflows" says that every
branch's gate trusts `forge` for the archives, which the pool builds and
pushes, and that the pool names no setup. `README.md`'s table and
"Releases" say the same in brief. Each comment that this change writes
says its point and names a rule only as a claim in Boom.

## Risks / Trade-offs

- [A cold pool run passes its time limit] → `20m`, timber's, on both
  branches (decision 7).
- [Each merge into a bolt waits for two builds on GitHub's runners] →
  the cost that `a-bolts-merge-builds-the-same-files-as-a-merge-into-main@5ae057099787`
  accepts; deneb runs none of them.
- [The static check runs the runner's `readelf`, `tar` and `uname`,
  which proto does not give] → departs from
  `a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins@99d919b6b94b`
  as sluice's and timber's `dist.sh` do: no proto plugin pins them, and
  the check reads only the binary's headers.
- [The push fails on a runner, so the store lacks an archive's entry] →
  the publish refuses that version, naming the archive, and the next
  landing that changes a component path publishes again.
- [The stalled fix `fix/main--mains-gate-trusts-the-github-pool` writes
  the same lines of `.config/sluice.toml`] → this change writes the whole
  policy of decision 7, which holds that fix's lines; whichever lands
  second takes this policy at its merge.
- [A future crate's C code that zig cannot compile] → weir's binary
  compiles no C today; such a crate stops the archives' build, and its
  fix is in that crate or in zig
  (`the-linux-archives-build-with-zig-from-the-trees-pins@ec57965d6bd8`).
- [proto counts zig among its unstable tools] → the same zig as sluice's
  and timber's, checked against ziglang.org's index.

## Migration Plan

The first landing on main after this change that touches a component
path is a version of weir that carries both archives. Before it, a
version of weir carries none. A rollback is the revert of this change's
merge: the policy then packs no output again, and the gates require no
archive.
