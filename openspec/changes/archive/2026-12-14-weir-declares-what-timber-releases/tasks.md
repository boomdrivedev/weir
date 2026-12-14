# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its spec. Every command runs from the place's root, as
written. Stage each new file with `git add <path>` as you write it, since
treefmt and the root's moon tasks read the files that git lists. Each
script is POSIX `sh`, as `check-licenses-cases.sh` is, with its scratch
folder made by `mktemp -d "${SLUICE_TMP:-${TMPDIR:-/tmp}}/<name>.XXXXXX"`
and removed on exit. Each comment that this change writes says its point
and names a rule only as a claim in Boom, by the claim's name, as
design.md names it (`a-code-comment-says-its-point-or-names-a-claim`).
No task reads a Markdown file for its words (`no-task-reads-markdown`), so
the verify stage reads each page that a task changes. The verify stage
runs the checks of every project that the change touches, once, after
every task is done.

## 1. The check of timber's policy and its cases

- [x] 1.1 `check-release.sh` at the root does what design decision 5
  says: `sh check-release.sh [<policy>]` reads the policy,
  `.config/timber.toml` beside the script unless given, through
  `taplo get -f <policy> -o json`, holds the JSON with jq, and gives one
  line `release: <policy>: <what>` on standard error for each break of
  decision 5's table, naming the policy as it was given, and exits 1; it
  holds only the component's `name`, `outputs`, `paths` and `prefix`,
  `[version]`'s two settings, and the top-level `outputs`, `projections`
  and `build`, compares the paths as a set, and where it finds nothing
  prints one line on standard output saying that the policy declares weir
  as one component that packs no output, over `Cargo.lock`, `Cargo.toml`,
  `crates/**` and `pack/**`, with the prefix `v` and the family's bump,
  and exits 0. For a policy that taplo cannot read, its line holds
  taplo's own words of where and why, with no path of a scratch folder
  in them. Its opening comment says what it holds and why, naming
  `a-version-belongs-to-a-declared-component`,
  `the-policy-is-read-from-a-landed-revision` and
  `tools-at-their-pinned-versions`. True when
  `devenv shell -- shellcheck check-release.sh` and
  `devenv shell -- treefmt --ci check-release.sh` pass.
- [x] 1.2 `release-cases/` holds the nine cases of design decision 6,
  one folder each, named as its table names them: each folder's
  `timber.toml` is its policy whole, the policy of the spec in
  `a-policy-that-holds` with the one break of its row in each other
  folder, and none in `no-policy`. `check-release-cases.sh` at the root
  runs `check-release.sh` over each folder's `release-cases/<case>/timber.toml`
  and compares its answer, standard output and standard error as one
  stream and then `exit <n>`, with the folder's `said.txt` byte for byte,
  as decision 6 says, and with `--write` writes each `said.txt` from the
  answer instead. Write each `said.txt` with
  `devenv shell -- sh check-release-cases.sh --write`, then read each and
  hold it to its case: `a-policy-that-holds` exits 0 with the pass line,
  and each other case exits 1 with the one line of its break.
  `treefmt.nix`'s excludes name `release-cases/*/said.txt` and
  `release-cases/a-policy-that-is-not-toml/timber.toml`, each with its
  reason, and `.taplo.toml` gives
  `exclude = ["release-cases/a-policy-that-is-not-toml/timber.toml"]`
  with its reason. The root's `moon.yml` gains `release-cases`, running
  `sh check-release-cases.sh`, tagged `check-fast`, with
  `runFromWorkspaceRoot: true` and the inputs `/check-release.sh`,
  `/check-release-cases.sh`, `/release-cases/**/*`, `@group(ignored)`,
  `/devenv.nix` and `/devenv.lock`, and a comment that says what it
  proves, naming `wrong-input-is-one-table-of-cases-for-each-input`. True
  when `devenv shell -- moon run root:release-cases` passes, and
  `devenv shell -- shellcheck check-release-cases.sh`,
  `devenv shell -- treefmt --ci check-release-cases.sh treefmt.nix .taplo.toml moon.yml release-cases`
  and `devenv shell -- deadnix --fail treefmt.nix` pass.

## 2. timber's policy for weir

- [x] 2.1 `.config/timber.toml` declares what design decisions 1 to 4
  give: one `[[component]]` with `name = "weir"`, `outputs = []`,
  `paths = ["Cargo.lock", "Cargo.toml", "crates/**", "pack/**"]` and
  `prefix = "v"`, with no `projections`, no `[build.outputs]` and no
  top-level `outputs`; and `[version]` with
  `features_always_bump_minor = true` and
  `breaking_always_bump_major = false` and no other key. Its opening
  comment says that this is timber's policy for weir, which timber reads
  at a landed revision of main, that timber's publish names, tags and
  records each version of weir from it and nothing of the tree does, and
  that main's job publishes each landing and then follows it, naming
  `the-policy-is-read-from-a-landed-revision`,
  `no-file-of-a-tree-carries-a-version`,
  `a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it`
  and `mains-ci-job-runs-timber-follow-after-its-publish`, and that
  `root:release` holds the file. The comment above `[[component]]` says
  why it packs no output and why its paths are what a build of weir
  reads, naming `each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`
  and `a-builds-table-of-fixed-bytes-is-no-state`, and that the first
  version is `v0.1.0`; the comment above `[version]` says what the bump
  is and why; and a last comment says that the signer, the acceptance
  and the installations come with main's job. The root's `moon.yml`
  gains `release`, running `sh check-release.sh`, tagged `check-fast`,
  with `runFromWorkspaceRoot: true` and the inputs
  `/.config/timber.toml`, `/check-release.sh`, `/devenv.nix` and
  `/devenv.lock`, and a comment that says what it holds. `README.md`
  and `CLAUDE.md` say what design decision 7 gives them: the README's
  row for `.config/timber.toml` and its section Releases, and
  `CLAUDE.md`'s check-fast row, its list of the root's tasks with
  `release` and `release-cases`, and its paragraph Releases. True when
  `devenv shell -- moon run root:release` passes and its line names the
  four paths, and
  `devenv shell -- taplo lint --no-schema -c .taplo.toml .config/timber.toml`
  and `devenv shell -- treefmt --ci .config/timber.toml moon.yml` pass.
- [x] 2.2 `cliff.toml`'s opening comment says, in place of its words
  that timber's version rule gives the bump, the initial version and the
  prefix, that timber's policy, `.config/timber.toml`, gives the bump and
  the prefix of the tag, so this file names neither; it keeps the rest
  of what it says (design decision 7). True when
  `devenv shell -- taplo lint --no-schema -c .taplo.toml cliff.toml` and
  `devenv shell -- treefmt --ci cliff.toml` pass.
