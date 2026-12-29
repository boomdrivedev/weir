//! The `weir` command line, whole but for the name of its build, which the
//! program hands [`main`]: the caller that runs the crates, holding no
//! rule of its own (no-crate-keeps-state-or-outlives-its-call). `weir check
//! <declaration>` reads a declaration of kinds, simple and statechart.
//! `weir capture folder` and `weir capture meeting` run the built-in
//! adapters as a host runs any adapter, with the arguments a host appends,
//! `--raw-dir <dir>` and `--cursor <c>`, and print their lines
//! (the-built-in-adapters-speak-the-contract-like-any-adapter). `weir
//! import signals` prints the import lines of a body read before its inbox
//! existed, for a host's import operation, and names on standard error
//! what it could not carry
//! (an-import-is-written-by-the-import-operation-alone). What it says of
//! the body comes from the crate that reads it
//! (weirs-code-names-no-tool-of-the-family-and-no-source). `weir conform
//! <host command>` runs a host against every host case of the pack and
//! says which it passed (weir-conform-holds-a-host-through-one-seam,
//! every-profile-host-and-adapter-passes-the-pack). `weir schema
//! gen` writes a store's Rust and TypeScript from its schema, or with
//! `--calls` a schema of calls', and `weir schema check` fails where a
//! folder differs from what it writes
//! (each-stores-events-have-one-schema-and-one-generator). With `--stable
//! <revision>`, `weir schema check` also holds each version that the
//! stable release before, the revision named, carries to that release's
//! folder, where it only grows, and fails on each difference other than by
//! growth, as a promotion to stable runs it
//! (a-released-schema-version-only-grows,
//! weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names).
//!
//! `weir schema compare --stable <set> <folder>` holds each version of a
//! stable schema set, a folder or the head of a repository's `beta` or
//! `stable` branch, to the set in a folder, where it only grows, and lists
//! each growth (a-released-schema-version-only-grows); `weir schema
//! publish --index <digest>` commits a folder's set onto a repository's
//! `beta` or `stable` branch, its commit naming the version and the digest
//! of the version's index, onto `stable` only where each stable version
//! only grew and some set of `beta` held each version; and `weir schema
//! published` names the version that a branch's head holds, or with
//! `--json` answers in one JSON object with the version, the index digest,
//! the head's commit and its time
//! (weir-checks-and-publishes-each-schema-set). Each
//! reads a remote through a copy in a temporary folder that one fetch
//! fills, removed as the run ends. weir takes no token: a push reaches the
//! remote through git's credential helpers alone, which its caller sets up
//! (no-record-of-weirs-holds-a-secret).
//!
//! `weir schema publish --starts-over <store>` starts one store over on the
//! branch of the published set that `--branch` names, and `weir schema compare --starts-over <store>`
//! says the same and writes nothing; `weir schema compare
//! --starts-over-file <file> --pin <revision>` passes over a store that a
//! repository's own file says starts over from that pin
//! (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format).
//!
//! `weir attachments copy --from <folder>` copies another folder's
//! `host.toml` files, each with its keys, into the folder of the host's,
//! for a host attached before its tools read that folder
//! (a-hosts-attachment-lies-in-flumes-configuration-folder).
//!
//! `weir --version` and `weir -V` name the version that weir's installer
//! wrote beside the executable, the tree of the files that the program was
//! built from and the build that made it
//! (a-tool-reads-its-version-from-the-package-that-installed-it,
//! a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).

mod attachments;
mod conform;
mod starts_over;
mod version;

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use weir_adapters::{folder, meeting, signals_folder};
use weir_capture::{ImportLine, Line};
use weir_kinds::{read_elaboration, read_kinds, Policy, Problem, StatechartKind};
use weir_pack::Pack;

pub use version::Build;

fn usage() -> String {
    format!(
        "usage:\n  \
         weir check <declaration>\n      \
         list the kinds a declaration holds, or name every field that fails it\n  \
         weir capture folder <dir> --raw-dir <dir> [--cursor <c>]\n      \
         offer one capture per file in <dir>, keyed by the folder and the file's content\n  \
         weir capture meeting <file> --raw-dir <dir> [--cursor <c>]\n      \
         offer one capture for the meeting file <file>\n  \
         weir import signals <root> [--moves <file>]\n      \
         {}\n  \
         weir conform [--pack <dir>] <host command> [<arg>...]\n      \
         run a host against every host case of the pack, one line a case\n  \
         weir schema gen <schema> [--calls] [--rust <dir>] [--typescript <dir>]\n      \
         write a store's Rust and its TypeScript, the latter by node, from its schema,\n      \
         or with --calls a schema of calls' Rust and TypeScript\n  \
         weir schema check <schema> [--calls] [--rust <dir>] [--typescript <dir>] [--stable <revision>]\n      \
         name each file where a folder differs from what weir schema gen writes, and with\n      \
         --stable each file of a version the stable release <revision> carries that changed\n      \
         other than by growth\n  \
         weir schema compare --stable <set> <folder>\n      \
         hold each version of the stable set <set>, a folder or <repository>@beta or\n      \
         <repository>@stable, to the set in <folder>, where it only grows, naming each\n      \
         that changed other than by growth or went, and listing each growth\n  \
         weir schema compare --stable <set> --starts-over <store> <folder>\n      \
         say what weir schema publish --starts-over would do to the set <set>, a folder or\n      \
         <repository>@<branch>, file by file, and write nothing\n  \
         weir schema compare --stable <set> --starts-over-file <file> --pin <revision> <folder>\n      \
         compare as without them, but for each store that <file> says starts over from the\n      \
         pin <revision>, by a table [[starts-over]] of store and pin; where the pin is\n      \
         another, the store is held as any other\n  \
         weir schema publish --repository <repository> --branch <beta|stable> --version <version>\n      \
         --index <digest> --asked-by <who> <folder>\n      \
         commit the set in <folder> onto the branch, naming the version and the digest of\n      \
         its index, onto stable only where each stable version only grew and some set of\n      \
         beta held each version\n  \
         weir schema publish --repository <repository> --branch <branch> --starts-over <store>\n      \
         --asked-by <who> <folder>\n      \
         start the store <store>, timber for stores/timber, over on the branch, whichever it\n      \
         is, with its versions in <folder>, each marked beta where the set there holds a\n      \
         marks.json: say what goes, changes and comes, then commit it, every other file as it\n      \
         is; <folder> may hold that store alone, and any other file in it must be as\n      \
         published; onto stable only where some set of beta held each version\n  \
         weir schema published --repository <repository> --branch <beta|stable> [--json]\n      \
         print the version that the branch's head names, or with --json one JSON object of\n      \
         its version, its index digest, its commit and the commit's time, each null where\n      \
         the remote holds no such branch\n  \
         weir attachments copy --from <folder>\n      \
         copy the host.toml files of <folder>, an absolute path, with their keys, into the\n      \
         folder of the host's, weir in the configuration home, leaving each file that stands\n      \
         there, one line a file\n  \
         <repository> is <owner>/<name> on GitHub, or a git address holding ://\n",
        signals_folder::HELP
    )
}

#[derive(Parser)]
#[command(name = "weir", about = "The weir command line")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Read a declaration of kinds, its elaboration sections included, and
    /// list its kinds of both formats, simple and statechart, in name order,
    /// or name every field that fails it.
    Check {
        /// The declaration's file, which is read and never written
        /// (the-kind-format-is-weirs-and-read-through-weir-kinds-alone).
        declaration: PathBuf,
    },
}

/// How a command ended: its exit status.
#[derive(Debug, PartialEq)]
enum Exit {
    Done,
    /// A run that could not begin, or did not finish, said why on standard
    /// error.
    Failed,
    /// `weir check` could not read its declaration, or `weir schema` its
    /// schema's folder, and named it.
    NotRead,
    /// The command line asked for no command weir has.
    Usage,
}

impl Exit {
    /// The exit status: 0, 1, or 2 for a file not read or a usage.
    fn code(&self) -> u8 {
        match self {
            Exit::Done => 0,
            Exit::Failed => 1,
            Exit::NotRead | Exit::Usage => 2,
        }
    }
}

/// Runs the command that the process's arguments name, for the program that
/// `build` names, and gives its exit status.
pub fn main(build: Build) -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let exit = run(
        &args,
        build,
        &mut io::stdout().lock(),
        &mut io::stderr().lock(),
    );
    ExitCode::from(exit.code())
}

/// The command `args` name, writing to `out` and `err` as the process's
/// standard output and error, and the usage on `err` where `args` name no
/// command. `weir check` is read by its parser; a
/// built-in adapter's arguments and the import's are read by hand, the few
/// a host appends.
fn run(args: &[&str], build: Build, out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    let exit = match args {
        ["--version" | "-V"] => version(build, out, err),
        ["check", ..] => {
            let words = std::iter::once("weir").chain(args.iter().copied());
            match Cli::parse_from(words).command {
                Command::Check { declaration } => check(&declaration, out, err),
            }
        }
        ["capture", adapter @ ("folder" | "meeting"), rest @ ..] => {
            capture(adapter, rest, out, err)
        }
        ["import", "signals", rest @ ..] => import_signals(rest, out, err),
        ["conform", rest @ ..] => conform(rest, out, err),
        ["schema", action @ ("gen" | "check"), rest @ ..] => schema(action, rest, err),
        ["schema", "compare", rest @ ..] => schema_compare(rest, out, err),
        ["schema", "publish", rest @ ..] => schema_publish(rest, out, err),
        ["schema", "published", rest @ ..] => schema_published(rest, out, err),
        ["attachments", "copy", rest @ ..] => attachments::copy(rest, out, err),
        _ => Exit::Usage,
    };
    if exit == Exit::Usage {
        let _ = write!(err, "{}", usage());
    }
    exit
}

/// `weir --version` and `weir -V`: the line that names the installed
/// version, where one is known, the tree and the build, on `out`.
fn version(build: Build, out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    let installed = std::env::current_exe()
        .ok()
        .and_then(|executable| version::installed(&executable));
    let line = version::line(build, installed.as_ref());
    print("--version", std::iter::once(line), out, err)
}

/// `weir check`: the kinds listed on standard output and exit 0; each
/// problem as `<field>: <reason>` on standard error and exit 1; a file it
/// cannot read named on standard error and exit 2.
fn check(path: &Path, out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            let _ = writeln!(err, "weir check: {}: {error}", path.display());
            return Exit::NotRead;
        }
    };
    match listing(&text) {
        Ok(lines) => print("check", lines.into_iter(), out, err),
        Err(problems) => {
            for problem in problems {
                let _ = writeln!(err, "{problem}");
            }
            Exit::Failed
        }
    }
}

/// A declaration's kinds of both formats in name order. A simple kind is
/// `<name>@<version>`, then the line `  lands with no stages` for a kind
/// that lands declaring none, `  lands as <type>` where it says what its
/// merges land as, `  landing fix <identity>` where it names its landing
/// fix, the identity as written, and `  landing fixes at most <n>` where it
/// names how many it runs, none of them where left out
/// (a-kind-that-lands-names-its-landing-fix-by-identity-in-both-formats). A
/// line per stage follows: `  <stage>: <deliverable>`, with `, manual` after
/// it where a person ends the stage, or `  <stage>: manual` where that stage
/// has no deliverable (a-stages-end-takes-the-policy-auto-or-manual). The
/// line `  elaboration` ends a kind that has that section. A statechart kind
/// is `<name>@<version>`,
/// `  title <title>`, its `lands as` and landing fix lines as a simple
/// kind's, and a line per region in name order,
/// `  region <region> from <initial>: <state>, <state> (final), …`, its
/// states in name order, each final state marked, a state's own regions
/// not listed. Or every problem of the kinds and of their elaboration
/// sections, gathered into one refusal
/// (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
fn listing(text: &str) -> Result<Vec<String>, Vec<Problem>> {
    let declaration = read_kinds(text).map_err(|refusal| refusal.problems)?;
    let mut lines = Vec::new();
    let mut problems = Vec::new();
    let mut names: Vec<&String> = declaration
        .kinds
        .keys()
        .chain(declaration.statecharts.keys())
        .collect();
    names.sort();
    for name in names {
        let Some(kind) = declaration.kinds.get(name) else {
            lines.extend(statechart_listing(&declaration.statecharts[name]));
            continue;
        };
        lines.push(format!("{}@{}", kind.name, kind.version));
        if kind.stages.is_empty() {
            lines.push("  lands with no stages".to_owned());
        }
        if let Some(lands_as) = &kind.lands_as {
            lines.push(format!("  lands as {lands_as}"));
        }
        if let Some(landing_fix) = &kind.landing_fix {
            lines.push(format!("  landing fix {landing_fix}"));
        }
        if let Some(times) = kind.max_landing_fixes {
            lines.push(format!("  landing fixes at most {times}"));
        }
        for stage in &kind.stages {
            let manual = (stage.policy == Policy::Manual).then(|| stage.policy.to_string());
            let end: Vec<String> = stage
                .deliverable
                .iter()
                .map(ToString::to_string)
                .chain(manual)
                .collect();
            lines.push(format!("  {}: {}", stage.name, end.join(", ")));
        }
        match read_elaboration(kind) {
            Ok(None) => {}
            Ok(Some(_)) => lines.push("  elaboration".to_owned()),
            Err(refusal) => problems.extend(refusal.problems),
        }
    }
    if problems.is_empty() {
        Ok(lines)
    } else {
        Err(problems)
    }
}

/// A statechart kind's lines: its name and version, its title, what its
/// merges land as, its landing fix and its bound where it gives them, and each region with its
/// initial state and its states.
fn statechart_listing(kind: &StatechartKind) -> Vec<String> {
    let mut lines = vec![
        format!("{}@{}", kind.name(), kind.version()),
        format!("  title {}", kind.title),
    ];
    if let Some(lands_as) = &kind.lands_as {
        lines.push(format!("  lands as {lands_as}"));
    }
    if let Some(landing_fix) = &kind.landing_fix {
        lines.push(format!("  landing fix {landing_fix}"));
    }
    if let Some(times) = kind.max_landing_fixes {
        lines.push(format!("  landing fixes at most {times}"));
    }
    for (name, region) in &kind.statechart.regions {
        let states: Vec<String> = region
            .states
            .iter()
            .map(|(state, read)| {
                if read.is_final {
                    format!("{state} (final)")
                } else {
                    state.clone()
                }
            })
            .collect();
        lines.push(format!(
            "  region {name} from {}: {}",
            region.initial,
            states.join(", ")
        ));
    }
    lines
}

/// A built-in adapter's run: its path, then the options a host appends.
/// The cursor is taken and never read, since neither adapter keeps one
/// (a-cursor-is-opaque-to-all-but-its-adapter).
fn capture(adapter: &str, args: &[&str], out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    let command = format!("capture {adapter}");
    let mut path = None;
    let mut raw_dir = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match *arg {
            "--raw-dir" => match args.next() {
                Some(dir) => raw_dir = Some(PathBuf::from(dir)),
                None => return Exit::Usage,
            },
            "--cursor" => {
                if args.next().is_none() {
                    return Exit::Usage;
                }
            }
            option if option.starts_with("--") => return Exit::Usage,
            given if path.is_none() => path = Some(PathBuf::from(given)),
            _ => return Exit::Usage,
        }
    }
    let Some(path) = path else {
        return Exit::Usage;
    };
    let Some(raw_dir) = raw_dir else {
        return failed(
            &command,
            "--raw-dir <dir> is required: the raw place a host hands the run",
            err,
        );
    };
    let run: fn(&Path, &Path) -> Result<Vec<Line>, String> = match adapter {
        "folder" => folder::run,
        _ => meeting::run,
    };
    match run(&path, &raw_dir) {
        Ok(lines) => print(&command, lines.iter().map(Line::to_json), out, err),
        Err(why) => failed(&command, &why, err),
    }
}

/// The import lines of the body at its root, its moves those of the file
/// `--moves` names when it names one, and on standard error each capture
/// not read whole and each move not carried, one a line; it fails when any
/// capture was not read, once the rest is printed.
fn import_signals(args: &[&str], out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    let command = "import signals";
    let mut root = None;
    let mut moves = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match *arg {
            "--moves" => match args.next() {
                Some(file) => moves = Some(PathBuf::from(file)),
                None => return Exit::Usage,
            },
            option if option.starts_with("--") => return Exit::Usage,
            given if root.is_none() => root = Some(PathBuf::from(given)),
            _ => return Exit::Usage,
        }
    }
    let Some(root) = root else {
        return Exit::Usage;
    };
    let reading = match signals_folder::read(&root, moves.as_deref()) {
        Ok(reading) => reading,
        Err(why) => return failed(command, &why, err),
    };
    let printed = print(
        command,
        reading.lines.iter().map(ImportLine::to_json),
        out,
        err,
    );
    for not_read in &reading.not_read {
        let _ = writeln!(err, "weir {command}: {not_read}");
    }
    for not_carried in &reading.not_carried {
        let _ = writeln!(err, "weir {command}: {not_carried}");
    }
    match printed {
        Exit::Done if reading.not_read.is_empty() => Exit::Done,
        _ => Exit::Failed,
    }
}

/// `weir conform [--pack <dir>] <program> [<arg>...]`: the options first,
/// and the first word that is none of them begins the host command, run
/// with no shell. Exits 0 when every case passed, 1 when any failed, and 2
/// when no host command is given.
fn conform(args: &[&str], out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    let command = "conform";
    let mut pack_dir = None;
    let mut args = args;
    loop {
        match args {
            ["--pack", dir, rest @ ..] => {
                pack_dir = Some(PathBuf::from(dir));
                args = rest;
            }
            ["--pack"] => return Exit::Usage,
            _ => break,
        }
    }
    let [program, host_args @ ..] = args else {
        return Exit::Usage;
    };
    let pack = match pack_dir {
        Some(dir) => match Pack::read(&dir) {
            Ok(pack) => pack,
            Err(why) => return failed(command, &why, err),
        },
        None => Pack::embedded(),
    };
    match conform::conform(&pack, program, host_args, out) {
        Ok(true) => Exit::Done,
        Ok(false) => Exit::Failed,
        Err(why) => failed(command, &why, err),
    }
}

/// `weir schema gen|check <schema> [--calls] [--rust <dir>] [--typescript
/// <dir>]`, `<schema>` a store's schema, or with `--calls` a schema of
/// calls: gen writes what each option names and exits 0; check writes nothing,
/// and exits 0 where each folder holds what gen writes, or names on
/// standard error each file that differs, is missing or names no version,
/// one a line, and exits 1. A schema refused is named a refusal a line, and
/// a TypeScript node could not write in one line, each exiting 1 with no
/// file written; a schema's folder that cannot be read is named, exiting 2.
///
/// check alone takes `--stable <revision>`, the stable release before as a
/// revision of the git repository that holds the schema's folder. Once the
/// schema is read and accepted, check also names each file of a version
/// that the stable release carries which changed since that release other
/// than by growth, one a line after the other check's, and exits 1 where
/// any does; a version that only grew passes; a repository or a revision
/// it cannot read is named in one line, exiting 2
/// (a-released-schema-version-only-grows,
/// weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names).
fn schema(action: &str, args: &[&str], err: &mut dyn Write) -> Exit {
    let command = format!("schema {action}");
    let mut schema = None;
    let mut rust = None;
    let mut typescript = None;
    let mut stable = None;
    let mut form = weir_schema::Form::Store;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match *arg {
            "--calls" => form = weir_schema::Form::Calls,
            "--stable" if action == "check" => match args.next() {
                Some(revision) => stable = Some(*revision),
                None => return Exit::Usage,
            },
            "--rust" => match args.next() {
                Some(dir) => rust = Some(PathBuf::from(dir)),
                None => return Exit::Usage,
            },
            "--typescript" => match args.next() {
                Some(dir) => typescript = Some(PathBuf::from(dir)),
                None => return Exit::Usage,
            },
            option if option.starts_with("--") => return Exit::Usage,
            given if schema.is_none() => schema = Some(PathBuf::from(given)),
            _ => return Exit::Usage,
        }
    }
    let Some(schema) = schema else {
        return Exit::Usage;
    };
    if rust.is_none() && typescript.is_none() && stable.is_none() {
        return Exit::Usage;
    }
    let outputs = weir_schema::Outputs {
        form,
        rust: rust.as_deref(),
        typescript: typescript.as_deref(),
    };
    let done = if action == "gen" {
        weir_schema::generate(&schema, &outputs).map(|()| Vec::<String>::new())
    } else {
        checked(&schema, &outputs, stable)
    };
    match done {
        Ok(differences) if differences.is_empty() => Exit::Done,
        Ok(differences) => {
            for difference in differences {
                let _ = writeln!(err, "weir {command}: {difference}");
            }
            Exit::Failed
        }
        Err(weir_schema::Failure::Read(error)) => {
            let _ = writeln!(err, "weir {command}: {error}");
            Exit::NotRead
        }
        Err(weir_schema::Failure::Refused(refusals)) => {
            for refusal in refusals {
                let _ = writeln!(err, "weir {command}: {refusal}");
            }
            Exit::Failed
        }
        Err(failure @ weir_schema::Failure::Repository { .. }) => {
            let _ = writeln!(
                err,
                "weir {command}: {}",
                failure.to_string().replace('\n', " ")
            );
            Exit::NotRead
        }
        Err(failure) => failed(&command, &failure.to_string(), err),
    }
}

/// `weir schema check`'s differences, each as its line: those of the
/// check, over the folders `outputs` names, which may be none, then, where
/// `stable` names the stable release before, those of the stable check,
/// each carried version that changed other than by growth, which runs only
/// once the schema is read and accepted
/// (a-released-schema-version-only-grows,
/// weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names).
fn checked(
    schema: &Path,
    outputs: &weir_schema::Outputs,
    stable: Option<&str>,
) -> Result<Vec<String>, weir_schema::Failure> {
    let mut lines: Vec<String> = weir_schema::check(schema, outputs)?
        .iter()
        .map(ToString::to_string)
        .collect();
    if let Some(release) = stable {
        let held = weir_schema::stable(schema, release)?;
        lines.extend(held.changes.iter().map(ToString::to_string));
    }
    Ok(lines)
}

/// The address of a repository as written: `<owner>/<name>`, each part of
/// letters, digits, `.`, `_` and `-` and neither `.` nor `..`, is GitHub's,
/// and one that holds `://` is that git address as written, once
/// weir-branch's check of an address takes it, which refuses one holding a
/// password and names it without the password
/// (weir-checks-and-publishes-each-schema-set,
/// no-record-of-weirs-holds-a-secret). `Err` says why any other is refused.
fn repository_address(repository: &str) -> Result<String, String> {
    if repository.contains("://") {
        weir_branch::check_url(repository)?;
        return Ok(repository.to_string());
    }
    let part = |part: &str| {
        !part.is_empty()
            && part != "."
            && part != ".."
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || ".-_".contains(c))
    };
    match repository.split_once('/') {
        Some((owner, name)) if part(owner) && part(name) => {
            Ok(format!("https://github.com/{owner}/{name}.git"))
        }
        _ => Err(format!(
            "the repository `{repository}` is neither `<owner>/<name>` on GitHub \
             nor a git address holding `://`"
        )),
    }
}

/// A remote reached through a copy in a new folder under the system's
/// temporary folder, which is removed when the copy is dropped, however
/// the run ends (no-crate-keeps-state-or-outlives-its-call).
struct Copy {
    remote: weir_branch::Remote,
    _folder: tempfile::TempDir,
}

impl Copy {
    /// A copy of the remote at `address`, which no fetch has made yet.
    fn of(address: &str) -> Result<Copy, String> {
        let folder = tempfile::Builder::new()
            .prefix("weir-schema.")
            .tempdir()
            .map_err(|error| format!("no temporary folder for the copy: {error}"))?;
        Ok(Copy {
            remote: weir_branch::Remote::new(folder.path().join("copy"), address),
            _folder: folder,
        })
    }
}

/// A fetch that failed, naming the branches and the address, which holds
/// no password once [`repository_address`] took it.
fn fetch_failed(branches: &[&str], address: &str, failure: &weir_branch::Failure) -> String {
    let names: Vec<String> = branches.iter().map(|name| format!("`{name}`")).collect();
    format!(
        "the fetch of {} from `{address}` failed: {}",
        names.join(" and "),
        failure.said
    )
}

/// Reads the options of a schema set command or of the attachments' copy: each of `options` takes one
/// value, given once, and one argument that is no option is the folder
/// where `folder` is asked for. `None` for a usage: an option not taken,
/// given twice or with no value, or a second folder.
#[allow(clippy::type_complexity)]
fn set_options<'a>(
    args: &[&'a str],
    options: &[&str],
    folder: bool,
) -> Option<(Vec<Option<&'a str>>, Option<&'a str>)> {
    let mut values = vec![None; options.len()];
    let mut given = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        if let Some(at) = options.iter().position(|option| option == arg) {
            let value = args.next()?;
            if values[at].replace(*value).is_some() {
                return None;
            }
        } else if arg.starts_with("--") || !folder || given.is_some() {
            return None;
        } else {
            given = Some(*arg);
        }
    }
    Some((values, given))
}

/// `beta` or `stable`, the branches a schema set lies on.
fn set_branch(name: &str) -> Option<weir_schema::SetBranch> {
    match name {
        "beta" => Some(weir_schema::SetBranch::Beta),
        "stable" => Some(weir_schema::SetBranch::Stable),
        _ => None,
    }
}

/// `weir schema compare --stable <set> <folder>`: holds each version of
/// the stable set to the set in `<folder>`, where it only grows, writing
/// nothing to either (weir-checks-and-publishes-each-schema-set,
/// a-released-schema-version-only-grows). `<set>` ending with `@beta` or
/// `@stable` is that branch of the repository before the last `@`, fetched
/// into a temporary copy in one call and read at its head, the stable set
/// named by the repository, the branch and the head's commit; any other is
/// a folder. Where no stable version changed other than by growth, one
/// line on standard output naming the stable set and how many versions it
/// compared, then one line for each growth, exit 0; each difference on
/// standard error, exit 1; a folder it cannot read, a repository it
/// refuses, or a fetch or a read of the copy that fails, named in one line,
/// exit 2.
///
/// With `--starts-over <store>` it is [`starts_over::say`], and `<set>` may
/// end with any branch's name. With `--starts-over-file <file>` and `--pin
/// <revision>`, each store that the file says starts over from that pin is
/// not compared, where `<folder>` holds a version of it, and a line says so;
/// an entry of another pin changes nothing, and a line says that too, on
/// standard error where the compare fails.
fn schema_compare(args: &[&str], out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    let command = "schema compare";
    let options = ["--stable", "--starts-over", "--starts-over-file", "--pin"];
    let Some((values, Some(folder))) = set_options(args, &options, true) else {
        return Exit::Usage;
    };
    let (stable, file) = match values[..] {
        [Some(stable), None, None, None] => (stable, None),
        [Some(stable), Some(store), None, None] => {
            return starts_over::say(stable, store, folder, out, err)
        }
        [Some(stable), None, Some(file), Some(pin)] => (stable, Some((file, pin))),
        _ => return Exit::Usage,
    };
    let not_read = |why: &str, err: &mut dyn Write| {
        let _ = writeln!(err, "weir {command}: {}", why.replace('\n', " "));
        Exit::NotRead
    };
    let candidate = match weir_schema::read_set(Path::new(folder)) {
        Ok(set) => set,
        Err(error) => return not_read(&error.to_string(), err),
    };
    let held = match stable.rsplit_once('@') {
        Some((repository, branch @ ("beta" | "stable"))) => branch_head(repository, branch)
            .map(|(head, name)| (head.set, name))
            .map_err(|why| not_read(&why, err)),
        _ => weir_schema::read_set(Path::new(stable))
            .map(|set| (set, stable.to_string()))
            .map_err(|error| not_read(&error.to_string(), err)),
    };
    let (stable, name) = match held {
        Ok(held) => held,
        Err(exit) => return exit,
    };
    let passed_over = match file {
        Some((file, pin)) => match starts_over::passed_over(file, pin, &stable, &candidate) {
            Ok(passed_over) => passed_over,
            Err(why) => return not_read(&why, err),
        },
        None => starts_over::PassedOver::default(),
    };
    let compared = weir_schema::compare_sets_but(&stable, &name, &candidate, &passed_over.stores);
    if compared.changes.is_empty() {
        let versions = versions(compared.versions.len());
        let line = format!(
            "compared {versions} of the stable set {name}, and none changed other than by growth"
        );
        let grown = compared.grown.iter().map(ToString::to_string);
        let lines = std::iter::once(line).chain(grown).chain(passed_over.lines);
        return print(command, lines, out, err);
    }
    let changes = compared.changes.iter().map(ToString::to_string);
    for line in changes.chain(passed_over.lines) {
        let _ = writeln!(err, "weir {command}: {line}");
    }
    Exit::Failed
}

/// How many versions, in words.
fn versions(count: usize) -> String {
    match count {
        0 => "no version".to_string(),
        1 => "1 version".to_string(),
        n => format!("{n} versions"),
    }
}

/// The set at the head of `branch` of `repository`, fetched into a
/// temporary copy in one call and read there, and its name: the
/// repository, the branch and the head's commit.
fn branch_head(repository: &str, branch: &str) -> Result<(weir_schema::Head, String), String> {
    let address = repository_address(repository)?;
    let copy = Copy::of(&address)?;
    copy.remote
        .fetch(&[branch], &[])
        .map_err(|failure| fetch_failed(&[branch], &address, &failure))?;
    let head =
        weir_schema::set_at(&copy.remote.branch(branch)).map_err(|error| error.to_string())?;
    let name = head.named(&format!("{repository}@{branch}"));
    Ok((head, name))
}

/// `weir schema publish --repository <repository> --branch <beta|stable>
/// --version <version> --index <digest> --asked-by <who> <folder>`:
/// commits the set in `<folder>` onto the branch as one whole write whose
/// commit names the version and `<digest>`, the digest of the version's
/// index, checked onto `stable` on the tip it lands on, through a temporary copy
/// that one fetch fills, with the machine's clock and a lock stale after
/// sixty seconds (weir-checks-and-publishes-each-schema-set,
/// a-write-lands-only-on-the-tip-it-was-checked-on). The push reaches the
/// remote through git's credential helpers alone
/// (no-record-of-weirs-holds-a-secret). One line on standard output naming
/// the commit and the version, or that the branch already holds the
/// version, exit 0; each difference, each version not held on `beta`, or
/// why the set, the ask or the write was refused, on standard error, exit
/// 1; a folder it cannot read, a repository it refuses, or a fetch or a
/// read of the copy that fails, named in one line, exit 2.
///
/// With `--starts-over <store>` it is [`starts_over::publish`], onto
/// whichever branch `--branch` names, and it takes neither `--version` nor `--index`.
fn schema_publish(args: &[&str], out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    let command = "schema publish";
    let options = [
        "--repository",
        "--branch",
        "--version",
        "--index",
        "--asked-by",
        "--starts-over",
    ];
    let Some((values, Some(folder))) = set_options(args, &options, true) else {
        return Exit::Usage;
    };
    if let [Some(repository), Some(branch), None, None, Some(who), Some(store)] = values[..] {
        return starts_over::publish(repository, branch, store, who, folder, out, err);
    }
    let [Some(repository), Some(branch), Some(version), Some(index), Some(who), None] = values[..]
    else {
        return Exit::Usage;
    };
    let Some(branch) = set_branch(branch) else {
        return Exit::Usage;
    };
    let not_read = |why: &str, err: &mut dyn Write| {
        let _ = writeln!(err, "weir {command}: {}", why.replace('\n', " "));
        Exit::NotRead
    };
    let address = match repository_address(repository) {
        Ok(address) => address,
        Err(why) => return not_read(&why, err),
    };
    let set = match weir_schema::read_set(Path::new(folder)) {
        Ok(set) => set,
        Err(error) => return not_read(&error.to_string(), err),
    };
    let copy = match Copy::of(&address) {
        Ok(copy) => copy,
        Err(why) => return not_read(&why, err),
    };
    let ask = weir_schema::PublishAsk {
        version,
        index,
        who,
        stale_after: std::time::Duration::from_secs(60),
        clock: &time::OffsetDateTime::now_utc,
    };
    match weir_schema::publish(&copy.remote, branch, &set, &ask) {
        Ok(weir_schema::Published::Landed(commit)) => {
            let line = format!("published {version} onto {} as {commit}", branch.name());
            print(command, std::iter::once(line), out, err)
        }
        Ok(weir_schema::Published::Held { at }) => {
            let at = at.map(|commit| format!(" at {commit}")).unwrap_or_default();
            let line = format!("{} already holds {version}{at}", branch.name());
            print(command, std::iter::once(line), out, err)
        }
        Err(weir_schema::PublishError::Fetch(failure)) => {
            let branches: &[&str] = match branch {
                weir_schema::SetBranch::Beta => &["beta"],
                weir_schema::SetBranch::Stable => &["stable", "beta"],
            };
            not_read(&fetch_failed(branches, &address, &failure), err)
        }
        Err(weir_schema::PublishError::Read(error)) => not_read(&error.to_string(), err),
        Err(refused) => {
            for line in refused.lines() {
                let _ = writeln!(err, "weir {command}: {line}");
            }
            Exit::Failed
        }
    }
}

/// `weir schema published --repository <repository> --branch
/// <beta|stable> [--json]`: fetches the branch into a temporary copy in one
/// call, and writes the version that its head's commit names and a line
/// break on standard output, exit 0; nothing where the remote holds no
/// such branch, exit 0; the commit on standard error where no publish made
/// it, exit 1; a repository it refuses, or a fetch or a read of the copy
/// that fails, named in one line, exit 2
/// (weir-checks-and-publishes-each-schema-set). With `--json`, given once
/// anywhere among its options, it writes in place of the version one JSON
/// object on one line, [`publication_json`], and with the same exits; where
/// no publish made the head it writes nothing on standard output.
fn schema_published(args: &[&str], out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    let command = "schema published";
    let json = args.iter().filter(|arg| **arg == "--json").count();
    if json > 1 {
        return Exit::Usage;
    }
    let args: Vec<&str> = args
        .iter()
        .copied()
        .filter(|arg| *arg != "--json")
        .collect();
    let Some((values, None)) = set_options(&args, &["--repository", "--branch"], false) else {
        return Exit::Usage;
    };
    let [Some(repository), Some(branch)] = values[..] else {
        return Exit::Usage;
    };
    let Some(branch) = set_branch(branch) else {
        return Exit::Usage;
    };
    let not_read = |why: &str, err: &mut dyn Write| {
        let _ = writeln!(err, "weir {command}: {}", why.replace('\n', " "));
        Exit::NotRead
    };
    let address = match repository_address(repository) {
        Ok(address) => address,
        Err(why) => return not_read(&why, err),
    };
    let copy = match Copy::of(&address) {
        Ok(copy) => copy,
        Err(why) => return not_read(&why, err),
    };
    let name = branch.name();
    if let Err(failure) = copy.remote.fetch(&[name], &[]) {
        return not_read(&fetch_failed(&[name], &address, &failure), err);
    }
    match weir_schema::published(&copy.remote.branch(name)) {
        Ok(publication) if json == 1 => match publication_json(publication.as_ref()) {
            Ok(line) => print(command, std::iter::once(line), out, err),
            Err(why) => not_read(&why, err),
        },
        Ok(Some(publication)) => print(command, std::iter::once(publication.version), out, err),
        Ok(None) => Exit::Done,
        Err(error @ weir_schema::BranchError::NotPublished { .. }) => {
            failed(command, &error.to_string(), err)
        }
        Err(error) => not_read(&error.to_string(), err),
    }
}

/// The answer of `weir schema published --json`: one JSON object on one
/// line, with `serde_json`, holding `version`, `index`, `commit` and `at`,
/// the version and the index digest that the head's commit names, the
/// commit, and the commit's time in UTC in RFC 3339, each null where the
/// remote holds no such branch (weir-checks-and-publishes-each-schema-set).
/// `Err` says why the time has no RFC 3339 form.
fn publication_json(publication: Option<&weir_schema::Publication>) -> Result<String, String> {
    let answer = match publication {
        Some(publication) => {
            let at = publication
                .at
                .to_offset(time::UtcOffset::UTC)
                .format(&time::format_description::well_known::Rfc3339)
                .map_err(|error| {
                    format!(
                        "the time of {} has no RFC 3339 form: {error}",
                        publication.commit
                    )
                })?;
            serde_json::json!({
                "version": publication.version,
                "index": publication.index,
                "commit": publication.commit,
                "at": at,
            })
        }
        None => serde_json::json!({
            "version": null,
            "index": null,
            "commit": null,
            "at": null,
        }),
    };
    Ok(answer.to_string())
}

/// Says on standard error, in one line, why the command did not finish.
fn failed(command: &str, why: &str, err: &mut dyn Write) -> Exit {
    let _ = writeln!(err, "weir {command}: {}", why.replace('\n', " "));
    Exit::Failed
}

/// Prints `lines` to standard output, one a line.
fn print(
    command: &str,
    mut lines: impl Iterator<Item = String>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Exit {
    let mut out = io::BufWriter::new(out);
    let written = lines
        .try_for_each(|line| writeln!(out, "{line}"))
        .and_then(|()| out.flush());
    match written {
        Ok(()) => Exit::Done,
        Err(error) => failed(command, &format!("standard output: {error}"), err),
    }
}

#[cfg(test)]
mod tests;
