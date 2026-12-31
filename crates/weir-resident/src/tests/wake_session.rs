//! What a resident of the computer has of the user's session and never of its
//! waker: the folders of its programs, and the XDG folders (resident-wake).

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::path::Path;

use crate::wake::given;
use crate::wake::manager::{path_in_launchd, says_path_in_systemd};
use crate::wake::session::{fixed_path, is_linked, is_xdg, path_of, Runs};

#[test]
fn the_fixed_path_is_the_one_that_the_spec_names() {
    let systems = "/run/wrappers/bin:/run/current-system/sw/bin:\
        /nix/var/nix/profiles/default/bin:/opt/homebrew/bin:/opt/homebrew/sbin:\
        /home/linuxbrew/.linuxbrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin";
    assert_eq!(path_of(None), systems);
    let users = "/home/someone/.local/bin:/home/someone/.nix-profile/bin:\
        /home/someone/.local/state/nix/profile/bin:/etc/profiles/per-user/someone/bin";
    let of_someone = path_of(Some((Path::new("/home/someone"), "someone")));
    assert_eq!(of_someone, format!("{users}:{systems}").as_str());
}

#[test]
fn a_home_of_the_wakers_run_adds_no_folder_of_programs() {
    let whole = BTreeMap::from([("HOME".into(), OsString::from("/a/checkout/home"))]);
    let given = given(&whole, &[]);
    assert_eq!(given[OsStr::new("HOME")], "/a/checkout/home");
    assert_eq!(given[OsStr::new("PATH")], fixed_path());
    let path = given[OsStr::new("PATH")].to_string_lossy();
    assert!(!path.contains("/a/checkout"), "{path}");
}

#[test]
fn the_sessions_own_path_is_read_and_an_empty_one_says_none() {
    let printed = |line: &str| {
        format!("gui/7 = {{\n\tenvironment = {{\n\t\tA => b\n{line}\t}}\n\n\tpart = {{\n\t\tPATH => /no\n\t}}\n}}\n")
    };
    let said = path_in_launchd(&printed("\t\tPATH => /a b/bin:/bin\n"));
    assert_eq!(said.as_deref(), Some("/a b/bin:/bin"));
    assert_eq!(path_in_launchd(&printed("\t\tPATH => \n")), None);
    assert_eq!(path_in_launchd(&printed("")), None);

    assert!(says_path_in_systemd("LANG=C\nPATH=$'/a b/bin'\n"));
    for none in ["LANG=C\n", "PATH=\n", "MANPATH=/a\n"] {
        assert!(!says_path_in_systemd(none), "{none}");
    }
}

#[test]
fn a_variable_of_an_xdg_folder_is_known_by_its_name() {
    for folder in ["XDG_CONFIG_HOME", "XDG_DATA_DIRS", "XDG_RUNTIME_DIR"] {
        assert!(is_xdg(OsStr::new(folder)), "{folder}");
    }
    for other in ["XDG_SESSION_ID", "XDG_HOME", "HOME", "TOOL_XDG_DATA_HOME"] {
        assert!(!is_xdg(OsStr::new(other)), "{other}");
    }
}

#[test]
fn a_folder_of_a_run_is_a_temporary_one_or_a_linked_worktree() {
    let scratch = tempfile::tempdir().unwrap();
    let at = scratch.path();
    let run = Runs::of(Some(at.as_os_str()), None);
    // The folder need not stand yet.
    for held in [at.join("state"), "/tmp/a/run".into(), "/var/tmp/run".into()] {
        assert!(!run.hold_none_of(held.as_os_str()), "{}", held.display());
    }
    assert!(run.hold_none_of(OsStr::new("/home/someone/state")));
    assert!(run.hold_none_of(OsStr::new("/home/someone/share:/usr/share:")));

    // No text that is no whole path, and no list of which one part is a run's.
    let list = format!("/usr/share:{}", at.display());
    for refused in ["", ":", "state", "/home/someone/absent/../..", &list] {
        assert!(!run.hold_none_of(OsStr::new(refused)), "{refused}");
    }
}

#[test]
fn a_linked_worktree_is_told_from_any_other_checkout() {
    let folder = tempfile::tempdir().unwrap();
    let at = folder.path();
    let of = |name: &str, git: &str| {
        let checkout = at.join(name);
        std::fs::create_dir(&checkout).unwrap();
        std::fs::write(checkout.join(".git"), git).unwrap();
        checkout
    };
    assert!(is_linked(&of("a", "gitdir: /a/tool.git/worktrees/a\n")));
    // A submodule, a file of another kind, a user's own checkout and none.
    assert!(!is_linked(&of("b", "gitdir: ../.git/modules/b\n")));
    assert!(!is_linked(&of("c", "worktrees")));
    std::fs::create_dir_all(at.join("d/.git/worktrees")).unwrap();
    assert!(!is_linked(&at.join("d")));
    assert!(!is_linked(at));
}

#[cfg(target_os = "macos")]
mod launchd {
    use std::os::unix::fs::PermissionsExt as _;
    use std::time::Duration;

    use super::*;
    use crate::wake::manager::Programs;
    use crate::wake::{woken, Children, Serves, Wake};

    /// The text of the job that a wake from a run with a `PATH` of its own
    /// hands to a script that stands in for launchctl, which shows `held` as
    /// the variables of the user's session.
    fn job(held: &str) -> String {
        let folder = tempfile::tempdir().unwrap();
        let at = folder.path();
        let script = at.join("launchctl");
        let text = format!(
            r#"#!/bin/sh
at="${{0%/*}}"
case "$1 $2" in
  "print "*weir-resident*) exit 113 ;;
  "print "*) printf 'gui/7 = {{\n\tenvironment = {{\n{held}\t}}\n}}\n' ;;
  "bootstrap "*) /bin/cp "$3" "$at/job" ;;
  "kickstart "*) echo "$PPID" ;;
esac
"#
        );
        std::fs::write(&script, text).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o700)).unwrap();
        std::fs::create_dir(at.join("state")).unwrap();
        let programs = Programs {
            launchctl: Box::leak(script.to_str().unwrap().into()),
            systemd_run: "false",
            systemctl: "false",
            // A Mac can take seconds to start a script that it has not run
            // before.
            ask: Duration::from_secs(60),
            wake: Duration::from_secs(300),
        };
        let wake = Wake {
            name: "tool host",
            program: Path::new("/bin/sh"),
            args: &[],
            state: &at.join("state"),
            log: Path::new("log"),
            needs: &["PATH"],
            serves: Serves::Computer,
            children: Children::EndWithIt,
        };
        let whole = [("PATH".into(), "/a/checkout/bin:/usr/bin".into())];
        woken(&wake, whole, Some(programs)).unwrap();
        std::fs::read_to_string(at.join("job")).unwrap()
    }

    #[test]
    fn a_job_holds_the_path_of_the_users_session_or_the_fixed_one() {
        let fixed = fixed_path().into_string().unwrap();
        for (held, path) in [
            (r"\t\tPATH => /session/bin:/bin\n", "/session/bin:/bin"),
            (r"\t\tANOTHER => /session/bin\n", &fixed),
        ] {
            let job = job(held);
            let holds = format!("<key>PATH</key><string>{path}</string>");
            assert!(job.contains(&holds), "{holds} in {job}");
            assert!(!job.contains("/a/checkout"), "{job}");
        }
    }
}
