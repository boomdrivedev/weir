//! The built-in adapters of the statement in boomdrivedev/blueprints
//! `design/weir/requirements.md`, held once so every host runs one copy of
//! each.
//!
//! The folder drop and the meeting file are adapters like any other: each
//! is a function from paths to an adapter's lines, which a host takes as it
//! takes any adapter's
//! (the-built-in-adapters-speak-the-contract-like-any-adapter). The
//! signals-folder import is no adapter: it reads a body of captures made
//! before their inbox existed into import lines, which a host's import
//! operation alone writes
//! (an-import-is-written-by-the-import-operation-alone).
//!
//! Every function answers from its arguments alone and writes only into the
//! raw place it is handed (no-crate-keeps-state-or-outlives-its-call).

mod copy;
pub mod event_time;
pub mod folder;
pub mod meeting;
pub mod signals_folder;

#[cfg(test)]
mod tests;
