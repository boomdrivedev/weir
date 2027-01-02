# versioning Specification

## Purpose
What timber releases of weir: the one component that `.config/timber.toml` declares, the paths that version it, the prefix of its tags and its bump, the workflows that run sluice's pool and timber, and the check that holds the policy and the workflows to them.

## Requirements

### Requirement: timber's policy declares weir as one component of its archives

`.config/timber.toml` SHALL declare one `[[component]]`, named `weir`, whose outputs are `weir-x86_64-linux.tar.gz`, `weir-aarch64-linux.tar.gz` and `weir-aarch64-darwin.tar.gz`, each projected as `file`, with the prefix `v` and no key but `name`, `outputs`, `paths`, `prefix` and `projections`. It SHALL hold no top-level key but `component`, `version`, `build`, `signers`, `acceptance` and `installations`.

#### Scenario: The component as it lands

- **WHEN** `root:release` reads the tree's `.config/timber.toml`
- **THEN** it passes, saying that the policy declares weir as one component of `weir-x86_64-linux.tar.gz`, `weir-aarch64-linux.tar.gz` and `weir-aarch64-darwin.tar.gz`, with the prefix `v`

#### Scenario: No policy

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `no-policy`, which holds no policy
- **THEN** its answer names the policy, says that there is none, so timber would take the whole tree as one component, `repository`, under its given rule, and exits 1

#### Scenario: A policy that is not TOML

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-policy-that-is-not-toml`, whose policy taplo cannot read
- **THEN** its answer names the policy, says that it cannot be read as TOML, with taplo's words of where and why, and exits 1

#### Scenario: Two components

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `two-components`, whose policy declares a second component, `site`
- **THEN** its answer names the policy, says that it declares 2 components, `weir` and `site`, where it declares one, `weir`, and exits 1

#### Scenario: A key that gives another value

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-key-that-gives-another-value`, whose component gives the prefix `weir-v`
- **THEN** its answer names the policy, the key, the value that it gives and the value that it must give, and exits 1

#### Scenario: A key that the policy does not give

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-key-the-policy-does-not-give`, whose policy holds `[channels.stable]`
- **THEN** its answer names the policy and the key `channels`, and exits 1

#### Scenario: An output left out

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `an-output-left-out`, whose component's outputs leave out `weir-aarch64-linux.tar.gz`
- **THEN** its answer names the policy, the outputs that the component gives and the outputs that it must give, and exits 1

### Requirement: The component's paths are what a build of weir reads

The component's paths SHALL be `Cargo.lock`, `Cargo.toml`, `crates/**`, `pack/**`, `rust-toolchain.toml` and `.prototools`, in any order: the workspace's manifest and lock, the folder of each member, the conformance pack that `weir-pack`'s build script builds in, and the toolchain's pins that each archive's build reads. A landing that changes none of their files SHALL make no version of weir, as timber matches each path, `*` matching `/` too.

#### Scenario: The paths as they land

- **WHEN** `root:release` reads the tree's `.config/timber.toml`
- **THEN** it passes, and its line names `Cargo.lock`, `Cargo.toml`, `crates/**`, `pack/**`, `rust-toolchain.toml` and `.prototools` as the component's paths

#### Scenario: A path left out

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-path-left-out`, whose paths leave out `pack/**`
- **THEN** its answer names the policy and `pack/**`, and exits 1

#### Scenario: A path added

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-path-added`, whose paths add `packages/**`
- **THEN** its answer names the policy and `packages/**`, a path that no build of weir reads, and exits 1

### Requirement: timber's policy gives weir's bump

`.config/timber.toml`'s `[version]` SHALL give `features_always_bump_minor = true` and `breaking_always_bump_major = false` and no other key: a feature bumps the minor version, and a breaking change bumps the minor version while the major version is 0 (`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`). weir has no tag, so its first version SHALL be timber's given initial version, `v0.1.0`.

#### Scenario: The bump as it lands

- **WHEN** `root:release` reads the tree's `.config/timber.toml`
- **THEN** it passes, and its line says that the policy gives the family's bump

#### Scenario: A key left out

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-key-left-out`, whose policy gives no `[version]`
- **THEN** its answer names the policy, `version` and the two settings that it must give, and exits 1

### Requirement: The policy alone sets the bump

`cliff.toml` SHALL hold no table `bump`, so that the policy's `[version]` alone sets weir's bump. Once the major version is 1 or more, a breaking change SHALL bump the major version, by the same two keys (`a-breaking-change-bumps-the-minor-version-while-the-major-is-0`).

#### Scenario: The notes' file sets no bump

- **WHEN** the tree's `cliff.toml` is read
- **THEN** it holds the tables `changelog` and `git` and no table `bump`

### Requirement: Each kind of answer of the check is one case

`root:release-cases` SHALL run `check-release.sh` over each case of `release-cases/`, its timber policy, its gate policy and its folder of workflows, one case for the inputs that hold and one for each kind of break, and SHALL compare each answer, standard output and standard error as one stream and then its exit, with the case's `said.txt` byte for byte, failing where any differs or where it finds no case (`wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`).

#### Scenario: The policy that holds

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-policy-that-holds`, whose two policies are those this spec gives and whose workflows are the tree's
- **THEN** its answer is the line that says what the two policies declare and what the workflows run, and exits 0

### Requirement: weir's workflows are sluice's pool and timber's one

`.github/workflows/` SHALL hold `sluice.yml` and `sluice-pr.yml`, the
workflows of sluice's pool, and `timber.yml`, timber's one workflow, and
no other file (`sluice-runs-in-a-workflow-by-its-own-action@e0bc9dd12448`,
`every-merge-and-each-deploy-runs-one-timber-workflow@9bd399a55c1e`).

#### Scenario: The workflows as they land

- **WHEN** `root:release` reads the tree's `.github/workflows/`
- **THEN** it passes, and its line says that the folder holds `sluice.yml`, `sluice-pr.yml` and `timber.yml` alone

#### Scenario: A fourth workflow

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-fourth-workflow`, whose folder holds `release.yml` beside the three
- **THEN** its answer names `release.yml`, says that it is no workflow of the pool's or timber's, and exits 1

#### Scenario: No pool workflows

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `no-pool-workflows`, whose folder holds `timber.yml` alone
- **THEN** its answer names `sluice.yml` and `sluice-pr.yml`, says that there is none of each, and exits 1

### Requirement: The workflow timber publishes each landing by timber's action

`.github/workflows/timber.yml` SHALL be what `timber init actions`
writes, with the one `registry` input that timber-action's current major
requires: one job whose one step is `boomdrivedev/timber-action`,
given the registry, the drive and the credentials, and granted
`contents`, `deployments`, `id-token` and `packages` to write. No step
SHALL run a command
(`every-merge-and-each-deploy-runs-one-timber-workflow@9bd399a55c1e`).

#### Scenario: The workflow as it lands

- **WHEN** `root:release` reads the tree's `.github/workflows/timber.yml`
- **THEN** it passes, and its line says that `timber.yml` runs `boomdrivedev/timber-action` as its one step, with the registry, the drive and the credentials as its inputs, named by `@v1` or by a commit's full hash

#### Scenario: No workflow of timber's

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `no-timber-workflow`, whose folder holds no `timber.yml`
- **THEN** its answer names `timber.yml`, says that there is none, so nothing runs timber's publish of weir, and exits 1

#### Scenario: A step of another action

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-step-of-another-action`, whose job uses `actions/checkout@v5` before the action
- **THEN** its answer names the workflow and each action that its steps use, where its one step uses `boomdrivedev/timber-action`, by `@v1` or by a commit's full hash, and exits 1

#### Scenario: A step that runs a command

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-step-that-runs-a-command`, whose job runs `timber follow` after the action
- **THEN** its answer names the workflow and the line that runs the command, and exits 1

#### Scenario: A permission left out

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-job-without-packages-write`
- **THEN** its answer names the workflow and the line `packages: write` that it does not hold, and exits 1

#### Scenario: A job of hand-rolled steps

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-job-of-hand-rolled-steps`, whose steps install timber, write its settings and run its publish and its follow, each by a command
- **THEN** its answer names the workflow, each line that runs a command, that no step uses an action, and the lines of the action's three inputs that it does not hold, and exits 1

### Requirement: Each step names timber's action by its major version or a fix build's commit

The step of `timber.yml` and the push step of `sluice.yml` SHALL each
name timber's action by its major version, `@v1`, or, in a workflow that
a stuck version stops, by the full hash of its fix build's commit, and
by nothing else
(`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@d0b19605ecdb`).

#### Scenario: A step at a full hash

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-step-at-a-full-hash`, whose `timber.yml` and `sluice.yml` each name timber's action by the full hash of a commit
- **THEN** it passes

#### Scenario: A step at a branch or a full version

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-step-at-a-branch`, whose `timber.yml` names timber's action by `@main` and whose `sluice.yml` names its push by `@v1.0.2`
- **THEN** its answer names each workflow and the action as its step names it, where the step names it by `@v1` or by a commit's full hash, and exits 1

### Requirement: timber's policy names main's workflow as its signer

`.config/timber.toml`'s `[signers.main]` SHALL give
`workflow = "https://github.com/boomdrivedev/weir/.github/workflows/timber.yml@refs/heads/main"`
and the kinds `provenance` and `promotion`, in any order, and no other
key, and its `[acceptance]` SHALL require
`{ kind = "provenance", signers = ["main"] }` among its claims and give
no key but `require`
(`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`).

#### Scenario: The signer as it lands

- **WHEN** `root:release` reads the tree's `.config/timber.toml`
- **THEN** it passes, and its line says that the signer `main` is the workflow `timber` on `main`, of provenance and promotion, and that the policy requires `main`'s provenance

#### Scenario: No signer

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `no-signer`, whose policy gives no `[signers.main]`
- **THEN** its answer names the policy and the `[signers.main]` that it must give, and exits 1

#### Scenario: A signer of another workflow

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-signer-of-another-workflow`, whose `main` is the workflow `ci.yml`
- **THEN** its answer names the policy, the workflow that `main` gives and the workflow that it must give, and exits 1

#### Scenario: A signer of provenance alone

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-signer-of-provenance-alone`, whose `main` gives `kinds = ["provenance"]`
- **THEN** its answer names the policy, the kinds that `main` gives and the kinds that it must give, and exits 1

#### Scenario: No acceptance

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `no-acceptance`, whose policy gives no `[acceptance]`
- **THEN** its answer names the policy and the `[acceptance]` that it must give, and exits 1

### Requirement: Each archive is built by its dist task

`.config/timber.toml`'s `[build.outputs]` SHALL name, for each archive and no other output, the moon task that builds it: `weir:dist-x86_64-linux` for `weir-x86_64-linux.tar.gz`, `weir:dist-aarch64-linux` for `weir-aarch64-linux.tar.gz` and `weir:dist-aarch64-darwin` for `weir-aarch64-darwin.tar.gz`, so a publish takes each archive from the cache entry of its task's passing verdict and builds nothing (`a-publish-with-verdicts-asks-the-build-seam-for-nothing@6c7560548546`).

#### Scenario: The tasks as they land

- **WHEN** `root:release` reads the tree's `.config/timber.toml`
- **THEN** it passes, and its line says that `weir:dist-x86_64-linux`, `weir:dist-aarch64-linux` and `weir:dist-aarch64-darwin` build the three archives

#### Scenario: An output of another task

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `an-output-of-another-task`, whose `weir-x86_64-linux.tar.gz` names the task `weir:build`
- **THEN** its answer names the policy, the archive, the task that it names and the task that it must name, and exits 1

### Requirement: A version counts on the pool's verdict of each archive

`.config/timber.toml`'s `[signers.forge]` SHALL give `workflow = "https://github.com/boomdrivedev/weir/.github/workflows/sluice.yml@refs/heads/main"`, `kinds = ["verdict"]` and the checks `weir:dist-x86_64-linux`, `weir:dist-aarch64-linux` and `weir:dist-aarch64-darwin`, and no other key, and `[acceptance]` SHALL require `forge`'s verdict of each of the three tasks beside `main`'s provenance (`the-policy-names-the-artifacts-each-claim-is-asked-of@0aa230145305`).

#### Scenario: The verdicts as they land

- **WHEN** `root:release` reads the tree's `.config/timber.toml`
- **THEN** it passes, and its line says that the signer `forge` is the workflow `sluice` on `main`, of the verdicts of the three dist tasks, and that the policy requires each verdict

#### Scenario: No verdict signer

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `no-verdict-signer`, whose policy gives no `[signers.forge]`
- **THEN** its answer names the policy and the `[signers.forge]` that it must give, and exits 1

#### Scenario: A verdict left out

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-verdict-left-out`, whose `[acceptance]` requires `main`'s provenance alone
- **THEN** its answer names the policy and the verdict of each dist task that it does not require, and exits 1

### Requirement: Each version becomes a release on GitHub

`.config/timber.toml`'s `[installations.weir.github]` SHALL follow the channel `beta`, run as a GitHub Actions job and give `github_release` the credential `weir-releases`, which `timber.yml` passes as the job's own token on a line after the secret `TIMBER_CREDENTIALS`, and the three archives as its assets, in any order. The policy SHALL name no other installation.

#### Scenario: The release as it lands

- **WHEN** `root:release` reads the tree's `.config/timber.toml`
- **THEN** it passes, and its line says that the installation `weir.github` follows `beta` and makes each version a release on GitHub that holds the three archives

#### Scenario: No installation

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `no-installation`, whose policy gives no `[installations.weir.github]`
- **THEN** its answer names the policy and the `[installations.weir.github]` that it must give, and exits 1

#### Scenario: A release without an archive

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-release-without-an-archive`, whose assets leave out `weir-aarch64-darwin.tar.gz`
- **THEN** its answer names the policy, the assets that it gives and the assets that it must give, and exits 1

#### Scenario: A release's token not passed

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-release-token-not-passed`, whose step's credentials are the secret `TIMBER_CREDENTIALS` alone
- **THEN** its answer names the workflow and the line `weir-releases=${{ github.token }}` that it does not hold, and exits 1

### Requirement: Main's gate sends each archive to its own system

`.config/sluice.toml`'s `[branches.main]` SHALL require `#check-static`, `#check-fast` and `#check-openspec`, send each of `weir:dist-x86_64-linux`, `weir:dist-aarch64-linux` and `weir:dist-aarch64-darwin` by `systems_for` to its own system alone, `linux-x64`, `linux-arm64` and `pool-macos-arm64`, the pool's Mac, and trust `forge` beside `sessions`.

#### Scenario: The gate as it lands

- **WHEN** `root:release` reads the tree's `.config/sluice.toml`
- **THEN** it passes, and its line says that main sends each of the three archives to its own system on the pool

#### Scenario: No gate policy

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `no-gate-policy`, which holds no gate policy
- **THEN** its answer names the gate policy, says that there is none, so no gate builds an archive, and exits 1

#### Scenario: An archive on another system

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `an-archive-on-another-system`, whose main sends `weir:dist-aarch64-linux` to `linux-x64`
- **THEN** its answer names the gate policy, main, the task, the systems that it gives and the system that it must give, and exits 1

#### Scenario: A macOS archive on a host's system

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-macos-archive-on-a-hosts-system`, whose main sends `weir:dist-aarch64-darwin` to `macos-arm64`, deneb's system
- **THEN** its answer names the gate policy, main, the task, `macos-arm64` and `pool-macos-arm64`, the system that it must give, and exits 1

#### Scenario: A gate that trusts no pool

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-gate-that-trusts-no-pool`, whose main trusts `sessions` alone
- **THEN** its answer names the gate policy, main and `forge`, whose verdicts of the archives it would not count, and exits 1

### Requirement: Main's gate builds the archives while GitHub's jobs can start

`[branches.main]` SHALL require the three dist tasks, except from 28 December 2026 until a sluice that gives moon's plugins' new address runs in GitHub's jobs. `check-release.sh` SHALL pass whether or not main requires them.

#### Scenario: A gate that builds no archive

- **WHEN** `root:release` reads the tree's `.config/sluice.toml`, whose main requires no dist task
- **THEN** it passes, and exits 0

### Requirement: A merge into a bolt waits for no slow test and no archive

`.config/sluice.toml`'s `[branches."bolt/*"]` SHALL require `#check-static` and `#check-openspec` alone: a bolt's slow tests run elsewhere before it goes to main, and its merge waits for no archive.

#### Scenario: A bolt that builds no archive

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-bolt-that-builds-no-archive`, whose `bolt/*` requires `#check-static` and `#check-fast` alone
- **THEN** it passes, and exits 0

### Requirement: The pool runs each archive's system and deneb runs none

`.config/sluice.toml`'s `[pools.forge]` SHALL sign as `forge` and give the runner `ubuntu-24.04` for `linux-x64`, `ubuntu-24.04-arm` for `linux-arm64` and `macos-15` for `pool-macos-arm64`, and `[signers.sessions]` SHALL claim `macos-arm64` alone, so deneb never takes an archive's run.

#### Scenario: The pool as it lands

- **WHEN** `root:release` reads the tree's `.config/sluice.toml`
- **THEN** it passes, and its line says that the pool has a runner for `linux-x64`, `linux-arm64` and `pool-macos-arm64` and that `sessions` claims `macos-arm64` alone

#### Scenario: A pool with no runner for an archive

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-pool-with-no-runner-for-an-archive`, whose pool gives no runner for `linux-arm64`
- **THEN** its answer names the gate policy, `[pools.forge]`, `linux-arm64` and `weir:dist-aarch64-linux`, which runs there, and exits 1

#### Scenario: A host that claims the archives

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-host-that-claims-the-archives`, whose `[signers.sessions]` names no systems
- **THEN** its answer names the gate policy and `[signers.sessions]`, which would claim the archives' runs, where it claims `macos-arm64` alone, and exits 1

### Requirement: The pool's run pushes each build's cache entry

`.github/workflows/sluice.yml`'s checks job SHALL be granted `packages: write` and, after sluice's action, run `boomdrivedev/timber-action/push` given `checkout: ${{ steps.sluice.outputs.checkout }}` and `registry: ${{ vars.TIMBER_REGISTRY }}`, so the cache entry of each archive that a run built reaches timber's store (`timbers-action-pushes-a-checks-jobs-cache-entries@cc018757fb0c`).

#### Scenario: The push as it lands

- **WHEN** `root:release` reads the tree's `.github/workflows/sluice.yml`
- **THEN** it passes, and its line says that the pool's run pushes each build's cache entry by `boomdrivedev/timber-action/push`, named by `@v1` or by a commit's full hash

#### Scenario: A pool run that pushes nothing

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-pool-run-that-pushes-nothing`, whose `sluice.yml` holds no push step and no `packages: write`
- **THEN** its answer names `sluice.yml` and each line that it does not hold, and exits 1
