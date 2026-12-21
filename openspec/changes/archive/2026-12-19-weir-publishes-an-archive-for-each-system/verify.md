# Verify

The verification of `weir-publishes-an-archive-for-each-system` on
`change/weir-publishes-an-archive-for-each-system` at `263a9a4d`, cut
from `bolt/weir-builds-its-command-line-for-the-familys-jobs` at
`cbf9749`. Verdict: the checks pass and the work meets the change. The
change is ready to archive.

## The checks

`sluice exec bolt/weir-builds-its-command-line-for-the-familys-jobs`,
run once with no command after it, read the bolt at `cbf9749` and ran
the checks that the head's changes affect since then. It exited 0:
100 tasks completed, 99 passed with 3 of them replayed, and sluice
recorded 96 results under their keys for `263a9a4`. The tasks that hold
this change's files answered:

| task | outcome |
|---|---|
| `root:release` | passed, with the pass line that the spec `versioning` gives for the two policies and the workflows |
| `root:release-cases` | passed, "check-release.sh's answer holds in each of 31 cases" |
| `weir:dist-cases` | passed, "dist.sh's answer holds in each of 9 cases" |
| `root:toolchain` | passed, "rust-toolchain.toml lists the Linux archives' musl targets" and "zig is 0.17.1 and cargo-zigbuild is 0.24.1" |
| `root:changes` | passed, the 2 open changes each valid under `openspec validate --strict` and archiving cleanly |
| `root:specs` | passed, 64 of 64 |
| `root:format`, `root:lint-shell`, `root:lint-yaml`, `root:lint-toml`, `root:lint-json`, `root:lint-nix`, `root:hooks` | passed |

Every crate's format, lint, typecheck and test ran and passed with
them, since `.prototools` is an input of each.

`weir:dist-x86_64-linux` and `weir:dist-aarch64-linux` did not run
here. They carry no layer. The gate sends each one to the pool on its
own Linux system, and `dist.sh` refuses deneb's `macos-arm64`. The
scenario "The pool builds an archive" is therefore held by the pool's
run at the gate. This verification cannot run it.

## OpenSpec

- `openspec instructions apply --change weir-publishes-an-archive-for-each-system --json`
  reads 8 of 8 tasks done, with the state `all_done`.
- `openspec validate weir-publishes-an-archive-for-each-system --strict`
  says the change is valid.

## The tasks against the work

- **1.1** `.prototools` lists `zig = "0.17.1"` and
  `"cargo:cargo-zigbuild" = "0.24.1"`. Its comment names
  `the-linux-archives-build-with-zig-from-the-trees-pins` and says how
  proto checks each tool. Its comment on `rust` says that
  `rust-toolchain.toml` names the same release.
  `rust-toolchain.toml` gives the channel `1.99.1`, `clippy` and
  `rustfmt`, the two musl targets and `profile = "minimal"`, with its
  head comment.
- **1.2** `check-toolchain.sh` holds the channel to `.prototools`' `rust`
  and requires both musl targets. It holds the zig on `PATH`, and the
  cargo-zigbuild in cargo's home before the one on `PATH`, to the listed
  releases, and says each one on a pass. `root:toolchain` takes
  `/rust-toolchain.toml` among its inputs.
- **2.1** `crates/weir/dist.sh` takes the seven steps of decision 3 for
  `x86_64-linux` and `aarch64-linux` alone. Its head comment names the
  three claims, follows sluice's script and says why it builds no macOS
  archive.
- **2.2** `crates/weir/check-dist-cases.sh` writes the stand-ins of
  decision 4 from each `case.toml`, runs a copy of `dist.sh` in a
  scratch tree and compares each answer byte for byte. `--write`
  writes each answer. The nine cases are there, and each one has its
  `case.toml` and `said.txt`. `weir:dist-cases` is tagged
  `check-fast`. `treefmt.nix` excludes the cases' `said.txt`, and
  `CLAUDE.md`'s "Checks" names the task.
- **2.3** `crates/weir/moon.yml` holds `dist-x86_64-linux` and
  `dist-aarch64-linux` as decision 5 gives them. Each has no tag, one
  output, `CARGO_TARGET_DIR: target/dist` and the component's paths as
  its inputs. `.gitignore` ignores `/crates/weir/dist/`, and the
  `ignored` group negates `/crates/weir/dist/**`.
- **3.1** `check-release.sh` takes the gate's policy as its third
  argument. The root's `release` and `release-cases` take
  `/.config/sluice.toml` among their inputs.
- **3.2** `.config/timber.toml` is decision 9's policy, and
  `.config/sluice.toml` is decision 7's. The comments of each one name
  the two departures. `sluice.yml`'s run job has `packages: write` and
  the push step between its `# sluice:` lines, as timber's own
  `sluice.yml` has it. Its sign-head matrix and `sluice-pr.yml`'s matrix
  hold both of the pool's systems. `CLAUDE.md` and `README.md` say what
  decision 11 gives.
- **3.3** `check-release-cases.sh` gives each case its `sluice.toml`.
  Each case that does not test the gate links the tree's
  `sluice.toml`. Each case of timber's policy holds decision 9's policy
  with its one break. `a-key-the-policy-does-not-give` holds
  `[installations.weir.github]`. The eleven new cases are there.

## The specs against the work

### `command-archives`

- *An archive of weir for each Linux system.* `an-x86_64-linux-archive`
  and `an-aarch64-linux-archive` each run the one
  `cargo zigbuild --release --locked -p weir --target <musl target>`,
  pack `weir` alone and exit 0. The x86_64 case also says the archive
  and its revision line. `a-system-it-does-not-build` gives the usage
  that names both systems, runs no cargo, packs nothing and exits 2.
- *An archive is built on its own system alone.*
  `a-host-of-another-system` names `x86_64-linux` and `aarch64-darwin`,
  runs no cargo, packs nothing and exits 1.
- *The Linux archives build with the zig and cargo-zigbuild that
  .prototools lists.* The archive cases say that cargo was given
  `CARGO_ZIGBUILD_ZIG_PATH=<tree>/bin/zig`, the zig that `zig env`
  names. `a-zig-other-than-the-one-listed` names `0.16.0` and `0.17.1`.
  `a-cargo-zigbuild-other-than-the-one-listed` names `0.23.0` and
  `0.24.1` and the one in cargo's home. `no-zig-listed` says
  `.prototools` lists no zig. Each of the three runs no cargo, packs
  nothing and exits 1.
- *Each archive's binary is static and names its revision.*
  `a-binary-linked-dynamically` says that `weir` for `x86_64-linux` is
  linked dynamically. `a-binary-that-names-no-revision` names
  `weir 0.1.0`. Neither packs an archive, and each exits 1.
- *Each kind of answer of dist.sh is one case.* `weir:dist-cases` passes
  over the nine cases and says how many cases hold. The check names a
  case that differs and shows its `diff -u`. It fails with no case.
- *A moon task builds each archive.* The two tasks are as the
  requirement gives them. The pool's run of the scenario is not
  verified here, as "The checks" says.
- *The toolchain pins the archives' tools.* `root:toolchain` passes
  with the two lines that the scenario names.

### `versioning`

- *timber's policy declares weir as one component of its Linux
  archives*, *The component's paths are what a build of weir reads*,
  *timber's policy names main's workflow as its signer*, *Each archive
  is built by its dist task* and *A version counts on the pool's
  verdict of each archive*. `root:release` gives each scenario "as it
  lands" in its pass line. Each break scenario has its case. The case's
  input differs from the tree's policy by its one break, and its
  `said.txt` names what the scenario names: `no-policy`,
  `a-policy-that-is-not-toml`, `two-components`,
  `a-key-that-gives-another-value`, `a-key-the-policy-does-not-give`
  (`installations`), `an-output-left-out`, `a-path-left-out`,
  `a-path-added`, `no-signer`, `a-signer-of-another-workflow`,
  `a-signer-of-provenance-alone`, `no-acceptance`,
  `an-output-of-another-task`, `no-verdict-signer` and
  `a-verdict-left-out` (a line for each dist task's verdict).
- *Every branch's gate builds each archive on its own system.*
  `no-gate-policy`, `a-bolt-that-builds-no-archive` (a line for each
  task), `an-archive-on-another-system` and
  `a-gate-that-trusts-no-pool` each name the gate policy and what their
  scenario names, and each exits 1.
- *The pool runs each archive's system and deneb runs none.*
  `a-pool-with-no-runner-for-an-archive` names `[pools.forge]`,
  `linux-arm64` and `weir:dist-aarch64-linux`.
  `a-host-that-claims-the-archives` names `[signers.sessions]` and
  `macos-arm64`.
- *The pool's run pushes each build's cache entry.*
  `a-pool-run-that-pushes-nothing` holds the tree's `sluice.yml` with
  no push step and no `packages: write`. It names `sluice.yml` and the
  four lines that the file does not hold.
- *Each kind of answer of the check is one case.* `root:release-cases`
  passes over the 31 cases, and `a-policy-that-holds` exits 0 with the
  pass line.

## The claims

The work cites each claim that it applies by name:
`the-linux-archives-build-with-zig-from-the-trees-pins`,
`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`,
`tools-at-their-pinned-versions`,
`a-publish-with-verdicts-asks-the-build-seam-for-nothing`,
`a-bolts-merge-builds-the-same-files-as-a-merge-into-main`,
`timbers-action-pushes-a-checks-jobs-cache-entries`,
`a-components-paths-hold-every-file-its-release-is-built-from` and
`wrong-input-is-one-table-of-cases-for-each-input`. The design and the
policies' comments name the two departures, with their reasons:
`every-family-tool-has-a-command-line-for-each-system-and-a-site`, for
macOS and the site (decision 1), and
`a-pool-names-the-setup-of-its-machines`, for the pool's setup
(decision 2). The change proposes no claim.
