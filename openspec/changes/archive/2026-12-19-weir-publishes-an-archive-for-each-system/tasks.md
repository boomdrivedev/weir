# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its two specs. The design's decision numbers are in
brackets. Every command runs from the place's root, as written. Stage
each new file with `git add <path>` as you write it, since treefmt and
the root's moon tasks read the files that git lists. Each comment that
this change writes says its point and names a rule only as a claim in
Boom, by the claim's name. No task reads a Markdown file for its words
(`no-task-reads-markdown`), so each page that a task changes is read by
hand before it is committed.

## 1. The toolchain's pins

- [x] 1.1 `.prototools` lists `zig = "0.17.1"` and
  `"cargo:cargo-zigbuild" = "0.24.1"`, with a comment that says what
  builds with them, that they are sluice's and timber's releases and how
  proto checks each, naming
  `the-linux-archives-build-with-zig-from-the-trees-pins`, and its
  comment on Rust's pin says that `rust-toolchain.toml` names it too.
  `rust-toolchain.toml` gives the channel, the components, the two musl
  targets and the profile of decision 6, with a head comment that says
  why the targets are listed and that `check-toolchain.sh` holds the file
  [6]. Entering the shell then installs both tools through proto. True
  when `devenv shell -- moon run root:lint-toml` passes.
- [x] 1.2 `check-toolchain.sh` fails, naming what it found, unless
  `rust-toolchain.toml`'s channel is `.prototools`' `rust` and it lists
  `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`, and unless
  the zig on `PATH` and the cargo-zigbuild that `cargo zigbuild` would
  run, cargo's home's before `PATH`'s, are the releases `.prototools`
  lists, and it says each on a pass; its head comment says so. The root's
  `moon.yml` adds `/rust-toolchain.toml` to `toolchain`'s inputs [6].
  True when `devenv shell -- moon run root:toolchain root:lint-shell`
  passes.

## 2. The archive's script and its cases

- [x] 2.1 `crates/weir/dist.sh` builds and packs an archive as decision
  3's seven steps give it, for `x86_64-linux` and `aarch64-linux` alone.
  Its head comment says what it builds, with what, on which host, what it
  refuses and what it checks, that it follows sluice's
  `crates/sluice/dist.sh`, and why it builds no macOS archive, naming
  `the-linux-archives-build-with-zig-from-the-trees-pins`,
  `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`
  and `tools-at-their-pinned-versions` [1, 3]. True when
  `devenv shell -- moon run root:lint-shell` passes.
- [x] 2.2 `crates/weir/check-dist-cases.sh` runs `dist.sh` over each case
  of `crates/weir/dist-cases/` with the stand-ins of decision 4, compares
  each answer with its `said.txt` and writes each with `--write`; the nine
  cases each hold their `case.toml`. Write each `said.txt` with
  `devenv shell -- sh crates/weir/check-dist-cases.sh --write`, then read
  each and hold it to its scenario in the spec `command-archives`: the
  two archives exit 0, each with its one cargo command, the zig it was
  given and an archive of `weir` alone, the usage exits 2, and every
  other case exits 1 with no cargo command where its scenario says so
  and no archive. `crates/weir/moon.yml` gains `dist-cases`, tagged
  `check-fast`, with its inputs and a comment; `treefmt.nix` excludes
  `crates/weir/dist-cases/*/said.txt` with its reason; `CLAUDE.md`'s
  "Checks" names the task in the fast layer [4, 11]. True when
  `devenv shell -- moon run weir:dist-cases root:lint-shell root:lint-toml root:format`
  passes.
- [x] 2.3 `crates/weir/moon.yml` gains `dist-x86_64-linux` and
  `dist-aarch64-linux` as decision 5 gives them, with a comment that says
  why they carry no layer and why their inputs are the component's paths;
  `.gitignore` ignores `/crates/weir/dist/`, and the group `ignored` of
  `.moon/tasks/all.yml` negates `/crates/weir/dist/**` [5]. True when
  `devenv shell -- moon run root:lint-yaml` passes and
  `devenv shell -- moon query tasks 'project=weir'` lists
  `dist-x86_64-linux` and `dist-aarch64-linux`, each with its one output.

## 3. Publishing the archives

- [x] 3.1 `check-release.sh` takes the gate's policy as its third
  argument, `.config/sluice.toml` unless given, and holds the three
  inputs as decision 10's table gives them, each break one line; its
  pass line says what the two policies declare and what the workflows
  run, and its head comment says what it holds and why, naming each
  claim that the spec `versioning` names. The root's `moon.yml` adds
  `/.config/sluice.toml` to the inputs of `release` and `release-cases`,
  and their comments say so [10]. True when
  `devenv shell -- moon run root:lint-shell` passes.
- [x] 3.2 `.config/timber.toml` is decision 9's policy and
  `.config/sluice.toml` decision 7's, each with comments that say why
  each part is there, the departures of decisions 1 and 2 among them;
  `.github/workflows/sluice.yml` and `sluice-pr.yml` are as decision 8
  gives them. `CLAUDE.md`'s "Releases" and "The workflows" and
  `README.md`'s table and "Releases" say what decision 11 gives [1, 2, 7,
  8, 9, 11]. True when
  `devenv shell -- moon run root:release root:lint-toml root:lint-yaml`
  passes.
- [x] 3.3 `check-release-cases.sh` gives `check-release.sh` each case's
  `sluice.toml` beside its policy and its workflows, and its head comment
  says so. Each existing case holds `sluice.toml` as a link to
  `../../.config/sluice.toml`, and each case of timber's policy holds
  decision 9's policy with its one break; `a-key-the-policy-does-not-give`
  holds `[installations.weir.github]`; the eleven new cases hold their
  input as decision 10 gives it. Write each `said.txt` with
  `devenv shell -- sh check-release-cases.sh --write`, then read each and
  hold it to its scenario in the spec `versioning`: `a-policy-that-holds`
  exits 0 with the pass line, and each other case exits 1 with the lines
  of its one break [10]. True when
  `devenv shell -- moon run root:release-cases root:lint-toml root:lint-yaml root:format`
  passes.
