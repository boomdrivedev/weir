//! A store lies in its own folder of its tool's data folder or state
//! folder, a new store lies in the data folder unless the cloud is its
//! backend, a store opens where it lies, an opening that cannot look for
//! a store's folder is refused, one leader holds it, and it keeps its
//! client id in its folder (tool-stores).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::Origin;

use super::backend::{given, host_toml, Refusing};
use super::commit::notes_of;
use super::{build, folders, note, runtime, schema, spoken, HOST};
use crate::store::{open, Folders, OpenError, OpenStore, Opening, CLIENT_ID, LEADER_LOCK, STORES};
use crate::sync::{Attached, Backend};

/// A drive of the cloud.
const DRIVE: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";

/// Another drive of the cloud.
const OTHER: &str = "16fd2706-8baf-433b-82eb-8c7fada847da";

/// The id of the store `notes` for [`DRIVE`].
fn notes_of_the_drive() -> String {
    format!("notes_{DRIVE}")
}

/// Opens `notes_local` with the folders of `root`.
async fn notes(root: &Path, tasks: &TaskTracker) -> Result<OpenStore, OpenError> {
    notes_in(&folders(root), tasks).await
}

/// Opens `notes_local` with `folders`.
async fn notes_in(folders: &Folders, tasks: &TaskTracker) -> Result<OpenStore, OpenError> {
    open(
        Opening::new(folders, "notes", "local", schema(), spoken(), build()),
        tasks,
        CancellationToken::new(),
    )
    .await
}

/// Makes `notes_local` in `stores/` of `folder`, through an opening whose
/// data folder and state folder are both `folder`, with the note `id`,
/// and shuts it, as an earlier opening leaves a store in a folder.
fn written_in(folder: &Path, id: &str, text: &str) {
    let only = Folders {
        data: folder.to_path_buf(),
        state: folder.to_path_buf(),
    };
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes_in(&only, &tasks).await.expect("the store opens");
        assert_eq!(store.folder(), folder.join(STORES).join("notes_local"));
        store.commit(vec![note(id, text).into()]).await.unwrap();
        store.shut().await.unwrap();
    });
}

/// The `host.toml` at `path`, with a source of tokens that refuses each
/// ask, so that the store's sync reaches no network. Its origin, where
/// [`host_toml`] writes it, is `https://cloud.example`, which no server
/// answers.
fn attached(path: &Path) -> Attached {
    Attached {
        host_toml: path.to_path_buf(),
        tokens: Arc::new(Refusing::default()),
    }
}

/// The folder of `notes_<DRIVE>`, opened with the folders of `root` and as
/// `with` sets its opening, once the store has shut.
fn made(root: &Path, with: impl FnOnce(&mut Opening)) -> PathBuf {
    let mut opening = Opening::new(&folders(root), "notes", DRIVE, schema(), spoken(), build());
    with(&mut opening);
    made_by(opening)
}

/// The folder of the store that `opening` opens, once the store has shut.
fn made_by(opening: Opening) -> PathBuf {
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = open(opening, &tasks, CancellationToken::new())
            .await
            .expect("the store opens");
        let folder = store.folder().to_path_buf();
        store.shut().await.unwrap();
        folder
    })
}

/// Opens `notes_<DRIVE>` with the folders of `root` and the `host.toml`
/// at `path`.
async fn drive_notes(root: &Path, path: &Path, tasks: &TaskTracker) -> OpenStore {
    let mut opening = Opening::new(&folders(root), "notes", DRIVE, schema(), spoken(), build());
    opening.attached = Some(attached(path));
    open(opening, tasks, CancellationToken::new())
        .await
        .expect("the store opens")
}

/// The note `id` with the text `text`, as [`notes_of`] reads it.
fn row(id: &str, text: &str) -> (String, String) {
    (id.to_string(), text.to_string())
}

/// Each file under `folder`, by its path, with its bytes.
fn bytes_under(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(bytes_under(&path));
        } else {
            let bytes = std::fs::read(&path).unwrap();
            files.insert(path, bytes);
        }
    }
    files
}

/// Fails the test where `folder` is there.
fn not_there(folder: &Path) {
    assert!(!folder.exists(), "{} is there", folder.display());
}

/// What the folder `folder` keeps as its client id.
fn kept(folder: &Path) -> String {
    std::fs::read_to_string(folder.join(CLIENT_ID))
        .unwrap()
        .trim()
        .to_string()
}

#[test]
fn an_open_store_is_send_and_sync() {
    fn shared<T: Send + Sync>() {}
    shared::<OpenStore>();
}

#[test]
fn the_folder_of_a_store() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes(root.path(), &tasks).await.unwrap();
        let folders = folders(root.path());
        let folder = folders.data.join(STORES).join("notes_local");
        assert_eq!(store.id(), "notes_local");
        assert_eq!(store.folder(), folder);
        assert_eq!(store.backend(), &Backend::None);
        assert!(folder.join(LEADER_LOCK).is_file());
        store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        assert!(
            folder.join("eventlog.db").is_file(),
            "no event log in {folder:?}"
        );
        let elsewhere = folders.state.join(STORES).join("notes_local");
        assert!(!elsewhere.exists(), "{elsewhere:?} is there");
        store.shut().await.unwrap();
    });
}

#[test]
fn a_second_opening_of_a_store() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let first = notes(root.path(), &tasks).await.unwrap();
        let refusal = notes(root.path(), &tasks)
            .await
            .expect_err("a second leader is refused");
        let folder = folders(root.path()).data.join(STORES).join("notes_local");
        assert!(
            matches!(&refusal, OpenError::Held(held) if *held == folder),
            "{refusal:?}"
        );
        assert_eq!(
            refusal.to_string(),
            format!("another leader holds the store at {}", folder.display())
        );
        first
            .store()
            .expect("the first stays open")
            .commit(note("note-1", "the first stays open"))
            .unwrap();
        first.shut().await.unwrap();
    });
}

#[test]
fn a_client_id_made_at_the_first_opening() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes(root.path(), &tasks).await.unwrap();
        let made = kept(store.folder());
        assert_eq!(made.len(), 32, "{made}");
        assert!(
            made.chars()
                .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)),
            "{made}"
        );
        assert_eq!(store.client_id(), made);
        assert_eq!(store.store().unwrap().client_id(), made);
        store.shut().await.unwrap();
    });
}

#[test]
fn a_client_id_kept() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let first = notes(root.path(), &tasks).await.unwrap();
        let made = first.client_id().to_string();
        first.shut().await.unwrap();
        let again = notes(root.path(), &tasks).await.unwrap();
        assert_eq!(again.client_id(), made);
        assert_eq!(kept(again.folder()), made);
        again.shut().await.unwrap();
    });
}

#[test]
fn a_client_id_that_the_folder_holds_before_the_first_opening() {
    let root = tempfile::tempdir().unwrap();
    let folder = folders(root.path()).data.join(STORES).join("notes_local");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(CLIENT_ID), "atlas\n").unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes(root.path(), &tasks).await.unwrap();
        assert_eq!(store.client_id(), "atlas");
        assert_eq!(store.store().unwrap().client_id(), "atlas");
        assert_eq!(kept(&folder), "atlas");
        store.shut().await.unwrap();
    });
}

#[test]
fn a_drive_that_host_toml_names() {
    let root = tempfile::tempdir().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let path = host_toml(scratch.path(), &[DRIVE]);
    let folder = made(root.path(), |opening| {
        opening.attached = Some(attached(&path))
    });
    let folders = folders(root.path());
    assert_eq!(
        folder,
        folders.state.join(STORES).join(notes_of_the_drive())
    );
    assert!(folder.is_dir(), "{} is not there", folder.display());
    not_there(&folders.data.join(STORES).join(notes_of_the_drive()));
}

#[test]
fn the_ledgers_copy_of_the_account_that_host_toml_names() {
    let root = tempfile::tempdir().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let path = host_toml(scratch.path(), &[]);
    let folders = folders(root.path());
    let mut opening = Opening::ledger(&folders, "acct-1", schema(), spoken(), build());
    opening.attached = Some(attached(&path));
    let folder = made_by(opening);
    assert_eq!(folder, folders.state.join(STORES).join("ledger_acct-1"));
    assert!(folder.is_dir(), "{} is not there", folder.display());
    not_there(&folders.data.join(STORES).join("ledger_acct-1"));
}

#[test]
fn a_drive_that_host_toml_does_not_name() {
    let root = tempfile::tempdir().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let path = host_toml(scratch.path(), &[OTHER]);
    let folder = made(root.path(), |opening| {
        opening.attached = Some(attached(&path))
    });
    let folders = folders(root.path());
    assert_eq!(folder, folders.data.join(STORES).join(notes_of_the_drive()));
    assert!(folder.is_dir(), "{} is not there", folder.display());
    not_there(&folders.state.join(STORES).join(notes_of_the_drive()));
}

#[test]
fn a_host_that_is_not_attached() {
    let root = tempfile::tempdir().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join("host.toml");
    let folder = made(root.path(), |opening| {
        opening.attached = Some(attached(&path))
    });
    let folders = folders(root.path());
    assert_eq!(folder, folders.data.join(STORES).join(notes_of_the_drive()));
    assert!(folder.is_dir(), "{} is not there", folder.display());
    not_there(&folders.state.join(STORES).join(notes_of_the_drive()));
}

#[test]
fn a_drive_given_a_sync() {
    let root = tempfile::tempdir().unwrap();
    let tokens = Arc::new(Refusing::default());
    let folder = made(root.path(), |opening| opening.given = Some(given(tokens)));
    let folders = folders(root.path());
    assert_eq!(
        folder,
        folders.state.join(STORES).join(notes_of_the_drive())
    );
    assert!(folder.is_dir(), "{} is not there", folder.display());
    not_there(&folders.data.join(STORES).join(notes_of_the_drive()));
}

#[test]
fn a_drive_that_joins_the_cloud() {
    let root = tempfile::tempdir().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join("host.toml");
    let folders = folders(root.path());
    let folder = folders.data.join(STORES).join(notes_of_the_drive());
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let first = drive_notes(root.path(), &path, &tasks).await;
        assert_eq!(first.backend(), &Backend::None);
        first
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        first.shut().await.unwrap();
        assert_eq!(host_toml(scratch.path(), &[DRIVE]), path);
        let again = drive_notes(root.path(), &path, &tasks).await;
        assert_eq!(again.folder(), folder);
        assert_eq!(
            again.backend(),
            &Backend::Cloud {
                origin: Origin::of_address("https://cloud.example").unwrap(),
                host: HOST.to_string(),
            }
        );
        assert_eq!(
            notes_of(&again.store().unwrap()),
            vec![row("note-1", "Milk.")]
        );
        again.shut().await.unwrap();
    });
    not_there(&folders.state.join(STORES).join(notes_of_the_drive()));
}

#[test]
fn a_store_that_lies_in_the_state_folder() {
    let root = tempfile::tempdir().unwrap();
    let folders = folders(root.path());
    written_in(&folders.state, "note-1", "Milk.");
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes_in(&folders, &tasks).await.expect("the store opens");
        assert_eq!(
            store.folder(),
            folders.state.join(STORES).join("notes_local")
        );
        assert_eq!(
            notes_of(&store.store().unwrap()),
            vec![row("note-1", "Milk.")]
        );
        store.shut().await.unwrap();
    });
    not_there(&folders.data.join(STORES).join("notes_local"));
}

#[test]
fn a_store_that_lies_in_both_folders() {
    let root = tempfile::tempdir().unwrap();
    let folders = folders(root.path());
    written_in(&folders.data, "n1", "In the data folder.");
    written_in(&folders.state, "n2", "In the state folder.");
    let beside = folders.state.join(STORES).join("notes_local");
    let kept = bytes_under(&beside);
    assert!(!kept.is_empty(), "{} holds no file", beside.display());
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes_in(&folders, &tasks).await.expect("the store opens");
        assert_eq!(
            store.folder(),
            folders.data.join(STORES).join("notes_local")
        );
        assert_eq!(
            notes_of(&store.store().unwrap()),
            vec![row("n1", "In the data folder.")]
        );
        store.shut().await.unwrap();
    });
    assert_eq!(bytes_under(&beside), kept);
}

#[test]
fn a_data_folder_whose_stores_is_a_file() {
    let root = tempfile::tempdir().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let path = host_toml(scratch.path(), &[DRIVE]);
    let folders = folders(root.path());
    std::fs::create_dir_all(&folders.data).unwrap();
    std::fs::write(folders.data.join(STORES), "not a folder").unwrap();
    let refusal = runtime().block_on(async {
        let mut opening = Opening::new(&folders, "notes", DRIVE, schema(), spoken(), build());
        opening.attached = Some(attached(&path));
        open(opening, &TaskTracker::new(), CancellationToken::new())
            .await
            .expect_err("the opening is refused")
    });
    let looked = folders.data.join(STORES).join(notes_of_the_drive());
    match &refusal {
        OpenError::Folder { folder, why } => {
            assert_eq!(folder, &looked);
            assert!(
                why.starts_with("weir could not tell whether the store is there: "),
                "{why}"
            );
        }
        other => panic!("{other:?}"),
    }
    let words = refusal.to_string();
    assert!(words.contains(&looked.display().to_string()), "{words}");
    not_there(&folders.state.join(STORES).join(notes_of_the_drive()));
}
