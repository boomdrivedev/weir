//! The person's own `ssh-keygen`, which signs a person's act with their
//! security key or a plain key
//! (weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace,
//! timbers-key-store-decides-which-key-signs). Both sign through the same
//! program, arguments and passphrase program. A security key asks for a
//! touch, and a plain key asks for none; a caller learns which from
//! [`crate::check_key_type`] of the signer's public key, before it signs.
//!
//! The program runs through std's `Command`, in the caller's process, and
//! ends before the call returns (no-crate-keeps-state-or-outlives-its-call).
//! Its standard error passes to the caller's while the program writes it,
//! so the person sees a security key ask for a touch before the act is
//! signed.

use std::ffi::OsString;
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::{ChildStderr, Command, Stdio};

use ssh_key::PublicKey;

use crate::check::verify;
use crate::key::{check_key_type, public_key_path, read_public_key, Key, Keys, SignError, Signer};

/// The person's own `ssh-keygen`, signing with the key a path names, a
/// security key or a plain key, and reading its public half from the file
/// beside it, `<key>.pub`. A plain key asks for no touch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SshKeygen {
    /// The program run to sign: `ssh-keygen` from `PATH`, unless the
    /// caller names another, as an OpenSSH that supports security keys.
    pub program: PathBuf,
}

impl Default for SshKeygen {
    fn default() -> Self {
        SshKeygen {
            program: PathBuf::from("ssh-keygen"),
        }
    }
}

impl SshKeygen {
    /// The arguments it runs its program with to sign with `key` in
    /// `namespace`: the act on standard input, the signature on standard
    /// output.
    pub fn arguments(&self, namespace: &str, key: &Path) -> Vec<OsString> {
        let mut arguments: Vec<OsString> = ["-Y", "sign", "-n", namespace, "-f"]
            .into_iter()
            .map(OsString::from)
            .collect();
        arguments.push(key.as_os_str().to_owned());
        arguments
    }
}

impl Keys for SshKeygen {
    fn signer(&self, key: &Key) -> Result<Box<dyn Signer + '_>, SignError> {
        let public_key = read_public_key(&public_key_path(&key.path))?;
        check_key_type(&public_key).map_err(|_| SignError::KeyType {
            found: public_key.algorithm().as_str().to_owned(),
        })?;
        Ok(Box::new(SshKeygenSigner {
            keygen: self,
            key: key.clone(),
            public_key,
        }))
    }
}

struct SshKeygenSigner<'a> {
    keygen: &'a SshKeygen,
    key: Key,
    public_key: PublicKey,
}

impl Signer for SshKeygenSigner<'_> {
    fn public_key(&self) -> &PublicKey {
        &self.public_key
    }

    fn sign(&self, namespace: &str, act: &[u8]) -> Result<String, SignError> {
        let program = &self.keygen.program;
        let not_signed = |why: String| SignError::NotSigned {
            program: program.clone(),
            why,
        };
        let mut command = Command::new(program);
        command.args(self.keygen.arguments(namespace, &self.key.path));
        // The caller's passphrase program: `ssh-keygen` runs it for the
        // passphrase, even where a terminal could ask, and weir never reads
        // the passphrase.
        if let Some(askpass) = &self.key.askpass {
            command
                .env("SSH_ASKPASS", askpass)
                .env("SSH_ASKPASS_REQUIRE", "force");
        }
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| not_signed(format!("could not be run: {error}")))?;
        let stdin = child.stdin.take().expect("standard input is piped");
        let stderr = child.stderr.take().expect("standard error is piped");
        // The echo of standard error runs on a scoped thread, which ends
        // before the scope does.
        let (written, output, words) = std::thread::scope(|scope| {
            let echo = scope.spawn(move || echo(stderr));
            let written = { stdin }.write_all(act);
            let output = child.wait_with_output();
            let words = echo.join().unwrap_or_default();
            (written, output, words)
        });
        let output = output.map_err(|error| not_signed(format!("did not end: {error}")))?;
        if !output.status.success() {
            return Err(not_signed(said(
                &format!("ended with {}", output.status),
                &words,
            )));
        }
        if let Err(error) = written {
            return Err(not_signed(said(
                &format!("did not read the act: {error}"),
                &words,
            )));
        }
        let signature = String::from_utf8(output.stdout)
            .map_err(|_| not_signed(said("wrote a signature that is not text", &words)))?;
        verify(namespace, &self.public_key, act, &signature).map_err(SignError::Refused)?;
        Ok(signature)
    }
}

/// Passes what the program writes on standard error to the caller's
/// standard error as it comes, and gives it back whole once the program
/// closes it.
fn echo(mut stderr: ChildStderr) -> String {
    let mut words = Vec::new();
    let mut buffer = [0u8; 1024];
    loop {
        let read = match stderr.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => read,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        };
        let mut caller = std::io::stderr();
        let _ = caller.write_all(&buffer[..read]);
        let _ = caller.flush();
        words.extend_from_slice(&buffer[..read]);
    }
    String::from_utf8_lossy(&words).into_owned()
}

/// `what` happened, with the program's words on standard error, where it
/// wrote any.
fn said(what: &str, words: &str) -> String {
    let words = words.trim();
    if words.is_empty() {
        what.to_owned()
    } else {
        format!("{what}: {words}")
    }
}
