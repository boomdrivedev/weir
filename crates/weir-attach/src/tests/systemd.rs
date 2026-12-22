//! On Linux the host's key and a tool's secret are each a credential that
//! the user's `systemd-creds` encrypts, systemd 256 or later: the key named
//! by its `host.toml`'s path and kept beside it, a secret named by its
//! tool's folder, its tool and its name and kept inside that folder. An old
//! or missing systemd keeps neither
//! (the-hosts-key-is-kept-only-in-the-hosts-credential-store,
//! a-hosts-key-is-kept-under-the-path-of-its-host-toml,
//! weir-attach-keeps-a-tools-secret-under-its-folder-its-tool-and-its-name).
//!
//! Each test runs a script of its own in place of `systemd-creds`, in a
//! folder apart from the `host.toml`'s, so it runs on any host, and no test
//! runs the real program. The script records each run's arguments in
//! `calls`, and what `encrypt` reads on standard input in `stdin`. It seals
//! any bytes by turning each byte's highest bit over, and unseals by turning
//! it back, so no byte of a key or a secret stands in the clear in the
//! credential file it writes.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use base64::Engine;

use super::id_key::{random_id_key, rfc_8032_id_key};
use super::key::{rfc_8032_key, RFC_8032_SECRET};
use super::runs::{awaited, read, TestRuns};
use super::secret::{encodings, largest, random, sign_in, NO_CREDENTIAL};
use crate::{
    keep_secret_and_read_back, HostKey, IdKeyName, IdKeyStore, KeyError, KeyName, KeyStore, Secret,
    SecretName, SecretStore, SystemdCreds, SystemdKeys,
};
use weir_bounded::Halt;
use weir_drive_id::DriveIdKey;

/// A folder of the test's own: the script that stands in for
/// `systemd-creds`, and, apart from it, the folder of a `host.toml`.
struct Host {
    scratch: tempfile::TempDir,
}

impl Host {
    /// A script that says it is systemd 256.
    fn new() -> Host {
        Host::saying("systemd 256 (256.8)\n+PAM +AUDIT -SELINUX")
    }

    /// A script whose `--version` prints `version`.
    fn saying(version: &str) -> Host {
        let scratch = tempfile::tempdir().unwrap();
        let program = scratch.path().join("program");
        std::fs::create_dir(&program).unwrap();
        let script = format!(
            "#!/bin/sh\n\
             dir=\"$(dirname \"$0\")\"\n\
             printf '%s\\n' \"$*\" >> \"$dir/calls\"\n\
             case \"$1\" in\n\
             --version) printf '%s\\n' '{version}' ;;\n\
             encrypt) tee -a \"$dir/stdin\" | LC_ALL=C tr '\\000-\\377' '\\200-\\377\\000-\\177' > \"$5\" ;;\n\
             decrypt) LC_ALL=C tr '\\000-\\377' '\\200-\\377\\000-\\177' < \"$4\" ;;\n\
             *) echo \"no such verb: $1\" >&2; exit 1 ;;\n\
             esac\n"
        );
        let path = program.join("systemd-creds");
        std::fs::write(&path, script).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        Host { scratch }
    }

    /// The script.
    fn program(&self) -> PathBuf {
        self.scratch.path().join("program").join("systemd-creds")
    }

    /// The store, opened on the script.
    fn store(&self) -> SystemdCreds {
        SystemdCreds::open(self.program()).unwrap()
    }

    /// The store of host keys, opened on the script and read through a child
    /// call that runs it.
    fn keys(&self) -> SystemdKeys {
        let runs = TestRuns::real();
        awaited(SystemdCreds::open_through(
            self.program(),
            runs.as_ref(),
            &Halt::default(),
        ))
        .unwrap()
        .keys(runs)
    }

    /// The folder of the `host.toml`, which no test makes.
    fn folder(&self) -> PathBuf {
        self.scratch.path().join("config").join("acct-1")
    }

    /// The name of the key of the `host.toml` in [`Host::folder`].
    fn name(&self) -> KeyName {
        KeyName::of(&self.folder().join("host.toml")).unwrap()
    }

    /// Each run's arguments, one line each.
    fn calls(&self) -> String {
        std::fs::read_to_string(self.scratch.path().join("program").join("calls"))
            .unwrap_or_default()
    }

    /// What `encrypt` read on standard input, every run's in turn.
    fn stdin(&self) -> Vec<u8> {
        std::fs::read(self.scratch.path().join("program").join("stdin")).unwrap()
    }

    /// The name of `key`'s id key, for the host's own `host.toml` in
    /// [`Host::folder`].
    fn id_key_name(&self, key: &DriveIdKey) -> IdKeyName {
        IdKeyName::of(&self.folder().join("host.toml"), &key.id()).unwrap()
    }

    /// The secret `sign-in` of the tool `example` in [`Host::folder`].
    fn secret_name(&self) -> SecretName {
        sign_in(&self.folder())
    }
}

/// `bytes` as the script seals them.
fn sealed(bytes: &[u8]) -> Vec<u8> {
    bytes.iter().map(|byte| byte ^ 0x80).collect()
}

/// The 64 lowercase hex digits of `key`'s private half.
fn hex_of(key: &HostKey) -> String {
    key.secret_hex().to_string()
}

/// Every regular file under `folder`.
fn files_under(folder: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                files.push(path);
            }
        }
    }
    files
}

#[test]
fn a_key_kept_and_read_back() {
    let host = Host::new();
    let (one, two) = (host.keys(), host.keys());
    let key = HostKey::make().unwrap();
    one.keep(&host.name(), &key).unwrap();
    assert_eq!(read(&one, &host.name()).unwrap(), Some(key.clone()));
    assert_eq!(read(&two, &host.name()).unwrap(), Some(key));
    let another = HostKey::make().unwrap();
    two.keep(&host.name(), &another).unwrap();
    assert_eq!(read(&one, &host.name()).unwrap(), Some(another.clone()));
    assert_eq!(read(&two, &host.name()).unwrap(), Some(another));
}

#[test]
fn the_credentials_name_and_place() {
    let known = KeyName::of(Path::new("/Users/example/.config/attach/host.toml")).unwrap();
    assert_eq!(
        known.credential(),
        "weir-attach.453ff9fd258fac04eb4e39410d954cb68ffc7ad7b168eb9f941e2a32aacdb405"
    );
    let host = Host::new();
    let name = host.name();
    let store = host.keys();
    let key = rfc_8032_key();
    store.keep(&name, &key).unwrap();
    assert_eq!(read(&store, &name).unwrap(), Some(key));
    let credential = format!("weir-attach.{}", name.account());
    let folder = host.folder().join("credstore.encrypted");
    let file = folder.join(&credential);
    assert!(file.is_file(), "no credential at {}", file.display());
    assert_eq!(
        host.calls(),
        format!(
            "--version\n\
             encrypt --user --name={credential} - {file}\n\
             decrypt --user --name={credential} {file} -\n",
            file = file.display()
        )
    );
    let mode = std::fs::metadata(&folder).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o700, "the folder is the user's alone");
}

#[test]
fn the_key_on_no_command_line_and_in_no_clear_file() {
    let host = Host::new();
    let key = rfc_8032_key();
    let store = host.keys();
    store.keep(&host.name(), &key).unwrap();
    assert_eq!(read(&store, &host.name()).unwrap(), Some(key.clone()));
    let hex = hex_of(&key);
    assert_eq!(
        host.stdin(),
        hex.as_bytes(),
        "encrypt reads the key's digits"
    );
    let encodings = [
        hex.clone(),
        hex.to_uppercase(),
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(RFC_8032_SECRET),
        base64::engine::general_purpose::STANDARD.encode(RFC_8032_SECRET),
    ];
    let calls = host.calls();
    for encoding in &encodings {
        assert!(!calls.contains(encoding.as_str()), "{calls}");
    }
    let files = files_under(&host.folder());
    assert_eq!(files.len(), 1, "{files:?}");
    for file in files {
        let bytes = std::fs::read(&file).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        for encoding in &encodings {
            assert!(!text.contains(encoding.as_str()), "{}", file.display());
        }
        assert!(
            !bytes.windows(32).any(|window| window == RFC_8032_SECRET),
            "{} holds the key's bytes",
            file.display()
        );
    }
}

#[test]
fn no_key_kept_under_a_name() {
    let host = Host::new();
    assert_eq!(read(&host.keys(), &host.name()).unwrap(), None);
    assert_eq!(host.calls(), "--version\n");
    assert!(!host.folder().exists(), "a read made a folder");
}

#[test]
fn a_credential_that_is_no_key() {
    let host = Host::new();
    let name = host.name();
    let folder = host.folder().join("credstore.encrypted");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(name.credential()), "wxyz").unwrap();
    let error = read(&host.keys(), &name).unwrap_err();
    assert_eq!(
        error,
        KeyError::Store {
            run: "systemd-creds decrypt".into(),
            why: "gave a credential that is not a host's key of 64 hex digits".into(),
        }
    );
    assert!(!error.to_string().contains("wxyz"), "{error}");
}

#[test]
fn an_old_or_missing_systemd() {
    let needs = "on Linux weir keeps a host's key and a tool's secret as credentials that systemd-creds of systemd 256 or later encrypts";
    let cases: [(&str, Option<&str>, KeyError, String); 4] = [
        (
            "an old systemd",
            Some("systemd 255 (255.4-1ubuntu8)"),
            KeyError::OldSystemd(255),
            format!("systemd-creds is of systemd 255: {needs}"),
        ),
        (
            "no version named",
            Some("systemd-creds of no release"),
            KeyError::NoSystemdVersion,
            format!("systemd-creds --version names no systemd version: {needs}"),
        ),
        (
            "a version that fails",
            Some("'; exit 3; '"),
            KeyError::NoSystemdCreds("its --version ended with exit status: 3".into()),
            format!(
                "systemd-creds could not be run (its --version ended with exit status: 3): {needs}"
            ),
        ),
        (
            "no program",
            None,
            KeyError::NoSystemdCreds("entity not found".into()),
            format!("systemd-creds could not be run (entity not found): {needs}"),
        ),
    ];
    for (case, version, refusal, words) in &cases {
        // A tool's secret opens the program itself, and a host's key through
        // its caller's child call: both judge the version alike.
        for through in [false, true] {
            let host = Host::saying(version.unwrap_or(""));
            let program = match version {
                Some(_) => host.program(),
                None => host.scratch.path().join("nowhere").join("systemd-creds"),
            };
            let opened = if through {
                let (runs, halt) = (TestRuns::real(), Halt::default());
                awaited(SystemdCreds::open_through(program, runs.as_ref(), &halt))
            } else {
                SystemdCreds::open(program)
            };
            let error = opened.unwrap_err();
            assert_eq!((case, &error), (case, refusal));
            assert_eq!((case, &error.to_string()), (case, words));
            let calls = if version.is_some() { "--version\n" } else { "" };
            assert_eq!((case, host.calls()), (case, calls.to_string()));
            assert!(!host.folder().exists(), "{case}: a folder was made");
        }
    }
}

#[test]
fn a_run_that_prints_more_than_a_key() {
    let host = Host::new();
    let name = host.name();
    let folder = host.folder().join("credstore.encrypted");
    std::fs::create_dir_all(&folder).unwrap();
    let printed = sealed("wxyz".repeat(100).as_bytes());
    std::fs::write(folder.join(name.credential()), printed).unwrap();
    let error = read(&host.keys(), &name).unwrap_err();
    assert_eq!(
        error,
        KeyError::Store {
            run: "systemd-creds decrypt".into(),
            why: "printed more than 128 bytes, so it gave no host's key".into(),
        }
    );
    assert!(!error.to_string().contains("wxyz"), "{error}");
}

#[test]
fn a_secret_kept_and_read_back() {
    let host = Host::new();
    let (one, two) = (host.store(), host.store());
    let name = host.secret_name();
    let secret = random(64);
    one.keep_secret(&name, &secret).unwrap();
    assert_eq!(one.read_secret(&name).unwrap(), Some(secret.clone()));
    assert_eq!(two.read_secret(&name).unwrap(), Some(secret));
    let another = random(64);
    two.keep_secret(&name, &another).unwrap();
    assert_eq!(one.read_secret(&name).unwrap(), Some(another.clone()));
    assert_eq!(two.read_secret(&name).unwrap(), Some(another));
}

#[test]
fn a_secrets_credential_and_its_place() {
    let host = Host::new();
    let name = host.secret_name();
    let store = host.store();
    let secret = Secret::new(NO_CREDENTIAL.to_vec()).unwrap();
    store.keep_secret(&name, &secret).unwrap();
    assert_eq!(store.read_secret(&name).unwrap(), Some(secret));
    let folder = host.folder().join("credstore.encrypted");
    let file = folder.join("weir-attach.example.sign-in");
    assert!(file.is_file(), "no credential at {}", file.display());
    assert_eq!(
        host.calls(),
        format!(
            "--version\n\
             encrypt --user --name=weir-attach.example.sign-in - {file}\n\
             decrypt --user --name=weir-attach.example.sign-in {file} -\n",
            file = file.display()
        )
    );
    let mode = std::fs::metadata(&folder).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o700, "the folder is the user's alone");
}

#[test]
fn the_secret_on_no_command_line_and_in_no_clear_file() {
    for secret in [Secret::new(NO_CREDENTIAL.to_vec()).unwrap(), random(32)] {
        let host = Host::new();
        let name = host.secret_name();
        let store = host.store();
        store.keep_secret(&name, &secret).unwrap();
        assert_eq!(store.read_secret(&name).unwrap(), Some(secret.clone()));
        assert_eq!(host.stdin(), secret.as_bytes(), "encrypt reads the bytes");
        let calls = host.calls();
        for encoding in encodings(secret.as_bytes()) {
            assert!(!calls.contains(encoding.as_str()), "{calls}");
        }
        let files = files_under(&host.folder());
        assert_eq!(files.len(), 1, "{files:?}");
        for file in files {
            let bytes = std::fs::read(&file).unwrap();
            let text = String::from_utf8_lossy(&bytes);
            for encoding in encodings(secret.as_bytes()) {
                assert!(!text.contains(encoding.as_str()), "{}", file.display());
            }
            let length = secret.as_bytes().len();
            assert!(
                !bytes
                    .windows(length)
                    .any(|window| window == secret.as_bytes()),
                "{} holds the secret's bytes",
                file.display()
            );
        }
    }
}

#[test]
fn no_secret_kept_under_a_name() {
    let host = Host::new();
    assert_eq!(host.store().read_secret(&host.secret_name()).unwrap(), None);
    assert_eq!(host.calls(), "--version\n");
    assert!(!host.folder().exists(), "a read made a folder");
}

#[test]
fn a_credential_that_is_no_secret() {
    let words = "wxyz".repeat(512) + "w";
    for given in [words.as_bytes(), b""] {
        let host = Host::new();
        let name = host.secret_name();
        let folder = host.folder().join("credstore.encrypted");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(name.credential()), sealed(given)).unwrap();
        let error = host.store().read_secret(&name).unwrap_err();
        assert_eq!(
            error,
            KeyError::Store {
                run: "systemd-creds decrypt".into(),
                why: "gave a credential that is not a tool's secret of 1 to 2048 bytes".into(),
            }
        );
        let said = error.to_string();
        assert!(!said.contains("wxyz"), "{said}");
        for encoding in encodings(b"wxyz") {
            assert!(!said.contains(&encoding), "{said}");
        }
    }
}

#[test]
fn an_old_systemd_keeps_no_secret() {
    let host = Host::saying("systemd 255 (255.4-1ubuntu8)");
    let error = SystemdCreds::open(host.program()).unwrap_err();
    assert_eq!(error, KeyError::OldSystemd(255));
    let said = error.to_string();
    for part in ["systemd 255", "systemd 256", "a tool's secret"] {
        assert!(said.contains(part), "{said}");
    }
    assert_eq!(host.calls(), "--version\n");
    assert!(!host.folder().exists(), "a folder was made");
}

#[test]
fn the_largest_secret() {
    let host = Host::new();
    let store = host.store();
    keep_secret_and_read_back(&host.secret_name(), &largest(), &store).unwrap();
    assert_eq!(
        store.read_secret(&host.secret_name()).unwrap(),
        Some(largest())
    );
    assert_eq!(host.stdin(), largest().as_bytes());
}

#[test]
fn another_tool_another_name_and_another_folder() {
    let host = Host::new();
    let store = host.store();
    let secret = Secret::new(NO_CREDENTIAL.to_vec()).unwrap();
    store.keep_secret(&host.secret_name(), &secret).unwrap();
    let other = host.scratch.path().join("config").join("other");
    let others = [
        (host.folder(), "other", "sign-in"),
        (host.folder(), "example", "sign-out"),
        (other.clone(), "example", "sign-in"),
    ];
    for (folder, tool, name) in others {
        let name = SecretName::of(&folder, tool, name).unwrap();
        assert_eq!((tool, store.read_secret(&name).unwrap()), (tool, None));
    }
    assert!(!other.exists(), "a read made a folder");
    assert_eq!(
        store.read_secret(&host.secret_name()).unwrap(),
        Some(secret)
    );
}

#[test]
fn a_secret_and_a_hosts_key_in_one_folder() {
    let host = Host::new();
    let (store, keys) = (host.store(), host.keys());
    let key = HostKey::make().unwrap();
    let secret = Secret::new(NO_CREDENTIAL.to_vec()).unwrap();
    keys.keep(&host.name(), &key).unwrap();
    store.keep_secret(&host.secret_name(), &secret).unwrap();
    assert_eq!(read(&keys, &host.name()).unwrap(), Some(key));
    assert_eq!(
        store.read_secret(&host.secret_name()).unwrap(),
        Some(secret)
    );
    let files = files_under(&host.folder().join("credstore.encrypted"));
    assert_eq!(files.len(), 2, "{files:?}");
}

#[test]
fn id_key_an_id_key_kept_read_back_and_deleted() {
    let host = Host::new();
    let store = host.store();
    let key = random_id_key();
    let name = host.id_key_name(&key);
    store.keep_id_key(&name, &key).unwrap();
    assert_eq!(store.read_id_key(&name).unwrap(), Some(key.clone()));
    let file = host
        .folder()
        .join("credstore.encrypted")
        .join(format!("weir-drive-key.{}", key.id()));
    assert!(file.is_file(), "no credential at {}", file.display());
    assert!(store.delete_id_key(&name).unwrap(), "no key was deleted");
    assert!(!file.exists(), "{} is there", file.display());
    assert_eq!(store.read_id_key(&name).unwrap(), None);
    assert_eq!(
        host.calls(),
        format!(
            "--version\n\
             encrypt --user --name=weir-drive-key.{id} - {file}\n\
             decrypt --user --name=weir-drive-key.{id} {file} -\n",
            id = key.id(),
            file = file.display()
        )
    );
}

#[test]
fn id_key_the_id_key_on_no_command_line_and_in_no_clear_file() {
    let host = Host::new();
    let key = rfc_8032_id_key();
    let name = host.id_key_name(&key);
    let store = host.store();
    store.keep_id_key(&name, &key).unwrap();
    assert_eq!(store.read_id_key(&name).unwrap(), Some(key.clone()));
    let hex = key.secret_hex().to_string();
    assert_eq!(
        host.stdin(),
        hex.as_bytes(),
        "encrypt reads the key's digits"
    );
    let encodings = [
        hex.clone(),
        hex.to_uppercase(),
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(RFC_8032_SECRET),
        base64::engine::general_purpose::STANDARD.encode(RFC_8032_SECRET),
    ];
    let calls = host.calls();
    for encoding in &encodings {
        assert!(!calls.contains(encoding.as_str()), "{calls}");
    }
    let files = files_under(&host.folder());
    assert_eq!(files.len(), 1, "{files:?}");
    for file in files {
        let bytes = std::fs::read(&file).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        for encoding in &encodings {
            assert!(!text.contains(encoding.as_str()), "{}", file.display());
        }
        assert!(
            !bytes.windows(32).any(|window| window == RFC_8032_SECRET),
            "{} holds the key's bytes",
            file.display()
        );
    }
}

#[test]
fn id_key_a_delete_of_no_key() {
    let host = Host::new();
    let name = host.id_key_name(&rfc_8032_id_key());
    assert!(
        !host.store().delete_id_key(&name).unwrap(),
        "a key was deleted"
    );
    assert_eq!(host.calls(), "--version\n");
    assert!(!host.folder().exists(), "a delete made a folder");
}
