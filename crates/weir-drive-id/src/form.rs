//! The one form of a drive's id: not empty, and each character an ASCII
//! letter, a digit, `-` or `_`. That is the set of characters LiveStore
//! allows in a store's id, so the host's `host.toml` files and a store's
//! opening take one form of id, and both a host's drive's id and `local`
//! fit it (a-rule-two-tools-apply-has-one-owner,
//! a-store-of-a-drive-is-named-by-its-store-and-its-drive). A host's
//! drive's id, which [`drive_id_of`](crate::drive_id_of) gives, is a
//! narrower form inside this one.
//!
//! And the one form of a store's name, the other half of a store's id: 1
//! to 32 lowercase letters and digits, starting with a letter, as the cloud
//! accepts it. A store's opening and an adapter's declaration of its trigger
//! take that one form (a-rule-two-tools-apply-has-one-owner).

use std::fmt;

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

/// A drive's id: a non-empty string of letters, digits, `-` and `_`, the
/// one form of id that the host's `host.toml` files take too. That is the
/// set of characters LiveStore allows in a store's id, and both a UUID and
/// `local` fit it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveId(String);

impl DriveId {
    /// Checks `drive`, or refuses it by name.
    pub fn new(drive: &str) -> Result<DriveId, NotADriveId> {
        if is_drive_id(drive) {
            Ok(DriveId(drive.to_string()))
        } else {
            Err(NotADriveId {
                drive: drive.to_string(),
            })
        }
    }

    /// The drive's id.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Why a text is no drive's id. It names the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotADriveId {
    /// The text that is no drive's id.
    pub drive: String,
}

impl fmt::Display for NotADriveId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the drive `{}` is not a drive's id: letters, digits, `-` and `_`, and not empty",
            self.drive
        )
    }
}

impl std::error::Error for NotADriveId {}

/// The longest store name the cloud accepts.
const NAME_MOST: usize = 32;

/// A store's name in the form the cloud accepts: 1 to 32 lowercase letters
/// and digits, starting with a letter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreName(String);

impl StoreName {
    /// Checks `name`, or refuses it by name.
    pub fn new(name: &str) -> Result<StoreName, NotAStoreName> {
        let mut letters = name.chars();
        let starts = letters.next().is_some_and(|c| c.is_ascii_lowercase());
        let rest = letters.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
        if starts && rest && name.len() <= NAME_MOST {
            Ok(StoreName(name.to_string()))
        } else {
            Err(NotAStoreName {
                name: name.to_string(),
            })
        }
    }

    /// The name.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Why a text is no store's name. It names the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotAStoreName {
    /// The text that is no store's name.
    pub name: String,
}

impl NotAStoreName {
    /// The form of a store's name, in weir's words.
    pub const FORM: &'static str = "1 to 32 lowercase letters and digits, starting with a letter";
}

impl fmt::Display for NotAStoreName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the store's name `{}` is not one the cloud takes: {}",
            self.name,
            NotAStoreName::FORM
        )
    }
}

impl std::error::Error for NotAStoreName {}
