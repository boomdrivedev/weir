# Proposal

## Why

The family's jobs need the `weir` command line on GitHub's Linux runners, and timber publishes nothing of weir but a tag: its one component packs no output (`.config/timber.toml`). Each family tool is a command line that timber publishes as an archive for each system it runs on (`every-family-tool-has-a-command-line-for-each-system-and-a-site@008d87057759`), and the family's jobs run on Linux.

## What Changes

- `crates/weir/dist.sh` builds `weir` for one Linux system and packs `crates/weir/dist/weir-<system>.tar.gz`: a static musl binary that `cargo zigbuild` builds with the zig and the cargo-zigbuild that `.prototools` lists, on a host of that system alone. The binary names its revision and passes a static check (`the-linux-archives-build-with-zig-from-the-trees-pins@ec57965d6bd8`).
- `weir:dist-cases` holds `dist.sh` to a table of cases, each run with stand-ins for the tools it calls, each answer compared with its `said.txt`.
- `.prototools` lists zig 0.17.1 and cargo-zigbuild 0.24.1, the releases that sluice and timber list. A new `rust-toolchain.toml` lists the two musl targets. `root:toolchain` holds each to its pin.
- weir's moon project gains `weir:dist-x86_64-linux` and `weir:dist-aarch64-linux`. Each runs `dist.sh` for its system and declares its archive as its one output.
- `.config/sluice.toml`: main and `bolt/*` both require the two dist tasks beside `#check-static` and `#check-fast`. Each task goes to the pool `forge` on its own system, and both branches trust `forge` beside `sessions` (`a-bolts-merge-builds-the-same-files-as-a-merge-into-main@5ae057099787`). The pool runs on `linux-x64` and `linux-arm64` and names no setup, since the sluice that leads weir's branches on deneb, 0.133.0, refuses the key. The `sessions` signer claims deneb's `macos-arm64` alone.
- `.github/workflows/sluice.yml`'s run job pushes each passing build's cache entry to timber's store by `boomdrivedev/timber-action/push@v1`, as sluice's and timber's do. `sluice-pr.yml` and the sign-head job run on each of the pool's two systems.
- `.config/timber.toml`: weir's component declares the two Linux archives as its outputs, each built by its dist task. Its paths add `.prototools` and `rust-toolchain.toml`. The pool's workflow `forge` signs the verdict of each task, and acceptance requires each verdict beside main's provenance, so a publish takes each archive from its verdict's cache entry (`a-publish-with-verdicts-asks-the-build-seam-for-nothing@6c7560548546`). The policy names no installation: weir has no GitHub release, is in no Boomdrive set and has no docs page.
- weir publishes no macOS archive. As for sluice and timber, `weir-aarch64-darwin.tar.gz` stays out of the policy and the gates until timber publishes a macOS build that timber-action takes.
- `check-release.sh` holds the gate's policy and the pool's push step as well as timber's policy and the workflows, with a case in `release-cases/` for each new kind of answer.

## Capabilities

### New Capabilities

- `command-archives`: the archive of the `weir` command line for each Linux system. It covers how the archive is built, the tools it is built with, the checks that each archive passes, the cases that hold the script and the moon task that makes each archive.

### Modified Capabilities

- `versioning`: weir's component packs the two Linux archives, built by its dist tasks and accepted on the pool's verdicts. Its paths add the toolchain's pins. Every branch's gate builds each archive on its own system on the pool, and the pool's run job pushes each build's cache entry. The check holds these with its cases.

## Impact

- Files: `crates/weir/dist.sh`, `crates/weir/check-dist-cases.sh`, `crates/weir/dist-cases/`, `crates/weir/moon.yml`, `.prototools`, `rust-toolchain.toml`, `check-toolchain.sh`, `.gitignore`, `.moon/tasks/all.yml`, `treefmt.nix`, `.config/sluice.toml`, `.config/timber.toml`, `.github/workflows/sluice.yml`, `.github/workflows/sluice-pr.yml`, `check-release.sh`, `check-release-cases.sh`, `release-cases/`, the root's `moon.yml`, `CLAUDE.md` and `README.md`.
- Gates: each merge into main or into a bolt that affects weir's crates waits for both archive builds on GitHub's Linux runners. deneb runs `#check-static` and `#check-fast` as before.
- Hosts: entering the shell installs zig and cargo-zigbuild through proto, once per host.
- Versions: each landing on main that changes a component path is a version of weir that carries `weir-x86_64-linux.tar.gz` and `weir-aarch64-linux.tar.gz` in the drive's registry.
