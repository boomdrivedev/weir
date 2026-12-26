//! The loss entry of a store with no backend that is behind the ledger's
//! head: one entry, after the restored events, that names the restored
//! head and the ledger's head, recorded once, refused where the tool names
//! no event for a loss or the store's check refuses the entry as weir
//! spells it
//! (restored-histories, "A store with no backend that is behind the
//! ledger's head records its loss", "A loss is recorded once", "A loss
//! with no entry to record it is refused", "A loss entry holds weir's
//! fields", "A loss entry is checked as weir spells it",
//! weir-alone-spells-a-restored-historys-loss-entry).

use std::path::{Path, PathBuf};

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use livestore_schema::EventInput;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio_util::task::TaskTracker;
use weir_instance::{Failure, Refused};

use super::{
    counts, local, local_opening, loss_check, loss_spoken, opened, refusing_check, write, Backup,
    LOST,
};
use crate::ledger_head::HeadAt;
use crate::restored::Entry;
use crate::store::{Lost, OpenError, OpenStore};
use crate::tests::runtime;

/// A store `notes_local` in `root` that held `held` notes, restored from a
/// backup taken when it held `restored`: its folder, the store's head at
/// `restored`, and its head at `held`, which the tests give as the
/// ledger's.
async fn restored_at(
    root: &Path,
    tasks: &TaskTracker,
    held: usize,
    restored: usize,
) -> (PathBuf, HeadAt, HeadAt) {
    let store = local(root, tasks, None).await.unwrap();
    write(&store, 1..=restored).await;
    let at_backup = store.head().unwrap();
    let folder = store.folder().to_path_buf();
    store.shut().await.unwrap();
    let backup = Backup::of(&folder);
    let store = local(root, tasks, None).await.unwrap();
    write(&store, restored + 1..=held).await;
    let ledger = store.head().unwrap();
    store.shut().await.unwrap();
    backup.restore(&folder);
    (folder, at_backup, ledger)
}

/// The arguments of each loss entry of `store`'s log.
fn entries(store: &OpenStore) -> Vec<serde_json::Value> {
    store
        .events(&[LOST])
        .unwrap()
        .into_iter()
        .map(|event| event.args)
        .collect()
}

#[test]
fn a_loss_recorded() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let (_, restored, ledger) = restored_at(root.path(), &tasks, 5, 3).await;
        let store = local(root.path(), &tasks, Some(ledger)).await.unwrap();
        assert_eq!(store.loss(), Some(Entry { restored, ledger }));
        assert_eq!(restored.size, 3);
        assert_eq!(ledger.size, 5);
        assert_eq!(counts(&store), (3, 1));
        let logged = store.events(&["v1.NoteWritten", LOST]).unwrap();
        assert_eq!(
            logged
                .iter()
                .map(|event| event.name.as_str())
                .collect::<Vec<_>>(),
            ["v1.NoteWritten", "v1.NoteWritten", "v1.NoteWritten", LOST],
            "the entry is not after the three notes"
        );
        assert_eq!(store.head().unwrap().size, 4);
        store.shut().await.unwrap();
    });
}

/// Each root is a digest in base64, which can look like a mixed run, and the
/// tool names no field: weir knows them itself.
#[test]
fn a_loss_entry_of_weirs() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let mut held = 0;
        let mixed = loop {
            let folder = root.path().join(held.to_string());
            let (_, restored, ledger) = restored_at(&folder, &tasks, held + 2, held + 1).await;
            let store = local(&folder, &tasks, Some(ledger)).await.unwrap();
            let entry = Entry { restored, ledger };
            assert_eq!(entries(&store), [entry.args()]);
            store.shut().await.unwrap();
            let mixed = weir_words::holds(&entry.args().to_string(), weir_words::Held::MixedRun);
            held += 1;
            if mixed || held == 8 {
                break mixed;
            }
        };
        assert!(mixed, "no root of the eight looked like a mixed run");
    });
}

#[test]
fn a_loss_opened_again() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let (_, _, ledger) = restored_at(root.path(), &tasks, 5, 3).await;
        let store = local(root.path(), &tasks, Some(ledger)).await.unwrap();
        assert!(store.loss().is_some(), "no loss was recorded");
        store.shut().await.unwrap();
        let store = local(root.path(), &tasks, Some(ledger)).await.unwrap();
        assert_eq!(counts(&store), (3, 1));
        assert_eq!(store.loss(), None);
        store.shut().await.unwrap();
    });
}

#[test]
fn a_loss_one_event_short() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let (_, _, ledger) = restored_at(root.path(), &tasks, 4, 3).await;
        let store = local(root.path(), &tasks, Some(ledger)).await.unwrap();
        assert!(store.loss().is_some(), "no loss was recorded");
        assert_eq!(store.head().unwrap().size, 4);
        store.shut().await.unwrap();
        let store = local(root.path(), &tasks, Some(ledger)).await.unwrap();
        assert_eq!(counts(&store), (3, 1));
        assert_eq!(store.loss(), None);
        store.shut().await.unwrap();
    });
}

#[test]
fn a_loss_that_the_tool_cannot_record() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let (_, restored, ledger) = restored_at(root.path(), &tasks, 5, 3).await;
        let mut opening = local_opening(root.path(), Some(ledger));
        opening.lost = None;
        let error = opened(opening, &tasks).await.unwrap_err();
        assert!(
            matches!(
                &error,
                OpenError::Unrecorded { store, restored: at, ledger: head }
                    if store == "notes_local" && *at == restored && *head == ledger
            ),
            "{error:?}"
        );
        let words = error.to_string();
        for part in [
            "notes_local".to_string(),
            format!("size 3 with the root {}", restored.root),
            format!("size 5 with the root {}", ledger.root),
        ] {
            assert!(words.contains(&part), "{words} names no {part}");
        }
        let store = local(root.path(), &tasks, None).await.unwrap();
        assert_eq!(counts(&store), (3, 0));
        store.shut().await.unwrap();
    });
}

#[test]
fn the_entrys_arguments() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let (_, restored, ledger) = restored_at(root.path(), &tasks, 5, 3).await;
        let store = local(root.path(), &tasks, Some(ledger)).await.unwrap();
        let spelt = json!({
            "restored": {"size": 3, "root": STANDARD.encode(restored.root.0)},
            "ledger": {"size": 5, "root": STANDARD.encode(ledger.root.0)},
        });
        assert_eq!(entries(&store), std::slice::from_ref(&spelt));
        assert!(
            spelt["ledger"]["root"].as_str().unwrap().ends_with('='),
            "a root without its padding"
        );
        assert_eq!(Entry::read(&spelt), Ok(Entry { restored, ledger }));
        let mut more = spelt.clone();
        more["by"] = json!("a field of no entry");
        assert!(Entry::read(&more).is_err(), "an entry with another field");
        let mut unpadded = spelt;
        unpadded["ledger"]["root"] = json!(STANDARD.encode(ledger.root.0).trim_end_matches('='));
        assert!(
            Entry::read(&unpadded).is_err(),
            "a root without its padding"
        );
        store.shut().await.unwrap();
    });
}

#[test]
fn an_entry_that_the_stores_check_refuses() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let (_, _, ledger) = restored_at(root.path(), &tasks, 5, 3).await;
        let mut opening = local_opening(root.path(), Some(ledger));
        opening.spoken = loss_spoken(refusing_check);
        let error = opened(opening, &tasks).await.unwrap_err();
        assert!(
            matches!(&error, OpenError::Entry { store, event, .. } if store == "notes_local" && event == LOST),
            "{error:?}"
        );
        let words = error.to_string();
        for part in ["notes_local", LOST, "/restored fails `false`"] {
            assert!(words.contains(part), "{words} names no {part}");
        }
        let store = local(root.path(), &tasks, None).await.unwrap();
        assert_eq!(counts(&store), (3, 0));
        store.shut().await.unwrap();
    });
}

/// The tests' event of a loss without the field `ledger`, as the Rust that
/// a tool generates from a schema that lacks the field holds it.
#[derive(livestore_schema::Event, Serialize, Deserialize, Clone, Debug)]
#[event(name = "v2.HistoryRestored")]
struct WithoutLedger {
    restored: Value,
}

/// The check of a store whose event of a loss lacks the field `ledger`: it
/// refuses the field, and takes the entry without it.
fn check_without_ledger(name: &str, args: &Value) -> Result<(), Refused> {
    if name == LOST && args.get("ledger").is_none() {
        return Ok(());
    }
    if name == LOST {
        return Err(Refused::Failed {
            name: name.to_string(),
            failures: vec![Failure {
                at: String::new(),
                keyword: "additionalProperties".to_string(),
            }],
        });
    }
    loss_check(name, args)
}

/// The maker of an event that lacks the field `ledger`, whose read leaves
/// the field out.
fn input_without_ledger(name: &str, args: Value) -> Result<EventInput, Refused> {
    let event: WithoutLedger = serde_json::from_value(args).map_err(|_| Refused::Unread {
        name: name.to_string(),
    })?;
    let input = EventInput::from(event);
    check_without_ledger(name, input.args())?;
    Ok(input)
}

#[test]
fn an_event_that_lacks_a_field_of_the_entry() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let (_, restored, ledger) = restored_at(root.path(), &tasks, 5, 3).await;
        let entry = Entry { restored, ledger };
        assert!(
            input_without_ledger(LOST, entry.args()).is_ok(),
            "the maker refuses the entry by itself"
        );
        let mut opening = local_opening(root.path(), Some(ledger));
        opening.spoken = loss_spoken(check_without_ledger);
        opening.lost = Some(Lost {
            name: LOST.to_string(),
            input: input_without_ledger,
        });
        let error = opened(opening, &tasks).await.unwrap_err();
        assert!(
            matches!(&error, OpenError::Entry { store, event, .. } if store == "notes_local" && event == LOST),
            "{error:?}"
        );
        let words = error.to_string();
        for part in [LOST, "its root fails `additionalProperties`"] {
            assert!(words.contains(part), "{words} names no {part}");
        }
        let store = local(root.path(), &tasks, None).await.unwrap();
        assert_eq!(counts(&store), (3, 0));
        assert_eq!(store.head().unwrap().size, 3);
        store.shut().await.unwrap();
    });
}
