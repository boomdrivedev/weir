//! The store that keeps a host's key, and the macOS keychain through
//! macOS's own `/usr/bin/security` alone
//! (the-hosts-key-is-read-through-macos-own-security; design 5).
//!
//! The keychain's access list trusts the program that made an item, so an
//! item that `/usr/bin/security` made is read again by it with no ask,
//! whatever version of a tool runs it. The key is passed on the standard
//! input of `security -i`, never on a command line
//! (no-record-of-weirs-holds-a-secret), and read from its standard output
//! into memory that is wiped. Each run is waited on to its end, with no
//! thread (no-crate-keeps-state-or-outlives-its-call), and an error names
//! the run and its exit, and never a byte of its input or output.

use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use zeroize::Zeroizing;

use crate::key::{HostKey, KeyError, KeyName};

/// The program that keeps and reads a host's key on macOS.
const SECURITY: &str = "/usr/bin/security";

/// The exit of `security find-generic-password` where the keychain holds
/// no item of the name.
const NOT_FOUND: i32 = 44;

/// A store that keeps one host's key under each name.
pub trait KeyStore {
    /// Keeps `key` under `name`, in place of any key kept under it.
    fn keep(&self, name: &KeyName, key: &HostKey) -> Result<(), KeyError>;

    /// The key kept under `name`, or none, which is no error.
    fn read(&self, name: &KeyName) -> Result<Option<HostKey>, KeyError>;
}

/// The store of the operating system `os`, as `std::env::consts::OS` names
/// it: the keychain for `macos`. Any other is refused, naming it, so no key
/// is kept anywhere else.
pub fn credential_store_for(os: &str) -> Result<Box<dyn KeyStore>, KeyError> {
    match os {
        "macos" => Ok(Box::new(Keychain::default_keychain())),
        other => Err(KeyError::NoStore(other.to_string())),
    }
}

/// The store of the operating system this runs on.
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

    /// The keychain file at `path`, which must be there: `security` given a
    /// keychain that is not there keeps an item in the default keychain.
    pub fn at(path: &Path) -> Keychain {
        Keychain {
            path: Some(path.to_path_buf()),
        }
    }

    /// The keychain's path as `security -i` reads one argument, in double
    /// quotes, where the keychain is one at a path.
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

    /// The run that keeps `key` under `name`: its arguments, and the one
    /// command it reads on its standard input, which alone holds the key.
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

    /// The arguments of the run that reads the key kept under `name`.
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
        // The command is far less than a pipe holds, so it is written whole
        // and the pipe closed before the wait, with no thread.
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
