## RENAMED Requirements

- FROM: `### Requirement: timber's policy declares weir as one component of no output`
- TO: `### Requirement: timber's policy declares weir as one component of its Linux archives`

## MODIFIED Requirements

### Requirement: timber's policy declares weir as one component of its Linux archives

`.config/timber.toml` SHALL declare one `[[component]]`, named `weir`, whose outputs are `weir-x86_64-linux.tar.gz` and `weir-aarch64-linux.tar.gz`, each projected as `file`, with the prefix `v` and no key but `name`, `outputs`, `paths`, `prefix` and `projections`. It SHALL hold no top-level key but `component`, `version`, `build`, `signers` and `acceptance`, so no installation follows a channel of weir.

#### Scenario: The component as it lands

- **WHEN** `root:release` reads the tree's `.config/timber.toml`
- **THEN** it passes, saying that the policy declares weir as one component of `weir-x86_64-linux.tar.gz` and `weir-aarch64-linux.tar.gz`, with the prefix `v`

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

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-key-the-policy-does-not-give`, whose policy holds `[installations.weir.github]`
- **THEN** its answer names the policy and the key `installations`, and exits 1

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

### Requirement: Each kind of answer of the check is one case

`root:release-cases` SHALL run `check-release.sh` over each case of `release-cases/`, its timber policy, its gate policy and its folder of workflows, one case for the inputs that hold and one for each kind of break, and SHALL compare each answer, standard output and standard error as one stream and then its exit, with the case's `said.txt` byte for byte, failing where any differs or where it finds no case (`wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`).

#### Scenario: The policy that holds

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-policy-that-holds`, whose two policies are those this spec gives and whose workflows are the tree's
- **THEN** its answer is the line that says what the two policies declare and what the workflows run, and exits 0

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

## ADDED Requirements

### Requirement: Each archive is built by its dist task

`.config/timber.toml`'s `[build.outputs]` SHALL name, for each archive and no other output, the moon task that builds it: `weir:dist-x86_64-linux` for `weir-x86_64-linux.tar.gz` and `weir:dist-aarch64-linux` for `weir-aarch64-linux.tar.gz`, so a publish takes each archive from the cache entry of its task's passing verdict and builds nothing (`a-publish-with-verdicts-asks-the-build-seam-for-nothing@6c7560548546`).

#### Scenario: The tasks as they land

- **WHEN** `root:release` reads the tree's `.config/timber.toml`
- **THEN** it passes, and its line says that `weir:dist-x86_64-linux` and `weir:dist-aarch64-linux` build the two archives

#### Scenario: An output of another task

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `an-output-of-another-task`, whose `weir-x86_64-linux.tar.gz` names the task `weir:build`
- **THEN** its answer names the policy, the archive, the task that it names and the task that it must name, and exits 1

### Requirement: A version counts on the pool's verdict of each archive

`.config/timber.toml`'s `[signers.forge]` SHALL give `workflow = "https://github.com/boomdrivedev/weir/.github/workflows/sluice.yml@refs/heads/main"`, `kinds = ["verdict"]` and the checks `weir:dist-x86_64-linux` and `weir:dist-aarch64-linux`, and no other key, and `[acceptance]` SHALL require `forge`'s verdict of each of the two tasks beside `main`'s provenance (`the-policy-names-the-artifacts-each-claim-is-asked-of@0aa230145305`).

#### Scenario: The verdicts as they land

- **WHEN** `root:release` reads the tree's `.config/timber.toml`
- **THEN** it passes, and its line says that the signer `forge` is the workflow `sluice` on `main`, of the verdicts of the two dist tasks, and that the policy requires each verdict

#### Scenario: No verdict signer

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `no-verdict-signer`, whose policy gives no `[signers.forge]`
- **THEN** its answer names the policy and the `[signers.forge]` that it must give, and exits 1

#### Scenario: A verdict left out

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-verdict-left-out`, whose `[acceptance]` requires `main`'s provenance alone
- **THEN** its answer names the policy and the verdict of each dist task that it does not require, and exits 1

### Requirement: Every branch's gate builds each archive on its own system

`.config/sluice.toml`'s `[branches.main]` and `[branches."bolt/*"]` SHALL each require `weir:dist-x86_64-linux` and `weir:dist-aarch64-linux` beside `#check-static` and `#check-fast`, send each task by `systems_for` to its own system alone, `linux-x64` and `linux-arm64`, and trust `forge` beside `sessions` (`a-bolts-merge-builds-the-same-files-as-a-merge-into-main@5ae057099787`).

#### Scenario: The gate as it lands

- **WHEN** `root:release` reads the tree's `.config/sluice.toml`
- **THEN** it passes, and its line says that main and `bolt/*` each build both archives, each on its own system on the pool

#### Scenario: No gate policy

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `no-gate-policy`, which holds no gate policy
- **THEN** its answer names the gate policy, says that there is none, so no gate builds an archive, and exits 1

#### Scenario: A bolt that builds no archive

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-bolt-that-builds-no-archive`, whose `bolt/*` requires `#check-static` and `#check-fast` alone
- **THEN** its answer names the gate policy, `bolt/*` and each dist task that it does not require, and exits 1

#### Scenario: An archive on another system

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `an-archive-on-another-system`, whose main sends `weir:dist-aarch64-linux` to `linux-x64`
- **THEN** its answer names the gate policy, main, the task, the systems that it gives and the system that it must give, and exits 1

#### Scenario: A gate that trusts no pool

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-gate-that-trusts-no-pool`, whose main trusts `sessions` alone
- **THEN** its answer names the gate policy, main and `forge`, whose verdicts of the archives it would not count, and exits 1

### Requirement: The pool runs each archive's system and deneb runs none

`.config/sluice.toml`'s `[pools.forge]` SHALL sign as `forge` and give the runner `ubuntu-24.04` for `linux-x64` and `ubuntu-24.04-arm` for `linux-arm64`, and `[signers.sessions]` SHALL claim `macos-arm64` alone, so deneb never takes an archive's run.

#### Scenario: The pool as it lands

- **WHEN** `root:release` reads the tree's `.config/sluice.toml`
- **THEN** it passes, and its line says that the pool has a runner for `linux-x64` and `linux-arm64` and that `sessions` claims `macos-arm64` alone

#### Scenario: A pool with no runner for an archive

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-pool-with-no-runner-for-an-archive`, whose pool gives no runner for `linux-arm64`
- **THEN** its answer names the gate policy, `[pools.forge]`, `linux-arm64` and `weir:dist-aarch64-linux`, which runs there, and exits 1

#### Scenario: A host that claims the archives

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-host-that-claims-the-archives`, whose `[signers.sessions]` names no systems
- **THEN** its answer names the gate policy and `[signers.sessions]`, which would claim the archives' runs, where it claims `macos-arm64` alone, and exits 1

### Requirement: The pool's run pushes each build's cache entry

`.github/workflows/sluice.yml`'s run job SHALL be granted `packages: write` and, after sluice's action, run `boomdrivedev/timber-action/push@v1` given `checkout: ${{ steps.sluice.outputs.checkout }}` and `registry: ${{ vars.TIMBER_REGISTRY }}`, so the cache entry of each archive that a run built reaches timber's store (`timbers-action-pushes-a-checks-jobs-cache-entries@cc018757fb0c`).

#### Scenario: The push as it lands

- **WHEN** `root:release` reads the tree's `.github/workflows/sluice.yml`
- **THEN** it passes, and its line says that the pool's run pushes each build's cache entry by `boomdrivedev/timber-action/push@v1`

#### Scenario: A pool run that pushes nothing

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-pool-run-that-pushes-nothing`, whose `sluice.yml` holds no push step and no `packages: write`
- **THEN** its answer names `sluice.yml` and each line that it does not hold, and exits 1
