//! The resident's skeleton, the one weir crate that keeps state and owns
//! tasks past a call
//! (the-residents-skeleton-is-the-one-weir-crate-that-keeps-state).
//!
//! It holds the one way that a tool opens its store for a drive on its
//! host. An open store keeps a lock on its folder, LiveStore's leader and
//! session on the tool's tokio runtime, a task on the tool's tracker that
//! owns the store's end, and, while `host.toml` names the store's drive,
//! the sync with the store's object in the cloud and the store's last sync
//! token in memory between its connections. It keeps nothing else: the
//! store's events and its client id lie in the store's folder, and no
//! secret lies in a file, a line or a log. The crate names no tool: the
//! tool gives its store's name, its state folder, its schema, the path of
//! `host.toml` and the source of its sync tokens.
#![deny(missing_docs)]

pub mod children;
#[cfg(feature = "kit")]
pub mod kit;
pub mod store;
pub mod sync;
pub mod tasks;
pub mod wait;

#[cfg(test)]
mod tests;
