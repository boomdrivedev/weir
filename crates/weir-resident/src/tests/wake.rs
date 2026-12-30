//! What a woken resident is given of its waker's environment, and whether
//! it is in its scope (resident-wake).

use std::collections::BTreeMap;
use std::ffi::OsString;

use crate::wake::{given, in_scope, words};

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

#[test]
fn a_process_is_in_a_scope_only_where_its_cgroup_is_the_scopes_own() {
    let unit = "weir-resident-1.scope";
    let app = "/user.slice/user-7.slice/user@7.service/app.slice";
    let cases = [
        (format!("0::{app}/{unit}\n"), true),
        (format!("1:name=systemd:{app}/{unit}\n0::/\n"), true),
        (format!("0::{app}/weir-resident-12.scope\n"), false),
        (format!("0::{app}/a-weir-resident-1.scope\n"), false),
        (format!("0::{app}/{unit}/within\n"), false),
        ("0::/\n".to_string(), false),
        (String::new(), false),
    ];
    for (cgroup, held) in cases {
        assert_eq!(in_scope(&cgroup, unit), held, "{cgroup}");
    }
}

#[test]
fn the_logs_words_name_each_variable_and_no_value() {
    let given = environment(&[("SERVICE_API_KEY", "a made-up key"), ("HOME", "/home/x")]);
    assert_eq!(
        words("tool", &BTreeMap::from_iter(given)),
        "woken by tool, given HOME, SERVICE_API_KEY"
    );
}
