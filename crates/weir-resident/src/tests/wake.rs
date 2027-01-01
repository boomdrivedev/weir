//! What a woken resident is given of its waker's environment, what its
//! service manager is given of it, and what it does where there is none or it
//! refuses
//! (resident-wake).

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use crate::children::sweep::{Processes as _, Running, Started};
use crate::wake::manager::{
    goes, label, listens, literal, looked, plist, runs, set_in_launchd, set_in_systemd, standing,
    unit, Job, Programs, Service, Stands, Unstarted, SYSTEM,
};
use crate::wake::session::fixed_path;
use crate::wake::{given, no_key, temporary, woken, words, Children, Held, Serves, Unwoken, Wake};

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
        ("TOOL_CLOUD", "https://cloud.example"),
        ("USER", "someone"),
        ("XDG_STATE_HOME", "/home/someone/state"),
    ];
    let mut whole = environment(&needed);
    whole.extend(environment(&[
        ("ANOTHER_TOOLS_PORT", "4242"),
        ("A_RUNS_MARK", "run-7"),
        ("CI", "true"),
        ("PATH", "/a/checkout/bin:/usr/bin"),
        ("PATHS", "/elsewhere"),
        ("SERVICE_API_KEY", "a made-up key"),
        ("TMPDIR", "/scratch/of/the/run"),
        ("XDG_CONFIG_HOME", "/home/someone/config"),
        (crate::children::OWNER, "1:2:/a/folder"),
    ]));
    let mut held = BTreeMap::from_iter(environment(&needed));
    held.extend(temporary().map(|folder| ("TMPDIR".into(), folder)));
    held.insert("PATH".into(), fixed_path());
    let needs = [
        "TOOL_CLOUD",
        "TOOL_ABSENT",
        "TMPDIR",
        "PATH",
        "XDG_STATE_HOME",
    ];
    let mut given = given(&BTreeMap::from_iter(whole), &needs);
    // The system's own, where this computer has it.
    given.remove(OsStr::new("XDG_RUNTIME_DIR"));
    assert_eq!(given, held);
}

#[cfg(target_os = "macos")]
#[test]
fn a_residents_temporary_folder_is_the_users_own() {
    let folder = temporary().expect("macOS gives each user one");
    assert!(Path::new(&folder).is_dir(), "{folder:?}");
}

/// What the two texts of a job's file hold: a program with arguments that its
/// form must escape, and one variable.
fn job_file(value: &str) -> Result<String, String> {
    of_a_job(value, Children::EndWithIt, plist)
}

/// What `form` makes of a job with one variable of the value `value`, whose
/// children end as `children` says.
fn of_a_job<T>(value: &str, children: Children, form: impl Fn(&str, &Job) -> T) -> T {
    form(
        "weir-resident.tool-host.1",
        &Job {
            program: Path::new("/bin/tool"),
            args: &[OsStr::new("a <b> & $HOME")],
            given: &BTreeMap::from_iter(environment(&[("TOOL_CONFIG", value)])),
            folder: Path::new("/home/someone"),
            log: Path::new("/state/log"),
            children,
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
        "<key>LaunchOnlyOnce</key><true/>",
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
fn a_tool_says_whether_its_residents_children_outlive_it() {
    for (children, abandons, mode) in [
        (Children::EndWithIt, "<false/>", "control-group"),
        (Children::OutliveIt, "<true/>", "process"),
    ] {
        let file = of_a_job("/a", children, plist).unwrap();
        let held = format!("<key>AbandonProcessGroup</key>{abandons}");
        assert!(file.contains(&held), "{file}");
        let args = of_a_job("/a", children, unit);
        let held = OsString::from(format!("--property=KillMode={mode}"));
        assert!(args.contains(&held), "{args:?}");
        // No argument holds a variable's value.
        assert!(args.contains(&"--setenv=TOOL_CONFIG".into()), "{args:?}");
    }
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
fn a_job_stands_as_its_own_lines_say_and_not_those_of_a_part() {
    let runs = "gui/7/job = {\n\tstate = running\n\tpid = 4242\n}\n";
    let ended = "gui/7/job = {\n\tstate = not running\n\tpart = {\n\t\tpid = 7\n\t}\n}\n";
    let ends = "gui/7/job = {\n\tstate = SIGTERMed\n\tpid = 4242\n}\n";
    assert_eq!(standing(runs), Stands::Runs(4242));
    assert_eq!(standing(ended), Stands::Idle);
    assert_eq!(standing(ends), Stands::Ends);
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
    no_key(&given, &["TOOL_CLOUD", "TOOL_CONFIG", "TOOL_ABSENT"], &[]).unwrap();
    let refused = no_key(&given, &["TOOL_CLOUD", "TOOL_KEY"], &[]).unwrap_err();
    let refused = refused.to_string();
    assert!(refused.contains("TOOL_KEY"), "{refused}");
    assert!(!refused.contains(&key), "{refused}");
}

/// The arguments with which a shell writes `started`.
fn echo() -> [&'static OsStr; 2] {
    ["-c", "echo started"].map(OsStr::new)
}

/// The wake of a resident that writes `started` where `args` say so, whose
/// state folder is `state`.
fn started_in<'a>(state: &'a Path, args: &'a [&'a OsStr]) -> Wake<'a> {
    Wake {
        name: "tool host",
        program: Path::new("/bin/sh"),
        args,
        state,
        log: Path::new("log"),
        needs: &[],
        serves: Serves::Computer,
        children: Children::EndWithIt,
    }
}

/// This process's environment, where a service manager of Linux listens in
/// the runtime folder `runtime`.
fn listened(runtime: &Path) -> (UnixListener, Vec<(OsString, OsString)>) {
    std::fs::create_dir(runtime.join("systemd")).unwrap();
    let listener = UnixListener::bind(runtime.join("systemd/private")).unwrap();
    let mut whole: Vec<_> = std::env::vars_os()
        .filter(|(name, _)| name != "XDG_RUNTIME_DIR")
        .collect();
    whole.push(("XDG_RUNTIME_DIR".into(), runtime.into()));
    (listener, whole)
}

#[test]
fn an_argument_or_a_value_of_any_form_of_key_is_refused() {
    let hexadecimal = "0a1b2c3d".repeat(5);
    let keys = [
        hexadecimal.clone(),
        format!("--token={hexadecimal}"),
        "https://someone:a-word@cloud.example/x".to_string(),
        format!("ghp_{}", "a1B2".repeat(9)),
    ];
    for key in &keys {
        let refused = no_key(&BTreeMap::new(), &[], &["host".as_ref(), key.as_ref()]);
        let refused = refused.unwrap_err().to_string();
        assert!(refused.contains("the argument 2"), "{refused}");
        let given = BTreeMap::from_iter(environment(&[("TOOL_KEY", key)]));
        let named = no_key(&given, &["TOOL_KEY"], &[]).unwrap_err().to_string();
        for words in [refused, named] {
            assert!(!words.contains(key), "{words}");
            assert!(!words.contains("a-word"), "{words}");
        }
    }
    let in_a_path = format!("--config=/a/{hexadecimal}/tool.toml");
    for plain in [
        "host",
        "--drive=1f0e9d8c-7b6a-5f4e-8d3c-2b1a0f9e8d7c",
        "https://cloud.example:8443/a@b",
        "https://someone@cloud.example",
        &in_a_path,
    ] {
        let passed = no_key(&BTreeMap::new(), &[], &[plain.as_ref()]);
        assert!(passed.is_ok(), "{plain}: {passed:?}");
    }
}

#[test]
fn a_resident_of_a_user_with_no_service_manager_starts_and_says_so() {
    let state = tempfile::tempdir().unwrap();
    let mut started = woken(
        &started_in(state.path(), &echo()),
        std::env::vars_os(),
        None,
    )
    .unwrap();
    let Held::NoManager(why) = started.held() else {
        panic!("{}", started.held());
    };
    assert_eq!(why, "no service manager of the user runs");
    while started.runs().unwrap() {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let log = std::fs::read_to_string(state.path().join("log")).unwrap();
    assert_eq!(log.matches("woken by").count(), 1, "{log}");
    assert!(log.ends_with("\nstarted\n"), "{log}");
}

/// Names the process `pid`, started at `start`, as a resident of the state
/// folder `state` that ends.
fn ends(state: &Path, pid: u32, start: u64) {
    std::fs::create_dir(state.join("resident")).unwrap();
    let text = format!("format: weir-ending/1\npid: {pid}\nstart: {start}\n");
    std::fs::write(state.join("resident/ending"), text).unwrap();
}

#[test]
fn a_wake_waits_for_the_end_of_a_resident_that_ends() {
    let state = tempfile::tempdir().unwrap();
    // It runs until its input closes.
    let mut earlier = Command::new("/bin/cat")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let pid = earlier.id();
    let Started::At(start) = Running.started(pid) else {
        panic!("its start does not read");
    };
    ends(state.path(), pid, start);
    let ended = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(300));
        earlier.wait().unwrap();
    });
    let mut started = woken(
        &started_in(state.path(), &echo()),
        std::env::vars_os(),
        None,
    )
    .unwrap();
    assert_eq!(Running.started(pid), Started::Gone, "it was not waited for");
    ended.join().unwrap();
    while started.runs().unwrap() {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

#[test]
fn a_wake_waits_for_no_process_that_got_an_ended_residents_number() {
    let state = tempfile::tempdir().unwrap();
    // This process runs on, and did not start at the epoch.
    ends(state.path(), std::process::id(), 0);
    let mut started = woken(
        &started_in(state.path(), &echo()),
        std::env::vars_os(),
        None,
    )
    .unwrap();
    while started.runs().unwrap() {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

#[test]
fn a_service_manager_that_refuses_has_no_resident_start() {
    let state = tempfile::tempdir().unwrap();
    let runtime = tempfile::tempdir().unwrap();
    let (_listener, whole) = listened(runtime.path());
    // One that a killed wake left.
    std::fs::create_dir(state.path().join("resident")).unwrap();
    let job = state.path().join("resident/wake.plist");
    std::fs::write(&job, "a variable's value").unwrap();
    // `false` stands in for a manager's program that refuses each ask.
    let refuses = Programs {
        launchctl: "false",
        systemd_run: "false",
        systemctl: "false",
        ..SYSTEM
    };
    let refused = woken(&started_in(state.path(), &echo()), whole, Some(refuses)).unwrap_err();
    let Unwoken::Refused(why) = &refused else {
        panic!("{refused}");
    };
    assert!(why.contains("false ended with"), "{why}");
    assert!(!job.exists(), "its file is left");
    let log = std::fs::read_to_string(state.path().join("log")).unwrap();
    assert!(!log.contains("\nstarted\n"), "{log}");
    // A line that says who wakes it is followed by why it did not start.
    let woken = log.matches("woken by").count();
    let not = log.matches("started no resident: ").count();
    assert_eq!(woken, not, "{log}");
}

#[test]
fn a_sandbox_that_hides_the_service_managers_socket_has_no_resident_start() {
    let state = tempfile::tempdir().unwrap();
    let runtime = tempfile::tempdir().unwrap();
    let missing = listens(Some(runtime.path()));
    assert!(matches!(missing, Err(Unstarted::Absent(_))), "{missing:?}");

    // The sandbox lays `/dev/null` over the socket. A link gives the same file
    // to the one that connects, and needs no mount.
    let (listener, whole) = listened(runtime.path());
    drop(listener);
    let socket = runtime.path().join("systemd/private");
    std::fs::remove_file(&socket).unwrap();
    std::os::unix::fs::symlink("/dev/null", &socket).unwrap();
    let hidden = listens(Some(runtime.path()));
    assert!(matches!(hidden, Err(Unstarted::Refused(_))), "{hidden:?}");

    // launchd's own program refuses on a Mac.
    let programs = Programs {
        launchctl: "false",
        systemd_run: "true",
        systemctl: "true",
        ..SYSTEM
    };
    let refused = woken(&started_in(state.path(), &echo()), whole, Some(programs)).unwrap_err();
    assert!(matches!(refused, Unwoken::Refused(_)), "{refused}");
    let log = std::fs::read_to_string(state.path().join("log")).unwrap();
    assert!(!log.contains("\nstarted\n"), "{log}");
    assert!(!log.starts_with("started\n"), "{log}");
}

/// launchctl's words where launchd does not let a process take a job away.
const STAYS: &str = "1: Operation not permitted";

/// launchctl's words where launchd takes a job away and is not done yet.
const GOES: &str = "36: Operation now in progress";

#[test]
fn a_job_stays_only_where_launchd_refuses_to_take_it_away() {
    let refused = |why: &str| Ok(Err(format!("launchctl ended with exit status: {why}")));
    assert!(goes(&Ok(Ok(String::new()))));
    assert!(goes(&refused(GOES)));
    assert!(goes(&Err(late())));
    assert!(!goes(&refused(STAYS)));
}

/// An ask that did not end in time.
fn late() -> Unstarted {
    Unstarted::Failed(std::io::ErrorKind::TimedOut.into())
}

#[test]
fn a_look_that_does_not_end_in_time_is_asked_once_more() {
    let asks = |answers: Vec<Result<u32, Unstarted>>| {
        let mut answers = answers.into_iter();
        let answer = looked(|| answers.next().expect("one look too many"));
        (answer, answers.len())
    };
    let (answer, left) = asks(vec![Err(late()), Ok(7)]);
    assert!(matches!(answer, Ok(7)), "{answer:?}");
    assert_eq!(left, 0);
    let (answer, left) = asks(vec![Err(late()), Err(late()), Ok(7)]);
    assert!(matches!(answer, Err(Unstarted::Failed(_))), "{answer:?}");
    assert_eq!(left, 1);
    // Any other answer stands.
    for first in [Ok(1), Err(Unstarted::Refused("no".to_string()))] {
        let (_, left) = asks(vec![first, Ok(7)]);
        assert_eq!(left, 1);
    }
}

/// The process id that a wake answers with where a script stands in for
/// launchctl, and how many loads of the job it was asked for. The last job
/// stands in the state `state` for `looks` looks at it, and launchctl fails
/// each ask to take it away in the words `kept`. A load is refused while that
/// job stands, and each load where `sandbox` says so, in the same words, as
/// launchd does. The process that the script names as the started one is this
/// test's.
#[cfg(target_os = "macos")]
fn loaded(state: &str, looks: usize, kept: &str, sandbox: bool) -> (Result<u32, Unwoken>, usize) {
    use std::os::unix::fs::PermissionsExt as _;
    let folder = tempfile::tempdir().unwrap();
    let script = folder.path().join("launchctl");
    // launchd shows a process of a job that ends, and none of one that has
    // ended: a job with a process that does not end is an answer to a wake.
    let pid = if state.starts_with("SIG") {
        r"\tpid = 1\n"
    } else {
        ""
    };
    let text = format!(
        r#"#!/bin/sh
at="${{0%/*}}"
seen=$(/usr/bin/wc -l < "$at/looks")
case "$1 $2" in
  "print gui/"*weir-resident*)
    echo look >> "$at/looks"
    [ "$seen" -lt {looks} ] || exit 113
    printf 'gui/7/job = {{\n\tstate = {state}\n{pid}}}\n' ;;
  "print "*weir-resident*) exit 113 ;;
  "bootout "*)
    echo "Boot-out failed: {kept}" >&2
    exit 1 ;;
  "bootstrap "*)
    echo load >> "$at/loads"
    if {sandbox} || [ "$seen" -lt {looks} ]; then
      echo "Bootstrap failed: 5: Input/output error" >&2
      exit 5
    fi ;;
  "kickstart "*) echo "$PPID" ;;
esac
"#
    );
    std::fs::write(&script, text).unwrap();
    std::fs::write(folder.path().join("looks"), "").unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o700)).unwrap();
    let programs = Programs {
        launchctl: Box::leak(script.to_str().unwrap().into()),
        systemd_run: "false",
        systemctl: "false",
        // A Mac can take seconds to start a script that it has not run before,
        // and these tests ask nothing about a slow answer.
        ask: Duration::from_secs(60),
        wake: Duration::from_secs(300),
    };
    let state = tempfile::tempdir().unwrap();
    let answer = woken(
        &started_in(state.path(), &echo()),
        std::env::vars_os(),
        Some(programs),
    );
    // The script makes the file at the first load.
    let loads = match std::fs::read_to_string(folder.path().join("loads")) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => 0,
        loads => loads.unwrap().lines().count(),
    };
    (answer.map(|woken| woken.pid()), loads)
}

#[test]
#[cfg(target_os = "macos")]
fn a_job_is_loaded_once_launchd_has_cleared_the_last_one() {
    // One ends already, and one is taken away by this wake's ask, which
    // launchctl fails while launchd is not done.
    for (state, kept) in [("SIGTERMed", STAYS), ("not running", GOES)] {
        let (woken, loads) = loaded(state, 4, kept, false);
        assert_eq!(loads, 1, "{state}: {woken:?}");
        // The process that ends is no answer.
        assert_eq!(woken.unwrap(), std::process::id());
    }
}

#[test]
#[cfg(target_os = "macos")]
fn a_job_that_launchd_refuses_with_none_to_clear_is_refused_for_good() {
    // None stands, one ends first, and one stays that this process may not
    // take away.
    for (state, looks) in [("", 0), ("SIGTERMed", 4), ("not running", usize::MAX >> 1)] {
        let (woken, loads) = loaded(state, looks, STAYS, true);
        let Err(Unwoken::Refused(why)) = &woken else {
            panic!("{state}: {loads} loads, {woken:?}");
        };
        assert!(why.contains("Input/output error"), "{why}");
        assert_eq!(loads, 1, "{state}");
    }
}

#[test]
fn a_resident_runs_where_its_service_manager_says_so() {
    let folder = tempfile::tempdir().unwrap();
    let given = BTreeMap::from_iter(std::env::vars_os());
    // `true` stands in for a systemctl that names no process, and `false` for
    // one that refuses.
    let programs = |systemctl| Programs {
        launchctl: "false",
        systemd_run: "false",
        systemctl,
        ..SYSTEM
    };
    let mut child = Command::new("/bin/cat")
        .stdin(Stdio::piped())
        .current_dir(folder.path())
        .spawn()
        .unwrap();
    let service = Service {
        pid: child.id(),
        name: "weir-resident.tool-host.1".to_string(),
    };
    // The process runs, which is what counts on a Mac. On Linux the service
    // manager's word counts, since the number may be of another process.
    let said = runs(&service, programs("true"), &given).unwrap();
    assert_eq!(said, cfg!(target_os = "macos"));
    child.wait().unwrap();
    assert!(!runs(&service, programs("true"), &given).unwrap());
    let unsaid = runs(&service, programs("false"), &given);
    assert_eq!(unsaid.is_err(), cfg!(target_os = "linux"), "{unsaid:?}");
}

#[test]
fn a_wake_whose_service_manager_stands_still_fails_and_leaves_no_resident() {
    let state = tempfile::tempdir().unwrap();
    let runtime = tempfile::tempdir().unwrap();
    let (_listener, whole) = listened(runtime.path());
    // It is a file of the tree: one that the test writes can still be open for
    // writing in a child of another test, and Linux then refuses to run it.
    let program = concat!(env!("CARGO_MANIFEST_DIR"), "/src/tests/stands_still.sh");
    let stands = Programs {
        launchctl: program,
        systemd_run: program,
        systemctl: program,
        ask: Duration::from_secs(1),
        ..SYSTEM
    };
    let failed = woken(&started_in(state.path(), &echo()), whole, Some(stands)).unwrap_err();
    assert!(matches!(failed, Unwoken::Failed(_)), "{failed}");
    assert!(
        failed.to_string().contains("did not end within"),
        "{failed}"
    );
    let log = std::fs::read_to_string(state.path().join("log")).unwrap();
    assert!(!log.contains("\nstarted\n"), "{log}");
}

#[test]
fn a_service_manager_that_cannot_be_asked_is_a_failure_and_no_resident_starts() {
    let state = tempfile::tempdir().unwrap();
    let runtime = tempfile::tempdir().unwrap();
    let (_listener, whole) = listened(runtime.path());
    let absent = Programs {
        launchctl: "/absent/launchctl",
        systemd_run: "/absent/systemd-run",
        systemctl: "/absent/systemctl",
        ..SYSTEM
    };
    let failed = woken(&started_in(state.path(), &echo()), whole, Some(absent)).unwrap_err();
    assert!(matches!(failed, Unwoken::Failed(_)), "{failed}");
    assert!(failed.to_string().contains("/absent/"), "{failed}");
    let log = std::fs::read_to_string(state.path().join("log")).unwrap();
    assert!(!log.contains("started"), "{log}");
}

#[test]
fn the_logs_words_name_each_variable_and_no_value() {
    let given = BTreeMap::from_iter(environment(&[
        ("SERVICE_API_KEY", "a made-up key"),
        ("HOME", "/home/x"),
    ]));
    assert_eq!(
        words("tool", &given, &[]),
        "woken by tool, given HOME, SERVICE_API_KEY"
    );
    let adds = ["HOME", "SSH_AUTH_SOCK"].map(str::to_string);
    assert_eq!(
        words("tool", &given, &adds),
        "woken by tool, given HOME, SERVICE_API_KEY, and by the service manager SSH_AUTH_SOCK"
    );
}

#[test]
fn the_service_managers_own_variables_are_read_by_their_names() {
    let printed = "gui/7 = {\n\ttype = login\n\tenvironment = {\n\t\tPATH => /bin\n\t\tA_KEY => a b => c\n\t}\n\n\tservices = {\n\t\tNOT => one\n\t}\n}\n";
    assert_eq!(set_in_launchd(printed), ["PATH", "A_KEY"]);
    assert_eq!(set_in_launchd("gui/7 = {\n}\n"), [""; 0]);
    let printed = "LANG=C\nA_KEY=$'a\\nb=c'\nno variable\n";
    assert_eq!(set_in_systemd(printed), ["LANG", "A_KEY"]);
}
