# Verify

The change `weir-is-versioned-by-timbers-publish`, on the branch
`change/weir-is-versioned-by-timbers-publish` at `5c8dc86a`, cut from
`bolt/weir-is-released-by-timbers-publish` at `966eb7f1`, verified on
2026-12-12. The checks pass, the work holds, and the change archives.

## The checks

`devenv shell -- sluice exec bolt/weir-is-released-by-timbers-publish`
ran once, with no command after it: the checks the repository names for
what the head touched against the bolt. It passed, 58 tasks of 59
completed, and recorded 58 results under their keys for `5c8dc86`. No
task failed.

Each task's own check, run as the task names it through
`devenv shell --`:

| task | check | outcome |
|---|---|---|
| 1.1 | `moon run root:lint-toml bounded:typecheck` | passed |
| 1.2 | `moon run root:lint-json root:install` | passed |
| 2.1 | `moon run weir:test-files -- tests::revision::revision_` | passed, 6 tests |
| 2.2 | `moon run weir:test-files -- tests::version::version_` | passed, 2 tests |
| 2.2 | `moon run weir:test-files -- tests::names` | passed, 2 tests |
| 2.2 | `moon run weir:lint` | passed |
| 3.1 | `moon run root:lint-toml root:format` | passed |

## OpenSpec

- `openspec instructions apply --change weir-is-versioned-by-timbers-publish --json`:
  state `all_done`, each of the 5 tasks done.
- `openspec validate weir-is-versioned-by-timbers-publish --strict`:
  the change is valid.

## The manifests

- `Cargo.toml`'s `[workspace.package]` holds `edition` and `license`
  and no `version`; none of the 17 crates' manifests under `crates/`
  holds a `version` key.
- Neither `package.json` nor `packages/schema-effect/package.json`
  holds `"version"`.
- `Cargo.lock` and `pnpm-lock.yaml` are unchanged against the bolt
  (design decision 2).

## Each requirement against the work

### weir-command

**Requirement: weir names its revision and its build, never a version.**
`crates/weir/build.rs` gives the crate `WEIR_REVISION` from
`build/revision.rs`'s `chosen` and `WEIR_BUILD` as `$RUSTC -V`, ` for `
and `$TARGET`; `src/main.rs` declares `version = VERSION_LINE`, and
`run` hands `--version` or `-V` alone to the parser and writes its
answer on `out` with exit 0. The built binary, run as
`cargo run -p weir -- --version` and `-- -V`, printed
`weir revision 5c8dc86aadb7610b1241f7ca19b11d1194102b3a, built by rustc 1.99.1 (58cf8f9c3 2026-10-13) for aarch64-apple-darwin`,
the checkout's HEAD, and exited 0.

| scenario | met by |
|---|---|
| The version line | `version_the_version_line`: exit 0, the line and a newline, `WEIR_BUILD` begins `rustc ` and holds ` for `, no `0.0.0` |
| The short flag | `version_the_short_flag`: `-V` prints what `--version` prints, exit 0 |
| A build in a checkout | `revision_a_build_in_a_checkout`: the full 40-character commit of HEAD, from the root and from a folder below it |
| A revision given | `revision_a_revision_given`: a given commit other than HEAD is chosen |
| An empty revision given | `revision_an_empty_revision_given`: `Some("")` falls to HEAD |
| No checkout | `revision_no_checkout`: `unknown` |
| A commit on the branch builds the line again | `revision_a_commit_on_the_branch_builds_the_line_again`: HEAD's file and `refs/heads/main` watched; a commit, a checkout and a reset each change a watched file; a packed branch is watched as missing; a linked worktree watches two files |
| A detached HEAD | `revision_a_detached_head`: HEAD's file alone watched, and a commit changes it |

`build.rs` prints `cargo:rerun-if-env-changed=WEIR_REVISION` and a
`cargo:rerun-if-changed` for each file `revision::watched` gives, each
found by `git rev-parse --path-format=absolute --git-path`.

## The other tasks' terms

- `build.rs`, `build/revision.rs`, `src/tests/revision.rs` and
  `src/tests/version.rs` name no tool of the family; `tests::names`
  reads `build.rs` and `build/` with `src` and `examples`. Their docs
  name `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`.
- `src/tests/mod.rs`'s doc names the revision tests among those that
  run git; the test repositories shut out the host's git configuration
  through `common::git`, moved there from `schema.rs`.
- `cliff.toml` holds `[changelog]` and `[git]`, the groups in the
  design's order, the `Co-Authored-By` preprocessor and links to
  `https://github.com/boomdrivedev/weir/commit/<id>`; no `output`, no
  `[bump]` and no `tag_pattern`. Its opening comment names
  `a-versions-notes-are-rendered-by-the-version-rules-tool` and
  `a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs`.

## Claims

The design's choices are proposed to Boom as
`weir-names-no-version-in-its-tree-and-takes-no-release-commit@09658014d532`,
still proposed, with no version accepted. Decision 2 departs from the
letter of `no-file-of-a-tree-carries-a-version@05cb6ae7f0ac` for
`Cargo.lock`, and says why.
