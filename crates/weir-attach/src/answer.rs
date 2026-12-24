//! The one answer of an attach, which every front door writes: a JSON
//! object of `attached` or of `refused`, and the exit of each
//! (a-machine-attaches-once-through-weir-attach-for-every-tool). A usage
//! error's exit, 2, is the caller's, whose parser alone sees one. Neither
//! form holds a byte of a key, a sign-in's secret or an attach code
//! (no-record-of-weirs-holds-a-secret).

use std::fmt;

use serde::Serialize;

use crate::attach_machine::{AttachRefused, Attached};

/// The answer of an attach. Its text, by [`fmt::Display`], is one JSON
/// object on one line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Answer {
    /// The machine is attached.
    Attached {
        /// The host's id.
        host: String,
        /// The account's id.
        account: String,
        /// The cloud's origin.
        cloud: String,
        /// Each drive that the account's `host.toml` lists.
        drives: Vec<AnswerDrive>,
        /// The path of the account's `host.toml`.
        file: String,
    },
    /// The machine was not attached.
    Refused {
        /// What failed.
        words: String,
    },
}

/// A drive of an [`Answer`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AnswerDrive {
    /// The drive's id.
    pub id: String,
    /// The drive's name, left out where it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl Answer {
    /// The answer of the flow's `result`.
    pub fn of(result: &Result<Attached, AttachRefused>) -> Answer {
        match result {
            Ok(attached) => Answer::Attached {
                host: attached.attachment.host_id.clone(),
                account: attached.attachment.account_id.clone(),
                cloud: attached.attachment.cloud_origin.as_str().to_string(),
                drives: attached
                    .attachment
                    .drives
                    .iter()
                    .map(|drive| AnswerDrive {
                        id: drive.id.clone(),
                        name: drive.name.clone(),
                    })
                    .collect(),
                file: attached.file.display().to_string(),
            },
            Err(refused) => Answer::Refused {
                words: refused.to_string(),
            },
        }
    }

    /// The exit of a command that writes the answer: 0 where the machine is
    /// attached, and 1 where it is not.
    pub fn exit(&self) -> u8 {
        match self {
            Answer::Attached { .. } => 0,
            Answer::Refused { .. } => 1,
        }
    }
}

impl fmt::Display for Answer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Text alone always has a JSON form.
        let text = serde_json::to_string(self).map_err(|_| fmt::Error)?;
        f.write_str(&text)
    }
}
