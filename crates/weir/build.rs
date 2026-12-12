//! What the binary names in place of any version: the revision it was
//! built from and the build that made it
//! (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
//! A build given WEIR_REVISION names it, since a build with no `.git` has
//! no HEAD; a build in a checkout names the commit of its HEAD, and runs
//! again whenever HEAD or the branch HEAD names moves, so no two builds of
//! one commit name two revisions.

use std::path::PathBuf;
use std::process::Command;

#[path = "build/revision.rs"]
mod revision;

fn main() {
    let crate_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default());
    let given = std::env::var("WEIR_REVISION").ok();
    let revision = revision::chosen(given.as_deref(), &crate_dir);
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compiler = Command::new(&rustc)
        .arg("-V")
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
        .unwrap_or_else(|| "rustc".to_string());
    let target = std::env::var("TARGET").unwrap_or_default();
    println!("cargo:rustc-env=WEIR_REVISION={revision}");
    println!("cargo:rustc-env=WEIR_BUILD={compiler} for {target}");
    println!("cargo:rerun-if-env-changed=WEIR_REVISION");
    for path in revision::watched(&crate_dir) {
        println!("cargo:rerun-if-changed={}", path.display());
    }
}
