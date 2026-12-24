//! A host's registry statement for each ask that a resident's socket takes:
//! the text that a program sends to the cloud's registry as the host's
//! refresh token
//! (a-host-signs-in-to-the-registry-with-its-key-and-a-job-with-githubs-token).
//!
//! The statement is `weir-attach`'s, so neither the tool nor the program
//! that asks signs
//! (a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach).
//! This module opens no socket and reads no ask: the tool's own socket code
//! reads the ask, calls [`RegistryStatements::statement`] and writes the
//! answer in a form of the tool's
//! (residents-speak-json-lines-over-a-unix-socket).

use std::fmt;
use std::path::Path;
use std::sync::Arc;

use time::OffsetDateTime;
use weir_attach::{registry_statement, CallError, CallLabels, KeyStore, Origin, RegistryStatement};
use weir_bounded::Halt;

/// Registry statements for the hosts that a resident's tool names, each
/// signed at the time of its ask with the key that the key store keeps. A
/// resident makes that store with its own
/// [`Children`](crate::children::Children), so the key's read is a child of
/// the resident and holds no thread of its runtime
/// (no-wait-on-another-tool-holds-a-resident-past-its-bounds,
/// each-process-a-tool-starts-goes-through-weir-residents-child-call). It
/// keeps no statement and no key between two asks, so each asker gets the
/// statement's whole time, and none stands after the host is attached anew.
pub struct RegistryStatements {
    keys: Arc<dyn KeyStore + Send + Sync>,
    labels: CallLabels,
}

impl RegistryStatements {
    /// Statements signed with the keys in `keys`, under the call labels
    /// `labels`.
    pub fn new(keys: Arc<dyn KeyStore + Send + Sync>, labels: CallLabels) -> RegistryStatements {
        RegistryStatements { keys, labels }
    }

    /// The registry statement of the host attached by the `host.toml` at
    /// `host_toml`, for `origin`, the one that the asker's call reaches, at
    /// the system clock's time. The path picks the account, since a key is
    /// kept for each `host.toml`. `halt` ends the read of the host's key,
    /// and the ask then gives no statement. The answer is a credential: the
    /// tool writes it to the asker alone
    /// (no-record-of-weirs-holds-a-secret).
    ///
    /// The time is the system clock's and not the resident's
    /// [`Clock`](crate::tasks::Clock)'s, which can stand still while the
    /// machine sleeps, and the cloud refuses a time more than 300 seconds
    /// off.
    pub async fn statement(
        &self,
        host_toml: &Path,
        origin: &Origin,
        halt: &Halt,
    ) -> Result<RegistryStatement, CallError> {
        self.statement_at(host_toml, origin, OffsetDateTime::now_utc(), halt)
            .await
    }

    /// As [`RegistryStatements::statement`], at the time `now`.
    pub(crate) async fn statement_at(
        &self,
        host_toml: &Path,
        origin: &Origin,
        now: OffsetDateTime,
        halt: &Halt,
    ) -> Result<RegistryStatement, CallError> {
        registry_statement(
            &self.labels,
            host_toml,
            self.keys.as_ref(),
            origin,
            now,
            halt,
        )
        .await
    }
}

impl fmt::Debug for RegistryStatements {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RegistryStatements")
            .field("labels", &self.labels)
            .finish_non_exhaustive()
    }
}
