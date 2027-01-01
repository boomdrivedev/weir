//! A kit runs its test on a paused clock, with a scratch data folder and
//! state folder that go with it, a store that never syncs and lies in the
//! data folder, the scripted child call, and a limit on the system's clock
//! (resident-test-kit), and a fake cloud that a ledger copy syncs with.

use std::time::Duration;

use serde_json::json;
use time::OffsetDateTime;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::HeadWords;

use crate::kit::cloud::{CLIENT, DOMAIN, SESSION};
use crate::kit::watch::held_to;
use crate::kit::{self, Cloud, Setup};
use crate::ledger_head::HeadTake;
use crate::store::{open, Opening};
use crate::tests::{build, folders, runtime, schema, spoken};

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

mod end {
    use std::sync::mpsc;

    use super::*;

    #[test]
    fn waits_for_a_call_that_still_writes_in_the_state_folder() {
        let (wrote, written) = mpsc::channel();
        let folder = kit::run(Setup::default(), |kit| async move {
            let state = kit.state().to_path_buf();
            let (begun, begins) = tokio::sync::oneshot::channel();
            let folder = state.clone();
            // Not one of the kit's tasks, for which the end waits by itself.
            tokio::task::spawn_blocking(move || {
                let mut begun = Some(begun);
                for number in 0..20 {
                    let file = folder.join(format!("file-{number}"));
                    let _ = wrote.send(std::fs::write(file, "a late write"));
                    if let Some(begun) = begun.take() {
                        let _ = begun.send(());
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
            });
            begins.await.unwrap();
            state
        });
        let written: Vec<_> = written.iter().collect();
        assert_eq!(written.len(), 20);
        assert!(written.iter().all(Result::is_ok), "{written:?}");
        assert!(!folder.exists(), "{} is still there", folder.display());
    }

    #[test]
    fn a_call_that_hangs_past_the_end_fails_the_test() {
        let (release, held) = mpsc::channel::<()>();
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            kit::run(Setup::default(), |_kit| async move {
                let (begun, begins) = tokio::sync::oneshot::channel();
                tokio::task::spawn_blocking(move || {
                    let _ = begun.send(());
                    let _ = held.recv();
                });
                begins.await.unwrap();
            })
        }));
        drop(release);
        let payload = caught.expect_err("the test fails at the kit's end");
        let words = payload.downcast_ref::<String>().cloned();
        let words = words.unwrap_or_default();
        assert!(words.contains("the blocking pool still ran"), "{words}");
    }

    #[test]
    fn names_what_is_still_there() {
        let folder = tempfile::tempdir().unwrap();
        let at = folder.path();
        assert!(kit::left(at).is_empty());
        std::fs::create_dir_all(at.join("stores/kit_local")).unwrap();
        std::fs::create_dir(at.join("empty")).unwrap();
        std::fs::write(at.join("stores/kit_local/log"), "").unwrap();
        std::fs::write(at.join("a-file"), "").unwrap();
        assert_eq!(kit::left(at), ["a-file", "empty", "stores/kit_local/log"]);
    }
}

mod store {
    use super::*;
    use crate::check::{Fields, Unfit};
    use crate::store::CommitError;
    use crate::store::STORES;
    use crate::sync::Backend;
    use crate::tests::{note, test_store, test_store_spoken, written};
    use livestore_sqlite::EventQuery;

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
    fn a_tools_fields_in_the_kit() {
        kit::run(Setup::default(), |kit| async move {
            let fields = Fields {
                paths: &[("v1.NoteWritten", "/id")],
                ..Fields::default()
            };
            let store = kit.store_with(schema(), spoken(), fields).await;
            let path = "/Users/someone/notes";
            store
                .commit(vec![note(path, "Milk.").into()])
                .await
                .unwrap();
            let refused = store.commit(vec![note("n2", path).into()]).await;
            let Err(CommitError::Unfit { why, .. }) = refused else {
                panic!("the store took a path in another field");
            };
            assert_eq!(
                why,
                Unfit::Path {
                    field: "/text".to_string()
                }
            );
        });
    }

    #[test]
    fn an_event_that_a_sync_brings() {
        // The store's own commit refuses a path in a field of words. What a
        // sync brings has been taken by the cloud already, so it stands.
        kit::run(Setup::default(), |kit| async move {
            let store = kit.store_with(schema(), spoken(), Fields::default()).await;
            let event = || vec![note("n1", "/Users/someone/notes").into()];
            assert!(store.commit(event()).await.is_err());
            kit::brought(&store, event()).unwrap();
            let rows = store
                .store()
                .unwrap()
                .query_raw(r#"select "text" from "notes" where "id" = 'n1'"#, &[])
                .unwrap();
            assert_eq!(rows[0]["text"], "/Users/someone/notes");
            // The session has it at once, and the log once the leader wrote it.
            while store.session_waits().unwrap() {
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
            let events = store.log().unwrap().events(&EventQuery::default());
            let events = events.unwrap();
            assert_eq!(events.len(), 1);
            assert_eq!(events[0].client_id, store.client_id());
            store.shut().await.unwrap();
            let why = kit::brought(&store, event()).unwrap_err();
            assert!(why.contains("is shut"), "{why}");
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
    use crate::children::{record, Call, Halt, Run};
    use crate::kit::{Answer, Called};

    /// The call of `program` with `arguments`.
    fn call(program: &str, arguments: &[&str]) -> Call {
        let mut command = Command::new(program);
        command.args(arguments);
        Call::new(program, command, kit::LIMIT)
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
                .output(call("git", &["rev-parse", "HEAD"]), &Halt::default())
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
                .output(call("git", &["fetch"]), &Halt::default())
                .expect_err("an unscripted call fails");
            assert!(refused.to_string().contains("git fetch"), "{refused}");
            assert_eq!(scripted.calls().len(), 1);
        });
    }
}

#[test]
fn a_call_whose_limit_is_longer_than_the_kits() {
    let days = Duration::from_secs(30 * 24 * 60 * 60);
    assert_eq!(held_to(Some(days)), Duration::from_secs(10 * 60));
    assert_eq!(held_to(Some(Duration::MAX)), kit::LIMIT);
    let second = Duration::from_secs(1);
    assert_eq!(held_to(Some(second)), second);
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

/// How long the test waits for the copy to hold the fake cloud's
/// events, and the bound of the take.
const STEP: Duration = Duration::from_secs(10);

#[test]
fn a_copy_of_a_fake_clouds_own_events() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let cloud = Cloud::serve().await;
        for at in 1..=2 {
            cloud.write(
                "v1.NoteWritten",
                json!({"id": format!("note-{at}"), "text": "Milk."}),
            );
        }
        let tasks = TaskTracker::new();
        let mut opening =
            Opening::ledger(&folders(root.path()), "acct-1", schema(), spoken(), build());
        opening.attached = Some(cloud.attached(root.path(), "acct-1"));
        let copy = open(opening, &tasks, CancellationToken::new())
            .await
            .expect("the copy opens");
        let words = HeadWords::new(DOMAIN, "example").unwrap();
        let take = copy.take_ledger_head(&words, STEP).await;
        assert!(
            matches!(&take, Ok(HeadTake::Taken { head, before: None }) if head.size() == 2),
            "{take:?}"
        );
        let events = copy.synced_events(2).unwrap();
        assert_eq!(events.len(), 2);
        for (at, event) in events.iter().enumerate() {
            assert_eq!(event.number, at as u64 + 1);
            assert_eq!(event.parent, at as u64);
            assert_eq!(event.name, "v1.NoteWritten");
            assert_eq!(event.args["id"], format!("note-{}", at + 1));
            assert_eq!(
                (event.client.as_str(), event.session.as_str()),
                (CLIENT, SESSION)
            );
        }
        copy.shut().await.unwrap();
    });
}
