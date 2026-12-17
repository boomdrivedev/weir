//! The crate's unit tests. Their keys are RFC 8032's published test keys
//! or are made from random seeds when each test runs
//! (no-credential-in-the-repository). No test runs a program, reads a file
//! but the crate's own or reaches a network
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

mod names;
