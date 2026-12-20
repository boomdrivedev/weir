//! The person's own `ssh-keygen`: what it is run with, the caller's
//! passphrase program, a plain key, a program that did not sign, and a
//! signature that the check refuses
//! (weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace).
//!
//! Each test runs a script of its own in place of `ssh-keygen`, in a
//! scratch folder, so it runs on any host and touches no real key. The
//! script records its arguments, what it reads on standard input and the
//! two passphrase variables it sees, writes a key's prompt on standard
//! error, and writes the signature that its test made in software.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::soft::{Made, SoftKey, ABSENT};
use crate::{Key, Keys, Refusal, SignError, SshKeygen};

const ACT: &[u8] = b"{\"act\":\"accepted\"}\n";

/// A scratch folder: the script that stands in for `ssh-keygen`, what it
/// records, and the keys' folder.
pub struct StandIn {
    scratch: tempfile::TempDir,
}

impl StandIn {
    /// A script that records what it is given and writes the signature
    /// that [`StandIn::will_write`] gives it.
    pub fn new() -> StandIn {
        StandIn::running(
            "dir=\"$(dirname \"$0\")\"\n\
             printf '%s\\n' \"$*\" > \"$dir/arguments\"\n\
             cat > \"$dir/act\"\n\
             printf 'SSH_ASKPASS=%s\\nSSH_ASKPASS_REQUIRE=%s\\n' \"${SSH_ASKPASS-unset}\" \"${SSH_ASKPASS_REQUIRE-unset}\" > \"$dir/environment\"\n\
             printf 'Confirm user presence for key\\n' >&2\n\
             cat \"$dir/signature\"\n",
        )
    }

    /// A script whose body is `body`.
    pub fn running(body: &str) -> StandIn {
        let scratch = tempfile::tempdir().unwrap();
        std::fs::create_dir(scratch.path().join("program")).unwrap();
        std::fs::create_dir(scratch.path().join("keys")).unwrap();
        let program = scratch.path().join("program").join("ssh-keygen");
        std::fs::write(&program, format!("#!/bin/sh\n{body}")).unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        StandIn { scratch }
    }

    /// `ssh-keygen` as the script.
    pub fn keygen(&self) -> SshKeygen {
        SshKeygen {
            program: self.recorded("ssh-keygen"),
        }
    }

    /// The keys' folder.
    pub fn keys(&self) -> PathBuf {
        self.scratch.path().join("keys")
    }

    /// The signature that the script writes.
    pub fn will_write(&self, signature: &str) {
        std::fs::write(self.recorded("signature"), signature).unwrap();
    }

    /// The file `name` beside the script.
    fn recorded(&self, name: &str) -> PathBuf {
        self.scratch.path().join("program").join(name)
    }

    /// What the script recorded as `name`, where it ran.
    pub fn read(&self, name: &str) -> Option<String> {
        std::fs::read_to_string(self.recorded(name)).ok()
    }
}

/// The two passphrase variables as the test's own environment holds them,
/// as the script writes them.
fn callers_environment() -> String {
    let variable = |name: &str| std::env::var(name).unwrap_or_else(|_| "unset".to_owned());
    format!(
        "SSH_ASKPASS={}\nSSH_ASKPASS_REQUIRE={}\n",
        variable("SSH_ASKPASS"),
        variable("SSH_ASKPASS_REQUIRE")
    )
}

/// Signs [`ACT`] in `example` through `stand_in` with `key`, whose public
/// half is `<keys>/ada.pub`.
fn sign(stand_in: &StandIn, key: &Key) -> Result<String, SignError> {
    let keygen = stand_in.keygen();
    let signer = keygen
        .signer(key)
        .unwrap_or_else(|error| panic!("a key's signer: {error}"));
    signer.sign("example", ACT)
}

#[test]
fn the_program_its_arguments_and_its_input() {
    let stand_in = StandIn::new();
    let ada = SoftKey::new(Made::Ed25519Sk, 1);
    let path = ada.write(&stand_in.keys(), "ada", "");
    let made = ada.sign("example", ACT);
    stand_in.will_write(&made);
    assert_eq!(sign(&stand_in, &Key::at(&path)), Ok(made));
    assert_eq!(
        stand_in.read("arguments"),
        Some(format!("-Y sign -n example -f {}\n", path.display()))
    );
    assert_eq!(
        stand_in.read("act").map(String::into_bytes),
        Some(ACT.to_vec())
    );
    assert_eq!(SshKeygen::default().program, Path::new("ssh-keygen"));
}

#[test]
fn a_plain_key_signs_as_a_security_key_does() {
    let stand_in = StandIn::new();
    let ada = SoftKey::new(Made::Plain, 1);
    let path = ada.write(&stand_in.keys(), "ada", "");
    let made = ada.sign("example", ACT);
    stand_in.will_write(&made);
    assert_eq!(sign(&stand_in, &Key::at(&path)), Ok(made));
    assert_eq!(
        stand_in.read("arguments"),
        Some(format!("-Y sign -n example -f {}\n", path.display()))
    );
    assert_eq!(
        stand_in.read("act").map(String::into_bytes),
        Some(ACT.to_vec())
    );
}

#[test]
fn with_a_passphrase_program_and_with_none() {
    let stand_in = StandIn::new();
    let bo = SoftKey::new(Made::EcdsaSk, 2);
    let path = bo.write(&stand_in.keys(), "bo", "");
    stand_in.will_write(&bo.sign("example", ACT));
    let askpass = stand_in.keys().join("askpass");
    let key = Key {
        path: path.clone(),
        askpass: Some(askpass.clone()),
    };
    sign(&stand_in, &key).unwrap();
    assert_eq!(
        stand_in.read("environment"),
        Some(format!(
            "SSH_ASKPASS={}\nSSH_ASKPASS_REQUIRE=force\n",
            askpass.display()
        ))
    );
    sign(&stand_in, &Key::at(&path)).unwrap();
    assert_eq!(stand_in.read("environment"), Some(callers_environment()));
}

#[test]
fn a_program_that_cannot_run_or_fails() {
    let ada = SoftKey::new(Made::Ed25519Sk, 1);
    let fails = StandIn::running("printf 'no key here\\n' >&2\nexit 1\n");
    let path = ada.write(&fails.keys(), "ada", "");
    let missing = fails.keys().join("no-such-program");
    let cases: [(&str, SshKeygen, &str); 2] = [
        (
            "a path where no program is",
            SshKeygen {
                program: missing.clone(),
            },
            "could not be run: No such file or directory (os error 2)",
        ),
        (
            "a program that fails",
            fails.keygen(),
            "ended with exit status: 1: no key here",
        ),
    ];
    for (case, keygen, why) in cases {
        let signer = keygen
            .signer(&Key::at(&path))
            .unwrap_or_else(|error| panic!("{case}: {error}"));
        let error = signer.sign("example", ACT).unwrap_err();
        assert_eq!(
            error,
            SignError::NotSigned {
                program: keygen.program.clone(),
                why: why.to_owned(),
            },
            "{case}"
        );
        assert_eq!(
            error.to_string(),
            format!(
                "the key's program did not sign: {} {why}",
                keygen.program.display()
            ),
            "{case}"
        );
    }
}

#[test]
fn a_signature_made_with_no_one_present() {
    let stand_in = StandIn::new();
    let ada = SoftKey::new(Made::Ed25519Sk, 1);
    let path = ada.write(&stand_in.keys(), "ada", "");
    stand_in.will_write(&ada.with_flags(ABSENT).sign("example", ACT));
    let error = sign(&stand_in, &Key::at(&path)).unwrap_err();
    assert_eq!(error, SignError::Refused(Refusal::NotPresent));
    assert_eq!(
        error.to_string(),
        "the key's program wrote a signature that is refused: the signature does not show its person present: its user-presence flag is unset"
    );
}
