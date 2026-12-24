//! A child's record, the sweep's end for each record, and the count of
//! the groups held, as units: the sweep reads the facts of each process
//! through a fake of its seam, and the count follows pids that no process
//! holds (resident-children).

use std::collections::BTreeMap;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::children::record::{bytes, read, Owner, Record, FORMAT};
use crate::children::sweep::{fate, of_another_parent, Fate, Processes, Running, Started};

/// 2026-01-01T00:00:00Z, in seconds since the epoch.
const NEW_YEAR: u64 = 1_767_225_600;

mod record {
    use super::*;

    #[test]
    fn holds_its_owner_its_start_and_its_word() {
        let owner = Owner {
            pid: 4242,
            start: NEW_YEAR,
        };
        let bytes = bytes(owner, "git");
        assert_eq!(
            String::from_utf8(bytes).unwrap(),
            format!("format: {FORMAT}\nowner: 4242\nowner-start: {NEW_YEAR}\nwhat: git\n")
        );
    }

    #[test]
    fn reads_back_as_written() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("4243");
        let owner = Owner {
            pid: 4242,
            start: NEW_YEAR,
        };
        std::fs::write(&file, bytes(owner, "git\nfetch")).unwrap();
        let written = std::fs::metadata(&file).unwrap().modified().unwrap();
        assert_eq!(
            read(&file).unwrap(),
            Record {
                owner,
                what: "git fetch".to_string(),
                written,
            }
        );
    }

    #[test]
    fn a_record_of_another_format_does_not_read() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("4243");
        std::fs::write(&file, "format: weir-child/2\nowner: 1\n").unwrap();
        let unread = read(&file).unwrap_err().to_string();
        assert!(unread.contains("weir-child/2"), "{unread}");
    }
}

mod sweep {
    use super::*;

    /// The facts of the processes: what the read of each pid answers, and
    /// that each other pid is gone.
    struct Facts(BTreeMap<u32, Started>);

    impl Processes for Facts {
        fn started(&self, pid: u32) -> Started {
            self.0.get(&pid).copied().unwrap_or(Started::Gone)
        }
    }

    /// The resident that sweeps.
    const ME: Owner = Owner {
        pid: 100,
        start: NEW_YEAR,
    };

    /// The owner of the records, which ran before the resident.
    const EARLIER: Owner = Owner {
        pid: 200,
        start: NEW_YEAR - 3600,
    };

    /// The child that the records name.
    const CHILD: u32 = 300;

    /// When each record was written.
    const WRITTEN: u64 = NEW_YEAR - 1800;

    /// The record of `CHILD`, owned by `owner`.
    fn record_of(owner: Owner) -> Record {
        Record {
            owner,
            what: "git".to_string(),
            written: UNIX_EPOCH + Duration::from_secs(WRITTEN),
        }
    }

    /// The facts of the processes `running`.
    fn facts(running: &[(u32, u64)]) -> Facts {
        Facts(
            running
                .iter()
                .map(|&(pid, start)| (pid, Started::At(start)))
                .collect(),
        )
    }

    /// The facts of the processes `running`, where `pid` does not read.
    fn unread(pid: u32, running: &[(u32, u64)]) -> Facts {
        let mut facts = facts(running);
        facts.0.insert(pid, Started::Unread);
        facts
    }

    #[test]
    fn kills_a_live_leftover_of_an_owner_that_ended() {
        let running = facts(&[(ME.pid, ME.start), (CHILD, WRITTEN)]);
        assert_eq!(fate(CHILD, &record_of(EARLIER), ME, &running), Fate::Kill);
        let reused = facts(&[(EARLIER.pid, NEW_YEAR), (CHILD, WRITTEN - 1)]);
        assert_eq!(fate(CHILD, &record_of(EARLIER), ME, &reused), Fate::Kill);
    }

    #[test]
    fn removes_without_a_signal_a_pid_given_to_another() {
        let given = facts(&[(CHILD, WRITTEN + 60)]);
        assert_eq!(fate(CHILD, &record_of(EARLIER), ME, &given), Fate::Remove);
        let gone = facts(&[]);
        assert_eq!(fate(CHILD, &record_of(EARLIER), ME, &gone), Fate::Remove);
    }

    #[test]
    fn leaves_the_record_of_an_owner_that_runs() {
        let running = facts(&[(EARLIER.pid, EARLIER.start), (CHILD, WRITTEN)]);
        assert_eq!(fate(CHILD, &record_of(EARLIER), ME, &running), Fate::Leave);
    }

    #[test]
    fn leaves_a_record_whose_owner_does_not_read() {
        let live = unread(EARLIER.pid, &[(ME.pid, ME.start), (CHILD, WRITTEN)]);
        assert_eq!(fate(CHILD, &record_of(EARLIER), ME, &live), Fate::Leave);
        let gone = unread(EARLIER.pid, &[(ME.pid, ME.start)]);
        assert_eq!(fate(CHILD, &record_of(EARLIER), ME, &gone), Fate::Leave);
    }

    #[test]
    fn leaves_a_record_whose_leader_does_not_read() {
        let running = unread(CHILD, &[(ME.pid, ME.start)]);
        assert_eq!(fate(CHILD, &record_of(EARLIER), ME, &running), Fate::Leave);
        assert_eq!(
            of_another_parent(CHILD, &record_of(ME), &running),
            Fate::Leave
        );
    }

    /// A child in a group of its own, killed and reaped at its drop.
    struct Live(Child);

    impl Drop for Live {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    #[test]
    fn a_sweep_ends_nothing_and_keeps_the_record_where_the_owner_does_not_read() {
        let folder = tempfile::tempdir().unwrap();
        let mut leader = Live(
            Command::new("sleep")
                .arg("600")
                .process_group(0)
                .spawn()
                .unwrap(),
        );
        let pid = leader.0.id();
        let file = folder.path().join(pid.to_string());
        std::fs::write(&file, bytes(EARLIER, "sleep")).unwrap();
        let written = read(&file).unwrap().written;
        let start = written.duration_since(UNIX_EPOCH).unwrap().as_secs();
        let running = unread(EARLIER.pid, &[(ME.pid, ME.start), (pid, start)]);
        let again = crate::children::sweep(folder.path(), ME, &running);
        assert!(again.is_empty(), "{again:?}");
        assert!(file.exists(), "the record of a live owner's child went");
        assert_eq!(leader.0.try_wait().unwrap(), None, "the child was ended");
    }

    #[test]
    fn waits_again_on_a_child_of_this_owner() {
        let running = facts(&[(ME.pid, ME.start), (CHILD, WRITTEN)]);
        assert_eq!(fate(CHILD, &record_of(ME), ME, &running), Fate::Wait);
        let ended = facts(&[(ME.pid, ME.start)]);
        assert_eq!(fate(CHILD, &record_of(ME), ME, &ended), Fate::Wait);
    }

    #[test]
    fn leaves_a_running_child_that_another_process_started_for_this_owner() {
        let running = facts(&[(ME.pid, ME.start), (CHILD, WRITTEN)]);
        assert_eq!(
            of_another_parent(CHILD, &record_of(ME), &running),
            Fate::Leave
        );
    }

    #[test]
    fn removes_a_child_that_another_process_started_for_this_owner_once_it_is_gone() {
        let gone = facts(&[(ME.pid, ME.start)]);
        assert_eq!(
            of_another_parent(CHILD, &record_of(ME), &gone),
            Fate::Remove
        );
        let given = facts(&[(ME.pid, ME.start), (CHILD, WRITTEN + 60)]);
        assert_eq!(
            of_another_parent(CHILD, &record_of(ME), &given),
            Fate::Remove
        );
    }

    #[test]
    fn a_record_written_now_is_taken_for_its_leader() {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let record = Record {
            written: UNIX_EPOCH + Duration::from_secs(now),
            ..record_of(EARLIER)
        };
        let running = facts(&[(CHILD, now - 2)]);
        assert_eq!(fate(CHILD, &record, ME, &running), Fate::Kill);
        let later = facts(&[(CHILD, now - 3)]);
        assert_eq!(fate(CHILD, &record, ME, &later), Fate::Remove);
    }
}

mod running {
    use super::*;

    #[test]
    fn this_process_reads_with_its_start_time() {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let Started::At(start) = Running.started(std::process::id()) else {
            panic!("this process does not read");
        };
        assert!((NEW_YEAR..=now + 2).contains(&start), "{start}, at {now}");
    }

    #[test]
    fn an_ended_process_is_gone_before_and_after_it_is_reaped() {
        let mut child = Command::new("true").spawn().unwrap();
        let pid = child.id();
        // SAFETY: zeros are a value of `siginfo_t`, and the call writes to
        // it alone. `WNOWAIT` leaves the child to be reaped.
        let waited = unsafe {
            let mut info: libc::siginfo_t = std::mem::zeroed();
            libc::waitid(libc::P_PID, pid, &mut info, libc::WEXITED | libc::WNOWAIT)
        };
        assert_eq!(waited, 0, "{}", std::io::Error::last_os_error());
        assert_eq!(Running.started(pid), Started::Gone);
        child.wait().unwrap();
        assert_eq!(Running.started(pid), Started::Gone);
    }

    #[test]
    fn a_pid_that_no_process_can_have_is_gone() {
        assert_eq!(Running.started(0), Started::Gone);
        assert_eq!(Running.started(u32::MAX), Started::Gone);
    }

    /// launchd is another user's process, which `proc_pidinfo` refuses: an
    /// ended owner whose pid such a process was given still reads as ended.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_process_of_another_user_reads() {
        assert!(matches!(Running.started(1), Started::At(start) if start > 0));
    }
}

mod owner {
    use std::ffi::OsStr;
    use std::process::Command;

    use crate::children::{inherits_no_owner, OWNER};

    #[test]
    fn a_child_inherits_no_owner() {
        let mut command = Command::new("sh");
        inherits_no_owner(&mut command);
        let envs: Vec<_> = command.get_envs().collect();
        assert_eq!(envs, vec![(OsStr::new(OWNER), None)]);
    }

    #[test]
    fn a_child_keeps_the_owner_that_its_command_sets() {
        let mut command = Command::new("sh");
        command.env(OWNER, "1:2:/state/children");
        inherits_no_owner(&mut command);
        let envs: Vec<_> = command.get_envs().collect();
        assert_eq!(
            envs,
            vec![(OsStr::new(OWNER), Some(OsStr::new("1:2:/state/children")))]
        );
    }

    #[cfg(feature = "kit")]
    #[test]
    fn the_owner_variable_names_the_owner_and_its_folder() {
        use std::os::unix::ffi::OsStrExt;

        use crate::children::sweep::{this, Running};
        use crate::kit::{self, Setup};

        kit::run(Setup::default(), |kit| async move {
            let children = kit.children().await;
            let (name, value) = children.owner();
            assert_eq!(name, OWNER);
            let me = this(&Running).unwrap();
            let mut named = format!("{}:{}:", me.pid, me.start).into_bytes();
            named.extend_from_slice(children.folder().as_os_str().as_bytes());
            assert_eq!(value.as_bytes(), named.as_slice());
        });
    }
}

#[cfg(feature = "kit")]
mod count {
    use crate::children::Groups;
    use crate::kit::{self, Setup};

    /// A pid that the groups hold, which names no process: the groups
    /// signal none.
    const HELD: u32 = 4243;

    #[test]
    fn a_count_that_moves_only_when_the_number_changes() {
        kit::run(Setup::default(), |_kit| async move {
            let groups = Groups::default();
            let mut count = groups.count();
            assert_eq!(*count.borrow_and_update(), 0);
            groups.hold(HELD);
            assert!(count.has_changed().unwrap(), "the count stood at a start");
            assert_eq!(*count.borrow_and_update(), 1);
            groups.hold(HELD);
            assert!(!count.has_changed().unwrap(), "the count moved again");
            groups.let_go(HELD + 1);
            assert!(
                !count.has_changed().unwrap(),
                "the count moved for no group"
            );
            let idle = tokio::spawn({
                let mut count = groups.count();
                async move { *count.wait_for(|count| *count == 0).await.unwrap() }
            });
            tokio::task::yield_now().await;
            assert!(!idle.is_finished(), "the wait for no child returned");
            groups.let_go(HELD);
            assert!(count.has_changed().unwrap(), "the count stood at an end");
            assert_eq!(*count.borrow_and_update(), 0);
            assert_eq!(idle.await.unwrap(), 0);
        });
    }
}
