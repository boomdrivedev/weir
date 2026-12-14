# Proposal

## Why

No file of weir's tree carries a version. git-cliff, in timber's
publish, names and tags each version of a landing of `main`
(`no-file-of-a-tree-carries-a-version@18dd08b92756`,
`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`).
timber reads what it releases from `.config/timber.toml` at a landed
revision (`the-policy-is-read-from-a-landed-revision@eb34397cb996`), and
weir's tree holds no such file. With no file, timber takes the whole
tree as one component, `repository`, under its given rule. A landing of
the specs, the shell or the TypeScript package alone then makes a
version, and the first breaking change makes weir 1.0.0. Main's job,
which runs `timber publish` and then `timber follow`
(`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`),
needs the policy to name weir first.

## What Changes

- **`.config/timber.toml` declares weir as one component.** Its name is
  `weir`. It packs no output: each tool takes weir's crates by git at
  one revision, and the cloud builds the `weir` command from weir's
  source at one revision, so a version is a name and a tag on the
  commit that main landed. Its paths are what those builds read of
  weir's tree: the workspace's manifest and lock, the folder of its
  members (`crates/**`), and the conformance pack (`pack/**`), which
  `weir-pack`'s build script builds into the crate. Its prefix is `v`.
- **The policy gives weir's bump.** Its `[version]` gives the family's
  bump: a feature bumps the minor version, and a breaking change bumps
  the minor version while the major version is 0. weir has no tag, so
  its first version is timber's given initial version, `v0.1.0`.
- **`root:release` holds the policy.** `check-release.sh` reads
  `.config/timber.toml` through taplo and jq, the shell's pinned tools,
  and fails on each break of the spec, naming the file and the break.
  `root:release-cases` runs it over `release-cases/`, a table of cases,
  one for the policy that holds and one for each kind of break, each
  with its answer beside it.
- **The words of the tree name the policy.** `cliff.toml`'s opening
  comment, the README and `CLAUDE.md` say that `.config/timber.toml`
  declares what timber releases of weir.

## Capabilities

### New Capabilities

- `versioning`: timber's policy declares weir as one component of no
  output, with the paths that version it and its prefix, and gives
  weir's bump; `root:release` holds the policy to it.

### Modified Capabilities

None.

## Impact

- Files: a new `.config/timber.toml`; new `check-release.sh` and
  `check-release-cases.sh`; the root's `moon.yml`, with the tasks
  `release` and `release-cases`, both tagged `check-fast`; `cliff.toml`'s
  opening comment; `README.md`; `CLAUDE.md`.
- History: none. weir has no tag, so timber's first publish of weir
  names `v0.1.0`.
- Other repositories: none changes. Each tool still takes weir's crates
  by a revision, and the cloud still builds `weir` from a revision.
  timber reads the policy once it lands on `main`.
- Out of scope: main's workflow, the signer of main's job
  (`[signers.main]`), the claims that accept a version
  (`[acceptance]`), any channel's policy and any installation. They
  wait on the later change of the bolt
  `weir-publishes-through-timbers-action` that writes main's job, which
  runs `timber publish` and `timber follow` by timber's own action. Until
  that job runs, nothing publishes weir.
