//! The Linux store of a host's key and of a tool's secret: a credential
//! that the user's `systemd-creds` encrypts, systemd 256 or later, which
//! binds it to the host's own key, to its TPM where it has one, and to the
//! user (the-hosts-key-is-kept-only-in-the-hosts-credential-store).
//!
//! The credential is named `weir-attach.<account>`
//! (a-hosts-key-is-kept-under-the-path-of-its-host-toml), and lies in the
//! folder `credstore.encrypted` beside its `host.toml`. Its place follows
//! from the `host.toml`'s path alone, so every tool that reads that
//! `host.toml` as the same user reads the same key, whatever its
//! environment, and the crate reads no environment variable
//! (weir-attach-keeps-a-hosts-key-on-linux-beside-its-host-toml,
//! no-crate-keeps-state-or-outlives-its-call).
//!
//! A tool's secret is the credential `weir-attach.<tool>.<name>`, in the
//! folder `credstore.encrypted` inside the tool's folder, so its place
//! follows from the three parts of its name alone
//! (weir-attach-keeps-a-tools-secret-under-its-folder-its-tool-and-its-name).
//! A drive's id key is the credential `weir-drive-key.<drive id>`, in the
//! folder `credstore.encrypted` beside the host's own `host.toml`, so its
//! place follows from that path and the drive's id alone
//! (a-drive-keeps-the-id-it-was-made-with-for-life). Its delete removes the
//! credential's file and runs nothing; a file that is not there is no key.
//! A key, a secret and an id key share the runs of `encrypt` and
//! `decrypt`.
//!
//! A key's or an id key's 64 hex digits, or a secret's bytes as they are, reach
//! `systemd-creds` on its standard input and come back on its standard
//! output, never in an argument, and are read into memory that is wiped.
//! `systemd-creds` writes the credential file itself, so no file in the
//! clear holds the key or the secret. Each run is waited on
//! until it ends, without a thread. An error names the run and why it
//! failed, never any of its input or output
//! (no-record-of-weirs-holds-a-secret).

use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use weir_drive_id::DriveIdKey;
use zeroize::Zeroizing;

use crate::id_key::{IdKeyName, IdKeyStore};
use crate::key::{HostKey, KeyError, KeyName};
use crate::keychain::KeyStore;
use crate::secret::{Secret, SecretName, SecretStore, MOST_SECRET_BYTES};

/// The user's `systemd-creds`, of systemd [`SystemdCreds::LEAST`] or later.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemdCreds {
    program: PathBuf,
}

impl SystemdCreds {
    /// The least systemd whose `systemd-creds` keeps a user's credential.
    pub const LEAST: u32 = 256;

    /// The folder, beside each `host.toml`, that holds its credential.
    pub const FOLDER: &'static str = "credstore.encrypted";

    /// `systemd-creds`, run by name as the operating system finds it.
    pub fn for_user() -> Result<SystemdCreds, KeyError> {
        SystemdCreds::open(PathBuf::from("systemd-creds"))
    }

    /// `program`, which speaks `systemd-creds`'s command line, once its own
    /// `--version` says it is systemd [`SystemdCreds::LEAST`] or later. It
    /// is refused where it cannot be run, names no version, or names an
    /// older one, and nothing else is run.
    pub fn open(program: PathBuf) -> Result<SystemdCreds, KeyError> {
        let output = Command::new(&program)
            .arg("--version")
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .map_err(|error| KeyError::NoSystemdCreds(error.kind().to_string()))?;
        if !output.status.success() {
            return Err(KeyError::NoSystemdCreds(format!(
                "its --version ended with {}",
                output.status
            )));
        }
        let text = String::from_utf8_lossy(&output.stdout);
        let version = text
            .lines()
            .next()
            .and_then(|line| line.strip_prefix("systemd "))
            .and_then(|rest| rest.split_whitespace().next())
            .and_then(|number| number.parse::<u32>().ok());
        match version {
            Some(version) if version >= SystemdCreds::LEAST => Ok(SystemdCreds { program }),
            Some(version) => Err(KeyError::OldSystemd(version)),
            None => Err(KeyError::NoSystemdVersion),
        }
    }

    /// The folder that holds the credential of `name`'s `host.toml`.
    pub(crate) fn folder(name: &KeyName) -> PathBuf {
        let path = name.path();
        path.parent().unwrap_or(path).join(SystemdCreds::FOLDER)
    }

    /// The folder, beside the host's own `host.toml`, that holds the
    /// credential of the id key `name`.
    pub(crate) fn id_key_folder(name: &IdKeyName) -> PathBuf {
        let path = name.path();
        path.parent().unwrap_or(path).join(SystemdCreds::FOLDER)
    }

    /// The folder, inside the tool's folder, that holds the credential of
    /// the secret `name`.
    pub(crate) fn secret_folder(name: &SecretName) -> PathBuf {
        name.folder().join(SystemdCreds::FOLDER)
    }

    /// Encrypts `input` as the credential `credential` in `folder`, which
    /// it makes for the user alone where it is not there. `systemd-creds`
    /// writes the file itself, so no file in the clear holds `input`.
    fn encrypt(&self, folder: &Path, credential: &str, input: &[u8]) -> Result<(), KeyError> {
        make_folder(folder).map_err(|error| KeyError::Store {
            run: format!("making {}", folder.display()),
            why: format!("failed: {}", error.kind()),
        })?;
        let args = [
            OsString::from("encrypt"),
            OsString::from("--user"),
            OsString::from(format!("--name={credential}")),
            OsString::from("-"),
            folder.join(credential).into_os_string(),
        ];
        self.run("encrypt", &args, input).map(|_| ())
    }

    /// The decrypted credential `credential` in `folder`, or `None` where
    /// the folder holds no file of it, which runs nothing.
    fn decrypt(
        &self,
        folder: &Path,
        credential: &str,
    ) -> Result<Option<Zeroizing<Vec<u8>>>, KeyError> {
        let file = folder.join(credential);
        if !file.exists() {
            return Ok(None);
        }
        let args = [
            OsString::from("decrypt"),
            OsString::from("--user"),
            OsString::from(format!("--name={credential}")),
            file.into_os_string(),
            OsString::from("-"),
        ];
        self.run("decrypt", &args, &[]).map(Some)
    }

    /// `systemd-creds` run as `verb` on `args`, given `input` on standard
    /// input: its standard output, in memory that is wiped.
    fn run(
        &self,
        verb: &str,
        args: &[OsString],
        input: &[u8],
    ) -> Result<Zeroizing<Vec<u8>>, KeyError> {
        let failed = |why: String| KeyError::Store {
            run: format!("systemd-creds {verb}"),
            why,
        };
        let mut child = Command::new(&self.program)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| failed(format!("could not be run: {}", error.kind())))?;
        // The input is at most a secret's bytes, far smaller than a pipe's
        // buffer, so it can be written in full and the pipe closed before
        // the output is read, without a thread.
        let written = match child.stdin.take() {
            Some(mut stdin) => stdin.write_all(input),
            None => Ok(()),
        };
        // Room for the largest secret, so the output is read with no copy
        // left behind in memory that is not wiped.
        let mut output = Zeroizing::new(Vec::with_capacity(2 * MOST_SECRET_BYTES));
        let read = match child.stdout.take() {
            Some(mut stdout) => stdout.read_to_end(&mut output).map(|_| ()),
            None => Ok(()),
        };
        let status = child
            .wait()
            .map_err(|error| failed(format!("was not waited on: {}", error.kind())))?;
        if !status.success() {
            return Err(failed(format!("ended with {status}")));
        }
        if let Err(error) = written {
            return Err(failed(format!("did not take its input: {}", error.kind())));
        }
        if let Err(error) = read {
            return Err(failed(format!(
                "gave no output that could be read: {}",
                error.kind()
            )));
        }
        Ok(output)
    }
}

impl KeyStore for SystemdCreds {
    fn keep(&self, name: &KeyName, key: &HostKey) -> Result<(), KeyError> {
        let folder = SystemdCreds::folder(name);
        self.encrypt(&folder, &name.credential(), key.secret_hex().as_bytes())
    }

    fn read(&self, name: &KeyName) -> Result<Option<HostKey>, KeyError> {
        let folder = SystemdCreds::folder(name);
        let Some(output) = self.decrypt(&folder, &name.credential())? else {
            return Ok(None);
        };
        let text = std::str::from_utf8(&output).ok();
        match text.and_then(HostKey::from_hex) {
            Some(key) => Ok(Some(key)),
            None => Err(KeyError::Store {
                run: "systemd-creds decrypt".to_string(),
                why: "gave a credential that is not a host's key of 64 hex digits".to_string(),
            }),
        }
    }
}

impl SecretStore for SystemdCreds {
    fn keep_secret(&self, name: &SecretName, secret: &Secret) -> Result<(), KeyError> {
        let folder = SystemdCreds::secret_folder(name);
        self.encrypt(&folder, &name.credential(), secret.as_bytes())
    }

    fn read_secret(&self, name: &SecretName) -> Result<Option<Secret>, KeyError> {
        let folder = SystemdCreds::secret_folder(name);
        let Some(output) = self.decrypt(&folder, &name.credential())? else {
            return Ok(None);
        };
        match Secret::new(output) {
            Ok(secret) => Ok(Some(secret)),
            Err(_) => Err(KeyError::Store {
                run: "systemd-creds decrypt".to_string(),
                why: format!(
                    "gave a credential that is not a tool's secret of 1 to {MOST_SECRET_BYTES} bytes"
                ),
            }),
        }
    }
}

impl IdKeyStore for SystemdCreds {
    fn keep_id_key(&self, name: &IdKeyName, key: &DriveIdKey) -> Result<(), KeyError> {
        let folder = SystemdCreds::id_key_folder(name);
        self.encrypt(&folder, &name.credential(), key.secret_hex().as_bytes())
    }

    fn read_id_key(&self, name: &IdKeyName) -> Result<Option<DriveIdKey>, KeyError> {
        let folder = SystemdCreds::id_key_folder(name);
        let Some(output) = self.decrypt(&folder, &name.credential())? else {
            return Ok(None);
        };
        let text = std::str::from_utf8(&output).ok();
        match text.and_then(DriveIdKey::from_secret_hex) {
            Some(key) => Ok(Some(key)),
            None => Err(KeyError::Store {
                run: "systemd-creds decrypt".to_string(),
                why: "gave a credential that is not a drive's id key of 64 hex digits".to_string(),
            }),
        }
    }

    /// Removes the credential's file, which runs nothing: a file that is
    /// not there answers that no key was kept.
    fn delete_id_key(&self, name: &IdKeyName) -> Result<bool, KeyError> {
        let file = SystemdCreds::id_key_folder(name).join(name.credential());
        match std::fs::remove_file(&file) {
            Ok(()) => Ok(true),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(KeyError::Store {
                run: format!("removing {}", file.display()),
                why: format!("failed: {}", error.kind()),
            }),
        }
    }
}

/// Makes `folder` and each folder above it that is not there, for the user
/// alone.
fn make_folder(folder: &Path) -> std::io::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(folder)
}
