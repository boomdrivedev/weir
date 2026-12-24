//! `weir import signals`, run as a host runs it: the example `weir`, its
//! standard output read as import lines and its standard error as what it
//! could not carry (an-import-is-written-by-the-import-operation-alone).

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use super::weir_program;

use weir_adapters::signals_folder;
use weir_capture::{read_import_line, CameIn};

fn weir(args: &[&str]) -> Output {
    Command::new(weir_program())
        .args(args)
        .output()
        .expect("the weir binary runs")
}

fn path(path: &Path) -> &str {
    path.to_str().expect("a UTF-8 path")
}

fn import(root: &Path) -> Output {
    weir(&["import", "signals", path(root)])
}

fn stdout_lines(output: &Output) -> Vec<String> {
    String::from_utf8(output.stdout.clone())
        .expect("standard output is UTF-8")
        .lines()
        .map(str::to_string)
        .collect()
}

fn stderr_lines(output: &Output) -> Vec<String> {
    String::from_utf8(output.stderr.clone())
        .expect("standard error is UTF-8")
        .lines()
        .map(str::to_string)
        .collect()
}

fn write(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn capture_md(day: u8) -> String {
    format!(
        "---\nsource: session\nat: 2026-10-0{day}T10:00:00Z\nraw: host-a:~/raw/{day}.jsonl\n---\n\n\
         # The capture of day {day}\n"
    )
}

fn signal_md(kind: &str) -> String {
    format!(
        "---\nkind: {kind}\nwho: design-agent\nsubject: [a, b]\n---\n\nIt is so.\n\n\
         > \"the words\" — 10:00:00Z\n"
    )
}

/// A body of `count` whole captures, `2026-10-0<n>-capture`, each with one
/// signal, and a moves file routing the first one's.
fn body(count: u8) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for day in 1..=count {
        let capture = format!("signals/2026-10-0{day}-capture");
        write(
            dir.path(),
            &format!("{capture}/capture.md"),
            &capture_md(day),
        );
        write(
            dir.path(),
            &format!("{capture}/01-said.md"),
            &signal_md("ask"),
        );
    }
    write(dir.path(), "signals/README.md", "# Signals\n");
    write(
        dir.path(),
        "moves.rec",
        "%rec: Move\n\nSignal: 2026-10-01-capture/01-said\nMove: route\nTarget: unit/x\n\
         Date: 2026-10-02\nBy: planner\n",
    );
    dir
}

#[test]
fn a_body_imported() {
    let root = body(3);
    let output = import(root.path());
    assert_eq!(output.status.code(), Some(0), "{:?}", stderr_lines(&output));
    let lines = stdout_lines(&output);
    assert_eq!(lines.len(), 3);
    for (n, line) in lines.iter().enumerate() {
        let read = read_import_line(line).expect(line);
        assert_eq!(
            read.capture.key.as_str(),
            format!("2026-10-0{}-capture", n + 1)
        );
        assert_eq!(read.came_in, CameIn::Import(signals_folder::BODY.into()));
        assert_eq!(read.signals.len(), 1);
    }
    let first = read_import_line(&lines[0]).unwrap();
    assert_eq!(first.moves.len(), 1);
    assert_eq!(first.moves[0].word, "route");
    assert!(
        stderr_lines(&output).is_empty(),
        "{:?}",
        stderr_lines(&output)
    );
    let files: Vec<_> = fs::read_dir(root.path()).unwrap().collect();
    assert_eq!(files.len(), 2, "nothing written beside the body");
}
