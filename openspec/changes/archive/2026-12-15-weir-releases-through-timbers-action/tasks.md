# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its spec. The design's decision numbers are in brackets.
Every command runs from the place's root, as written. Stage each new
file with `git add <path>` as you write it, since treefmt and the root's
moon tasks read the files that git lists. Each comment that this change
writes says its point and names a rule only as a claim in Boom, by the
claim's name (`a-code-comment-says-its-point-or-names-a-claim`). No task
reads a Markdown file for its words (`no-task-reads-markdown`), so each
page that a task changes is read by hand before it is committed.

## 1. The workflow and the policy's signer

- [x] 1.1 Write `.github/workflows/release.yml` as decision 1 gives it:
  `name: release`, on a push to `main`, `permissions: contents: read`,
  and one job `publish` on `ubuntu-latest`, granted `contents: write`,
  `id-token: write` and `packages: write`, in the concurrency group
  `timber-publish` with `cancel-in-progress: false`, whose one step is
  `uses: boomdrivedev/timber-action@v1` with
  `registry: ${{ vars.TIMBER_REGISTRY }}` and
  `drive: ${{ vars.TIMBER_DRIVE }}`. Its head comment says what the
  action does at a push and why the job holds no other step, and the
  comment above the job says what each grant is for. `.yamllint.yaml`
  gives `truthy: {check-keys: false}` with its reason [7]. True when
  `devenv shell -- moon run root:lint-yaml root:format` passes.
- [x] 1.2 `.config/timber.toml` gives `[signers.main]` and
  `[acceptance]` as decisions 2 and 3 give them, each with a comment
  above it, and its head comment says that the workflow `release`
  publishes each landing and that `root:release` holds the file and the
  workflow [2, 3, 8]. True when
  `devenv shell -- moon run root:lint-toml root:format` passes.

## 2. The check and its cases

- [x] 2.1 `check-release.sh` holds the signer and the acceptance as
  decision 4's table gives them, and the workflow, its second argument,
  as decision 5's table gives it, reading the workflow's lines by awk;
  it reads the policy and the workflow each whole, and its line on a
  pass says what the policy declares and what the workflow runs. Its
  head comment says what it holds and why, naming
  `timber-signs-in-a-ci-job-by-its-workflow-identity`,
  `mains-ci-job-runs-timber-follow-after-its-publish` and
  `timbers-action-is-a-github-marketplace-action`. The root's
  `moon.yml` adds `/.github/workflows/release.yml` to the inputs of
  `release` and `release-cases`, and their comments say so [4, 5, 6].
  True when `devenv shell -- moon run root:release root:lint-shell`
  passes.
- [x] 2.2 `check-release-cases.sh` gives `check-release.sh` each case's
  `release.yml` beside its `timber.toml`, and its head comment says so.
  Each existing case's policy gains the signer and the acceptance, and
  holds `release.yml` as a link to `../../.github/workflows/release.yml`;
  the nine new cases of decision 6 hold their input as its table gives
  it. Write each `said.txt` with
  `devenv shell -- sh check-release-cases.sh --write`, then read each
  and hold it to its case: `a-policy-that-holds` exits 0 with the pass
  line, and each other case exits 1 with the lines of its break [6].
  True when `devenv shell -- moon run root:release-cases root:lint-yaml root:lint-toml root:format`
  passes.

## 3. The words of the tree

- [x] 3.1 `CLAUDE.md`'s "Releases" says that the workflow `release`
  publishes each landing of `main` and follows it by the one step
  `boomdrivedev/timber-action@v1`, signed as `main`, which the policy
  lists and `root:release` holds, with the workflow; the README's
  "Releases" says that the workflow `release` publishes each landing
  [8]. True when `devenv shell -- moon run root:format` passes, and both
  sections are read by hand.

## 4. The checks of the change

- [x] 4.1 The change is valid and archives cleanly, and the root's
  checks that it touches pass. True when
  `devenv shell -- openspec validate weir-releases-through-timbers-action --strict`
  exits 0 and
  `devenv shell -- moon run root:changes root:specs root:release root:release-cases root:format root:lint-shell root:lint-yaml root:lint-toml`
  passes.
