//! A child's record, and the sweep's end for each record, as units: the
//! sweep reads the facts of each process through a fake of its seam
//! (resident-children).

use std::collections::BTreeMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::children::record::{bytes, read, Owner, Record, FORMAT};
use crate::children::sweep::{fate, Fate, Processes};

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

    /// The facts of the processes that run: each pid's start time.
    struct Facts(BTreeMap<u32, u64>);

    impl Processes for Facts {
        fn started(&self, pid: u32) -> Option<u64> {
            self.0.get(&pid).copied()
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
        Facts(running.iter().copied().collect())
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
    fn waits_again_on_a_child_of_this_owner() {
        let running = facts(&[(ME.pid, ME.start), (CHILD, WRITTEN)]);
        assert_eq!(fate(CHILD, &record_of(ME), ME, &running), Fate::Wait);
        let ended = facts(&[(ME.pid, ME.start)]);
        assert_eq!(fate(CHILD, &record_of(ME), ME, &ended), Fate::Wait);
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
