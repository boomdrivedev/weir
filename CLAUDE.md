# weir

The shared code of the agentplot tool family, one Rust workspace. It
defines, once, the capture contract, the record formats, the
shared-branch write protocol, the kind format, cadence, the built-in
adapters and the conformance pack. millpond, headwater, eddy, sounding
and flume build on it, and Boomdrive later. Designed, not built.

The design is in Boom: the claims that bind weir, which
`boom query --repository weir` gives, and the narratives that include
them. Where this repository and Boom disagree, Boom wins.

## The family

**The family.** This tool works with the others of the Boomdrive
family: sluice (the merge queue), Flume (places and their agents),
Boomdrive (the runner), timber, weir and boom. Each tool's claims are
in Boom: `boom query --repository <tool>`. Before designing or fixing a
behavior here, look at how the related tools do the same thing, in
their code and their claims: readiness,
configuration, credentials, retries, what a place is. Where two tools do
one thing, reconcile them into one design with one owner the others call
or cite, and say so in the design. Never fix one tool alone when the
cause is that the tools differ.

**Specs.** A change, new behaviour designed as one, alters
`openspec/specs/` through an OpenSpec change: a proposal, a delta spec,
and tasks, validated with `sluice exec <base> -- check-openspec` and
archived with `openspec archive`, so the spec reconciles. A fix or a
chore that changes what a spec states edits that spec's text in the same commit as
the fix. It writes no OpenSpec change: no proposal, no design, no tasks
and no archive (the person, 2026-12-18: "It just seems ridiculous to
write an OpenSpec change for what amounts to one tiny config version
fix").

**The drawing.** `structure/weir.c4` draws what runs in weir and what it keeps.
A box or an arrow changes in the commit that changes its code.

## Rules

**Rules.** weir's rules and decisions are claims in Boom, and this
repository keeps none of its own. Before you change a file, read the
claims that bind it: `boom query --path weir:<file>`, or
`boom search <words>`. A design or a commit that relies on a claim
names it. One that departs from a claim names it and says why. A new
rule or decision that guides other work in its scope (the whole
system, a context or this repository) is proposed to Boom as a claim,
with `boom propose`, naming its provenance; what one change builds
stays in its OpenSpec change
(`boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`).
A change to one is a new version of the claim
that covers it. The claim stays proposed until the person accepts it in
Boom. Where Boom and the narrative docs disagree, Boom wins.

## Builds are the scarce thing

An edit runs only the checks of its own part. That is a goal of this
repository, as much as a passing gate.

- Moon reuses a result when no input of the task changed, and every
  worktree of a clone shares those results. So a task names as inputs
  only the files that it reads, and a slow test or lint that names
  nearly every crate is a fault to mend, not a fact to live with. Here
  `command:lint` and `command:test` name nearly every crate.
- Before you add a crate, a dependency between crates, or an input: ask
  which slow checks each later edit will then run. Put logic where few
  others depend on it.
- See what an edit costs: `sluice exec <base> -- moon run
  <project>:<task> --summary`. A check of more than 30 seconds that ran
  though your edit can't change its answer goes into your report, with
  its input that is too wide.
- Run a build in the background and go on working.

When to run tests:

- Not after each edit. Finish a piece that can work, then test it once.
- Before you end, run the quick checks of each project you changed, and
  of no other: its format, its lint and its type check, and the tests of
  what you changed, each as
  `sluice exec <branch> -- moon run <project>:<task>`. A formatter runs
  by itself. The merge queue runs every check that the merge requires, so
  never run `sluice exec <branch>` with no command after it, unless your
  task is to verify a change. On a branch that lands on a bolt, write the
  test and run none: the bolt's whole tests run on another computer before
  it goes to main.
- After a failure, run the failed test alone until it passes.
- Then submit.
- Start tests through Moon, not `cargo test`: a run past Moon reuses
  nothing and saves nothing. One test while you debug is the exception.

## Checks

Every tool runs through the shell, one command at a time:
`devenv shell -- <command>`, and a build, check or test as
`devenv shell -- sluice exec <base> -- <command>`.

Every build, check or test you run, a quick, narrow one such as
`cargo check` or one crate's `cargo test` among them, runs as
`sluice exec <base> -- <command>`, so sluice counts it in the host's one
count of cores and memory, and it waits there for room
(`every-build-and-test-of-an-agent-counts-in-its-hosts-room`). When
`sluice exec` misbehaves, find the cause and fix it or report it; don't
route around it.

moon runs the checks, tagged by layer:

| tag | what | how long |
|---|---|---|
| `check-static` | each project's format, lint and typecheck: treefmt, shellcheck, deadnix, yamllint, taplo, Biome, cargo-deny's read of each crate's licence, each crate's `cargo fmt` and `cargo clippy`, which is its type check (`one-task-per-check@b09b9c7af93a`), and the TypeScript's Biome, `tsc` and the licence of each package its bundle holds. It runs no test and builds no binary | the gate, seconds |
| `check-fast` | format (treefmt), the lint of the shell (shellcheck), the Nix (deadnix), the YAML (yamllint), the TOML (taplo) and the JSON (Biome), the licence of each crate (cargo-deny) and of each package the emitter bundles, with that check's cases, the message of each commit since the last `v*` tag (git-cliff, by `cliff.toml`), timber's policy for weir (`root:release`), with its cases, each crate's tests, the builds for wasm32-unknown-unknown of weir-drive-id (`drive-id:build-wasm`), of weir-duration (`duration:build-wasm`) and of weir-tree, whose tree timber's page and Boom's judge run there (`tree:build-wasm`), and the cases of the script that builds weir's archives (`weir:dist-cases`) | the gate |
| `check-openspec` | the root's `openspec`: plugin-openspec's program `check-openspec`, pinned in `devenv.yaml`, over the specs and each open change as it would archive (`open-changes-archive-cleanly`) | the gate |

Every branch's gate requires `check-static` and `check-openspec`, and
main's requires `check-fast` too, over the projects a candidate affects
(`.config/sluice.toml`; the person, 2026-12-18: "Agents shouldn't be running by hand. They need to be part
of the merge sluice gate and then they could run by hand using `sluice
exec`"). No slow tier is in any gate (the user, 2026-12-03). Run one
check with `sluice exec <base> -- moon run <task>`, in weir's devenv shell:
`root:format`, `lint-shell`, `lint-nix`,
`lint-yaml`, `lint-toml`, `lint-json`, `lint-licenses`,
`commits`, `openspec`, `release` and `release-cases` run one each. Each crate
brings its cargo tests and lint as a moon project of its own, and
`weir:dist-cases` holds `crates/weir/dist.sh` to its cases in
`crates/weir/dist-cases/`. No task
reads a Markdown
file of the tree's own but OpenSpec's validation of the specs and of
each open change as it would archive (`no-task-reads-markdown`).

## Licenses

weir is MIT OR Apache-2.0, in `LICENSE-MIT` and `LICENSE-APACHE`
(`each-tool-is-licensed-mit-or-apache-2-0`,
`each-tools-copyright-line-names-madswan-llc`), and a contribution
comes in with a DCO sign-off (`CONTRIBUTING.md`,
`a-contribution-comes-in-with-a-dco-sign-off`). `deny.toml` holds the
licenses that leave weir free: `root:lint-licenses` holds each crate
to it with cargo-deny, and `schema-effect:lint-licenses` each package
that the emitter's bundle holds
(`a-tools-dependencies-leave-its-license-free`). A dependency whose
license is off the list fails the gate until the change that takes it
in adds the license, or the crate by name, with its reason, or drops it.

## Releases

**Releases.** `.config/timber.toml` declares what timber releases of
weir: one component, `weir`, of the three archives of the `weir`
command line, `weir-x86_64-linux.tar.gz`, `weir-aarch64-linux.tar.gz` and
`weir-aarch64-darwin.tar.gz`, each built by its dist task,
`weir:dist-x86_64-linux`, `weir:dist-aarch64-linux` or
`weir:dist-aarch64-darwin`, which runs `crates/weir/dist.sh` with the zig
and the cargo-zigbuild that `.prototools` lists
(`the-linux-archives-build-with-zig-from-the-trees-pins@ec57965d6bd8`),
over `Cargo.lock`, `Cargo.toml`, `crates/**`, `pack/**`,
`rust-toolchain.toml` and `.prototools`, what a build of weir reads of
the tree, with the prefix `v` and the family's bump. A publish takes each
archive from the cache entry of its task's passing verdict, which the
pool's workflow, the signer `forge`, signs
(`a-publish-with-verdicts-asks-the-build-seam-for-nothing@6c7560548546`).
Each version becomes a release on weir's GitHub page that holds the three
archives: the installation `weir.github` follows the channel `beta`, with
the job's own token, which `timber.yml` passes as `weir-releases`.
timber's one workflow, `.github/workflows/timber.yml`,
publishes each landing of `main` and follows it by one job's one step,
`boomdrivedev/timber-action@v1`, to the drive that the organization's
variable `TIMBER_DRIVE` names
(`every-merge-and-each-deploy-runs-one-timber-workflow@9bd399a55c1e`).
`timber init actions` writes it from the policy, and
`timber init actions --force` writes it again; its `registry` line is
the one written by hand, since timber-action's current major requires
it. timber signs as `main`, which the policy lists as that workflow on
`main`, of provenance and promotion, and a version counts only on
`main`'s provenance and `forge`'s verdict of each archive
(`timber-signs-in-a-ci-job-by-its-workflow-identity@35cbbb36cbfa`).

## The workflows

`.github/workflows/` holds three files: sluice's pool, `sluice.yml` and
`sluice-pr.yml`, and timber's one workflow, `timber.yml`
(`sluice-runs-in-a-workflow-by-its-own-action@e0bc9dd12448`). Each job
runs a family tool only as one step of its own action
(`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action@f003ba29d660`).
`sluice init actions --force` writes the pool's two from
`.config/sluice.toml`, keeping timber's push step and the checks job's
`packages: write`; each step of sluice's action names the commit that
`[pools.forge]`'s `action` gives, so a new version of the action moves
that key and the command writes the steps. `sluice.yml`'s one sign job
signs a dispatched run and a pull request's head alike, holds no secret
and records nothing: the host that leads the branch reads the signed
result from the workflow run and records it
(`the-leading-host-records-a-pools-signed-result@3b73ff3c3f21`). Every
branch's runs are deneb's system, `macos-arm64`, so deneb, whose signer
claims `macos-arm64` alone, runs `#check-static`, `#check-openspec` and
main's `#check-fast`. Main's gate, and no bolt's,
requires the three dist tasks too, sends each by its `systems_for` to the pool on its own system,
`linux-x64`, `linux-arm64` or `pool-macos-arm64`, GitHub's Mac and never
deneb's `macos-arm64`, and trusts the pool's signer `forge` beside
`sessions`:
the pool builds the archives, and its checks job pushes each build's
cache entry to timber's store by `boomdrivedev/timber-action/push`. The
three dist tasks are off in every gate since 28 December 2026, until a
sluice that gives moon's plugins' new address runs in GitHub's jobs. The
pool names its setup, `proto`, which sluice's action installs.
`root:release` holds the two policies and the workflows to the spec
`versioning`, and fails on any other file in the folder, and
`root:release-cases` holds the check to its cases in `release-cases/`.
A change that makes a build of weir read a file outside the component's
paths adds the path to the policy, to the spec `versioning` and to
`check-release.sh` in the same change.

## Claude Code

**Claude Code.** The MCP servers are `devenv.nix`'s
(`claude.code.mcpServers`), devenv's hosted `mcp.devenv.sh` among them,
each approved by name, so a session in a trusted folder starts them
unasked. devenv writes `.mcp.json` and `.claude/settings.json` on
entering the shell, and as a place's readiness sources it, and the tree
tracks both (`weirs-devenv-declares-its-mcp-servers`): a Claude
Code setting of the repository's goes into devenv's options, never into
those files. OpenSpec's skills and commands under `.claude/` are tracked
as the OpenSpec `devenv.nix` pins writes them; when the pin moves,
`devenv shell -- sh write-openspec-claude.sh` writes them again.

## Commits

Stage by pathspec and commit the paths you wrote: `git add <paths>`, then
`git commit -m "<subject>" -- <paths>`. Never `-a`, never `add .`.
Conventional Commits subjects, scope the part of the tree touched;
`root:commits` refuses any other, in the gate.
