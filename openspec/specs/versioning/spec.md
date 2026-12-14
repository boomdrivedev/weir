# versioning Specification

## Purpose
What timber releases of weir: the one component that `.config/timber.toml` declares, the paths that version it, the prefix of its tags and its bump, and the check that holds the policy to them.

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

`root:release-cases` SHALL run `check-release.sh` over each case of `release-cases/`, one for the policy that holds and one for each kind of break, and SHALL compare each answer, standard output and standard error as one stream and then its exit, with the case's `said.txt` byte for byte, failing where any differs or where it finds no case (`wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`).

#### Scenario: The policy that holds

- **WHEN** `root:release-cases` runs `check-release.sh` over the case `a-policy-that-holds`, whose policy is this spec's
- **THEN** its answer is the line that says what the policy declares, and exits 0
