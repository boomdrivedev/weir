//! Where a host's key is stored: the [`KeyStore`] trait, the store for
//! each operating system, and the macOS keychain, reached only through
//! macOS's own `/usr/bin/security`
//! (the-hosts-key-is-read-through-macos-own-security). On Linux the key is
//! a credential that the user's `systemd-creds` encrypts, in
//! [`crate::SystemdCreds`].
//!
//! A keychain item's access list trusts the program that created it. An
//! item that `/usr/bin/security` created can therefore be read back by it
//! without a prompt, whichever version of a tool runs it. The key is
//! written to the standard input of `security -i`, never placed on a
//! command line (no-record-of-weirs-holds-a-secret), and is read from its
//! standard output into memory that is wiped. Each run is waited on until
//! it ends, without a thread (no-crate-keeps-state-or-outlives-its-call).
//! An error names the run and its exit status, never any of its input or
//! output. A call to the cloud runs the read on its caller's runtime, once
//! before its first try: tens of milliseconds, with no blocking task of the
//! crate's own.

use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use zeroize::Zeroizing;

use crate::key::{HostKey, KeyError, KeyName};
use crate::systemd::SystemdCreds;

/// The program that stores and reads a host's key on macOS.
const SECURITY: &str = "/usr/bin/security";

/// The exit status of `security find-generic-password` when the keychain
/// has no item with the name.
const NOT_FOUND: i32 = 44;

/// A store that keeps one host key under each name. It is `Send` and
/// `Sync`, so a call holds `&dyn KeyStore` across its awaits and its future
/// is `Send`, which a caller that spawns the call, or LiveStore's header
/// provider, needs
/// (weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy). A
/// call reads its key once, before its first try, on its caller's runtime.
pub trait KeyStore: Send + Sync {
    /// Stores `key` under `name`, replacing any key already there.
    fn keep(&self, name: &KeyName, key: &HostKey) -> Result<(), KeyError>;

    /// The key stored under `name`. `Ok(None)` when there is none, which
    /// is not an error.
    fn read(&self, name: &KeyName) -> Result<Option<HostKey>, KeyError>;
}

/// The credential store for the operating system `os`, spelled as
/// `std::env::consts::OS` spells it: the keychain for `macos`, and the
/// user's `systemd-creds` for `linux`, refused where it is older than
/// systemd 256 or cannot be run. Any other operating system is refused by
/// name, so no key is ever stored anywhere else
/// (the-hosts-key-is-kept-only-in-the-hosts-credential-store).
pub fn credential_store_for(os: &str) -> Result<Box<dyn KeyStore>, KeyError> {
    match os {
        "macos" => Ok(Box::new(Keychain::default_keychain())),
        "linux" => Ok(Box::new(SystemdCreds::for_user()?)),
        other => Err(KeyError::NoStore(other.to_string())),
    }
}

/// The credential store for the operating system this runs on.
pub fn credential_store() -> Result<Box<dyn KeyStore>, KeyError> {
    credential_store_for(std::env::consts::OS)
}

/// The macOS keychain: the user's default keychain, or one at a path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keychain {
    path: Option<PathBuf>,
}

impl Keychain {
    /// The user's default keychain.
    pub fn default_keychain() -> Keychain {
        Keychain { path: None }
    }

    /// The keychain file at `path`, which must exist: given a keychain
    /// that does not exist, `security` stores the item in the default
    /// keychain instead.
    pub fn at(path: &Path) -> Keychain {
        Keychain {
            path: Some(path.to_path_buf()),
        }
    }

    /// The keychain's path in double quotes, so that `security -i` reads it
    /// as one argument. `None` for the default keychain.
    fn quoted_path(&self) -> Result<Option<String>, KeyError> {
        let Some(path) = &self.path else {
            return Ok(None);
        };
        let text = path
            .to_str()
            .filter(|text| !text.contains(['"', '\n', '\r', '\\']));
        match text {
            Some(text) if path.is_file() => Ok(Some(format!("\"{text}\""))),
            _ => Err(KeyError::NoKeychain(path.clone())),
        }
    }

    /// The run that stores `key` under `name`: its arguments, and the one
    /// command it reads on standard input. Only that input contains the
    /// key.
    pub(crate) fn keep_run(
        &self,
        name: &KeyName,
        key: &HostKey,
    ) -> Result<(Vec<OsString>, Zeroizing<String>), KeyError> {
        let mut input = Zeroizing::new(format!(
            "add-generic-password -U -s {} -a {} -w {}",
            name.service(),
            name.account(),
            key.secret_hex().as_str()
        ));
        if let Some(path) = self.quoted_path()? {
            input.push(' ');
            input.push_str(&path);
        }
        input.push('\n');
        Ok((vec![OsString::from("-i")], input))
    }

    /// The arguments of the run that reads the key stored under `name`.
    pub(crate) fn read_run(&self, name: &KeyName) -> Result<Vec<OsString>, KeyError> {
        let mut args: Vec<OsString> = [
            "find-generic-password",
            "-s",
            name.service(),
            "-a",
            name.account(),
            "-w",
        ]
        .into_iter()
        .map(OsString::from)
        .collect();
        if self.quoted_path()?.is_some() {
            args.extend(self.path.iter().map(|path| path.as_os_str().to_os_string()));
        }
        Ok(args)
    }
}

impl KeyStore for Keychain {
    fn keep(&self, name: &KeyName, key: &HostKey) -> Result<(), KeyError> {
        let (args, input) = self.keep_run(name, key)?;
        let run = "security add-generic-password";
        let failed = |why: String| KeyError::Store {
            run: run.to_string(),
            why,
        };
        let mut child = Command::new(SECURITY)
            .args(&args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| failed(format!("could not be run: {}", error.kind())))?;
        // The command is far smaller than a pipe's buffer, so it can be
        // written in full and the pipe closed before the wait, without a
        // thread.
        let written = match child.stdin.take() {
            Some(mut stdin) => stdin.write_all(input.as_bytes()),
            None => Ok(()),
        };
        let status = child
            .wait()
            .map_err(|error| failed(format!("was not waited on: {}", error.kind())))?;
        if let Err(error) = written {
            return Err(failed(format!("did not take its input: {}", error.kind())));
        }
        if !status.success() {
            return Err(failed(format!("ended with {status}")));
        }
        Ok(())
    }

    fn read(&self, name: &KeyName) -> Result<Option<HostKey>, KeyError> {
        let args = self.read_run(name)?;
        let run = "security find-generic-password";
        let failed = |why: String| KeyError::Store {
            run: run.to_string(),
            why,
        };
        let mut child = Command::new(SECURITY)
            .args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| failed(format!("could not be run: {}", error.kind())))?;
        let mut output = Zeroizing::new(Vec::with_capacity(256));
        let read = match child.stdout.take() {
            Some(mut stdout) => stdout.read_to_end(&mut output).map(|_| ()),
            None => Ok(()),
        };
        let status = child
            .wait()
            .map_err(|error| failed(format!("was not waited on: {}", error.kind())))?;
        if status.code() == Some(NOT_FOUND) {
            return Ok(None);
        }
        if !status.success() {
            return Err(failed(format!("ended with {status}")));
        }
        if let Err(error) = read {
            return Err(failed(format!(
                "gave no output that could be read: {}",
                error.kind()
            )));
        }
        let text = std::str::from_utf8(&output).ok();
        match text.and_then(HostKey::from_hex) {
            Some(key) => Ok(Some(key)),
            None => Err(failed(
                "gave an item that is not a host's key of 64 hex digits".to_string(),
            )),
        }
    }
}
