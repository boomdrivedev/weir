//! The log of an open store and its sync's state, for a tool to read alone:
//! LiveStore's leader, which holds both, takes a push of any event, so no
//! tool gets it
//! (weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store).

use std::fmt;
use std::sync::PoisonError;

use livestore_core::{Event, SyncState};
use livestore_schema::SqlValue;
use livestore_sqlite::db::query_rows_with;
use livestore_sqlite::{EventQuery, Row};
use livestore_sync::Leader;
use tokio::sync::watch;

use crate::store::OpenStore;

/// The log of an open store and the state of its sync, to read alone.
pub struct Log(Leader);

impl fmt::Debug for Log {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Log").finish_non_exhaustive()
    }
}

impl Log {
    /// The events that `query` asks for, in the log's order: LiveStore's own
    /// query, by numbers and by names, which gives a page of at most its
    /// `batch_size`. Each event has its number and the client that wrote it.
    /// Fails with SQLite's words.
    pub fn events(&self, query: &EventQuery) -> Result<Vec<Event>, String> {
        let db = self.0.db().lock().unwrap_or_else(PoisonError::into_inner);
        db.query_events(query).map_err(|error| error.to_string())
    }

    /// The rows that the one SQL statement `sql` reads from the log's file
    /// with `binds`. A statement that SQLite does not say only reads, or
    /// that gives no row by its form, is refused before it runs. Fails with
    /// the words of why.
    pub fn rows(&self, sql: &str, binds: &[SqlValue]) -> Result<Vec<Row>, String> {
        let db = self.0.db().lock().unwrap_or_else(PoisonError::into_inner);
        let log = db.eventlog_conn();
        let reads = log
            .prepare(sql)
            .map(|statement| statement.readonly() && statement.column_count() > 0)
            .map_err(|error| error.to_string())?;
        if !reads {
            return Err("the statement does not only read, so it was not run".to_string());
        }
        query_rows_with(log, sql, binds).map_err(|error| error.to_string())
    }

    /// LiveStore's state of the store's sync as it changes: the log's head,
    /// the head that the store's object confirmed, and each event that waits
    /// to go.
    pub fn sync_state(&self) -> watch::Receiver<SyncState> {
        self.0.sync_state()
    }
}

impl OpenStore {
    /// The store's log, or none once its shut has begun. What a tool keeps
    /// of it past the shut keeps the store's databases open.
    pub fn log(&self) -> Option<Log> {
        if self.ending().is_cancelled() {
            return None;
        }
        self.leader().map(Log)
    }
}
