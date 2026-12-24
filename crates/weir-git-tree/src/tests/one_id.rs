//! `source-tree.sh` gives a flake's source, a folder with no git folder, the
//! id that the crate gives the checkout.

use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use super::{environment, git, Scratch};

/// Runs `source-tree.sh` with `args`, its home and git's configuration ones
/// that would change the id, were they read.
fn source_tree(scratch: &Scratch, args: &[&Path]) -> Output {
    let home = scratch.0.path().join("home");
    fs::create_dir_all(&home).unwrap();
    let config = home.join(".gitconfig");
    fs::write(&config, "[core]\n\tfileMode = false\n\tsymlinks = false\n").unwrap();
    Command::new("sh")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("source-tree.sh"))
        .args(args)
        .env_clear()
        .envs(environment())
        .env("HOME", &home)
        .env("GIT_CONFIG_GLOBAL", &config)
        .env("GIT_DIR", scratch.root().join(".git"))
        .env("GIT_INDEX_FILE", scratch.root().join(".git/index"))
        .output()
        .unwrap()
}

/// The folder of a store of the test's own. Nix takes the right to write
/// from each folder that it keeps there, so this gives it back, and the
/// temporary folder can be removed.
struct Store(PathBuf);

impl Drop for Store {
    fn drop(&mut self) {
        let _ = Command::new("chmod")
            .args(["-R", "u+w"])
            .arg(&self.0)
            .status();
    }
}

/// The folder that Nix makes of the checkout as a flake's source in `store`,
/// which takes no daemon and no network.
fn flakes_source(store: &Store) -> PathBuf {
    let place = store.0.parent().unwrap();
    let output = Command::new("nix")
        .args(["--extra-experimental-features", "nix-command flakes"])
        .args(["flake", "prefetch", "--json", "--store"])
        .arg(format!("local?root={}", store.0.display()))
        .arg(format!("git+file://{}", place.join("checkout").display()))
        .env_clear()
        .envs(environment())
        .env("HOME", place.join("nix-home"))
        .env("XDG_CACHE_HOME", place.join("nix-cache"))
        .output()
        .unwrap_or_else(|error| panic!("nix did not run: {error}"));
    assert!(
        output.status.success(),
        "nix: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let said: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let path = said["storePath"].as_str().expect("the source's store path");
    store.0.join(path.trim_start_matches('/'))
}

#[test]
fn one_id_for_one_set_of_files() {
    let scratch = Scratch::checkout();
    let root = scratch.root();
    scratch.write("run.sh", "#!/bin/sh\n");
    fs::set_permissions(root.join("run.sh"), PermissionsExt::from_mode(0o755)).unwrap();
    symlink("README.md", root.join("link")).unwrap();
    scratch.write(".gitignore", "kept\n");
    scratch.write("kept", "Kept.\n");
    git(
        &root,
        &["add", "--force", "run.sh", "link", ".gitignore", "kept"],
    );
    scratch.commit("an executable file, a link and an ignored file");

    // Nix takes no store behind a link, as a temporary folder can lie.
    let place = fs::canonicalize(scratch.0.path()).unwrap();
    let store = Store(place.join("store"));

    let id = || {
        let source = flakes_source(&store);
        assert!(!source.join(".git").exists());
        let output = source_tree(&scratch, &[&source]);
        let said = String::from_utf8(output.stdout).unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(said, format!("{}\n", scratch.tree_id()));
        said.trim().to_string()
    };

    let clean = id();
    assert_eq!(clean, scratch.heads_tree());
    scratch.write("README.md", "Another tool.\n");
    let changed = id();
    assert_ne!(changed, clean);
    scratch.write("new.md", "New.\n");
    assert_eq!(id(), changed);
}

#[test]
fn one_id_needs_a_folder() {
    let scratch = Scratch::checkout();
    let missing = scratch.0.path().join("missing");
    let file = scratch.root().join("README.md");
    for args in [&[missing.as_path()][..], &[&file], &[]] {
        let output = source_tree(&scratch, args);
        assert!(!output.status.success(), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        assert!(!output.stderr.is_empty(), "{args:?}");
    }
}
