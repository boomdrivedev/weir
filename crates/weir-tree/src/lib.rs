//! The one tree of a store's log, which every tool that checks a store's
//! log takes from weir (each-stores-log-is-proved-by-a-hash-tree,
//! a-capability-is-built-once-in-the-context-responsible-for-it): the form
//! of a store's document, each event's leaf in its store's tree, and each
//! store's chain of events with its tree's root at each size, read from
//! the tree's right edge, and each signed head read as a checkpoint of its
//! own store, signed by a head key that its caller gives, its root held to
//! the tree's where the events give its size and otherwise tied by a
//! consistency proof to a head that holds, and each event held alone tied
//! by an inclusion proof to a head that holds.
//!
//! The domain of each head's origin is its caller's: the crate names no
//! tool of the family (weirs-code-names-no-tool-of-the-family-and-no-source).
//! It reads no file, clock, network or random source, so it builds for
//! wasm32-unknown-unknown, where timber's page module and Boom's judge run
//! the tree.

#![deny(missing_docs)]
