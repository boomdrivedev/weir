//! The act of a drive's join to an Account, and its proof: the drive's id
//! key's armored SSH signature over the act
//! (a-drive-keeps-the-id-it-was-made-with-for-life,
//! a-drives-join-holds-its-id-in-the-drive-before-any-write). The act names
//! its format and major, `weir-drive-join/1`, and puts a NUL byte before
//! each field, as the host's statements do
//! (every-record-names-its-format-and-major). The signature is made in the
//! process by `ssh-key`, with no program and no file, in the namespace
//! `weir-drive-join`, which names weir's format and no tool.

use std::fmt;

use ssh_key::{HashAlg, LineEnding, PrivateKey};

use crate::key::DriveIdKey;

/// The format and major version that the act of a join names
/// (every-record-names-its-format-and-major).
pub const FORMAT: &str = "weir-drive-join/1";

/// The namespace of a join's SSH signature, so no signature of the id key
/// made for another purpose is ever taken as a join.
pub const NAMESPACE: &str = "weir-drive-join";

/// Why an Account's id forms no act of a join. It names the Account's id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoAct {
    /// The Account's id is empty.
    Empty,
    /// The Account's id holds a NUL byte, which would end its field early.
    Nul {
        /// The Account's id.
        account: String,
    },
}

impl fmt::Display for NoAct {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NoAct::Empty => write!(
                f,
                "the Account's id \"\" is empty, and a drive's join is to an Account's id of one byte or more"
            ),
            NoAct::Nul { account } => write!(
                f,
                "the Account's id {account:?} holds a NUL byte, and the act of a drive's join puts a NUL byte before each field"
            ),
        }
    }
}

impl std::error::Error for NoAct {}

/// The act of the drive `drive` joining the Account `account`: the bytes
/// of [`FORMAT`], a NUL byte, the drive's id, a NUL byte and the Account's
/// id. An Account's id that is empty or holds a NUL byte is refused,
/// naming it, so no field ends the act early.
pub fn act(drive: &str, account: &str) -> Result<Vec<u8>, NoAct> {
    if account.is_empty() {
        return Err(NoAct::Empty);
    }
    if account.contains('\0') {
        return Err(NoAct::Nul {
            account: account.to_owned(),
        });
    }
    let mut act = Vec::with_capacity(FORMAT.len() + drive.len() + account.len() + 2);
    for field in [FORMAT, drive, account] {
        if !act.is_empty() {
            act.push(0);
        }
        act.extend_from_slice(field.as_bytes());
    }
    Ok(act)
}

/// A drive's proof of its join to an Account, as the host gives it at its
/// attach: the drive's id, its id key's line and the armored signature. It
/// holds no secret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JoinProof {
    /// The drive's id.
    pub drive: String,
    /// The id key's public half, an OpenSSH `ssh-ed25519` line with no
    /// comment.
    pub key: String,
    /// The id key's armored SSH signature over the act, in [`NAMESPACE`],
    /// hashed with SHA-512, with `\n` line ends.
    pub proof: String,
}

impl DriveIdKey {
    /// The proof of this key's drive joining the Account `account`, signed
    /// in the process. An Account's id that forms no [`act`] is refused.
    pub fn sign_join(&self, account: &str) -> Result<JoinProof, NoAct> {
        let drive = self.id();
        let act = act(&drive, account)?;
        // An Ed25519 key signs any bytes, the namespace is not empty and
        // the armor holds no line of its own, so neither step fails.
        let proof = PrivateKey::from(self.keypair().clone())
            .sign(NAMESPACE, HashAlg::Sha512, &act)
            .and_then(|signature| signature.to_pem(LineEnding::LF))
            .expect("an Ed25519 key signs and armors any act");
        Ok(JoinProof {
            drive,
            key: self.line(),
            proof,
        })
    }
}
