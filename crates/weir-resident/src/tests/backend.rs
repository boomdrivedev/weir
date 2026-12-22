//! A store's backend follows host.toml where the file names its drive and
//! lists the store among its stores, a host.toml that does not read
//! refuses the opening of a store of any drive, a store of any drive syncs
//! as its tool gives, an opening gives host.toml or a sync and never both,
//! and a store with no backend opens no connection (store-sync,
//! a-drive-is-the-same-with-or-without-the-cloud,
//! a-store-syncs-with-its-object-while-host-toml-names-its-drive). An event that
//! names its maker names the principal as which its store syncs, and a
//! store with no backend checks no maker (commit-checks).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::{
    write_attachment, Attachment, AttachmentError, Call, CallError, Drive, Failure, Origin,
    SyncToken,
};
use weir_bounded::Halt;

use super::{
    build, folders, note, runtime, schema, spoken, spoken_with_maker, Asked, ANOTHER, HOST,
};
use crate::check::Unfit;
use crate::store::{open, CommitError, OpenError, OpenStore, Opening, LEDGER};
use crate::sync::{Attached, Backend, Given, Tokens};

/// A drive of the cloud that host.toml names.
const NAMED: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";

/// A drive of the cloud that it does not.
const OTHER: &str = "16fd2706-8baf-433b-82eb-8c7fada847da";

/// A source of tokens that counts its asks and refuses each, as the cloud
/// refuses a revoked host's key.
#[derive(Default)]
pub(crate) struct Refusing(pub AtomicUsize);

impl Tokens for Refusing {
    fn token<'a>(&'a self, _: &'a str, _: Option<SyncToken>, _: &'a Halt) -> Asked<'a> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Box::pin(std::future::ready(Err(failed(refused_key()))))
    }
}

/// The sync token call, failed `failure` at `https://cloud.example` on its
/// one try.
pub(crate) fn failed(failure: Failure) -> CallError {
    CallError::Failed {
        call: Call::SyncToken,
        origin: "https://cloud.example".into(),
        failure,
        tries: 1,
    }
}

/// The cloud's refusal of a revoked host's key.
pub(crate) fn refused_key() -> Failure {
    Failure::Refused {
        status: 401,
        refused: "key".into(),
        words: "The host's key is revoked.".into(),
    }
}

/// The attachment to the cloud at `origin` of a host that serves `drives`,
/// each listing the store `notes`.
pub(crate) fn attachment(origin: &str, drives: &[&str]) -> Attachment {
    Attachment {
        host_id: HOST.into(),
        account_id: "acct-1".into(),
        cloud_origin: Origin::of_address(origin).unwrap(),
        drives: drives
            .iter()
            .map(|id| Drive {
                id: id.to_string(),
                name: None,
                stores: vec!["notes".into()],
            })
            .collect(),
        tools: Default::default(),
    }
}

/// The path of a `host.toml` in `scratch` that attaches a host serving
/// `drives` to `https://cloud.example`.
pub(crate) fn host_toml(scratch: &Path, drives: &[&str]) -> PathBuf {
    let path = scratch.join("host.toml");
    write_attachment(&path, &attachment("https://cloud.example", drives)).unwrap();
    path
}

/// Opens `notes_<drive>` with the folders of `root`, the `host.toml` at
/// `path` and `tokens`.
async fn notes_of(
    root: &Path,
    drive: &str,
    path: &Path,
    tokens: Arc<Refusing>,
    tasks: &TaskTracker,
) -> Result<OpenStore, OpenError> {
    let mut opening = Opening::new(&folders(root), "notes", drive, schema(), spoken(), build());
    opening.attached = Some(Attached {
        host_toml: path.to_path_buf(),
        tokens,
    });
    open(opening, tasks, CancellationToken::new()).await
}

/// The backend that opening `notes_<drive>` with the folders of a scratch
/// folder gives, with a `host.toml` written by `write` in a scratch folder, and
/// the asks of its tokens.
fn backend(drive: &str, write: impl FnOnce(&Path) -> PathBuf) -> (Backend, usize) {
    backend_of_opening(
        |root| Opening::new(&folders(root), "notes", drive, schema(), spoken(), build()),
        write,
    )
}

/// The backend that opening the ledger's copy of `scope` through
/// [`Opening::ledger`] with the folders of a scratch folder gives, with a
/// `host.toml` written by `write` in a scratch folder, and the asks of its
/// tokens.
fn ledger_backend(scope: &str, write: impl FnOnce(&Path) -> PathBuf) -> (Backend, usize) {
    backend_of_opening(
        |root| Opening::ledger(&folders(root), scope, schema(), spoken(), build()),
        write,
    )
}

/// The backend of the store that `opening` gives for the folders of a
/// scratch folder, opened with a `host.toml` written by `write` in a scratch
/// folder, and the asks of its tokens.
fn backend_of_opening(
    opening: impl FnOnce(&Path) -> Opening,
    write: impl FnOnce(&Path) -> PathBuf,
) -> (Backend, usize) {
    let state = tempfile::tempdir().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let path = write(scratch.path());
    let tokens = Arc::new(Refusing::default());
    let mut opening = opening(state.path());
    opening.attached = Some(Attached {
        host_toml: path,
        tokens: tokens.clone(),
    });
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = open(opening, &tasks, CancellationToken::new())
            .await
            .unwrap();
        let backend = store.backend().clone();
        store.shut().await.unwrap();
        (backend, tokens.0.load(Ordering::SeqCst))
    })
}

#[test]
fn a_drive_that_host_toml_names() {
    let (backend, _) = backend(NAMED, |scratch| host_toml(scratch, &[OTHER, NAMED]));
    assert_eq!(
        backend,
        Backend::Cloud {
            origin: Origin::of_address("https://cloud.example").unwrap(),
            host: "hst-21fe31dfa154a261626bf854046fd227".to_string(),
        }
    );
}

#[test]
fn the_drive_local_on_an_attached_host() {
    let (backend, _) = backend("local", |scratch| host_toml(scratch, &[OTHER, "local"]));
    assert_eq!(
        backend,
        Backend::Cloud {
            origin: cloud(),
            host: HOST.to_string(),
        }
    );
}

/// The path of a `host.toml` in `scratch` that attaches a host serving the
/// drive [`NAMED`], whose `stores` are `stores`, to `https://cloud.example`.
fn host_toml_holding(scratch: &Path, stores: &[&str]) -> PathBuf {
    let path = scratch.join("host.toml");
    let mut attachment = attachment("https://cloud.example", &[NAMED]);
    attachment.drives[0].stores = stores.iter().map(|store| store.to_string()).collect();
    write_attachment(&path, &attachment).unwrap();
    path
}

#[test]
fn a_drive_that_holds_the_store() {
    let (backend, _) = backend(NAMED, |scratch| {
        host_toml_holding(scratch, &["files", "notes"])
    });
    assert_eq!(
        backend,
        Backend::Cloud {
            origin: cloud(),
            host: HOST.to_string(),
        }
    );
}

#[test]
fn a_drive_that_does_not_hold_the_store() {
    let (backend, asks) = backend(NAMED, |scratch| host_toml_holding(scratch, &["files"]));
    assert_eq!(backend, Backend::None);
    assert_eq!(asks, 0, "a sync token was asked for");
}

#[test]
fn a_drive_that_lists_no_stores() {
    let (backend, asks) = backend(NAMED, |scratch| host_toml_holding(scratch, &[]));
    assert_eq!(backend, Backend::None);
    assert_eq!(asks, 0, "a sync token was asked for");
}

#[test]
fn the_ledgers_copy_of_the_files_account() {
    let (backend, _) = ledger_backend("acct-1", |scratch| host_toml(scratch, &[]));
    assert_eq!(
        backend,
        Backend::Cloud {
            origin: cloud(),
            host: HOST.to_string(),
        }
    );
}

#[test]
fn the_ledgers_copy_of_another_account() {
    let (backend, asks) = ledger_backend("acct-2", |scratch| host_toml(scratch, &[NAMED]));
    assert_eq!(backend, Backend::None);
    assert_eq!(asks, 0, "a sync token was asked for");
}

#[test]
fn a_drive_that_lists_the_ledger() {
    let (backend, asks) = ledger_backend(NAMED, |scratch| host_toml_holding(scratch, &[LEDGER]));
    assert_eq!(backend, Backend::None);
    assert_eq!(asks, 0, "a sync token was asked for");
}

#[test]
fn a_drive_that_host_toml_does_not_name() {
    let (backend, asks) = backend(NAMED, |scratch| host_toml(scratch, &[OTHER]));
    assert_eq!(backend, Backend::None);
    assert_eq!(asks, 0);
}

#[test]
fn a_host_that_is_not_attached() {
    let (backend, asks) = backend(NAMED, |scratch| scratch.join("host.toml"));
    assert_eq!(backend, Backend::None);
    assert_eq!(asks, 0);
}

/// The principal as which a store that its tool gives a sync syncs.
const PRINCIPAL: &str = "principal-1";

/// The origin of the cloud of the tests' `host.toml` and of the tests'
/// own sync.
fn cloud() -> Origin {
    Origin::of_address("https://cloud.example").unwrap()
}

/// A sync of the test's own with the cloud at [`cloud`], as [`PRINCIPAL`],
/// whose sync tokens come from `tokens`.
pub(crate) fn given(tokens: Arc<Refusing>) -> Given {
    Given {
        origin: cloud(),
        principal: PRINCIPAL.to_string(),
        tokens,
    }
}

/// Opens `notes_<drive>` with the folders of `root`, `spoken` and a sync
/// of the test's own whose tokens come from `tokens`, and with no
/// `host.toml`.
async fn given_notes(
    root: &Path,
    drive: &str,
    spoken: crate::check::Spoken,
    tokens: Arc<Refusing>,
    tasks: &TaskTracker,
) -> Result<OpenStore, OpenError> {
    let mut opening = Opening::new(&folders(root), "notes", drive, schema(), spoken, build());
    opening.given = Some(given(tokens));
    open(opening, tasks, CancellationToken::new()).await
}

#[test]
fn a_drive_given_a_sync() {
    assert_eq!(
        given_backend(NAMED),
        Backend::Given {
            origin: cloud(),
            principal: PRINCIPAL.to_string(),
        }
    );
}

/// The backend that opening `notes_<drive>` in a scratch state folder
/// with a sync of the test's own gives.
fn given_backend(drive: &str) -> Backend {
    let state = tempfile::tempdir().unwrap();
    let tokens = Arc::new(Refusing::default());
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = given_notes(state.path(), drive, spoken(), tokens, &tasks)
            .await
            .unwrap();
        let backend = store.backend().clone();
        store.shut().await.unwrap();
        backend
    })
}

#[test]
fn the_drive_local_given_a_sync() {
    assert_eq!(
        given_backend("local"),
        Backend::Given {
            origin: cloud(),
            principal: PRINCIPAL.to_string(),
        }
    );
}

#[test]
fn an_opening_that_gives_both() {
    let state = tempfile::tempdir().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let path = host_toml(scratch.path(), &[NAMED]);
    let (attached, given_tokens) = (Arc::new(Refusing::default()), Arc::new(Refusing::default()));
    let refusal = runtime().block_on(async {
        let mut opening = Opening::new(
            &folders(state.path()),
            "notes",
            NAMED,
            schema(),
            spoken(),
            build(),
        );
        opening.attached = Some(Attached {
            host_toml: path.clone(),
            tokens: attached.clone(),
        });
        opening.given = Some(given(given_tokens.clone()));
        open(opening, &TaskTracker::new(), CancellationToken::new())
            .await
            .expect_err("the opening is refused")
    });
    match &refusal {
        OpenError::AttachedAndGiven { host_toml, origin } => {
            assert_eq!(host_toml, &path);
            assert_eq!(origin, &cloud());
        }
        other => panic!("{other:?}"),
    }
    let words = refusal.to_string();
    assert!(words.contains(&path.display().to_string()), "{words}");
    assert!(words.contains("https://cloud.example"), "{words}");
    assert_eq!(
        std::fs::read_dir(state.path()).unwrap().count(),
        0,
        "a folder was made"
    );
    assert_eq!(attached.0.load(Ordering::SeqCst), 0);
    assert_eq!(given_tokens.0.load(Ordering::SeqCst), 0);
}

/// The path of a `host.toml` in `scratch` that names `drives` and the
/// format `weir-attachment/2`, which weir does not read.
fn later_host_toml(scratch: &Path, drives: &[&str]) -> PathBuf {
    let path = host_toml(scratch, drives);
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("weir-attachment/1"));
    std::fs::write(
        &path,
        text.replace("weir-attachment/1", "weir-attachment/2"),
    )
    .unwrap();
    path
}

/// The opening of `notes_<drive>` beside a `host.toml` of the format
/// `weir-attachment/2` that names `drives`, which must be refused, naming
/// the file and its `format`, with no folder made and no token asked for.
fn refused_beside_a_later_format(drive: &str, drives: &[&str]) {
    let state = tempfile::tempdir().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let path = later_host_toml(scratch.path(), drives);
    let tokens = Arc::new(Refusing::default());
    let refusal = runtime().block_on(async {
        notes_of(
            state.path(),
            drive,
            &path,
            tokens.clone(),
            &TaskTracker::new(),
        )
        .await
        .expect_err("the opening is refused")
    });
    match &refusal {
        OpenError::Attachment(AttachmentError::Refused {
            path: file,
            refusals,
        }) => {
            assert_eq!(file, &path);
            assert!(
                refusals.iter().any(|refusal| refusal.key == "format"),
                "{refusals:?}"
            );
        }
        other => panic!("{other:?}"),
    }
    let words = refusal.to_string();
    assert!(words.contains(&path.display().to_string()), "{words}");
    assert!(words.contains("format"), "{words}");
    assert_eq!(
        std::fs::read_dir(state.path()).unwrap().count(),
        0,
        "a folder was made"
    );
    assert_eq!(tokens.0.load(Ordering::SeqCst), 0);
}

#[test]
fn a_host_toml_of_a_later_format() {
    refused_beside_a_later_format(NAMED, &[NAMED]);
}

#[test]
fn the_drive_local_beside_a_host_toml_that_does_not_read() {
    for drives in [&[NAMED][..], &["local"][..]] {
        refused_beside_a_later_format("local", drives);
    }
}

#[test]
fn a_store_of_local_open_and_committed() {
    let state = tempfile::tempdir().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let path = host_toml(scratch.path(), &[NAMED]);
    let tokens = Arc::new(Refusing::default());
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = notes_of(state.path(), "local", &path, tokens.clone(), &tasks)
            .await
            .unwrap();
        assert!(
            store.leader().unwrap().sync_backend().is_none(),
            "a backend was made"
        );
        store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        store.shut().await.unwrap();
    });
    assert_eq!(
        tokens.0.load(Ordering::SeqCst),
        0,
        "a sync token was asked for"
    );
}

/// The commit of the tests' `v1.NoteWritten` whose maker's field, `text`,
/// holds `maker`, to `notes_<drive>` opened with the maker's `Spoken`,
/// a `host.toml` that names the drive [`NAMED`], and a source of tokens
/// that refuses each ask, so that a store of that drive syncs as [`HOST`]
/// and reaches no network.
fn committed(drive: &str, maker: &str) -> Result<(), CommitError> {
    let state = tempfile::tempdir().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let path = host_toml(scratch.path(), &[NAMED]);
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let mut opening = Opening::new(
            &folders(state.path()),
            "notes",
            drive,
            schema(),
            spoken_with_maker(),
            build(),
        );
        opening.attached = Some(Attached {
            host_toml: path,
            tokens: Arc::new(Refusing::default()),
        });
        let store = open(opening, &tasks, CancellationToken::new())
            .await
            .unwrap();
        let synced_as = match store.backend() {
            Backend::Cloud { host, .. } => Some(host.as_str()),
            Backend::Given { principal, .. } => Some(principal.as_str()),
            Backend::None => None,
        };
        assert_eq!(synced_as, (drive == NAMED).then_some(HOST));
        let committed = store.commit(vec![note("note-1", maker).into()]).await;
        store.shut().await.unwrap();
        committed
    })
}

#[test]
fn an_event_made_by_its_host() {
    committed(NAMED, HOST).unwrap();
}

#[test]
fn an_event_made_by_another() {
    let refusal = committed(NAMED, ANOTHER).expect_err("the commit is refused");
    match &refusal {
        CommitError::Unfit { why, .. } => assert_eq!(
            why,
            &Unfit::Maker {
                field: "text".to_string()
            }
        ),
        other => panic!("{other:?}"),
    }
    let words = refusal.to_string();
    assert!(words.contains("`text`"), "{words}");
    assert!(!words.contains(ANOTHER), "{words}");
}

#[test]
fn a_store_with_no_backend_checks_no_maker() {
    committed("local", ANOTHER).unwrap();
}

/// The commit of the tests' `v1.NoteWritten` whose maker's field, `text`,
/// holds `maker`, to `notes_<drive>` of the drive [`NAMED`], opened with
/// the maker's `Spoken` and a sync of the test's own as [`PRINCIPAL`],
/// whose source refuses each ask, so that the store reaches no network.
fn committed_given(maker: &str) -> Result<(), CommitError> {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let tokens = Arc::new(Refusing::default());
        let store = given_notes(state.path(), NAMED, spoken_with_maker(), tokens, &tasks)
            .await
            .unwrap();
        assert!(
            matches!(store.backend(), Backend::Given { principal, .. } if principal == PRINCIPAL),
            "{:?}",
            store.backend()
        );
        let committed = store.commit(vec![note("note-1", maker).into()]).await;
        store.shut().await.unwrap();
        committed
    })
}

#[test]
fn an_event_made_by_the_principal_given() {
    committed_given(PRINCIPAL).unwrap();
}

#[test]
fn an_event_made_by_another_than_the_principal_given() {
    let refusal = committed_given(HOST).expect_err("the commit is refused");
    match &refusal {
        CommitError::Unfit { why, .. } => assert_eq!(
            why,
            &Unfit::Maker {
                field: "text".to_string()
            }
        ),
        other => panic!("{other:?}"),
    }
    let words = refusal.to_string();
    assert!(words.contains("`text`"), "{words}");
    assert!(!words.contains(HOST), "{words}");
}
