# Proposal

## Why

`.config/timber.toml` declares what timber releases of weir
(`weir-is-one-timber-component-over-what-a-build-of-weir-reads@04b8e9d98e5b`),
and nothing runs timber's publish: weir has no workflow. Main's workflow
runs `timber publish` and then `timber follow` by one step of timber's
own GitHub Action, `boomdrivedev/timber-action`
(`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`, whose
version `32704d75221d` names the action and waits on the person;
`timbers-action-is-a-github-marketplace-action@07cf4261eb5d`). The
user, on 2026-12-13, of main's hand-written publish job: "We built a
timber GitHub action for the whole purpose of not having to … have
duplicated actions like this all over the place and workflows all like
this all over the place." timber-action `v1.0.0` is released on the
Marketplace, and its major tag `v1` names `233f1f4`, as `v1.0.0` does,
with the publish of a push of the default branch. The words that sent
this chore back on 2026-12-15 say: "Use boomdrivedev/timber-action@v1 in
the workflow, and go on with the chore."

timber signs the publish and each move by the job's workflow identity
(`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`), so
the policy lists that identity as its signer `main`, and requires
`main`'s provenance, which the change that declared the policy left to
the change that writes main's workflow.

## What Changes

- **`.github/workflows/release.yml` publishes each landing.** At each
  push to `main`, one job, `publish`, runs one step,
  `boomdrivedev/timber-action@v1`, with the registry and the drive as
  its inputs, from the organization's variables `TIMBER_REGISTRY` and
  `TIMBER_DRIVE`. The action installs timber, checks out the
  repository, logs in to the registry, writes timber's settings,
  publishes the pushed head and follows each version that the publish
  named. The job is granted `contents: write`, `id-token: write` and
  `packages: write`, runs one publish at a time and cancels none, and
  holds no step that installs timber, writes its settings, or runs its
  publish or its follow.
- **`.config/timber.toml` names its signer and its acceptance.**
  `[signers.main]` lists the workflow `release` on `refs/heads/main` for
  provenance and promotion, and `[acceptance]` requires a provenance
  that `main` signed.
- **`root:release` holds the signer, the acceptance and the workflow.**
  `sh check-release.sh [<policy> [<workflow>]]` fails naming the policy
  where `[signers.main]` or `[acceptance]` is missing or gives another
  value, and naming the workflow where it is missing, where its steps use
  anything but the one action, where a step runs a command, and where it
  leaves out a permission or an input of the action.
  `root:release-cases` gives it each case's workflow beside its policy,
  and holds a case for each new kind of answer.
- **The words of the tree say that `release` publishes weir.**
  `.config/timber.toml`'s comments, `CLAUDE.md`'s "Releases" section and
  the README's "Releases" section.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `versioning`: the workflow `release` publishes and follows each
  landing by timber's action, timber's policy names `main` as its signer
  and requires `main`'s provenance, and `root:release` holds both.

## Impact

- Files: a new `.github/workflows/release.yml`; `.config/timber.toml`;
  `check-release.sh` and `check-release-cases.sh`; `release-cases/`,
  each case's policy given the signer and the acceptance and its
  workflow beside it, and the new cases; the root's `moon.yml`, the
  inputs of `release` and `release-cases`; `.yamllint.yaml`; `README.md`;
  `CLAUDE.md`.
- GitHub: the job reads the organization's variables `TIMBER_REGISTRY`
  and `TIMBER_DRIVE`, which Boomdrive's, headwater's and flume's
  publishes read too. The cloud registers `boomdrivedev/weir` with the
  drive the variable names before a publish reaches its store
  (`a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@d49745a67d91`).
- History: none. weir has no tag, so the first landing on `main` that
  changes the component after this change lands is `v0.1.0`.
- Out of scope: an installation of weir and any channel's own policy.
  Each tool takes weir's crates by a revision, and the cloud builds
  `weir` from a revision, so none waits on one.
