//! What a woken resident is given of its waker's environment
//! (resident-wake).

use std::collections::BTreeMap;
use std::ffi::OsString;

use crate::wake::given;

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
