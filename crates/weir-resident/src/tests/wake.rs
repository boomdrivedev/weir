//! What a woken resident is given of its waker's environment, what its
//! service manager is given of it, and its start where none takes it
//! (resident-wake).

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::path::Path;

use crate::wake::manager::{label, literal, pid_of, plist, Job, Programs};
use crate::wake::{given, no_key, woken, words, Held, Serves, Wake};

/// The environment of the pairs `pairs`.
fn environment(pairs: &[(&str, &str)]) -> Vec<(OsString, OsString)> {
    pairs
        .iter()
        .map(|(name, value)| (name.into(), value.into()))
        .collect()
}

#[test]
fn a_resident_of_the_computer_is_given_what_it_needs_and_nothing_else() {
    let needed = [
        ("HOME", "/home/someone"),
        ("LANG", "en_US.UTF-8"),
        ("PATH", "/usr/bin:/bin"),
        ("TMPDIR", "/tmp/someone"),
        ("TOOL_CLOUD", "https://cloud.example"),
        ("USER", "someone"),
        ("XDG_RUNTIME_DIR", "/run/user/7"),
        ("XDG_STATE_HOME", "/home/someone/state"),
    ];
    let mut whole = environment(&needed);
    whole.extend(environment(&[
        ("ANOTHER_TOOLS_PORT", "4242"),
        ("A_RUNS_MARK", "run-7"),
        ("CI", "true"),
        ("PATHS", "/elsewhere"),
        ("SERVICE_API_KEY", "a made-up key"),
        (crate::children::OWNER, "1:2:/a/folder"),
    ]));
    assert_eq!(
        given(whole, &["TOOL_CLOUD", "TOOL_ABSENT"]),
        BTreeMap::from_iter(environment(&needed))
    );
}

/// What the two texts of a job's file hold: a program with arguments that its
/// form must escape, and one variable.
fn job_file(value: &str) -> Result<String, String> {
    plist(
        "weir-resident.tool-host.1",
        &Job {
            program: Path::new("/bin/tool"),
            args: &[OsStr::new("a <b> & $HOME")],
            given: &BTreeMap::from_iter(environment(&[("TOOL_CONFIG", value)])),
            folder: Path::new("/home/someone"),
            log: Path::new("/state/log"),
        },
    )
}

#[test]
fn a_job_starts_only_as_it_is_asked_and_holds_each_text_whole() {
    let file = job_file("/a/b&c").unwrap();
    for held in [
        "<key>Label</key><string>weir-resident.tool-host.1</string>",
        "<array><string>/bin/tool</string><string>a &lt;b&gt; &amp; $HOME</string></array>",
        "<dict><key>TOOL_CONFIG</key><string>/a/b&amp;c</string></dict>",
        "<key>WorkingDirectory</key><string>/home/someone</string>",
        "<key>StandardOutPath</key><string>/state/log</string>",
    ] {
        assert!(file.contains(held), "{held} in {file}");
    }
    for starts in ["RunAtLoad", "KeepAlive", "StartInterval", "WatchPaths"] {
        assert!(!file.contains(starts), "{file}");
    }
    let refused = job_file("a\u{1}b").unwrap_err();
    assert!(refused.contains("TOOL_CONFIG"), "{refused}");
}

#[test]
fn a_label_is_one_for_each_tool_and_state_folder() {
    let one = label("tool host", Path::new("/state/tool"));
    assert_eq!(one, label("tool host", Path::new("/state/tool")));
    assert!(one.starts_with("weir-resident.tool-host."), "{one}");
    assert_ne!(one, label("tool host", Path::new("/state/tool2")));
    assert_ne!(one, label("another host", Path::new("/state/tool")));
}

#[test]
fn a_jobs_process_id_is_its_own_and_not_that_of_a_part() {
    let runs = "gui/7/job = {\n\tstate = running\n\tpid = 4242\n}\n";
    let ended = "gui/7/job = {\n\tstate = not running\n\tpart = {\n\t\tpid = 7\n\t}\n}\n";
    assert_eq!(pid_of(runs), Some(4242));
    assert_eq!(pid_of(ended), None);
}

#[test]
fn an_argument_for_systemd_names_no_variable() {
    assert_eq!(literal(OsStr::new("a $HOME $$")), "a $$HOME $$$$");
    assert_eq!(literal(OsStr::new("plain")), "plain");
}

#[test]
fn a_key_that_the_tool_names_is_refused_and_not_said() {
    let key = format!("ghp_{}", "a1B2".repeat(9));
    let given = BTreeMap::from_iter(environment(&[
        ("TOOL_CLOUD", "https://cloud.example"),
        ("TOOL_CONFIG", "/home/someone/tool.toml"),
        ("TOOL_KEY", &key),
    ]));
    no_key(&given, &["TOOL_CLOUD", "TOOL_CONFIG", "TOOL_ABSENT"]).unwrap();
    let refused = no_key(&given, &["TOOL_CLOUD", "TOOL_KEY"]).unwrap_err();
    let refused = refused.to_string();
    assert!(refused.contains("TOOL_KEY"), "{refused}");
    assert!(!refused.contains(&key), "{refused}");
}

#[test]
fn a_resident_that_no_service_manager_takes_starts_and_says_so() {
    let state = tempfile::tempdir().unwrap();
    let absent = Programs {
        launchctl: "/absent/launchctl",
        systemd_run: "/absent/systemd-run",
        systemctl: "/absent/systemctl",
    };
    let mut started = woken(
        &Wake {
            name: "tool host",
            program: Path::new("/bin/sh"),
            args: &[OsStr::new("-c"), OsStr::new("echo started")],
            state: state.path(),
            log: Path::new("log"),
            needs: &[],
            serves: Serves::Computer,
        },
        absent,
    )
    .unwrap();
    let Held::NoManager(why) = started.held() else {
        panic!("{}", started.held());
    };
    assert!(
        why.contains("/absent/") || why == "no service manager of the user runs",
        "{why}"
    );
    while started.runs().unwrap() {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let log = std::fs::read_to_string(state.path().join("log")).unwrap();
    assert_eq!(log.matches("woken by").count(), 1, "{log}");
    assert!(log.ends_with("\nstarted\n"), "{log}");
}

#[test]
fn the_logs_words_name_each_variable_and_no_value() {
    let given = environment(&[("SERVICE_API_KEY", "a made-up key"), ("HOME", "/home/x")]);
    assert_eq!(
        words("tool", &BTreeMap::from_iter(given)),
        "woken by tool, given HOME, SERVICE_API_KEY"
    );
}
