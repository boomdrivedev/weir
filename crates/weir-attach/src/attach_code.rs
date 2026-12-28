//! An attach code as the machine reads it before it sends it:
//! `bda1.<account>.<id>.<secret>`, which names the account that the
//! machine attaches to
//! (a-machine-attaches-once-through-weir-attach-for-every-tool). A code of
//! another form, such as one cut short in a paste, is refused before
//! anything is sent. A code is a secret: it is held in memory that is
//! wiped, and no words and no debug form hold a part of it
//! (no-record-of-weirs-holds-a-secret).

use std::fmt;

use zeroize::Zeroizing;

use crate::folder::names_a_folder;

/// The first part of an attach code, which names its form.
const FORM: &str = "bda1";

/// How many characters of base64url an attach code's secret holds.
const SECRET: usize = 43;

/// An attach code of the form that the cloud gives, and its account.
pub(crate) struct AttachCode {
    text: Zeroizing<String>,
    account: String,
}

/// An attach code of another form. It holds no part of the code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NoAttachCode;

impl AttachCode {
    /// Reads `text` as an attach code: four parts split at `.`, the form's
    /// name, the account's id, which names a folder, the code's id, not
    /// empty and with no whitespace, and the secret, 43 characters of
    /// base64url.
    pub(crate) fn read(text: &str) -> Result<AttachCode, NoAttachCode> {
        let parts: Vec<&str> = text.split('.').collect();
        let [FORM, account, id, secret] = parts[..] else {
            return Err(NoAttachCode);
        };
        let of_the_form = names_a_folder(account)
            && !id.is_empty()
            && !id.contains(char::is_whitespace)
            && secret.len() == SECRET
            && secret
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'));
        if !of_the_form {
            return Err(NoAttachCode);
        }
        Ok(AttachCode {
            text: Zeroizing::new(text.to_string()),
            account: account.to_string(),
        })
    }

    /// The id of the account that the code attaches a machine to.
    pub(crate) fn account(&self) -> &str {
        &self.account
    }

    /// The code itself, which is a secret.
    pub(crate) fn text(&self) -> &str {
        &self.text
    }
}

impl fmt::Debug for AttachCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AttachCode").finish_non_exhaustive()
    }
}

impl fmt::Display for NoAttachCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "the attach code is not of the form that the cloud gives, so nothing was sent: give the whole code, or take a new one",
        )
    }
}

impl std::error::Error for NoAttachCode {}
