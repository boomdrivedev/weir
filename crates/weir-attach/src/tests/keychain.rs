//! On macOS the host's key and a tool's secret are stored and read only
//! through `/usr/bin/security`, passed on its standard input and never on a
//! command line, each line of it read whole, and no key is stored on an
//! operating system other than macOS and Linux
//! (the-hosts-key-is-read-through-macos-own-security,
//! the-hosts-key-is-kept-only-in-the-hosts-credential-store,
//! weir-attach-keeps-a-tools-secret-under-its-folder-its-tool-and-its-name).

use std::path::{Path, PathBuf};

use weir_bounded::Halt;

use super::id_key::{random_id_key, rfc_8032_id_key, FIRST_ID, OWN_HOST_TOML};
use super::key::{rfc_8032_key, RFC_8032_SECRET};
#[cfg(target_os = "macos")]
use super::runs::read;
use super::runs::{awaited, TestRuns};
use super::secret::{encodings, largest, sign_in, FOLDER, NO_CREDENTIAL};
use crate::{credential_store_for, IdKeyName, KeyError, KeyName, Keychain, Secret, SecretName};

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
fn id_key_the_id_key_on_no_command_line() {
    use base64::Engine;
    let name = IdKeyName::of(Path::new(OWN_HOST_TOML), FIRST_ID).unwrap();
    let keychain = Keychain::default_keychain();
    let (args, input) = keychain.keep_id_key_run(&name, &rfc_8032_id_key()).unwrap();
    let hex: String = RFC_8032_SECRET.iter().map(|b| format!("{b:02x}")).collect();
    let encodings = [
        hex.clone(),
        hex.to_uppercase(),
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(RFC_8032_SECRET),
        base64::engine::general_purpose::STANDARD.encode(RFC_8032_SECRET),
        String::from_utf8_lossy(&RFC_8032_SECRET).into_owned(),
    ];
    let line = |args: Vec<std::ffi::OsString>| -> Vec<String> {
        args.iter()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect()
    };
    let keep = line(args);
    assert_eq!(keep, ["-i"]);
    assert_eq!(
        input.as_str(),
        format!(
            "add-generic-password -U -s weir-drive-key.{FIRST_ID} -a 453ff9fd258fac04eb4e39410d954cb68ffc7ad7b168eb9f941e2a32aacdb405 -w {hex}\n"
        )
    );
    let read = line(keychain.read_id_key_run(&name).unwrap());
    let delete = line(keychain.delete_id_key_run(&name).unwrap());
    let service = format!("weir-drive-key.{FIRST_ID}");
    assert_eq!(
        read,
        [
            "find-generic-password",
            "-s",
            &service,
            "-a",
            name.account(),
            "-w"
        ]
    );
    assert_eq!(
        delete,
        [
            "delete-generic-password",
            "-s",
            &service,
            "-a",
            name.account()
        ]
    );
    for arg in keep.iter().chain(&read).chain(&delete) {
        for encoding in &encodings {
            assert!(!arg.contains(encoding.as_str()), "{arg}");
        }
    }
}

#[test]
fn the_secret_on_no_command_line() {
    use base64::Engine;
    let name = sign_in(Path::new(FOLDER));
    for secret in [Secret::new(NO_CREDENTIAL.to_vec()).unwrap(), largest()] {
        let (args, input) = Keychain::default_keychain()
            .keep_secret_run(&name, &secret)
            .unwrap();
        let line: Vec<String> = args
            .iter()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        assert_eq!(line, ["-i"]);
        for arg in &line {
            for encoding in encodings(secret.as_bytes()) {
                assert!(!arg.contains(encoding.as_str()), "{arg}");
            }
        }
        let base64 = base64::engine::general_purpose::STANDARD.encode(secret.as_bytes());
        assert_eq!(
            input.as_str(),
            format!(
                "add-generic-password -U -s weir-attach.example.sign-in -a 3f3baeae3c018b350d4aa937bcebb5bed2849025a25a01b2ece167fa6ff3a978 -w {base64}\n"
            )
        );
    }
    let read: Vec<String> = Keychain::default_keychain()
        .read_secret_run(&name)
        .unwrap()
        .iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        read,
        [
            "find-generic-password",
            "-s",
            "weir-attach.example.sign-in",
            "-a",
            name.account(),
            "-w"
        ]
    );
}

/// An empty file at a path of `length` bytes inside `scratch`, made through
/// folders of 150 bytes' names, as a file's name holds 255 bytes at most.
fn a_file_at_a_path_of(scratch: &Path, length: usize) -> PathBuf {
    let mut path = scratch.to_path_buf();
    loop {
        let left = length - path.as_os_str().len() - 1;
        if left <= 200 {
            path.push("k".repeat(left));
            break;
        }
        path.push("d".repeat(150));
        std::fs::create_dir(&path).unwrap();
    }
    std::fs::write(&path, b"").unwrap();
    assert_eq!(path.as_os_str().len(), length);
    path
}

#[test]
fn the_longest_line() {
    let scratch = tempfile::tempdir().unwrap();
    let keychain = a_file_at_a_path_of(scratch.path(), 1000);
    let longest = "a".repeat(32);
    let name = SecretName::of(Path::new(FOLDER), &longest, &longest).unwrap();
    let (_, input) = Keychain::at(&keychain)
        .keep_secret_run(&name, &largest())
        .unwrap();
    assert!(input.len() <= 4096, "a line of {} bytes", input.len());
    assert_eq!(input.len(), 2908 + 1 + 1002 + 1);
    assert_eq!(input.matches('\n').count(), 1);
    assert!(input.ends_with(&format!(" \"{}\"\n", keychain.display())));
}

#[test]
fn another_operating_system() {
    let scratch = tempfile::tempdir().unwrap();
    let (runs, halt) = (TestRuns::real(), Halt::default());
    let opened = awaited(credential_store_for("freebsd", runs.clone(), &halt));
    let Err(error) = opened else {
        panic!("a store on freebsd");
    };
    assert_eq!(error, KeyError::NoStore("freebsd".into()));
    assert_eq!(
        error.to_string(),
        "freebsd has no credential store that weir keeps a host's key or a tool's secret in: weir keeps them in the macOS keychain, or on Linux as credentials that systemd-creds encrypts"
    );
    assert_eq!(runs.asked(), Vec::new(), "a program was run");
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
    let store = Keychain::at(&keychain.path).keys(TestRuns::real());
    let name = KeyName::of(Path::new("/Users/example/.config/attach/host.toml")).unwrap();
    let key = HostKey::make().unwrap();
    store.keep(&name, &key).unwrap();
    assert_eq!(read(&store, &name).unwrap(), Some(key));
    let another = HostKey::make().unwrap();
    store.keep(&name, &another).unwrap();
    assert_eq!(read(&store, &name).unwrap(), Some(another));
}

#[cfg(target_os = "macos")]
#[test]
fn no_key_kept_under_a_name() {
    let keychain = TestKeychain::make();
    let store = Keychain::at(&keychain.path).keys(TestRuns::real());
    let name = KeyName::of(Path::new("/Users/example/elsewhere/host.toml")).unwrap();
    assert_eq!(read(&store, &name).unwrap(), None);
}

#[cfg(target_os = "macos")]
#[test]
fn a_secret_kept_and_read_back() {
    use super::secret::random;
    use crate::SecretStore;
    let keychain = TestKeychain::make();
    let store = Keychain::at(&keychain.path);
    let name = sign_in(Path::new(FOLDER));
    let secret = random(64);
    store.keep_secret(&name, &secret).unwrap();
    assert_eq!(store.read_secret(&name).unwrap(), Some(secret));
    let another = random(64);
    store.keep_secret(&name, &another).unwrap();
    assert_eq!(store.read_secret(&name).unwrap(), Some(another));
}

#[cfg(target_os = "macos")]
#[test]
fn no_secret_kept_under_a_name() {
    use crate::SecretStore;
    let keychain = TestKeychain::make();
    let store = Keychain::at(&keychain.path);
    let name = sign_in(Path::new("/Users/example/elsewhere"));
    assert_eq!(store.read_secret(&name).unwrap(), None);
}

#[cfg(target_os = "macos")]
#[test]
fn the_largest_secret() {
    use crate::{keep_secret_and_read_back, SecretStore};
    let keychain = TestKeychain::make();
    let store = Keychain::at(&keychain.path);
    let name = sign_in(Path::new(FOLDER));
    keep_secret_and_read_back(&name, &largest(), &store).unwrap();
    assert_eq!(store.read_secret(&name).unwrap(), Some(largest()));
}

#[cfg(target_os = "macos")]
#[test]
fn another_tool_another_name_and_another_folder() {
    use crate::SecretStore;
    let keychain = TestKeychain::make();
    let store = Keychain::at(&keychain.path);
    let secret = Secret::new(NO_CREDENTIAL.to_vec()).unwrap();
    store
        .keep_secret(&sign_in(Path::new(FOLDER)), &secret)
        .unwrap();
    let others = [
        (FOLDER, "other", "sign-in"),
        (FOLDER, "example", "sign-out"),
        ("/Users/example/.config/other", "example", "sign-in"),
    ];
    for (folder, tool, name) in others {
        let name = SecretName::of(Path::new(folder), tool, name).unwrap();
        assert_eq!((tool, store.read_secret(&name).unwrap()), (tool, None));
    }
    assert_eq!(
        store.read_secret(&sign_in(Path::new(FOLDER))).unwrap(),
        Some(secret)
    );
}

#[cfg(target_os = "macos")]
#[test]
fn a_secret_and_a_hosts_key_in_one_folder() {
    use crate::{HostKey, KeyStore, SecretStore};
    let keychain = TestKeychain::make();
    let store = Keychain::at(&keychain.path);
    let keys = store.keys(TestRuns::real());
    let key_name = KeyName::of(&Path::new(FOLDER).join("host.toml")).unwrap();
    let key = HostKey::make().unwrap();
    let secret = Secret::new(NO_CREDENTIAL.to_vec()).unwrap();
    keys.keep(&key_name, &key).unwrap();
    store
        .keep_secret(&sign_in(Path::new(FOLDER)), &secret)
        .unwrap();
    assert_eq!(read(&keys, &key_name).unwrap(), Some(key));
    assert_eq!(
        store.read_secret(&sign_in(Path::new(FOLDER))).unwrap(),
        Some(secret)
    );
}

#[cfg(target_os = "macos")]
#[test]
fn id_key_an_id_key_kept_read_back_and_deleted() {
    use crate::IdKeyStore;
    let keychain = TestKeychain::make();
    let store = Keychain::at(&keychain.path);
    let key = random_id_key();
    let name = IdKeyName::of(Path::new(OWN_HOST_TOML), &key.id()).unwrap();
    store.keep_id_key(&name, &key).unwrap();
    assert_eq!(store.read_id_key(&name).unwrap(), Some(key));
    assert!(store.delete_id_key(&name).unwrap(), "no key was deleted");
    assert_eq!(store.read_id_key(&name).unwrap(), None);
}

#[cfg(target_os = "macos")]
#[test]
fn id_key_a_delete_of_no_key() {
    use crate::IdKeyStore;
    let keychain = TestKeychain::make();
    let store = Keychain::at(&keychain.path);
    let name = IdKeyName::of(Path::new(OWN_HOST_TOML), FIRST_ID).unwrap();
    assert!(!store.delete_id_key(&name).unwrap(), "a key was deleted");
    assert_eq!(store.read_id_key(&name).unwrap(), None);
}
