{
  pkgs,
  lib,
  config,
  inputs,
  ...
}:

let
  # nixpkgs trails proto by minor versions or more. Linux takes the static musl
  # build, so no loader needs patching.
  proto =
    let
      version = "0.63.1";
      system = pkgs.stdenv.hostPlatform.system;
      target =
        {
          aarch64-darwin = "aarch64-apple-darwin";
          x86_64-darwin = "x86_64-apple-darwin";
          aarch64-linux = "aarch64-unknown-linux-musl";
          x86_64-linux = "x86_64-unknown-linux-musl";
        }
        .${system} or (throw "proto ${version}: no release build for ${system}");
      hashes = {
        aarch64-apple-darwin = "8bfde4c862381eeb6e82d0858bb6215732cbd1e384e4eae45da8fa08095e0ffd";
        x86_64-apple-darwin = "aaaff78c7125de1b765f00177f35da75ee16fb1363e07632ace27213ff5d893b";
        aarch64-unknown-linux-musl = "111f5b6a38d3979ebafbc095c8d91ef69c99d1f018addb3582179d4ab91b3441";
        x86_64-unknown-linux-musl = "8596b98ccd833d1203e71931ba25e866d3239f9d3859c922a035a7b830f29d17";
      };
    in
    pkgs.stdenvNoCC.mkDerivation {
      pname = "proto";
      inherit version;
      src = pkgs.fetchurl {
        url = "https://github.com/moonrepo/proto/releases/download/v${version}/proto_cli-${target}.tar.xz";
        sha256 = hashes.${target};
      };
      sourceRoot = "proto_cli-${target}";
      installPhase = ''
        runHook preInstall
        install -Dm755 -t $out/bin proto proto-shim
        runHook postInstall
      '';
    };

  # Node and pnpm from their own release builds, since nixpkgs trails both. To
  # bump: the pin in .prototools, then each hash here.
  pins = builtins.fromTOML (builtins.readFile ./.prototools);
  releaseBuild =
    {
      pname,
      version,
      builds,
      url,
      installPhase,
    }:
    let
      system = pkgs.stdenv.hostPlatform.system;
      build = builds.${system} or (throw "${pname} ${version}: no release build for ${system}");
    in
    pkgs.stdenv.mkDerivation {
      inherit pname version installPhase;
      src = pkgs.fetchurl {
        url = url build.target;
        inherit (build) hash;
      };
      nativeBuildInputs = lib.optionals pkgs.stdenv.hostPlatform.isLinux [ pkgs.autoPatchelfHook ];
      buildInputs = lib.optionals pkgs.stdenv.hostPlatform.isLinux [ pkgs.stdenv.cc.cc.lib ];
      dontConfigure = true;
      dontBuild = true;
      dontStrip = true;
    };
  node = releaseBuild rec {
    pname = "node";
    version = pins.node;
    builds = {
      aarch64-darwin = {
        target = "darwin-arm64";
        hash = "sha256-b1sxh9nfn8AH6IEWeQW8fWmtJkUN3Dd8g9YyVqJJW24=";
      };
      x86_64-darwin = {
        target = "darwin-x64";
        hash = "sha256-i9Y2vJgakuGrkwwCNA7s4gdusar5TRTkIc3u3cEpIpg=";
      };
      aarch64-linux = {
        target = "linux-arm64";
        hash = "sha256-QG/j+94cBUrf+LKXwW/bWvZlnbMnwayKzUa1bvGvmpI=";
      };
      x86_64-linux = {
        target = "linux-x64";
        hash = "sha256-0oqWr2w4WW9tnZfA7lMcE9I411d0I4fRko3oItlZ6Zc=";
      };
    };
    url = target: "https://nodejs.org/download/release/v${version}/node-v${version}-${target}.tar.xz";
    installPhase = ''
      runHook preInstall
      mkdir -p $out
      cp -R bin include lib share $out/
      runHook postInstall
    '';
  };
  pnpm = releaseBuild rec {
    pname = "pnpm";
    version = pins.pnpm;
    builds = {
      aarch64-darwin = {
        target = "darwin-arm64";
        hash = "sha512-pVbmIIbhixiLvADLu1WA3TaW8FZy/D72R1De27WbbFx8/2mxvnsTyFVm4fO9kjpjMY7RzJd48CiQ96p8fO3ebQ==";
      };
      x86_64-darwin = {
        target = "darwin-x64";
        hash = "sha512-xZvQBFqcZjO7vFKTK3XsJpqY6lnBL9EWSLCzVUPq3kZ94+D96gwJCa76xxGNK8Cj32f4eeM91Qg+yNRR4sRpDw==";
      };
      aarch64-linux = {
        target = "linux-arm64";
        hash = "sha512-JaRd5gNxwdNGBBkrZFt8bknrK4YmHVJBW0JMhUQ0fJ0dEYp6C2GT9ExaCqOO8EwYEyqM+jpKgJIK+8WFaJy3ew==";
      };
      x86_64-linux = {
        target = "linux-x64";
        hash = "sha512-RK//8ZLcXGW8A2k8bQOXZDBN1Qu92zN4dYnG1bzj1zoQ1fkZ6jNzZ1AvXtsfGVma795CJtvoaF5bLXf4l/FIUw==";
      };
    };
    url = target: "https://registry.npmjs.org/@pnpm/exe.${target}/-/exe.${target}-${version}.tgz";
    installPhase = ''
      runHook preInstall
      install -Dm755 -t $out/bin pnpm
      runHook postInstall
    '';
  };

  # proto's home is in the git common dir, so every worktree shares it.
  protoHome = ''
    PROTO_HOME="$(${lib.getExe pkgs.git} rev-parse --path-format=absolute --git-common-dir)/proto"
    export PROTO_HOME
  '';
  activateTools = ''
    eval "$(${proto}/bin/proto activate bash --export --no-bin --config-mode upwards 2>/dev/null)"
  '';
  activate = ''
    ${protoHome}
    ${activateTools}
  '';

  # To bump: the version, each hash from the mismatch the build reports, then
  # .claude/'s skills and commands, by `sh write-openspec-claude.sh`.
  openspecVersion = "1.14.3";
  openspec = pkgs.openspec.overrideAttrs (
    finalAttrs: _: {
      version = openspecVersion;
      src = pkgs.fetchFromGitHub {
        owner = "Fission-AI";
        repo = "OpenSpec";
        tag = "v${finalAttrs.version}";
        hash = "sha256-tdTX0nkDe/aNZgLckh6/B6BtoSb40w0Y5qzg+d1LjHU=";
      };
      pnpmDeps = pkgs.fetchPnpmDeps {
        inherit (finalAttrs) pname version src;
        pnpm = pkgs.pnpm_10;
        fetcherVersion = 3;
        hash = "sha256-fKm4sBdTDeQfIiE0k301jtRbiuJrBE7YIEBu8RZxuXI=";
      };
    }
  );

  # nixpkgs' builds, as devenv.lock gives them, are asserted to be the versions
  # named here, so a lock that moves one fails to evaluate.
  cargoDenyVersion = "0.20.2";
  cargoDeny =
    assert lib.assertMsg (pkgs.cargo-deny.version == cargoDenyVersion)
      "devenv.lock's nixpkgs gives cargo-deny ${pkgs.cargo-deny.version}, devenv.nix pins ${cargoDenyVersion}";
    pkgs.cargo-deny;

  gitCliffVersion = "2.14.1";
  gitCliff =
    assert lib.assertMsg (pkgs.git-cliff.version == gitCliffVersion)
      "devenv.lock's nixpkgs gives git-cliff ${pkgs.git-cliff.version}, devenv.nix pins ${gitCliffVersion}";
    pkgs.git-cliff;

  writeFiles = ''
    cd ${lib.escapeShellArg config.devenv.root} || exit
    ${config.tasks."devenv:files".exec}
  '';

  # treefmt's rustfmt: the pinned toolchain's. proto's home is PROTO_HOME where
  # it is set: root:format sets it, since it runs treefmt in a copy of the tree
  # that is no git repository.
  rustfmt = pkgs.writeShellApplication {
    name = "rustfmt";
    text = ''
      if [ -z "''${PROTO_HOME:-}" ]; then
        ${protoHome}
      fi
      ${activateTools}
      exec rustfmt "$@"
    '';
  };
in
{
  # check-structure, likec4 and the viewer that `devenv up structure` starts.
  imports = [ "${inputs.boomdrive}/nix/devenv/structure.nix" ];

  packages = [
    pkgs.git
    pkgs.jq
    proto
    node
    pnpm
    openspec
    inputs.plugin-openspec.packages.${pkgs.stdenv.hostPlatform.system}.check-openspec
    # The crates' tests hold every record they write to `recfix`.
    pkgs.recutils
    pkgs.shellcheck
    pkgs.deadnix
    pkgs.yamllint
    config.treefmt.config.programs.taplo.package
    pkgs.biome
    cargoDeny
    gitCliff
  ];

  enterShell = ''
    # A place's readiness sources this script and runs no devenv task, so
    # devenv's files are written here too, silently, since the caller reads the
    # environment from the output.
    if ! (${writeFiles}) >/dev/null; then
      echo "devenv.nix: Claude Code's files were not written in ${config.devenv.root}" >&2
    fi
    # moon's task archives are shared by every worktree; the rest of .moon/cache
    # records the checkout's absolute paths and stays its own.
    if _moon_root="$(git rev-parse --show-toplevel 2>/dev/null)" &&
      _moon_common="$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null)"; then
      _moon_cache="$_moon_root/.moon/cache"
      [ -L "$_moon_cache" ] && rm -f "$_moon_cache"
      mkdir -p "$_moon_common/moon-outputs" "$_moon_cache"
      if [ ! -L "$_moon_cache/outputs" ]; then
        rm -rf "$_moon_cache/outputs"
        ln -s "$_moon_common/moon-outputs" "$_moon_cache/outputs"
      fi
      # moon puts $MOON_HOME/bin on every task's PATH: this repository's, so no
      # moon of the user's runs in a task.
      MOON_HOME="$_moon_common/moon-home"
      export MOON_HOME
    fi
    unset _moon_root _moon_common _moon_cache
    # A sluice run keeps to its share of the host's cores.
    if [ -n "''${SLUICE_JOBS:-}" ]; then
      CARGO_BUILD_JOBS="$SLUICE_JOBS"
      RUST_TEST_THREADS="$SLUICE_JOBS"
      export CARGO_BUILD_JOBS RUST_TEST_THREADS
    fi
    # Only activates: sluice sources this where nothing may be installed.
    ${activate}
  '';

  env.WEIR_PUBLISHED_SCHEMAS = "${inputs.schemas}";
  # moon's maker is titon now, and moon's and proto's plugins come from there: each goes once the pinned tool asks titon by itself.
  env.MOON_BUILTIN_REGISTRY_NAMESPACE = "titon";
  env.PROTO_BUILTIN_REGISTRY_NAMESPACE = "titon";

  # rustup installs Rust first, with rust-toolchain.toml's components and
  # targets, which proto's own install leaves out. A task, not enterShell, so a
  # check run that sources enterShell installs nothing.
  tasks."weir:proto:install" = {
    exec = ''
      cd "$(${lib.getExe pkgs.git} rev-parse --show-toplevel)"
      ${pkgs.rustup}/bin/rustup toolchain install
      ${protoHome}
      ${proto}/bin/proto install --config-mode upwards
    '';
    before = [
      "devenv:enterShell"
      "devenv:treefmt:run"
    ];
  };

  # Naming a server replaces devenv's default list, so devenv's own is named.
  claude.code = {
    enable = true;
    mcpServers."mcp.devenv.sh" = {
      type = "http";
      url = "https://mcp.devenv.sh";
    };
  };
  # Copies, never links: Claude Code watches a settings file by its real path,
  # and a link has it watch the whole store.
  files.${config.claude.code.settingsPath} = {
    json.enabledMcpjsonServers = lib.attrNames config.claude.code.mcpServers;
    copyMode = "copy";
  };
  files.".mcp.json".copyMode = "copy";

  treefmt.enable = true;
  treefmt.config = {
    imports = [ ./treefmt.nix ];
    projectRootFile = "devenv.nix";
    programs.rustfmt.package = rustfmt;
  };
}
