//! The helpers that a tool's tests take, and nothing else does: this crate
//! is a dev-dependency alone.
//!
//! [`restart_cases`] proves of a tool that a stop of its resident loses
//! nothing and does nothing twice, whichever of the four places it comes at.
//! The tool gives its own deciding function, records and acts, as a
//! [`RestartScenario`], with its own fakes of the outside
//! (an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated,
//! news-from-outside-wakes-a-tool-and-decides-nothing).

#![deny(missing_docs)]

mod restart;

pub use restart::{restart_cases, RestartScenario};

#[cfg(test)]
mod tests;
