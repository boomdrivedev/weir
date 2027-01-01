//! A resident may hold many files open, however low the limit of what started
//! it (resident-ends). The test binary runs again as the resident, from a shell
//! that sets launchd's limit.

use std::path::PathBuf;
use std::process::{Command, Stdio};

use weir_resident::run::Run;
use weir_resident::tasks::Clock;

/// The variable that names the resident's scratch folder.
const FOLDER: &str = "WEIR_RESIDENT_TEST_FILES";

/// The test that the test binary runs as the resident.
const RESIDENT: &str = "files::a_resident";

#[test]
fn a_run_raises_the_limit_of_open_files_that_launchd_gives() {
    let folder = tempfile::tempdir().unwrap();
    let ended = Command::new("/bin/sh")
        .args(["-c", "ulimit -Sn 256; exec \"$0\" \"$@\""])
        .arg(std::env::current_exe().unwrap())
        .args(["--exact", RESIDENT, "--ignored", "--test-threads=1", "-q"])
        .env(FOLDER, folder.path())
        .stdout(Stdio::null())
        .status()
        .unwrap();
    assert!(ended.success(), "{ended}");
    let limit = std::fs::read_to_string(folder.path().join("limit")).unwrap();
    let mut limits = limit
        .split_whitespace()
        .map(|limit| limit.parse().unwrap_or(u64::MAX));
    let (soft, hard) = (limits.next().unwrap(), limits.next().unwrap());
    assert_eq!(soft, hard.min(65_536), "{limit}");
}

#[test]
#[ignore = "a helper of the test above, run by it alone"]
fn a_resident() {
    let Some(folder) = std::env::var_os(FOLDER).map(PathBuf::from) else {
        return;
    };
    let log = Box::new(std::io::sink());
    let _run = Run::start(&folder, "tool host", "0.1.0", Clock::system(), log).unwrap();
    // A child has the limits of the process that started it.
    let limits = Command::new("/bin/sh")
        .args(["-c", "ulimit -Sn; ulimit -Hn"])
        .output()
        .unwrap();
    std::fs::write(folder.join("limit"), limits.stdout).unwrap();
}
