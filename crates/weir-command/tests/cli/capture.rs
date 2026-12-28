//! `weir capture folder` and `weir capture meeting`, run as a host runs
//! any adapter: the example `weir`, its standard output read as the
//! contract's lines
//! (the-built-in-adapters-speak-the-contract-like-any-adapter).

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use super::weir_program;

use weir_capture::declaration::CAPTURE_TRIGGER;
use weir_capture::{content_hash, read_line, Completion, Line};

fn weir(args: &[&str]) -> Output {
    Command::new(weir_program())
        .args(args)
        .output()
        .expect("the weir binary runs")
}

fn path(path: &Path) -> &str {
    path.to_str().expect("a UTF-8 path")
}

fn stdout_lines(output: &Output) -> Vec<String> {
    String::from_utf8(output.stdout.clone())
        .expect("standard output is UTF-8")
        .lines()
        .map(str::to_string)
        .collect()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("standard error is UTF-8")
}

/// A folder named `name` in a temporary directory, holding `files`.
fn folder(name: &str, files: &[(&str, &[u8])]) -> (tempfile::TempDir, std::path::PathBuf) {
    let top = tempfile::tempdir().unwrap();
    let dir = top.path().join(name);
    fs::create_dir(&dir).unwrap();
    for (file, bytes) in files {
        fs::write(dir.join(file), bytes).unwrap();
    }
    (top, dir)
}

#[test]
fn the_folder_drop_through_the_command() {
    let (_top, dir) = folder("drop", &[("a.txt", b"a"), ("b.txt", b"b")]);
    let raw = tempfile::tempdir().unwrap();
    let output = weir(&[
        "capture",
        "folder",
        path(&dir),
        "--raw-dir",
        path(raw.path()),
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines: Vec<Line> = stdout_lines(&output)
        .iter()
        .map(|line| read_line(line).expect(line))
        .collect();
    assert_eq!(lines.len(), 3);
    assert!(matches!(lines[0], Line::Offer(_)));
    assert!(matches!(lines[1], Line::Offer(_)));
    assert_eq!(
        lines[2],
        Line::Done(Completion {
            listed: 2,
            failed: vec![],
            not_taken: vec![],
        })
    );
}

/// An event's number changes nothing of a run of an adapter that does not
/// read it (a-channels-move-runs-each-source-that-reads-it-within-a-minute).
#[test]
fn the_folder_drop_handed_the_number_of_a_trigger() {
    let (_top, dir) = folder("drop", &[("a.txt", b"a"), ("b.txt", b"b")]);
    let run = |trigger: Option<&str>| {
        let raw = tempfile::tempdir().unwrap();
        let mut command = Command::new(weir_program());
        command
            .args(["capture", "folder", path(&dir), "--raw-dir"])
            .arg(raw.path())
            .env_remove(CAPTURE_TRIGGER);
        if let Some(trigger) = trigger {
            command.env(CAPTURE_TRIGGER, trigger);
        }
        let output = command.output().expect("the weir binary runs");
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        stdout_lines(&output)
    };
    let handed = run(Some("4190"));
    assert_eq!(handed.len(), 3, "{handed:?}");
    assert_eq!(handed, run(None));
}

#[test]
fn the_meeting_file_through_the_command() {
    let (_top, dir) = folder("calls", &[("standup.vtt", b"WEBVTT\n")]);
    let raw = tempfile::tempdir().unwrap();
    let output = weir(&[
        "capture",
        "meeting",
        path(&dir.join("standup.vtt")),
        "--raw-dir",
        path(raw.path()),
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout_lines(&output);
    let Ok(Line::Offer(offer)) = read_line(&lines[0]) else {
        panic!("not an offer: {lines:?}");
    };
    assert_eq!(
        offer.key.as_str(),
        format!("meeting/file/{}", content_hash(b"WEBVTT\n"))
    );
    assert_eq!(lines[1], r#"{"done":{"listed":1,"failed":[]}}"#);
}
