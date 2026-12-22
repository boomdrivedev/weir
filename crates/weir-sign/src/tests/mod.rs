//! The crate's unit tests. Their keys are made in software when each test
//! runs (no-credential-in-the-repository). A test that runs a program runs
//! a script of its own in place of `ssh-keygen`, in a scratch folder: no
//! test runs the real program, touches a real key or reaches a network
//! (logic-is-tested-as-units-and-few-tests-run-the-binary). They sign
//! with the crate's software keys, [`crate::soft`], so each test that
//! signs builds with the feature `soft`, as the project's checks build it.

#[cfg(feature = "soft")]
mod check;
#[cfg(all(unix, feature = "soft"))]
mod keygen;
#[cfg(all(unix, feature = "soft"))]
mod keys;
mod names;
#[cfg(feature = "soft")]
mod passkey;
#[cfg(feature = "soft")]
mod soft;
