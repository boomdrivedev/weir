# Verify

The work on `change/weir-declares-what-timber-releases` at e15f7a48,
cut from `bolt/weir-publishes-through-timbers-action` at d7529208,
holds against this change. The checks that sluice names for it pass,
every task is ticked, the change is valid under `--strict`, and every
requirement and scenario of the spec `versioning` is met by the work.
The change is archived with this report.

## Checks

- `sluice exec bolt/weir-publishes-through-timbers-action`, once, at
  e15f7a48: 9 tasks passed, 4 of them replayed, none failed:
  `root:format`, `root:lint-shell`, `root:lint-nix`, `root:lint-yaml`,
  `root:lint-toml`, `root:lint-json`, `root:lint-licenses`,
  `schema-effect:lint-licenses` and `schema-effect:typecheck`, with
  `root:install` before them. It recorded 5 results under their keys for
  e15f7a4.
- `devenv shell -- moon run root:release root:release-cases`, the two
  tasks that the spec's scenarios name, as evidence for them: both
  passed. `root:release` printed `release: .config/timber.toml declares
  weir as one component that packs no output, over Cargo.lock,
  Cargo.toml, crates/** and pack/**, with the prefix v, and gives the
  family's bump: ...`. `root:release-cases` printed
  `release-cases: check-release.sh's answer holds in each of 9 cases`.

## OpenSpec

- `openspec instructions apply --change weir-declares-what-timber-releases --json`:
  state `all_done`, 4 of 4 tasks complete, none remaining.
- `openspec validate weir-declares-what-timber-releases --strict`:
  `Change 'weir-declares-what-timber-releases' is valid`.
- `openspec/specs/versioning` does not exist before the archive, so the
  delta's four ADDED requirements make a new spec.

## Tasks

- 1.1 `check-release.sh` reads the policy, `.config/timber.toml` beside
  the script unless given, through `taplo get -o json` and holds it with
  jq. It holds the component's `name`, `outputs`, `paths` and `prefix`,
  `[version]`'s two settings and the top-level `outputs`, `projections`
  and `build`, compares the paths as a set, and gives one line
  `release: <policy>: <what>` on standard error for each break of
  design decision 5's table. For a policy that taplo cannot read, the
  line holds taplo's own words: taplo's first error over the case is
  `7:6`, `expected "="`, and the answer is `invalid TOML at 7:6,
  expected "="`, with no scratch path. Its opening comment names
  `a-version-belongs-to-a-declared-component`,
  `the-policy-is-read-from-a-landed-revision` and
  `tools-at-their-pinned-versions`. shellcheck and treefmt passed in
  `root:lint-shell` and `root:format` above.
- 1.2 `release-cases/` holds the nine cases of design decision 6, each
  folder named as the table names it. Each `timber.toml` is the spec's
  policy with the one break of its row, and `no-policy` holds none.
  `check-release-cases.sh` compares standard output and standard error
  as one stream, then `exit <n>`, with `said.txt` through `cmp`, fails
  where it finds no case, and writes each `said.txt` with `--write`.
  Each `said.txt` was read and holds its case: `a-policy-that-holds`
  exits 0 with the pass line, and each other exits 1 with the one line
  of its break. `treefmt.nix` excludes `release-cases/*/said.txt` and
  the non-TOML input, and `.taplo.toml` excludes the non-TOML input,
  each with its reason. The root's `moon.yml` gives `release-cases` the
  command, tag, option and inputs the task names, `@group(ignored)`
  among them, which `.moon/tasks/all.yml` defines, and a comment naming
  `wrong-input-is-one-table-of-cases-for-each-input`.
- 2.1 `.config/timber.toml` declares one `[[component]]` with
  `name = "weir"`, `outputs = []`,
  `paths = ["Cargo.lock", "Cargo.toml", "crates/**", "pack/**"]` and
  `prefix = "v"`, and `[version]` with the two settings and no other
  key, with no `projections`, `build` or top-level `outputs`. Its
  comments name the claims the task names, say why it packs no output,
  why its paths are what a build reads, that the first version is
  `v0.1.0`, what the bump is and why, and that the signer, the
  acceptance and the installations come with main's job. `moon.yml`
  gives `release` its command, tag, option, inputs and comment. The
  README has the row for `.config/timber.toml` and the section
  Releases; `CLAUDE.md` has the check-fast row, `release` and
  `release-cases` in its list of the root's tasks, and the paragraph
  Releases.
- 2.2 `cliff.toml`'s opening comment says that timber's policy,
  `.config/timber.toml`, gives the bump and the prefix of the tag, so
  the file names neither, and keeps the rest.

## Specs

### versioning

- *timber's policy declares weir as one component of no output*:
  *The component as it lands* holds by `root:release`'s pass line above.
  *No policy*, *A policy that is not TOML*, *Two components*, *A key
  that gives another value* and *A key that the policy does not give*
  each hold by their case's `said.txt`, which names the policy and says
  what the scenario asks (`two-components`: `it declares 2 components,
  "weir" and "site", where it declares one, "weir"`;
  `a-key-the-policy-does-not-give`: `it gives build, ...`), with
  `exit 1`, and `root:release-cases` passed over them.
- *The component's paths are what a build of weir reads*: *The paths as
  they land* holds by `root:release`'s line, which names the four
  paths. *A path left out* names `"pack/**"` and *A path added* names
  `"packages/**"`, `which no build of weir reads`, each with `exit 1`.
  That a landing touching none of the paths makes no version is
  timber's matching of the paths, which no task of weir's runs. The
  policy gives timber the paths the requirement names.
- *timber's policy gives weir's bump*: *The bump as it lands* holds by
  `root:release`'s line, `gives the family's bump`. *A key left out*
  names `[version]` and its two settings, with `exit 1`. weir has no
  tag, locally or on `origin`, so its first version is timber's given
  `v0.1.0`.
- *Each kind of answer of the check is one case*: *The policy that
  holds* exits 0 with the pass line. `check-release-cases.sh` runs each
  of the nine cases, compares the one stream and the exit byte for
  byte, and fails where any differs or it finds no case.

## The claim

Design decision 8's claim,
`weir-is-one-timber-component-over-what-a-build-of-weir-reads@04b8e9d98e5b`,
is in Boom as proposed, with the design as its origin and
`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`
as its cause. It waits for the person's accept, as the design says, and
does not hold the archive.
