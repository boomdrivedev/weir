{ pkgs, lib, ... }:
{
  # A tracked file no formatter claims and no exclude names fails the check:
  # a new file type is decided in the change that adds it.
  settings.on-unmatched = "fatal";

  # What no formatter owns, each with its reason.
  settings.excludes = [
    # Markdown: no formatter the gate runs reads it (no-task-reads-markdown).
    # OpenSpec's Claude Code skills and commands under .claude are kept as
    # the pinned openspec writes them (`write-openspec-claude.sh`;
    # weirs-devenv-declares-its-mcp-servers).
    "*.md"
    # Written by cargo, devenv and pnpm in their own layouts.
    "*.lock"
    "pnpm-lock.yaml"
    # The two license texts, each kept as issued
    # (each-tool-is-licensed-mit-or-apache-2-0).
    "LICENSE-MIT"
    "LICENSE-APACHE"
    # A list in gitignore syntax, which no formatter reads.
    ".gitignore"
    # The pack's cases compare these byte for byte, so no formatter may
    # rewrite them: their lines and import lines, the records a case starts
    # from and the records it expects, the raw material a case hands a
    # host, and the input a case hands a built-in adapter. A case's
    # case.toml stays taplo's, and its adapter script shfmt's. biome.json's
    # files leave the same folders out for the same reason: Biome reads no
    # comment there, so its reasons are these.
    "pack/**/*.jsonl"
    "pack/**/*.rec"
    "pack/**/start/**"
    "pack/**/tip/**"
    "pack/**/raw/**"
    "pack/**/input/**"
    # The test schema's documents, which weir-schema writes from the test
    # schema in its own layout and its tests compare byte for byte, and
    # the emitter's tests read. biome.json's files leave it out for the
    # same reason.
    "packages/schema-effect/test/notes/documents.json"
    # The test schema of calls' documents, which weir-schema writes from
    # the test schema of calls in its own layout and its tests compare byte
    # for byte, and the emitter's tests read. biome.json's files leave it
    # out for the same reason.
    "packages/schema-effect/test/greetings/documents.json"
    # The test schema's TypeScript, which the emitter writes from those
    # documents and its tests compare byte for byte. biome.json's files
    # leave it out for the same reason.
    "packages/schema-effect/test/notes/v*.ts"
    # The test schema of calls' TypeScript, which the emitter writes from
    # its documents and its tests compare byte for byte. biome.json's files
    # leave it out for the same reason.
    "packages/schema-effect/test/greetings/v*.ts"
    # The emitter's bundle, which esbuild writes minified from the emitter
    # and schema-effect:bundle compares byte for byte with a fresh one.
    # biome.json's files leave it out for the same reason.
    "crates/weir-schema/emitter/emit.mjs"
    # The test schema's Rust, which weir-schema writes from the test schema
    # as prettyplease lays it out, and its tests compare byte for byte.
    "crates/weir-schema/tests/fixtures/notes/rust/**"
    # The test schema of calls' Rust, which weir-schema writes from the
    # test schema of calls as prettyplease lays it out, and its tests
    # compare byte for byte.
    "crates/weir-schema/tests/fixtures/greetings/rust/**"
    # weir-attach's Rust of its calls' bodies, which weir schema gen lays
    # out with prettyplease from the crate's schema of calls, and a test
    # compares byte for byte.
    "crates/weir-attach/src/bodies/**"
    # weir-attach's Rust of the sync calls' bodies, which weir schema gen
    # lays out with prettyplease from calls/sync of the pinned published
    # copy, and a test compares byte for byte.
    "crates/weir-attach/src/sync_bodies/**"
    # weir-resident's Rust of the cloud's test store, which weir schema gen
    # lays out with prettyplease from the store's schema, and a test
    # compares byte for byte.
    "crates/weir-resident/tests/fixtures/test-store/rust/**"
    # weir-ledger's Rust of the ledger's events, which weir schema gen lays
    # out with prettyplease from stores/ledger of the pinned published
    # copy, and a test compares byte for byte.
    "crates/weir-ledger/src/events/**"
    # The answers of root:release-cases, which it compares byte for byte
    # with what check-release.sh prints over each case, so no formatter may
    # rewrite them (`wrong-input-is-one-table-of-cases-for-each-input`).
    "release-cases/*/said.txt"
    # The answers of weir:dist-cases, which it compares byte for byte with
    # what crates/weir/dist.sh answers over each case, so no formatter may
    # rewrite them (wrong-input-is-one-table-of-cases-for-each-input). A
    # case's case.toml stays taplo's.
    "crates/weir/dist-cases/*/said.txt"
    # The input of the case a-policy-that-is-not-toml, which is not TOML on
    # purpose, so taplo cannot format it. .taplo.toml leaves it out of
    # root:lint-toml for the same reason.
    "release-cases/a-policy-that-is-not-toml/timber.toml"
    # The pool's two workflows, kept as `sluice init actions` writes them:
    # yamlfmt moves the two comments that open and close the room for the
    # repository's own steps to another indentation, and sluice then reads
    # the workflow as one it does not write. yamllint still reads them.
    ".github/workflows/sluice.yml"
    ".github/workflows/sluice-pr.yml"
    # Build outputs and caches.
    "target/**"
    ".devenv/**"
    ".moon/cache/**"
    "**/node_modules/**"
  ];

  # The crates' Rust, with the pinned toolchain's rustfmt (devenv.nix).
  programs.rustfmt.enable = true;
  programs.rustfmt.edition = "2021";

  # The shell scripts, laid out by shfmt, and the Nix files by nixfmt.
  # Their linters, shellcheck and deadnix, are moon tasks of their own,
  # root:lint-shell and root:lint-nix
  # (each-language-with-a-linter-has-a-lint-task-of-its-own).
  programs.shfmt.enable = true;
  programs.shfmt.indent_size = 2;
  programs.nixfmt.enable = true;

  # The TOML, laid out by taplo, and the YAML by yamlfmt. Their linters,
  # taplo lint and yamllint, are root:lint-toml and root:lint-yaml.
  # .prototools is TOML and .versionrc convco's YAML, under names with no
  # extension.
  programs.taplo.enable = true;
  settings.formatter.taplo.includes = [ ".prototools" ];
  programs.yamlfmt.enable = true;
  settings.formatter.yamlfmt.includes = [ ".versionrc" ];
  programs.yamlfmt.settings.formatter = {
    type = "basic";
    retain_line_breaks_single = true;
  };

  # The TypeScript and the JSON, laid out by Biome, devenv.nix's, with the
  # root's biome.json, the cloud's formatter settings: the one
  # configuration the TypeScript part's format and lint tasks read too, so
  # the hook, root:format and each part hold a file to one Biome. It runs
  # Biome's formatter alone; Biome's lint is root:lint-json for the JSON and
  # schema-effect:lint for the TypeScript
  # (each-language-with-a-linter-has-a-lint-task-of-its-own).
  settings.formatter.biome = {
    command = lib.getExe pkgs.biome;
    options = [
      "format"
      "--write"
      "--no-errors-on-unmatched"
    ];
    includes = [
      "*.ts"
      "*.json"
    ];
  };
}
