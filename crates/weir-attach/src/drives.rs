//! The host's drives: the host's own `host.toml`, which lists each drive
//! that no account holds and names the default drive, and the list of
//! every drive that the host keeps, read from the folder that its caller
//! gives (host-toml-lists-every-drive-the-host-keeps,
//! weir-attach-lists-the-hosts-drives-and-takes-each-tools-drive).
//!
//! The folder holds the host's own `host.toml` at its top, and each
//! account's `host.toml` at `accounts/<account id>/host.toml`
//! (a-hosts-attachment-lies-in-flumes-configuration-folder). weir names no
//! folder of a host's: the caller gives it.

/// The name of each `host.toml` of the folder: the host's own, at its top,
/// and each account's, in the account's folder under [`ACCOUNTS`].
pub const HOST_TOML: &str = "host.toml";

/// The folder, at the top of the folder that the caller gives, that holds
/// one folder for each account, named for the account's id, each with its
/// `host.toml`.
pub const ACCOUNTS: &str = "accounts";

/// The format and major version that the host's own `host.toml` records
/// (every-record-names-its-format-and-major).
pub const OWN_FORMAT: &str = "weir-host-drives/1";

/// Whether `text` is a drive's id: not empty, and each character an ASCII
/// letter, a digit, `-` or `_`. That is the set of characters LiveStore
/// allows in a store's id, so the host's files and a store's opening take
/// one form of id.
pub fn is_drive_id(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}
