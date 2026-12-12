//! The resident's skeleton, the one weir crate that keeps state and owns
//! tasks and processes past a call
//! (the-residents-skeleton-is-the-one-weir-crate-that-keeps-state,
//! one-weir-crate-holds-the-residents-skeleton-and-its-child-ownership).
//! Its parts, each bound by its claim:
//!
//! - **The store** ([`store`], [`sync`], [`health`]): the one way that a
//!   tool opens its store for a drive on its host, led by one process, and
//!   its sync with the store's object in the cloud, while `host.toml` names
//!   its drive or through a sync that the tool gives of its own, the
//!   cloud's origin, its principal and its source of sync tokens
//!   (a-tool-opens-its-store-for-a-drive-through-weir-resident,
//!   a-store-syncs-with-its-object-while-host-toml-names-its-drive,
//!   a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity).
//!   The store's events and its client id lie in its folder, and no secret
//!   lies in a file, a line or a log. An open store answers its sync's
//!   health when its tool asks: whether it is connected, how many of its
//!   events wait to go, its sync's last error, its token refusal, and the
//!   cloud's refusal of its push, which names the refused event and the
//!   cloud's reason while the events wait
//!   (a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend,
//!   a-refused-push-waits-on-its-copy-and-is-shown).
//! - **The check** ([`check`]): each event of a commit checked against
//!   the store as the cloud speaks it before LiveStore takes it, for its
//!   size, its version and its maker, so that a fault is refused on the
//!   host and never waits on the copy as a refused push
//!   (a-refused-push-waits-on-its-copy-and-is-shown).
//! - **The wait** ([`wait`]): a wait on a fact about one thing in the
//!   store, woken by a commit that changes the thing's rows and once a
//!   minute, never by a read
//!   (a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute).
//! - **The children** ([`children`]): the one call through which a tool
//!   starts each process, in a group of its own, recorded before its work,
//!   ended with its owner, held to the tool's limit, and swept when a
//!   resident starts
//!   (each-process-a-tool-starts-goes-through-weir-residents-child-call).
//! - **The tasks** ([`tasks`]): a resident's tasks on one tracker under one
//!   tree of stop tokens, its core's calls on the bounded blocking pool,
//!   the one runtime that its `main` builds, and its edge's clock
//!   (a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate).
//! - **The kit** (`kit`, the feature `kit`): what a unit test of a tool
//!   takes from the skeleton, on a paused clock, ending all that the test
//!   started (weir-residents-kit-makes-a-unit-test-the-easy-test).
//!
//! The crate names no tool: the tool gives its store's name, its state
//! folder, its schema and the store as the cloud speaks it, its queries,
//! its commands, its limits, and the path of `host.toml` or a sync of its
//! own.
#![deny(missing_docs)]

pub mod check;
pub mod children;
pub mod health;
#[cfg(feature = "kit")]
pub mod kit;
pub mod store;
pub mod sync;
pub mod tasks;
pub mod version;
pub mod wait;

#[cfg(test)]
mod tests;
