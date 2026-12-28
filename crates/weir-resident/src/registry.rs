//! The drive's registry, as the cloud names it to an open store
//! (a-timber-sync-tokens-answer-names-the-drives-registry).
//!
//! The cloud names the registry in its answer to the ask for a sync token
//! of the store that publishes the drive's versions, and the store's sync
//! holds that token. So a tool learns the registry from its open store,
//! through [`OpenStore::registry`](crate::store::OpenStore::registry), and
//! makes no call of its own to the cloud for it.
//!
//! The ask follows the rules of each other ask for the store's token. The
//! token held answers while it is not due, and otherwise the source's next,
//! which the store's next connection then takes
//! (a-sync-token-is-renewed-five-minutes-before-its-end). While the cloud's
//! refusal is kept, nothing is asked
//! (a-stores-sync-keeps-the-clouds-refusal-of-its-token-for-an-hour). So a
//! registry that the drive's owner changed reaches the tool with the next
//! token.
//!
//! A tool's client can wait on the ask, so it ends at the bound that the
//! tool names, at most weir-bounded's [`TRY_FOR`], and at the store's shut
//! (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
//!
//! The crate opens no socket for the answer: a tool that gives it to its
//! clients does so on its own socket.

use std::fmt;
use std::time::Duration;

use tokio::time::sleep;
use weir_attach::DriveRegistry;
use weir_bounded::{grouped, Halt, Stopped, TRY_FOR};

use crate::health::Memory;
use crate::sync::{token_of, TokenSource};

/// Why an open store gave no answer to an ask for its drive's registry.
/// Each variant names the store, and none holds a part of a token, a
/// statement or a key. A cloud that names no registry is no failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryError {
    /// The store has no backend, so no cloud names its drive's registry, and
    /// nothing was asked.
    NoBackend {
        /// The store's id.
        store: String,
    },
    /// The ask for the store's sync token failed, or the cloud refused an
    /// ask within the hour, so nothing was asked. The store stays open.
    Token {
        /// The store's id.
        store: String,
        /// The failure's words, as the store's health gives them.
        why: String,
    },
    /// The ask was still going at its bound, and was stopped. A later ask
    /// may pass.
    AtLimit {
        /// The store's id.
        store: String,
        /// How long the ask waited: the shorter of the tool's bound and
        /// weir-bounded's limit for a call to a remote.
        limit: Duration,
    },
    /// The store is shut, or shut while the ask waited.
    Shut {
        /// The store's id.
        store: String,
    },
}

impl fmt::Display for RegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RegistryError::NoBackend { store } => write!(
                f,
                "the store {store} has no backend, so no cloud names its drive's registry, and nothing was asked"
            ),
            RegistryError::Token { store, why } => write!(
                f,
                "the store {store} cannot give its drive's registry: {why}"
            ),
            RegistryError::AtLimit { store, limit } => write!(
                f,
                "the ask of the store {store} for its drive's registry was still going after {}, and was stopped",
                weir_bounded::span(*limit)
            ),
            RegistryError::Shut { store } => write!(
                f,
                "the store {store} is shut, so it gives no registry of its drive"
            ),
        }
    }
}

impl std::error::Error for RegistryError {}

/// The registry that the sync token of the store `store_id` holds, or none
/// where it holds none. The token is `source`'s, by the rule of
/// [`token_of`], which keeps a failure in `memory`. The ask ends at the
/// shorter of `within` and [`TRY_FOR`], where it leaves no failure in
/// `memory`, since nothing failed, and at once at `halt`, the store's.
pub(crate) async fn ask(
    store_id: &str,
    source: &TokenSource,
    memory: &Memory,
    halt: &Halt,
    within: Duration,
) -> Result<Option<DriveRegistry>, RegistryError> {
    let store = store_id.to_string();
    let limit = within.min(TRY_FOR);
    let asked = token_of(store_id, source, memory, halt);
    match grouped(asked, sleep(limit), halt).await {
        Ok(Ok(token)) => Ok(token.registry().cloned()),
        // The halt ends the source's ask too, whose failure can come first.
        Ok(Err(_)) if halt.halted() => Err(RegistryError::Shut { store }),
        Ok(Err(why)) => Err(RegistryError::Token { store, why }),
        Err(Stopped::AtLimit) => Err(RegistryError::AtLimit { store, limit }),
        Err(Stopped::Halted) => Err(RegistryError::Shut { store }),
    }
}
