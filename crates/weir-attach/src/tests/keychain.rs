//! On macOS the host's key is stored and read only through
//! `/usr/bin/security`, passed on its standard input and never on a
//! command line, and no key is stored on an operating system other than
//! macOS and Linux (the-hosts-key-is-read-through-macos-own-security,
//! the-hosts-key-is-kept-only-in-the-hosts-credential-store).

use std::path::Path;

use super::key::{rfc_8032_key, RFC_8032_SECRET};
use crate::{credential_store_for, KeyError, KeyName, Keychain};

#[test]
fn the_key_on_no_command_line() {
    use base64::Engine;
    let name = KeyName::of(Path::new("/Users/example/.config/attach/host.toml")).unwrap();
    let (args, input) = Keychain::default_keychain()
        .keep_run(&name, &rfc_8032_key())
        .unwrap();
    let hex: String = RFC_8032_SECRET.iter().map(|b| format!("{b:02x}")).collect();
    let encodings = [
        hex.clone(),
        hex.to_uppercase(),
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(RFC_8032_SECRET),
        base64::engine::general_purpose::STANDARD.encode(RFC_8032_SECRET),
        String::from_utf8_lossy(&RFC_8032_SECRET).into_owned(),
    ];
    let line: Vec<String> = args
        .iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    assert_eq!(line, ["-i"]);
    for arg in &line {
        for encoding in &encodings {
            assert!(!arg.contains(encoding.as_str()), "{arg}");
        }
    }
    assert!(input.contains(&hex), "the input holds no key");
    assert!(input.starts_with("add-generic-password -U -s weir-attach -a 453ff9fd"));
    assert!(input.ends_with('\n'));
    let read: Vec<String> = Keychain::default_keychain()
        .read_run(&name)
        .unwrap()
        .iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        read,
        [
            "find-generic-password",
            "-s",
            "weir-attach",
            "-a",
            name.account(),
            "-w"
        ]
    );
}

#[test]
fn another_operating_system() {
    let scratch = tempfile::tempdir().unwrap();
    let Err(error) = credential_store_for("freebsd") else {
        panic!("a store on freebsd");
    };
    assert_eq!(error, KeyError::NoStore("freebsd".into()));
    assert_eq!(
        error.to_string(),
        "freebsd has no credential store that weir keeps a host's key in: weir keeps it in the macOS keychain, or on Linux as a credential that systemd-creds encrypts"
    );
    assert_eq!(std::fs::read_dir(scratch.path()).unwrap().count(), 0);
}

#[test]
fn a_keychain_that_is_not_there() {
    let scratch = tempfile::tempdir().unwrap();
    let missing = scratch.path().join("missing.keychain-db");
    let name = KeyName::of(Path::new("/Users/example/.config/attach/host.toml")).unwrap();
    let error = Keychain::at(&missing)
        .keep_run(&name, &rfc_8032_key())
        .unwrap_err();
    assert_eq!(error, KeyError::NoKeychain(missing));
}

/// A keychain made for a test in a scratch folder, with a random password
/// given through `security -i`, and deleted when it drops. It never
/// touches the login keychain.
#[cfg(target_os = "macos")]
struct TestKeychain {
    _scratch: tempfile::TempDir,
    path: std::path::PathBuf,
}

#[cfg(target_os = "macos")]
impl TestKeychain {
    fn make() -> TestKeychain {
        use std::io::Write;
        use std::process::{Command, Stdio};
        let scratch = tempfile::tempdir().unwrap();
        let path = scratch.path().join("test.keychain-db");
        let mut bytes = [0u8; 24];
        getrandom::fill(&mut bytes).unwrap();
        let password: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        let mut child = Command::new("/usr/bin/security")
            .arg("-i")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let command = format!("create-keychain -p {password} \"{}\"\n", path.display());
        child
            .stdin
            .take()
            .unwrap()
            .write_all(command.as_bytes())
            .unwrap();
        let status = child.wait().unwrap();
        assert!(
            status.success(),
            "security create-keychain ended with {status}"
        );
        assert!(path.is_file(), "no keychain at {}", path.display());
        TestKeychain {
            _scratch: scratch,
            path,
        }
    }
}

#[cfg(target_os = "macos")]
impl Drop for TestKeychain {
    fn drop(&mut self) {
        let _ = std::process::Command::new("/usr/bin/security")
            .arg("delete-keychain")
            .arg(&self.path)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
}

#[cfg(target_os = "macos")]
#[test]
fn a_key_kept_and_read_back() {
    use crate::{HostKey, KeyStore};
    let keychain = TestKeychain::make();
    let store = Keychain::at(&keychain.path);
    let name = KeyName::of(Path::new("/Users/example/.config/attach/host.toml")).unwrap();
    let key = HostKey::make().unwrap();
    store.keep(&name, &key).unwrap();
    assert_eq!(store.read(&name).unwrap(), Some(key));
    let another = HostKey::make().unwrap();
    store.keep(&name, &another).unwrap();
    assert_eq!(store.read(&name).unwrap(), Some(another));
}

#[cfg(target_os = "macos")]
#[test]
fn no_key_kept_under_a_name() {
    use crate::KeyStore;
    let keychain = TestKeychain::make();
    let store = Keychain::at(&keychain.path);
    let name = KeyName::of(Path::new("/Users/example/elsewhere/host.toml")).unwrap();
    assert_eq!(store.read(&name).unwrap(), None);
}
