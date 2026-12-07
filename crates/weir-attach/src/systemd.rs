//! The Linux store of a host's key: a credential that the user's
//! `systemd-creds` encrypts, systemd 256 or later, which binds it to the
//! host's own key, to its TPM where it has one, and to the user
//! (the-hosts-key-is-kept-only-in-the-hosts-credential-store).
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
//! The key's 64 hex digits reach `systemd-creds` on its standard input and
//! come back on its standard output, never in an argument, and are read
//! into memory that is wiped. `systemd-creds` writes the credential file
//! itself, so no file in the clear holds the key. Each run is waited on
//! until it ends, without a thread. An error names the run and why it
//! failed, never any of its input or output
//! (no-record-of-weirs-holds-a-secret).

use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use zeroize::Zeroizing;

use crate::key::{HostKey, KeyError, KeyName};
use crate::keychain::KeyStore;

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

    /// The credential file of `name`.
    pub(crate) fn credential_file(name: &KeyName) -> PathBuf {
        SystemdCreds::folder(name).join(name.credential())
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
        // The input is far smaller than a pipe's buffer, so it can be
        // written in full and the pipe closed before the output is read,
        // without a thread.
        let written = match child.stdin.take() {
            Some(mut stdin) => stdin.write_all(input),
            None => Ok(()),
        };
        let mut output = Zeroizing::new(Vec::with_capacity(128));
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
        make_folder(&folder).map_err(|error| KeyError::Store {
            run: format!("making {}", folder.display()),
            why: format!("failed: {}", error.kind()),
        })?;
        let args = [
            OsString::from("encrypt"),
            OsString::from("--user"),
            OsString::from(format!("--name={}", name.credential())),
            OsString::from("-"),
            SystemdCreds::credential_file(name).into_os_string(),
        ];
        self.run("encrypt", &args, key.secret_hex().as_bytes())
            .map(|_| ())
    }

    fn read(&self, name: &KeyName) -> Result<Option<HostKey>, KeyError> {
        let file = SystemdCreds::credential_file(name);
        if !file.exists() {
            return Ok(None);
        }
        let args = [
            OsString::from("decrypt"),
            OsString::from("--user"),
            OsString::from(format!("--name={}", name.credential())),
            file.into_os_string(),
            OsString::from("-"),
        ];
        let output = self.run("decrypt", &args, &[])?;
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
