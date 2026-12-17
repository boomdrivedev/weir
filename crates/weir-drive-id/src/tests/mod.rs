//! The crate's unit tests. Their keys are RFC 8032's published test keys
//! or are made from random seeds when each test runs
//! (no-credential-in-the-repository). No test runs a program, reads a file
//! but the crate's own or reaches a network
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

use crate::DriveIdKey;

mod join;
mod key;
mod names;

/// The private half of RFC 8032's first test key: a published test vector
/// that belongs to no real drive.
pub(crate) const RFC_8032_FIRST: [u8; 32] = [
    0x9d, 0x61, 0xb1, 0x9d, 0xef, 0xfd, 0x5a, 0x60, 0xba, 0x84, 0x4a, 0xf4, 0x92, 0xec, 0x2c, 0xc4,
    0x44, 0x49, 0xc5, 0x69, 0x7b, 0x32, 0x69, 0x19, 0x70, 0x3b, 0xac, 0x03, 0x1c, 0xae, 0x7f, 0x60,
];

/// The id of the drive of RFC 8032's first test key.
pub(crate) const FIRST_ID: &str = "18bff7b3-2316-55de-aade-38259fb31fd0";

/// RFC 8032's first test key, as a drive's id key.
pub(crate) fn first_key() -> DriveIdKey {
    DriveIdKey::from_seed(&RFC_8032_FIRST)
}

/// `bytes` as lowercase hex digits.
pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
