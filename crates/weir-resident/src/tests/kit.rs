//! A kit runs its test on a paused clock, with a scratch data folder and
//! state folder that go with it, a store that never syncs and lies in the
//! data folder, the scripted child call, and a limit on the system's clock
//! (resident-test-kit).

use std::time::Duration;

use time::OffsetDateTime;

use crate::kit::{self, Setup};

mod base {
    use super::*;

    #[test]
    fn an_hour_passes_at_once() {
        kit::run(Setup::default(), |kit| async move {
            tokio::time::sleep(Duration::from_secs(60 * 60)).await;
            assert_eq!(
                kit.clock().now(),
                OffsetDateTime::from_unix_timestamp(1_767_225_600 + 60 * 60).unwrap()
            );
        });
    }

    #[test]
    fn the_state_folder_goes_with_the_kit() {
        let folder = kit::run(Setup::default(), |kit| async move {
            let file = kit.state().join("written");
            std::fs::write(&file, "a test's file").unwrap();
            assert_eq!(std::fs::read_to_string(&file).unwrap(), "a test's file");
            kit.state().to_path_buf()
        });
        assert!(!folder.exists(), "{} is still there", folder.display());
    }

    #[test]
    fn the_data_folder_goes_with_the_kit() {
        let folder = kit::run(Setup::default(), |kit| async move {
            let file = kit.data().join("written");
            std::fs::write(&file, "a test's file").unwrap();
            assert_eq!(std::fs::read_to_string(&file).unwrap(), "a test's file");
            kit.data().to_path_buf()
        });
        assert!(!folder.exists(), "{} is still there", folder.display());
    }
}

mod store {
    use super::*;
    use crate::store::STORES;
    use crate::sync::Backend;
    use crate::tests::{test_store, test_store_spoken, written};

    #[test]
    fn opens_a_store_that_never_syncs() {
        kit::run(Setup::default(), |kit| async move {
            let store = kit.store(test_store(), test_store_spoken()).await;
            assert_eq!(store.id(), format!("{}_local", kit::STORE));
            assert!(
                matches!(store.backend(), Backend::None),
                "{:?}",
                store.backend()
            );
            store
                .commit(vec![written("note-00000001", "Milk.")])
                .await
                .unwrap();
            let rows = store
                .store()
                .unwrap()
                .query_raw(
                    r#"select "text" from "notes" where "id" = 'note-00000001'"#,
                    &[],
                )
                .unwrap();
            assert_eq!(rows[0]["text"], "Milk.");
            assert!(store.folder().starts_with(kit.state()));
        });
    }

    #[test]
    fn the_kits_store_lies_in_its_data_folder() {
        kit::run(Setup::default(), |kit| async move {
            let store = kit.store(test_store(), test_store_spoken()).await;
            let id = format!("{}_{}", kit::STORE, kit::DRIVE);
            assert_eq!(store.folder(), kit.data().join(STORES).join(&id));
            let elsewhere = kit.state().join(STORES).join(&id);
            assert!(!elsewhere.exists(), "{} is there", elsewhere.display());
        });
    }

    #[test]
    fn the_kits_store_names_the_kits_build() {
        kit::run(Setup::default(), |kit| async move {
            let store = kit.store(test_store(), test_store_spoken()).await;
            let live = store.store().unwrap();
            let rows = live.query_raw(r#"select * from "build""#, &[]).unwrap();
            assert!(rows.is_empty(), "{rows:?}");
            let columns = live
                .query_raw(
                    "select dflt_value from pragma_table_info('build') where name = 'name'",
                    &[],
                )
                .unwrap();
            assert_eq!(columns.len(), 1, "{columns:?}");
            assert_eq!(columns[0]["dflt_value"], "'revision kit, built by the kit'");
        });
    }
}

mod scripted {
    use std::process::Command;

    use super::*;
    use crate::children::{record, Call, Run};
    use crate::kit::{Answer, Called};

    /// The call of `program` with `arguments`.
    fn call(program: &str, arguments: &[&str]) -> Call {
        let mut command = Command::new(program);
        command.args(arguments);
        Call::new(program, command)
    }

    #[test]
    fn answers_a_scripted_call_and_keeps_it() {
        kit::run(Setup::default(), |kit| async move {
            let scripted = kit.scripted();
            scripted.script(
                "git",
                &["rev-parse", "HEAD"],
                Answer::code(0).stdout("abc\n"),
            );
            let ended = scripted
                .output(call("git", &["rev-parse", "HEAD"]))
                .unwrap();
            assert!(ended.status.is_some_and(|status| status.success()));
            assert_eq!(ended.stdout, b"abc\n");
            assert_eq!(
                kit.scripted().calls(),
                vec![Called {
                    what: "git".to_string(),
                    program: "git".to_string(),
                    arguments: vec!["rev-parse".to_string(), "HEAD".to_string()],
                    input: None,
                }]
            );
            assert!(
                !kit.state().join(record::FOLDER).exists(),
                "a process started"
            );
        });
    }

    #[test]
    fn fails_a_call_the_test_did_not_script() {
        kit::run(Setup::default(), |kit| async move {
            let scripted = kit.scripted();
            scripted.script("git", &["rev-parse", "HEAD"], Answer::code(0));
            let refused = scripted
                .output(call("git", &["fetch"]))
                .expect_err("an unscripted call fails");
            assert!(refused.to_string().contains("git fetch"), "{refused}");
            assert_eq!(scripted.calls().len(), 1);
        });
    }
}

mod past_limit {
    use std::panic::{catch_unwind, AssertUnwindSafe};
    use std::sync::{Arc, Mutex};

    use super::*;

    #[test]
    fn a_test_that_awaits_what_nothing_sends_fails_at_its_limit() {
        let folder = Arc::new(Mutex::new(None));
        let kept = folder.clone();
        let setup = Setup {
            limit: Duration::from_secs(1),
            ..Setup::default()
        };
        let caught = catch_unwind(AssertUnwindSafe(|| {
            kit::run(setup, |kit| async move {
                *kept.lock().unwrap() = Some(kit.state().to_path_buf());
                let (_unsent, never) = tokio::sync::oneshot::channel::<()>();
                let _ = never.await;
            })
        }));
        let payload = caught.expect_err("the test fails at its limit");
        let words = payload
            .downcast_ref::<String>()
            .cloned()
            .unwrap_or_default();
        assert!(words.contains("its limit of 1s"), "{words}");
        let folder = folder.lock().unwrap().take().unwrap();
        assert!(!folder.exists(), "{} is still there", folder.display());
    }

    #[test]
    fn a_kits_end_that_waits_on_a_task_that_ignores_its_stop_fails_at_its_limit() {
        let folder = Arc::new(Mutex::new(None));
        let kept = folder.clone();
        let setup = Setup {
            limit: Duration::from_secs(1),
            ..Setup::default()
        };
        let caught = catch_unwind(AssertUnwindSafe(|| {
            kit::run(setup, |kit| async move {
                *kept.lock().unwrap() = Some(kit.state().to_path_buf());
                kit.tasks().spawn(|_stop| std::future::pending::<()>());
            })
        }));
        let payload = caught.expect_err("the kit's end fails at the test's limit");
        let words = payload
            .downcast_ref::<String>()
            .cloned()
            .unwrap_or_default();
        assert!(words.contains("the kit's end"), "{words}");
        assert!(words.contains("limit of 1s"), "{words}");
        let folder = folder.lock().unwrap().take().unwrap();
        assert!(!folder.exists(), "{} is still there", folder.display());
    }
}
