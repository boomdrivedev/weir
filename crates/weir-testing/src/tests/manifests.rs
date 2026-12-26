//! Only tests take the crate: a manifest of the workspace names it in its
//! dev-dependencies, or not at all (restart-cases).

use std::fs;
use std::path::Path;

/// The tables of `manifest` outside its dev-dependencies that name the
/// crate, each by its header.
fn taken_by(manifest: &str) -> Vec<String> {
    let mut table = String::new();
    let mut found = Vec::new();
    for line in manifest.lines() {
        let line = line.split('#').next().unwrap_or_default().trim();
        if line.starts_with('[') {
            table = line.to_string();
        }
        if line.contains("weir-testing") && !table.contains("dev-dependencies") {
            found.push(table.clone());
        }
    }
    found
}

#[test]
fn only_tests_take_the_crate() {
    let own = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut read = 0;
    for entry in fs::read_dir(own.parent().expect("the crates' folder")).unwrap() {
        let folder = entry.unwrap().path();
        let path = folder.join("Cargo.toml");
        if folder == own || !path.is_file() {
            continue;
        }
        let manifest = fs::read_to_string(&path).unwrap();
        assert_eq!(
            taken_by(&manifest),
            Vec::<String>::new(),
            "{}",
            path.display()
        );
        read += 1;
    }
    assert!(read > 10, "{read} manifests were read");
}

#[test]
fn a_dependency_on_the_crate_is_found() {
    for (manifest, found) in [
        ("[dependencies]\nweir-testing = { path = \"..\" }", 1),
        ("[build-dependencies]\nweir-testing.workspace = true", 1),
        ("[dependencies.weir-testing]\npath = \"..\"", 1),
        ("[dev-dependencies]\nweir-testing = { path = \"..\" }", 0),
        ("[dependencies]\n# weir-testing is for tests", 0),
    ] {
        assert_eq!(taken_by(manifest).len(), found, "{manifest}");
    }
}
