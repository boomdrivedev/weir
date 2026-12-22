//! Where a host's key is stored: the [`KeyStore`] trait, the store for
//! each operating system, and the macOS keychain, reached only through
//! macOS's own `/usr/bin/security`
//! (the-hosts-key-is-read-through-macos-own-security). The keychain keeps a
//! tool's secret beside the key, as a [`crate::SecretStore`], through the
//! same runs: the item's service is `weir-attach.<tool>.<name>`, its
//! account the digest of the tool's folder, and it holds the secret in
//! standard base64 with padding
//! (weir-attach-keeps-a-tools-secret-under-its-folder-its-tool-and-its-name).
//! A drive's id key is kept beside them, as an [`crate::IdKeyStore`],
//! through the same runs: the item's service is `weir-drive-key.<drive
//! id>`, its account the digest of the path of the host's own `host.toml`,
//! and it holds the key's 64 hex digits. Its delete runs `security
//! delete-generic-password`, which ends with 44 where no item is, read as
//! no key (a-drive-keeps-the-id-it-was-made-with-for-life,
//! a-hosts-key-is-kept-under-the-path-of-its-host-toml). On Linux the key,
//! a secret and an id key are each a credential that the user's
//! `systemd-creds` encrypts, in [`crate::SystemdCreds`].
//!
//! A keychain item's access list trusts the program that created it. An
//! item that `/usr/bin/security` created can therefore be read back by it
//! without a prompt, whichever version of a tool runs it. The key, the
//! secret or the id key is written to the standard input of `security -i`, never placed
//! on a command line (no-record-of-weirs-holds-a-secret), and is read from
//! its standard output into memory that is wiped. `security -i` reads 4096
//! bytes of a line whole, and the bounds of a secret's names and length
//! keep each line within it for a keychain at any path that macOS opens.
//! An error names the run and its exit status, never any of its input or
//! output.
//!
//! The host's key is read through the child call that its caller gives
//! ([`Runs`]), awaited, to its limit or its caller's halt, so the read
//! blocks no thread of a resident's runtime
//! (no-wait-on-another-tool-holds-a-resident-past-its-bounds): a store of
//! host keys is made with that child call, by [`Keychain::keys`]. Every
//! other run, the key's keep among them, is waited on until it ends,
//! without a thread (no-crate-keeps-state-or-outlives-its-call).

use std::ffi::OsString;
use std::future::Future;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::process::{Command, Stdio};
use std::sync::Arc;

use weir_bounded::Halt;
use weir_drive_id::DriveIdKey;
use zeroize::Zeroizing;

use crate::id_key::{IdKeyName, IdKeyStore};
use crate::key::{HostKey, KeyError, KeyName};
use crate::runs::{Runs, StoreRun, KEY_KEPT, KEY_READ_FOR};
use crate::secret::{Secret, SecretName, SecretStore, MOST_SECRET_BYTES};
use crate::systemd::SystemdCreds;

/// The program that stores and reads a host's key on macOS.
const SECURITY: &str = "/usr/bin/security";

/// The exit status of `security find-generic-password`, and of
/// `security delete-generic-password`, when the keychain has no item with
/// the name.
const NOT_FOUND: i32 = 44;

/// The most bytes of a line, its end among them, that `security -i` reads
/// whole as one command. It cuts a longer line and runs the rest as a
/// second command.
const LINE: usize = 4096;

/// The run that keeps an item.
const ADD: &str = "security add-generic-password";

/// The run that reads an item.
const FIND: &str = "security find-generic-password";

/// The run that deletes an item.
const DELETE: &str = "security delete-generic-password";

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
    /// is not an error. A store that runs a program for the read ends it at
    /// `halt`, and fails with [`KeyError::Halted`]. The read is a boxed
    /// future, so a store stays a trait object.
    fn read<'a>(
        &'a self,
        name: &'a KeyName,
        halt: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = Result<Option<HostKey>, KeyError>> + Send + 'a>>;
}

/// The credential store for the operating system `os`, spelled as
/// `std::env::consts::OS` spells it: the keychain for `macos`, and the
/// user's `systemd-creds` for `linux`, refused where it is older than
/// systemd 256 or cannot be run. Any other operating system is refused by
/// name, so no key is ever stored anywhere else
/// (the-hosts-key-is-kept-only-in-the-hosts-credential-store). The store
/// reads its key through `runs`, its caller's child call, and on Linux the
/// ask of the version runs through it too, to its limit or `halt`.
pub async fn credential_store_for(
    os: &str,
    runs: Arc<dyn Runs>,
    halt: &Halt,
) -> Result<Box<dyn KeyStore>, KeyError> {
    match os {
        "macos" => Ok(Box::new(Keychain::default_keychain().keys(runs))),
        "linux" => {
            let creds = SystemdCreds::for_user_through(runs.as_ref(), halt).await?;
            Ok(Box::new(creds.keys(runs)))
        }
        other => Err(KeyError::NoStore(other.to_string())),
    }
}

/// The credential store for the operating system this runs on, as
/// [`credential_store_for`] gives it.
pub async fn credential_store(
    runs: Arc<dyn Runs>,
    halt: &Halt,
) -> Result<Box<dyn KeyStore>, KeyError> {
    credential_store_for(std::env::consts::OS, runs, halt).await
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

    /// The store of host keys in this keychain, which reads each key
    /// through `runs`, its caller's child call.
    pub fn keys(&self, runs: Arc<dyn Runs>) -> KeychainKeys {
        KeychainKeys {
            keychain: self.clone(),
            runs,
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
        self.add_run(name.service(), name.account(), &key.secret_hex())
    }

    /// The arguments of the run that reads the key stored under `name`.
    pub(crate) fn read_run(&self, name: &KeyName) -> Result<Vec<OsString>, KeyError> {
        self.find_run(name.service(), name.account())
    }

    /// The run that keeps `secret` under `name`: its arguments, and the one
    /// command it reads on standard input, which alone holds the secret, in
    /// standard base64.
    pub(crate) fn keep_secret_run(
        &self,
        name: &SecretName,
        secret: &Secret,
    ) -> Result<(Vec<OsString>, Zeroizing<String>), KeyError> {
        self.add_run(&name.service(), name.account(), &secret.to_base64())
    }

    /// The arguments of the run that reads the secret kept under `name`.
    pub(crate) fn read_secret_run(&self, name: &SecretName) -> Result<Vec<OsString>, KeyError> {
        self.find_run(&name.service(), name.account())
    }

    /// The run that keeps the drive's id key `key` under `name`: its
    /// arguments, and the one command it reads on standard input, which
    /// alone holds the key, as 64 hex digits.
    pub(crate) fn keep_id_key_run(
        &self,
        name: &IdKeyName,
        key: &DriveIdKey,
    ) -> Result<(Vec<OsString>, Zeroizing<String>), KeyError> {
        self.add_run(&name.service(), name.account(), &key.secret_hex())
    }

    /// The arguments of the run that reads the id key kept under `name`.
    pub(crate) fn read_id_key_run(&self, name: &IdKeyName) -> Result<Vec<OsString>, KeyError> {
        self.find_run(&name.service(), name.account())
    }

    /// The arguments of the run that deletes the id key kept under `name`.
    /// They hold its name alone.
    pub(crate) fn delete_id_key_run(&self, name: &IdKeyName) -> Result<Vec<OsString>, KeyError> {
        let service = name.service();
        let mut args: Vec<OsString> = [
            "delete-generic-password",
            "-s",
            service.as_str(),
            "-a",
            name.account(),
        ]
        .into_iter()
        .map(OsString::from)
        .collect();
        if self.quoted_path()?.is_some() {
            args.extend(self.path.iter().map(|path| path.as_os_str().to_os_string()));
        }
        Ok(args)
    }

    /// The run of `security -i` that stores `password` under `service` and
    /// `account`: its arguments, and its one line of standard input, which
    /// alone holds the password. A line longer than [`LINE`] is refused, so
    /// `security` never cuts it and runs the rest as a second command.
    fn add_run(
        &self,
        service: &str,
        account: &str,
        password: &str,
    ) -> Result<(Vec<OsString>, Zeroizing<String>), KeyError> {
        let path = self.quoted_path()?;
        let words = [
            "add-generic-password -U -s ",
            service,
            " -a ",
            account,
            " -w ",
            password,
        ];
        let length = words.iter().map(|word| word.len()).sum::<usize>()
            + path.as_ref().map_or(0, |path| path.len() + 1)
            + 1;
        if length > LINE {
            return Err(KeyError::Store {
                run: ADD.to_string(),
                why: format!(
                    "would read a line of {length} bytes, and security -i reads {LINE} bytes of a line whole"
                ),
            });
        }
        // The line is made in place at its full length, so no copy of the
        // password is left behind in memory that is not wiped.
        let mut input = Zeroizing::new(String::with_capacity(length));
        for word in words {
            input.push_str(word);
        }
        if let Some(path) = path {
            input.push(' ');
            input.push_str(&path);
        }
        input.push('\n');
        Ok((vec![OsString::from("-i")], input))
    }

    /// The arguments of the run that reads the password stored under
    /// `service` and `account`.
    fn find_run(&self, service: &str, account: &str) -> Result<Vec<OsString>, KeyError> {
        let mut args: Vec<OsString> = ["find-generic-password", "-s", service, "-a", account, "-w"]
            .into_iter()
            .map(OsString::from)
            .collect();
        if self.quoted_path()?.is_some() {
            args.extend(self.path.iter().map(|path| path.as_os_str().to_os_string()));
        }
        Ok(args)
    }

    /// Runs `security` on `args`, with `input` on its standard input.
    fn add(&self, args: &[OsString], input: &str) -> Result<(), KeyError> {
        let failed = |why: String| KeyError::Store {
            run: ADD.to_string(),
            why,
        };
        let mut child = Command::new(SECURITY)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| failed(format!("could not be run: {}", error.kind())))?;
        // The command is at most LINE bytes, far smaller than a pipe's
        // buffer, so it can be written in full and the pipe closed before
        // the wait, without a thread.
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

    /// Runs `security delete-generic-password` on `args`, and answers
    /// whether the keychain held an item of the name: `false` where it ends
    /// with [`NOT_FOUND`], which is no error.
    fn delete(&self, args: &[OsString]) -> Result<bool, KeyError> {
        let failed = |why: String| KeyError::Store {
            run: DELETE.to_string(),
            why,
        };
        let status = Command::new(SECURITY)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(|error| failed(format!("could not be run: {}", error.kind())))?;
        if status.code() == Some(NOT_FOUND) {
            return Ok(false);
        }
        if !status.success() {
            return Err(failed(format!("ended with {status}")));
        }
        Ok(true)
    }

    /// Runs `security` on `args`: its standard output, in memory that is
    /// wiped, or `None` where the keychain holds no item of the name.
    fn find(&self, args: &[OsString]) -> Result<Option<Zeroizing<Vec<u8>>>, KeyError> {
        let failed = |why: String| KeyError::Store {
            run: FIND.to_string(),
            why,
        };
        let mut child = Command::new(SECURITY)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| failed(format!("could not be run: {}", error.kind())))?;
        let mut output = Zeroizing::new(Vec::with_capacity(LINE));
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
        Ok(Some(output))
    }
}

/// The store of host keys in a macOS keychain, made by [`Keychain::keys`].
#[derive(Clone)]
pub struct KeychainKeys {
    keychain: Keychain,
    runs: Arc<dyn Runs>,
}

impl KeychainKeys {
    /// The key kept under `name`, read by one run through the store's child
    /// call.
    async fn read_key(&self, name: &KeyName, halt: &Halt) -> Result<Option<HostKey>, KeyError> {
        let run = StoreRun {
            what: FIND,
            program: PathBuf::from(SECURITY),
            args: self.keychain.read_run(name)?,
            limit: KEY_READ_FOR,
            kept: KEY_KEPT,
        };
        let failed = |why: String| KeyError::Store {
            run: FIND.to_string(),
            why,
        };
        let end = self
            .runs
            .run(run, halt)
            .await
            .map_err(|error| failed(format!("could not be run: {}", error.kind())))?;
        let status = end.exit(FIND, KEY_READ_FOR)?;
        if status.code() == Some(NOT_FOUND) {
            return Ok(None);
        }
        if !status.success() {
            return Err(failed(format!("ended with {status}")));
        }
        let output = end.whole(FIND, KEY_KEPT)?;
        let text = std::str::from_utf8(&output).ok();
        match text.and_then(HostKey::from_hex) {
            Some(key) => Ok(Some(key)),
            None => Err(failed(
                "gave an item that is not a host's key of 64 hex digits".to_string(),
            )),
        }
    }
}

impl KeyStore for KeychainKeys {
    fn keep(&self, name: &KeyName, key: &HostKey) -> Result<(), KeyError> {
        let (args, input) = self.keychain.keep_run(name, key)?;
        self.keychain.add(&args, &input)
    }

    fn read<'a>(
        &'a self,
        name: &'a KeyName,
        halt: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = Result<Option<HostKey>, KeyError>> + Send + 'a>> {
        Box::pin(self.read_key(name, halt))
    }
}

impl SecretStore for Keychain {
    fn keep_secret(&self, name: &SecretName, secret: &Secret) -> Result<(), KeyError> {
        let (args, input) = self.keep_secret_run(name, secret)?;
        self.add(&args, &input)
    }

    fn read_secret(&self, name: &SecretName) -> Result<Option<Secret>, KeyError> {
        let Some(output) = self.find(&self.read_secret_run(name)?)? else {
            return Ok(None);
        };
        match Secret::from_base64(&output) {
            Some(secret) => Ok(Some(secret)),
            None => Err(KeyError::Store {
                run: FIND.to_string(),
                why: format!(
                    "gave an item that is not a tool's secret of 1 to {MOST_SECRET_BYTES} bytes in base64"
                ),
            }),
        }
    }
}

impl IdKeyStore for Keychain {
    fn keep_id_key(&self, name: &IdKeyName, key: &DriveIdKey) -> Result<(), KeyError> {
        let (args, input) = self.keep_id_key_run(name, key)?;
        self.add(&args, &input)
    }

    fn read_id_key(&self, name: &IdKeyName) -> Result<Option<DriveIdKey>, KeyError> {
        let Some(output) = self.find(&self.read_id_key_run(name)?)? else {
            return Ok(None);
        };
        let text = std::str::from_utf8(&output).ok();
        match text.and_then(DriveIdKey::from_secret_hex) {
            Some(key) => Ok(Some(key)),
            None => Err(KeyError::Store {
                run: FIND.to_string(),
                why: "gave an item that is not a drive's id key of 64 hex digits".to_string(),
            }),
        }
    }

    fn delete_id_key(&self, name: &IdKeyName) -> Result<bool, KeyError> {
        self.delete(&self.delete_id_key_run(name)?)
    }
}
