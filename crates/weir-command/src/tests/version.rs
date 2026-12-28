//! The line of `weir --version` and `weir -V`: the version that an installer
//! wrote beside the executable, and the tree and the build that the library
//! is handed (a-tool-reads-its-version-from-the-package-that-installed-it,
//! a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).

use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

use super::common::{weir, BUILD};
use crate::version::{installed, line};

const WITH_NO_VERSION: &str =
    "weir tree 4b825dc642cb6eb9a060e54bf8d69288fbee4904, built by rustc 0.0.0 for a-test";

/// The line of a weir at `executable`.
fn line_of(executable: &Path) -> String {
    line(BUILD, installed(executable).as_ref())
}

#[test]
fn version_the_library_given_an_id() {
    assert_eq!(line(BUILD, None), WITH_NO_VERSION);
}

#[test]
fn version_either_flag() {
    for flag in ["--version", "-V"] {
        let output = weir(&[flag]);
        assert_eq!(output.status.code(), Some(0));
        assert_eq!(
            String::from_utf8(output.stdout).unwrap(),
            format!("{WITH_NO_VERSION}\n")
        );
        assert!(output.stderr.is_empty());
    }
}

#[test]
fn version_of_an_installed_weir() {
    let scratch = tempfile::tempdir().unwrap();
    let (package, bin) = (scratch.path().join("package"), scratch.path().join("bin"));
    fs::create_dir_all(&package).unwrap();
    fs::create_dir_all(&bin).unwrap();
    fs::write(package.join("weir"), "").unwrap();
    // A link to a link, and a version beside the link that is not weir's.
    symlink(package.join("weir"), scratch.path().join("weir")).unwrap();
    symlink("../weir", bin.join("weir")).unwrap();
    fs::write(bin.join("weir.version"), "9.9.9\n").unwrap();
    assert_eq!(line_of(&bin.join("weir")), WITH_NO_VERSION);

    for text in [
        "0.31.0-bolt.reads-its-store.2\n",
        "0.31.0-bolt.reads-its-store.2",
    ] {
        fs::write(package.join("weir.version"), text).unwrap();
        assert_eq!(
            line_of(&bin.join("weir")),
            "weir 0.31.0-bolt.reads-its-store.2, \
             tree 4b825dc642cb6eb9a060e54bf8d69288fbee4904, built by rustc 0.0.0 for a-test"
        );
    }
}

#[test]
fn version_of_a_file_that_gives_none() {
    let scratch = tempfile::tempdir().unwrap();
    let executable = scratch.path().join("weir");
    fs::write(&executable, "").unwrap();
    for text in [
        "",
        "\n",
        "v0.31.0\n",
        "0.31.0+build.7\n",
        "0.31.0\n0.32.0\n",
        "0.31.0\n\n",
        " 0.31.0\n",
        "0.31\n",
    ] {
        fs::write(scratch.path().join("weir.version"), text).unwrap();
        assert_eq!(line_of(&executable), WITH_NO_VERSION, "{text:?}");
    }
}
