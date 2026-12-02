//! A synchronous call of the core runs its child on the resident's edge,
//! through the seam `Run` (resident-children).

use std::process::Command;

use weir_resident::children::{record, Call, Run};
use weir_resident::kit::{self, Setup};

use crate::support::this;

#[test]
fn a_core_call_runs_its_child_on_the_edge() {
    kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        let folder = children.folder().to_path_buf();
        let (version, held) = kit
            .tasks()
            .core(move || {
                let mut git = Command::new("git");
                git.arg("--version");
                let version = Run::output(&children, Call::new("git", git)).unwrap();
                let mut own = Command::new("sh");
                own.args(["-c", "cat \"$0/$$\"", &folder.display().to_string()]);
                let held = Run::output(&children, Call::new("git", own)).unwrap();
                (version, held)
            })
            .await;
        assert!(
            version.status.is_some_and(|status| status.success()),
            "{version:?}"
        );
        let said = String::from_utf8(version.stdout).unwrap();
        assert!(said.starts_with("git version"), "{said}");
        let held = String::from_utf8(held.stdout).unwrap();
        assert_eq!(held.into_bytes(), record::bytes(this(), "git"));
    });
}
