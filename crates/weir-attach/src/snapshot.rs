//! A store's snapshot ask: on a store's sync token, the cloud gives the
//! newest snapshot its object keeps of the store, or none
//! (a-hosts-snapshot-ask-cuts-its-account-ledger, the cloud's). weir asks
//! it with `GET <origin>/sync/snapshot?storeId=<id>`, at the host's sync
//! door, and reads the answer as version 1 of `calls/sync`'s
//! `SnapshotAnswer`, past each property that the pinned version lacks,
//! since a version that production speaks only grows
//! (each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published,
//! a-released-schema-version-only-grows).
//! It fetches no snapshot's bytes and reads no `LedgerSnapshot`: a host
//! never starts its copy from a snapshot, and a caller takes the
//! snapshot's checkpoint, the store's signed head at its event.
//!
//! The ask carries no statement and reads no key: the store's sync token,
//! which the caller holds from [`crate::sync_token`], is its credential,
//! sent as `Authorization: Bearer <token>`, as the file calls send it
//! (a-store-syncs-with-its-object-while-host-toml-names-its-drive). It is
//! async on its caller's tokio runtime, each try within the family's limit
//! and its caller's halt, and it tries again under the sync token call's
//! policy after a busy answer and a try that reached no cloud, each try
//! sending the same token
//! (weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy,
//! no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit,
//! every-call-to-a-remote-runs-under-one-retry-policy). Any other status
//! ends it at once, naming the status. No error and no debug form holds
//! the token (no-record-of-weirs-holds-a-secret), and weir keeps nothing
//! of the answer past the call (no-crate-keeps-state-or-outlives-its-call).

use std::time::Duration;

use serde_json::Value;
use weir_bounded::{Halt, TRY_FOR};

use crate::calls::{fetched, fetched_status, Answered, Fetch};
use crate::error::{Call, CallError, Failure};
use crate::origin::Origin;
use crate::policy::Policy;
use crate::statement::field;
use crate::sync_bodies::{read, v1, Body};
use crate::tokens::SyncToken;

/// The cloud's answer to a store's snapshot ask: the store, and its newest
/// snapshot, or none where its object keeps none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreSnapshot {
    store: String,
    snapshot: Option<Snapshot>,
}

impl StoreSnapshot {
    /// The id of the store the snapshot is of.
    pub fn store(&self) -> &str {
        &self.store
    }

    /// The store's newest snapshot, or none where its object keeps none.
    pub fn snapshot(&self) -> Option<&Snapshot> {
        self.snapshot.as_ref()
    }
}

/// A store's snapshot, as the cloud names it: its event, the store's head
/// that its object signed at that event, the SHA-256 and the size of its
/// bytes, and LiveStore's name of its tables' file, none for an account's
/// ledger.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    event: u64,
    checkpoint: String,
    sha256: String,
    size: u64,
    tables: Option<String>,
}

impl Snapshot {
    /// The snapshot's event: the last event of the segment cut.
    pub fn event(&self) -> u64 {
        self.event
    }

    /// The store's head as its object signed it at the snapshot's event: a
    /// C2SP checkpoint in a C2SP signed note, as text.
    pub fn checkpoint(&self) -> &str {
        &self.checkpoint
    }

    /// The SHA-256 of the snapshot's bytes, in 64 lowercase hex digits.
    pub fn sha256(&self) -> &str {
        &self.sha256
    }

    /// The snapshot's size in bytes.
    pub fn size(&self) -> u64 {
        self.size
    }

    /// LiveStore's name of the file of the store's state database, or none
    /// for an account's ledger, whose snapshot holds no table.
    pub fn tables(&self) -> Option<&str> {
        self.tables.as_deref()
    }
}

/// The newest snapshot of the store that `token` is for, asked of the cloud
/// at `origin`, the cloud's origin that the host syncs with, on `token`,
/// the store's sync token that the caller holds. A store id that is empty
/// or holds a NUL byte is refused before any call. The ask tries again
/// under the sync token call's policy, and ends at `halt`.
pub async fn snapshot(
    origin: &Origin,
    token: &SyncToken,
    halt: &Halt,
) -> Result<StoreSnapshot, CallError> {
    snapshot_within(origin, token, halt, TRY_FOR, &Policy::default()).await
}

/// [`snapshot`] with each try's timeout set to `limit` and its policy
/// `policy`, so a test can use shorter ones.
pub(crate) async fn snapshot_within(
    origin: &Origin,
    token: &SyncToken,
    halt: &Halt,
    limit: Duration,
    policy: &Policy,
) -> Result<StoreSnapshot, CallError> {
    let store = token.store();
    field("store id", store)?;
    let query: String = url::form_urlencoded::byte_serialize(store.as_bytes()).collect();
    let path = format!("/sync/snapshot?storeId={query}");
    let authorization = format!("Bearer {}", token.token());
    let fetch = Fetch::new(Call::Snapshot, origin, &path, Some(&authorization), limit)?;
    fetched(
        fetch,
        |answered| snapshot_of(answered, store),
        halt,
        Some(policy),
    )
    .await
}

/// The snapshot in a try's answer to the ask for the store `asked`: a 200
/// of JSON read by `SnapshotAnswer`'s schema of version 1, which leaves out
/// each property that the pinned version lacks, naming that store.
fn snapshot_of(answered: &Answered, asked: &str) -> Result<StoreSnapshot, Failure> {
    fetched_status(answered)?;
    let unreadable = |why: String| Failure::Unreadable(why);
    let value: Value = serde_json::from_slice(answered.bytes())
        .map_err(|_| unreadable("its 200 answer is not JSON".into()))?;
    let value = read(Body::SnapshotAnswer, value).map_err(unreadable)?;
    let answer: v1::SnapshotAnswer = serde_json::from_value(value).map_err(|error| {
        unreadable(format!(
            "its 200 answer does not read as SnapshotAnswer: {error}"
        ))
    })?;
    if answer.store.0 != asked {
        return Err(unreadable(format!(
            "it gives the snapshot of the store {}, and the ask was for {asked}",
            answer.store.0
        )));
    }
    let snapshot = answer
        .snapshot
        .map(|snapshot| {
            let whole = |what: &str, number: i64| {
                u64::try_from(number)
                    .map_err(|_| unreadable(format!("its snapshot's {what} {number} is below 0")))
            };
            Ok::<_, Failure>(Snapshot {
                event: whole("event", snapshot.event.0)?,
                checkpoint: snapshot.checkpoint,
                sha256: snapshot.sha256.0,
                size: whole("size", snapshot.size)?,
                tables: snapshot.tables,
            })
        })
        .transpose()?;
    Ok(StoreSnapshot {
        store: answer.store.0,
        snapshot,
    })
}
