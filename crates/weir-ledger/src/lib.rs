//! The reader of the host's copy of an account's ledger: the one reader
//! through which every tool that counts approvals reads the account's
//! teams and their members, so that no tool parses the ledger's form
//! (weir-reads-the-hosts-copy-of-the-ledger-for-every-tool). It reads a
//! copy that `weir-resident` opened, and keeps nothing
//! (the-residents-skeleton-is-the-one-weir-crate-that-keeps-state,
//! no-crate-keeps-state-or-outlives-its-call).
#![deny(missing_docs)]
