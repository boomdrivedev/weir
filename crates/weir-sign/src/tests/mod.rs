//! The crate's unit tests. Their keys are made in software when each test
//! runs (no-credential-in-the-repository). A test that runs a program runs
//! a script of its own in place of `ssh-keygen`, in a scratch folder: no
//! test runs the real program, touches a real key or reaches a network
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

mod check;
#[cfg(unix)]
mod keygen;
#[cfg(unix)]
mod keys;
mod names;
mod passkey;
mod soft;
