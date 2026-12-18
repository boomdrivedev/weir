# versioning Specification

## Purpose
What timber releases of weir: the one component that `.config/timber.toml` declares, the paths that version it, the prefix of its tags and its bump, the workflows that run sluice's pool and timber, and the check that holds the policy and the workflows to them.

## Requirements

### Requirement: timber's policy declares weir as one component of no output

`.config/timber.toml` SHALL declare one `[[component]]`, named `weir`, with `outputs = []`, the prefix `v` and no key but `name`, `outputs`, `paths` and `prefix`, and SHALL hold no top-level `outputs`, `projections` or `build`, so that a version of weir is a name and a tag on the commit that main landed (`a-version-belongs-to-a-declared-component@599ce9146994`, `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`).

#### Scenario: The component as it lands

- **WHEN** `root:release` reads the tree's `.config/timber.toml`
- **THEN** it passes, saying that the policy declares weir as one component that packs no output, with the prefix `v`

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

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-key-the-policy-does-not-give`, whose policy holds `[build.outputs."weir.tar.gz"]`
- **THEN** its answer names the policy and the key `build`, and exits 1

### Requirement: The component's paths are what a build of weir reads

The component's paths SHALL be `Cargo.lock`, `Cargo.toml`, `crates/**` and `pack/**`, in any order: the workspace's manifest and lock, the folder that holds each member of the workspace, and the conformance pack, which `weir-pack`'s build script builds into the crate. A landing that changes none of their files SHALL make no version of weir, as timber matches each path, `*` matching `/` too.

#### Scenario: The paths as they land

- **WHEN** `root:release` reads the tree's `.config/timber.toml`
- **THEN** it passes, and its line names `Cargo.lock`, `Cargo.toml`, `crates/**` and `pack/**` as the component's paths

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

### Requirement: Each kind of answer of the check is one case

`root:release-cases` SHALL run `check-release.sh` over each case of `release-cases/`, its policy and its folder of workflows, one case for the policy and the workflows that hold and one for each kind of break, and SHALL compare each answer, standard output and standard error as one stream and then its exit, with the case's `said.txt` byte for byte, failing where any differs or where it finds no case (`wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`).

#### Scenario: The policy that holds

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-policy-that-holds`, whose policy is this spec's and whose workflows are the tree's
- **THEN** its answer is the line that says what the policy declares and what the workflows run, and exits 0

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
requires: one job whose one step is `boomdrivedev/timber-action@v1`,
given the registry, the drive and the credentials, and granted
`contents`, `deployments`, `id-token` and `packages` to write. No step
SHALL run a command
(`every-merge-and-each-deploy-runs-one-timber-workflow@9bd399a55c1e`).

#### Scenario: The workflow as it lands

- **WHEN** `root:release` reads the tree's `.github/workflows/timber.yml`
- **THEN** it passes, and its line says that `timber.yml` runs `boomdrivedev/timber-action@v1` as its one step, with the registry, the drive and the credentials as its inputs

#### Scenario: No workflow of timber's

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `no-timber-workflow`, whose folder holds no `timber.yml`
- **THEN** its answer names `timber.yml`, says that there is none, so nothing runs timber's publish of weir, and exits 1

#### Scenario: A step of another action

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-step-of-another-action`, whose job uses `actions/checkout@v5` before the action
- **THEN** its answer names the workflow and each action that its steps use, where its one step uses `boomdrivedev/timber-action@v1`, and exits 1

#### Scenario: A step that runs a command

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-step-that-runs-a-command`, whose job runs `timber follow` after the action
- **THEN** its answer names the workflow and the line that runs the command, and exits 1

#### Scenario: A permission left out

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-job-without-packages-write`
- **THEN** its answer names the workflow and the line `packages: write` that it does not hold, and exits 1

#### Scenario: A job of hand-rolled steps

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-job-of-hand-rolled-steps`, whose steps install timber, write its settings and run its publish and its follow, each by a command
- **THEN** its answer names the workflow, each line that runs a command, that no step uses an action, and the lines of the action's three inputs that it does not hold, and exits 1

### Requirement: timber's policy names main's workflow as its signer

`.config/timber.toml`'s `[signers.main]` SHALL give
`workflow = "https://github.com/boomdrivedev/weir/.github/workflows/timber.yml@refs/heads/main"`
and the kinds `provenance` and `promotion`, in any order, and no other
key, and its `[acceptance]` SHALL give
`require = [{ kind = "provenance", signers = ["main"] }]` and no other
key (`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`).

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
