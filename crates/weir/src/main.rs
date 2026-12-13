//! The `weir` command line: the caller that runs the crates, holding no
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
//! folder, and fails on each difference, as a promotion to stable runs it
//! (a-released-schema-version-never-changes,
//! weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names).
//! `weir --version` and `weir -V` name the revision the binary was built
//! from and the build that made it, and no version
//! (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).

mod conform;

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use weir_adapters::{folder, meeting, signals_folder};
use weir_capture::{ImportLine, Line};
use weir_kinds::{read_elaboration, read_kinds, End, Problem, StatechartKind};
use weir_pack::Pack;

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
         --stable each file of a version the stable release <revision> carries that differs from it\n",
        signals_folder::HELP
    )
}

/// What `weir --version` prints after the name: the revision and the
/// build that the build script gives.
const VERSION_LINE: &str = concat!(
    "revision ",
    env!("WEIR_REVISION"),
    ", built by ",
    env!("WEIR_BUILD")
);

#[derive(Parser)]
#[command(name = "weir", version = VERSION_LINE, about = "The weir command line")]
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

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let exit = run(&args, &mut io::stdout().lock(), &mut io::stderr().lock());
    ExitCode::from(exit.code())
}

/// The command `args` name, writing to `out` and `err` as the process's
/// standard output and error, and the usage on `err` where `args` name no
/// command. `weir check`, `--version` and `-V` are read by its parser; a
/// built-in adapter's arguments and the import's are read by hand, the few
/// a host appends.
fn run(args: &[&str], out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    let exit = match args {
        [flag @ ("--version" | "-V")] => version(flag, out),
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
        _ => Exit::Usage,
    };
    if exit == Exit::Usage {
        let _ = write!(err, "{}", usage());
    }
    exit
}

/// `weir --version` and `weir -V`: the parser's answer, the line that
/// names the binary's revision and its build, on `out`.
fn version(flag: &str, out: &mut dyn Write) -> Exit {
    match Cli::try_parse_from(["weir", flag]) {
        Err(answer) if answer.kind() == clap::error::ErrorKind::DisplayVersion => {
            let _ = write!(out, "{answer}");
            Exit::Done
        }
        _ => Exit::Usage,
    }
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
/// `<name>@<version>` with a line per stage, or the line
/// `  lands with no stages` for a kind that lands declaring none, below it
/// `  landing fix <identity>` where the kind names its landing fix, the
/// identity as written, and `  landing fixes at most <n>` where it names how
/// many it runs, neither where left out
/// (a-kind-that-lands-names-its-landing-fix-by-identity-in-both-formats),
/// and one line for an elaboration kind's ending. A statechart kind is `<name>@<version>`,
/// `  title <title>`, its landing fix lines as a simple kind's, and a line
/// per region in name order,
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
        if let Some(landing_fix) = &kind.landing_fix {
            lines.push(format!("  landing fix {landing_fix}"));
        }
        if let Some(times) = kind.max_landing_fixes {
            lines.push(format!("  landing fixes at most {times}"));
        }
        for stage in &kind.stages {
            lines.push(match &stage.end {
                End::Deliverable(deliverable) => format!("  {}: {deliverable}", stage.name),
                End::Conversation => format!("  {}: conversation", stage.name),
            });
        }
        match read_elaboration(kind) {
            Ok(None) => {}
            Ok(Some(elaboration)) => lines.push(match elaboration.ending {
                Some(ending) => format!("  elaboration: {ending}"),
                None => "  elaboration: no ending".to_owned(),
            }),
            Err(refusal) => problems.extend(refusal.problems),
        }
    }
    if problems.is_empty() {
        Ok(lines)
    } else {
        Err(problems)
    }
}

/// A statechart kind's lines: its name and version, its title, its
/// landing fix and its bound where it names them, and each region with its
/// initial state and its states.
fn statechart_listing(kind: &StatechartKind) -> Vec<String> {
    let mut lines = vec![
        format!("{}@{}", kind.name(), kind.version()),
        format!("  title {}", kind.title),
    ];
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
/// that the stable release carries which differs from that release's
/// folder, one a line after the other check's, and exits 1 where any
/// does; a repository or a revision it cannot read is named in one line,
/// exiting 2 (a-released-schema-version-never-changes,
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
/// which runs only once the schema is read and accepted
/// (a-released-schema-version-never-changes,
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
