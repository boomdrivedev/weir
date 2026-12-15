# Design

## Context

See proposal.md for why. `.config/timber.toml` declares weir as one
component that packs no output, over `Cargo.lock`, `Cargo.toml`,
`crates/**` and `pack/**`, with the prefix `v` and the family's bump,
and `root:release` holds it to the spec `versioning`
(`weir-is-one-timber-component-over-what-a-build-of-weir-reads@04b8e9d98e5b`).
It names no signer and no acceptance, and weir's tree holds no workflow.

`boomdrivedev/timber-action@v1` names `233f1f4`, as `v1.0.0` does. On a
push of the default branch it installs timber, checks out the
repository with every commit and tag, logs in to the registry, writes
timber's settings with `[signing]` naming its input `signer`, `main` by
default, and runs `timber publish <head> --branch <default branch>
--drive <drive> --json` and then `timber follow` of each version that
the publish named
(`timber-action-publishes-and-follows-a-push-of-the-default-branch@97fbc40fe1fa`,
which waits on the person). Its input `registry` is required, and a
push requires `drive`. Its README gives main's whole publish job as
that one step, granted `contents: write` for the tag, `id-token: write`
for the drive's store and the signature, and `packages: write` for
GitHub's registry, in a concurrency group `timber-publish` that cancels
none in progress.

headwater's and flume's chores of the same bolt have landed this job.
flume names its workflow `release`, headwater `publish`. Both read the
organization's variables `TIMBER_REGISTRY` and `TIMBER_DRIVE`, list
`[signers.main]` by the workflow on `refs/heads/main` with
`kinds = ["provenance", "promotion"]`, and require `main`'s provenance
in `[acceptance]`, as crew's and Boomdrive's policies do.

`check-release.sh` reads the policy by taplo and jq, the tools that
`devenv.nix` pins (`tools-at-their-pinned-versions@274efe1244ff`), and
`release-cases/` holds one folder for each kind of its answer, each with
its policy whole and its answer, `said.txt`
(`wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`).
weir's specs ask a moon task to prove each scenario
(`openspec/config.yaml`). No tool that the shell pins reads YAML:
yamllint lints it and yamlfmt lays it out.

## Goals / Non-Goals

**Goals:**

- Each landing of `main` that changes weir's component is published,
  tagged and followed, signed by `main`'s workflow identity.
- The workflow is timber's action and nothing beside it.
- A check holds the policy's signer and acceptance, and the workflow's
  one step, and a case holds each kind of the check's answer.

**Non-Goals:**

- An installation of weir, or a channel's own policy.
- A YAML reader in weir's shell.

## Decisions

### 1. One job, one step: `boomdrivedev/timber-action@v1`

`.github/workflows/release.yml`, `name: release`, runs on a push to
`main` and grants the workflow `contents: read`. Its one job, `publish`,
runs on `ubuntu-latest`, is granted `contents: write`, `id-token: write`
and `packages: write`, runs in the concurrency group `timber-publish`
with `cancel-in-progress: false`, and has one step,
`uses: boomdrivedev/timber-action@v1`, with
`registry: ${{ vars.TIMBER_REGISTRY }}` and
`drive: ${{ vars.TIMBER_DRIVE }}`. The signer is the action's default,
`main`
(`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`,
`timbers-action-is-a-github-marketplace-action@07cf4261eb5d`).

- Not taken: a job written by hand, as Boomdrive's `publish` is, which
  installs Nix, logs in to the registry, writes timber's settings and
  runs both commands. It is what the action exists to remove, in the
  user's words of 2026-12-13.
- Not taken: the action pinned by its commit. The words that sent this
  chore back name `@v1`, the major tag that the action's releases move.
- Not taken: the registry and the drive written in the workflow. The
  organization's variables hold them for each repository that
  publishes, as Boomdrive's, headwater's and flume's jobs read them.
- Not taken: the name `publish`, headwater's. The brief names weir's
  release workflow, and flume, boom and millpond name theirs `release`.

### 2. The signer `main` is the workflow `release` on `main`

`[signers.main]` gives
`workflow = "https://github.com/boomdrivedev/weir/.github/workflows/release.yml@refs/heads/main"`
and `kinds = ["provenance", "promotion"]`: provenance for each version,
and promotion for each move that the follow makes
(`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`).

- Not taken: `kinds = ["provenance"]`. The follow's move would be
  refused, since no signer of the policy could claim a promotion.

### 3. A version counts only with `main`'s provenance

`[acceptance]` gives
`require = [{ kind = "provenance", signers = ["main"] }]`, as crew's,
Boomdrive's, headwater's and flume's policies do.

- Not taken: no `[acceptance]`, which requires no claim. A version that
  a host key or a person published by hand would count.

### 4. `root:release` holds the signer and the acceptance

`check-release.sh`'s jq program holds two tables more, with the helpers
it holds the component and `[version]` with:

| kind of break | what it says |
|---|---|
| no `[signers.main]` | the signer it must give, so timber would sign as no signer that the policy names |
| no `[acceptance]` | the acceptance it must give, so a version that `main` did not sign would count |
| a key that gives another value | the key, the value it gives and the value it must give |
| a key that the policy does not give | the key |

It compares the identity whole, so another repository, workflow or ref
is another value, and `kinds` as a set, since timber reads no order. It
holds no other signer and no other top-level key.

### 5. `root:release` holds the workflow's one step

`sh check-release.sh [<policy> [<workflow>]]` reads the workflow,
`.github/workflows/release.yml` beside the script unless given, line by
line with awk, each line without its comment, its indent and the dash of
a list item. Its breaks are each one line,
`release: <workflow>: <what>`, on standard error:

| kind of break | what it says |
|---|---|
| no workflow | there is none, so nothing runs timber's publish and `main` signs nothing |
| a step that runs a command | the line, and that the action alone installs timber, writes its settings and runs its publish and its follow |
| steps that use anything but the action | each action that the steps use, where the one step uses `boomdrivedev/timber-action@v1` |
| no step that uses an action | that, where the one step uses the action |
| a line left out | the line, of `contents: write`, `id-token: write`, `packages: write`, `registry: ${{ vars.TIMBER_REGISTRY }}` and `drive: ${{ vars.TIMBER_DRIVE }}`, and what it is for |

It reads the policy and the workflow each whole, so a missing policy no
longer ends the check before the workflow. Where it finds nothing, its
one line says what the policy declares and that the workflow runs the
action as its one step.

The check holds what the release workflow declares, as decision 5 of
`weir-declares-what-timber-releases` held the policy: what runs at each
landing, by what step and with what grants. It checks no pattern of the
code, so `a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a` does
not rule it out.

- Not taken: no check of the workflow, as headwater's design chose.
  weir's specs ask a moon task to prove each scenario, and the brief's
  one step is the scenario.
- Not taken: a YAML reader, such as yq, pinned in the shell for one
  file of one job. yamllint already reads the file as YAML, and the
  lines that the check holds are the ones the action's README gives.
- Not taken: a nix test, as flume's. weir's shell pins no nix.

### 6. Each case gives the check a policy and a workflow

`check-release-cases.sh` runs
`sh check-release.sh release-cases/<case>/timber.toml release-cases/<case>/release.yml`.
Each case of the policy holds `release.yml` as a link to the tree's
`../../.github/workflows/release.yml`, so its answer holds no break of
the workflow, and each case of the workflow holds the policy that holds.
Each existing policy gains the signer and the acceptance, so it still
plants one break. The new cases:

| case | its input |
|---|---|
| `no-signer` | a policy with no `[signers.main]` |
| `a-signer-of-another-workflow` | `main` the workflow `ci.yml` on `main` |
| `a-signer-of-provenance-alone` | `main` of `kinds = ["provenance"]` |
| `no-acceptance` | a policy with no `[acceptance]` |
| `no-workflow` | no `release.yml` |
| `a-step-of-another-action` | a step `actions/checkout@v5` before the action's |
| `a-step-that-runs-a-command` | a step `run: timber follow …` after the action's |
| `a-job-without-packages-write` | the job granted no `packages: write` |
| `a-job-of-hand-rolled-steps` | the job's steps those that the action takes, each a command |

The root's `moon.yml` adds `/.github/workflows/release.yml` to the
inputs of `release` and of `release-cases`, whose links read it.

- Not taken: a copy of the workflow in each case of the policy. Thirteen
  copies would each change with the tree's workflow.
- Not taken: the tree's workflow given where a case holds none. Then no
  case could leave the workflow out.

### 7. yamllint reads `on` as a key

`.yamllint.yaml` gives `truthy: {check-keys: false}`: a GitHub workflow
names its trigger by the key `on`, which YAML 1.1 reads as a truth
value, and `root:lint-yaml` would fail on it. The rule still holds each
value.

- Not taken: `"on":` quoted in the workflow. GitHub's own form is
  unquoted, and each workflow of the family writes it so.

### 8. The words of the tree

`.config/timber.toml`'s comments say that the workflow `release`
publishes each landing and that `root:release` holds the file and the
workflow, and say what the signer and the acceptance are for.
`CLAUDE.md`'s "Releases" and the README's "Releases" say that the
workflow `release` publishes each landing of `main` by timber's action,
signed as `main`.

## Risks / Trade-offs

- [`v1` moves with the action's releases] → A release of the action
  changes what main's job runs with no commit of weir's. A major that
  breaks a caller's `with:` is `v2`, which `v1` never names.
- [timber 0.18.0, which `v1.0.0` installs, does not sync the drive's
  store from a job] → The publish tags the commit and pushes the
  version's artifacts, and its records stay in the run's own store. A
  later release of the action that carries the sync reaches the drive's
  store with no change here.
- [A landing that GitHub runs no workflow for publishes nothing until
  the next push to `main`] → The next publish names a version from every
  commit since the newest tag, so no landing is lost.
- [The check reads lines, not YAML] → A step written in a form it does
  not read, such as a flow mapping, could hide a `run:`. The workflow is
  one step in the form the action's README gives, and a change that
  writes another form changes the check.
- [The cloud must register `boomdrivedev/weir` with the drive that
  `TIMBER_DRIVE` names] → Until it does, the trade of the job's token
  for a sync token is refused, and the job fails with timber's words
  (`a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@d49745a67d91`).

## Migration Plan

The workflow runs at the first push to `main` after this change lands,
and timber reads the policy from that landed revision. weir has no tag,
so its first version is `v0.1.0`, at the first landing that changes the
component. To roll back, a change removes the workflow, the signer, the
acceptance and their checks and cases.

## The claim

Decisions 1 to 6 are proposed to Boom as one decision that binds weir,
`weirs-workflow-release-publishes-each-landing-by-timbers-action@403c3d14bcce`,
with this design as its origin and
`mains-ci-job-runs-timber-follow-after-its-publish@32704d75221d` as its
cause. It waits for the person's accept.
