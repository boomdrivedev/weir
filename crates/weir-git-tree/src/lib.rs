//! The one way a tool names a build by its files
//! (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree,
//! a-rule-two-tools-apply-has-one-owner). A program's build script is one
//! call:
//!
//! ```ignore
//! fn main() {
//!     weir_git_tree::stamp("TOOL", &["Cargo.toml", "Cargo.lock", "crates"]);
//! }
//! ```
//!
//! and the program then holds `env!("TOOL_TREE")`, the tree id of its files,
//! and `env!("TOOL_BUILD")`, its compiler and its target.
//!
//! The tree id is the id that git gives the whole of a checkout's tracked
//! files as they are on disk, those that are changed and not committed
//! among them. So two commits of the same files give one id, and no id
//! names a commit. A build with no checkout is given the id in `TOOL_TREE`:
//! a Nix build gets it from `source-tree.sh`, beside this crate's manifest.
//! A build that has neither is named `unknown`.
//!
//! Cargo compiles every target of a package again once its build script
//! has run, so the call belongs in a package that holds the program alone.
//!
//! The crate needs no other package, so a tool can take it at one revision
//! and the crates beside it at another. It writes nothing in the checkout.

#![deny(missing_docs)]

mod git;

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;

use git::{Checkout, Environment};

/// The name of a build that is given no id and has no checkout.
const UNKNOWN: &str = "unknown";

/// Gives the program of the build script that calls it `<name>_TREE`, the
/// tree id of its files, and `<name>_BUILD`, `<compiler> for <target>`, and
/// tells Cargo when to run the script again: when `<name>_TREE` is given
/// another value, when the checkout's HEAD moves, and when a tracked file
/// under `paths` changes.
///
/// `name` is the tool's name in capitals. `paths` are what the program is
/// built from, git pathspecs from the checkout's root, so
/// `:(exclude)*.md` leaves out the documents among them.
///
/// It ends the build script with a failure, and says why, where
/// `<name>_TREE` is given text that is no tree id, or where the script does
/// not run under Cargo.
pub fn stamp(name: &str, paths: &[&str]) {
    match Build::of_cargo(name).and_then(|build| build.lines(paths)) {
        Ok(lines) => lines.iter().for_each(|line| println!("{line}")),
        Err(why) => {
            eprintln!("{why}");
            std::process::exit(1);
        }
    }
}

/// What a build script is run with, as values, so that a test gives them
/// and sets no variable of its own process.
struct Build {
    /// The tool's name in capitals.
    name: String,
    /// The folder of the package that is built.
    folder: PathBuf,
    /// A folder of the build's own, made and removed as the id is asked for.
    scratch: PathBuf,
    /// The compiler's program.
    compiler: OsString,
    target: String,
    environment: Environment,
}

impl Build {
    /// The build that Cargo runs this script for.
    fn of_cargo(name: &str) -> Result<Build, String> {
        let given = |variable: &str| {
            std::env::var_os(variable)
                .ok_or_else(|| format!("{variable} is not set, where Cargo sets it"))
        };
        Ok(Build {
            name: name.to_string(),
            folder: given("CARGO_MANIFEST_DIR")?.into(),
            scratch: PathBuf::from(given("OUT_DIR")?).join("weir-git-tree"),
            compiler: given("RUSTC")?,
            target: given("TARGET")?.to_string_lossy().into_owned(),
            environment: std::env::vars_os().collect(),
        })
    }

    /// The variable that gives the build its tree id, and the program too.
    fn variable(&self) -> String {
        format!("{}_TREE", self.name)
    }

    /// The lines that Cargo reads: the program's two variables, the
    /// variable and the files that are watched, and a warning where the
    /// build is named `unknown` or a file cannot be watched.
    fn lines(&self, paths: &[&str]) -> Result<Vec<String>, String> {
        let variable = self.variable();
        let (tree, mut warnings) = self.chosen()?;
        let mut lines = vec![
            format!("cargo:rustc-env={variable}={tree}"),
            format!(
                "cargo:rustc-env={}_BUILD={} for {}",
                self.name,
                self.compiler()?,
                self.target
            ),
            format!("cargo:rerun-if-env-changed={variable}"),
        ];
        match Checkout::holding(&self.folder, &self.environment)
            .and_then(|checkout| checkout.watched(paths))
        {
            Ok(watched) => lines.extend(
                watched
                    .iter()
                    .map(|path| format!("cargo:rerun-if-changed={}", path.display())),
            ),
            // A build that is given its id needs no checkout, and one that is
            // named `unknown` has said why.
            Err(why) if tree != UNKNOWN && !self.is_given() => warnings.push(why),
            Err(_) => {}
        }
        // Cargo reads one line for each warning.
        lines.extend(
            warnings
                .iter()
                .map(|why| format!("cargo:warning={}", why.replace('\n', " "))),
        );
        Ok(lines)
    }

    /// The tree id that names the build: the one it is given, where that is
    /// not empty, else its checkout's, else `unknown` with a warning of
    /// git's words. Text that is no tree id is refused.
    fn chosen(&self) -> Result<(String, Vec<String>), String> {
        if let Some(given) = self.given() {
            return if is_id(&given) {
                Ok((given, Vec::new()))
            } else {
                Err(format!(
                    "{} is `{given}`, where a tree id is 40 or 64 lowercase hexadecimal digits",
                    self.variable()
                ))
            };
        }
        Ok(match self.tree_id() {
            Ok(id) => (id, Vec::new()),
            Err(why) => (
                UNKNOWN.to_string(),
                vec![format!("{} is {UNKNOWN}: {why}", self.variable())],
            ),
        })
    }

    /// The text that the build is given for its id, none where it is empty.
    fn given(&self) -> Option<String> {
        let variable = self.variable();
        self.environment
            .iter()
            .find(|(name, _)| *name == *variable)
            .map(|(_, value)| value.to_string_lossy().into_owned())
            .filter(|value| !value.is_empty())
    }

    fn is_given(&self) -> bool {
        self.given().is_some()
    }

    /// The tree id of the checkout that holds the package's folder.
    fn tree_id(&self) -> Result<String, String> {
        Checkout::holding(&self.folder, &self.environment)?.tree_id(&self.scratch)
    }

    /// What the build's compiler says that it is.
    fn compiler(&self) -> Result<String, String> {
        let name = self.compiler.to_string_lossy();
        let output = Command::new(&self.compiler)
            .arg("-V")
            .output()
            .map_err(|error| format!("{name} did not run: {error}"))?;
        if !output.status.success() {
            return Err(format!("{name} -V ended with {}", output.status));
        }
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }
}

/// Whether `text` is an id of git's: 40 or 64 lowercase hexadecimal digits.
fn is_id(text: &str) -> bool {
    matches!(text.len(), 40 | 64) && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

#[cfg(test)]
mod tests;
