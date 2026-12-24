//! The line of `weir --version`: the version that weir's installer wrote in
//! `weir.version` beside the executable
//! (a-tool-reads-its-version-from-the-package-that-installed-it), then the
//! tree and the build that the program hands the library
//! (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).

use std::fs;
use std::path::Path;

use weir_resident::version::Version;

/// The file beside the executable in which an installer writes the version.
const FILE: &str = "weir.version";

/// What the program names its build by.
#[derive(Clone, Copy, Debug)]
pub struct Build {
    /// The tree id of the files that the program was built from.
    pub tree: &'static str,
    /// `<compiler> for <target>`.
    pub built_by: &'static str,
}

/// The line of `build`, installed as `version` where that is known.
pub(crate) fn line(build: Build, version: Option<&Version>) -> String {
    let Build { tree, built_by } = build;
    match version {
        Some(version) => format!("weir {version}, tree {tree}, built by {built_by}"),
        None => format!("weir tree {tree}, built by {built_by}"),
    }
}

/// The version that the installer of `executable` wrote in the folder that
/// holds it, once every link to it is followed. A file that is missing, or
/// that holds anything but one line of a version, gives none.
pub(crate) fn installed(executable: &Path) -> Option<Version> {
    let executable = fs::canonicalize(executable).ok()?;
    let text = fs::read_to_string(executable.with_file_name(FILE)).ok()?;
    Version::parse(text.strip_suffix('\n').unwrap_or(&text))
}
