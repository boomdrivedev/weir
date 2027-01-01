//! On macOS the host's key and a tool's secret are stored and read only
//! through `/usr/bin/security`, passed on its standard input and never on a
//! command line, each line of it read whole, and no key is stored on an
//! operating system other than macOS and Linux
//! (the-hosts-key-is-read-through-macos-own-security,
//! the-hosts-key-is-kept-only-in-the-hosts-credential-store,
//! weir-attach-keeps-a-tools-secret-under-its-folder-its-tool-and-its-name).

use std::path::{Path, PathBuf};

use weir_bounded::{Halt, Stopped};

use super::id_key::{rfc_8032_id_key, FIRST_ID, OWN_HOST_TOML};
use super::key::{rfc_8032_key, RFC_8032_SECRET};
use super::runs::{awaited, TestRuns};
use super::secret::{encodings, given, kept, largest, proven, sign_in, FOLDER, NO_CREDENTIAL};
use crate::{
    credential_store_for, IdKeyName, KeyError, KeyName, Keychain, Secret, SecretName, KEY_READ_FOR,
};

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

/// The words of a run past its limit say that the keychain may be locked,
/// name the run and the limit, hold no byte of the secret, and never say
/// that no secret is kept.
fn says_no_answer(error: &KeyError, run: &str) {
    let said = error.to_string();
    for part in ["did not answer", "may be locked", run, "10s"] {
        assert!(said.contains(part), "{said} names no {part}");
    }
    for part in ["no such", "no secret", "keeps no"] {
        assert!(!said.contains(part), "{said}");
    }
    for encoding in encodings(NO_CREDENTIAL) {
        assert!(!said.contains(&encoding), "{said}");
    }
}

#[test]
fn a_secrets_read_past_its_limit() {
    let runs = TestRuns::stopped([Stopped::AtLimit]);
    let store = Keychain::default_keychain().secrets(runs.clone());
    let error = given(&store, &sign_in(Path::new(FOLDER))).unwrap_err();
    let run = "security find-generic-password";
    assert_eq!(
        error,
        KeyError::SecretNotRead {
            run: run.into(),
            limit: KEY_READ_FOR,
        }
    );
    assert!(error.passes(), "the failure does not pass");
    says_no_answer(&error, run);
    let asked = runs.asked();
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!((asked[0].what, asked[0].limit), (run, KEY_READ_FOR));
    assert_eq!(asked[0].input, None);
    assert_eq!(asked[0].program, Path::new("/usr/bin/security"));
}

#[test]
fn a_secrets_keep_past_its_limit() {
    let runs = TestRuns::stopped([Stopped::AtLimit]);
    let store = Keychain::default_keychain().secrets(runs.clone());
    let secret = Secret::new(NO_CREDENTIAL.to_vec()).unwrap();
    let error = proven(&store, &sign_in(Path::new(FOLDER)), &secret).unwrap_err();
    let run = "security add-generic-password";
    assert_eq!(
        error,
        KeyError::SecretMaybeKept {
            run: run.into(),
            limit: KEY_READ_FOR,
        }
    );
    assert!(error.passes(), "the failure does not pass");
    says_no_answer(&error, run);
    assert!(error.to_string().contains("kept or not"), "{error}");
    let asked = runs.asked();
    assert_eq!(asked.len(), 1, "a read followed the stopped keep");
    assert_eq!((asked[0].what, asked[0].limit), (run, KEY_READ_FOR));
    assert!(asked[0].input.is_some(), "the run was given no input");
    let debug = format!("{asked:?}");
    for encoding in encodings(NO_CREDENTIAL) {
        assert!(!debug.contains(&encoding), "{debug}");
    }
}

#[test]
fn a_secrets_keep_and_read_halted() {
    let runs = TestRuns::stopped([Stopped::Halted, Stopped::Halted]);
    let store = Keychain::default_keychain().secrets(runs);
    let name = sign_in(Path::new(FOLDER));
    let secret = Secret::new(NO_CREDENTIAL.to_vec()).unwrap();
    let halted = |run: &str| KeyError::Halted { run: run.into() };
    assert_eq!(
        kept(&store, &name, &secret).unwrap_err(),
        halted("security add-generic-password")
    );
    assert_eq!(
        given(&store, &name).unwrap_err(),
        halted("security find-generic-password")
    );
}

/// What a store of this keychain keeps and gives back. Each case runs twice:
/// here on [`stand_in`]'s script, and on a real keychain in [`real`], so the
/// script is held to what `security` does (a-fake-is-proved-by-its-seams-suite-alone).
#[cfg(unix)]
mod cases {
    use std::path::Path;

    use super::super::id_key::{random_id_key, FIRST_ID, OWN_HOST_TOML};
    use super::super::runs::{read, TestRuns};
    use super::super::secret::{
        given, kept, largest, proven, random, sign_in, FOLDER, NO_CREDENTIAL,
    };
    use crate::{HostKey, IdKeyName, IdKeyStore, KeyName, KeyStore, Keychain, Secret, SecretName};

    pub(super) fn a_key_kept_and_read_back(keychain: &Keychain) {
        let store = keychain.keys(TestRuns::real());
        let name = KeyName::of(Path::new("/Users/example/.config/attach/host.toml")).unwrap();
        let key = HostKey::make().unwrap();
        store.keep(&name, &key).unwrap();
        assert_eq!(read(&store, &name).unwrap(), Some(key));
        let another = HostKey::make().unwrap();
        store.keep(&name, &another).unwrap();
        assert_eq!(read(&store, &name).unwrap(), Some(another));
    }

    pub(super) fn no_key_kept_under_a_name(keychain: &Keychain) {
        let store = keychain.keys(TestRuns::real());
        let name = KeyName::of(Path::new("/Users/example/elsewhere/host.toml")).unwrap();
        assert_eq!(read(&store, &name).unwrap(), None);
    }

    pub(super) fn a_secret_kept_and_read_back(keychain: &Keychain) {
        let store = keychain.secrets(TestRuns::real());
        let name = sign_in(Path::new(FOLDER));
        let secret = random(64);
        kept(&store, &name, &secret).unwrap();
        assert_eq!(given(&store, &name).unwrap(), Some(secret));
        let another = random(64);
        kept(&store, &name, &another).unwrap();
        assert_eq!(given(&store, &name).unwrap(), Some(another));
    }

    pub(super) fn no_secret_kept_under_a_name(keychain: &Keychain) {
        let store = keychain.secrets(TestRuns::real());
        let name = sign_in(Path::new("/Users/example/elsewhere"));
        assert_eq!(given(&store, &name).unwrap(), None);
    }

    pub(super) fn the_largest_secret(keychain: &Keychain) {
        let store = keychain.secrets(TestRuns::real());
        let name = sign_in(Path::new(FOLDER));
        proven(&store, &name, &largest()).unwrap();
        assert_eq!(given(&store, &name).unwrap(), Some(largest()));
    }

    pub(super) fn another_tool_another_name_and_another_folder(keychain: &Keychain) {
        let store = keychain.secrets(TestRuns::real());
        let secret = Secret::new(NO_CREDENTIAL.to_vec()).unwrap();
        kept(&store, &sign_in(Path::new(FOLDER)), &secret).unwrap();
        let others = [
            (FOLDER, "other", "sign-in"),
            (FOLDER, "example", "sign-out"),
            ("/Users/example/.config/other", "example", "sign-in"),
        ];
        for (folder, tool, name) in others {
            let name = SecretName::of(Path::new(folder), tool, name).unwrap();
            assert_eq!((tool, given(&store, &name).unwrap()), (tool, None));
        }
        assert_eq!(
            given(&store, &sign_in(Path::new(FOLDER))).unwrap(),
            Some(secret)
        );
    }

    pub(super) fn a_secret_and_a_hosts_key_in_one_folder(keychain: &Keychain) {
        let store = keychain.secrets(TestRuns::real());
        let keys = keychain.keys(TestRuns::real());
        let key_name = KeyName::of(&Path::new(FOLDER).join("host.toml")).unwrap();
        let key = HostKey::make().unwrap();
        let secret = Secret::new(NO_CREDENTIAL.to_vec()).unwrap();
        keys.keep(&key_name, &key).unwrap();
        kept(&store, &sign_in(Path::new(FOLDER)), &secret).unwrap();
        assert_eq!(read(&keys, &key_name).unwrap(), Some(key));
        assert_eq!(
            given(&store, &sign_in(Path::new(FOLDER))).unwrap(),
            Some(secret)
        );
    }

    pub(super) fn id_key_an_id_key_kept_read_back_and_deleted(keychain: &Keychain) {
        let key = random_id_key();
        let name = IdKeyName::of(Path::new(OWN_HOST_TOML), &key.id()).unwrap();
        keychain.keep_id_key(&name, &key).unwrap();
        assert_eq!(keychain.read_id_key(&name).unwrap(), Some(key));
        assert!(keychain.delete_id_key(&name).unwrap(), "no key was deleted");
        assert_eq!(keychain.read_id_key(&name).unwrap(), None);
    }

    pub(super) fn id_key_a_delete_of_no_key(keychain: &Keychain) {
        let name = IdKeyName::of(Path::new(OWN_HOST_TOML), FIRST_ID).unwrap();
        assert!(!keychain.delete_id_key(&name).unwrap(), "a key was deleted");
        assert_eq!(keychain.read_id_key(&name).unwrap(), None);
    }
}

/// A keychain that a script keeps in place of `security`, so its cases run
/// on any host and reach no key store.
#[cfg(unix)]
mod stand_in {
    use std::os::unix::fs::PermissionsExt;

    use crate::Keychain;

    /// The script. It takes only the command lines that weir forms, ends with
    /// 64 on any other, and keeps each item in a file of its own beside the
    /// keychain's, named by its service and its account. As `security` does,
    /// it reads one line of 4096 bytes or fewer with `-i`, gives a password
    /// with the end of a line, and ends with 44 where it holds no item.
    const SCRIPT: &str = r#"#!/bin/sh
LC_ALL=C
export LC_ALL
refuses() { echo "$1" >&2; exit 64; }
at() {
  [ -f "$3" ] || refuses "no keychain"
  item="$3.$1.$2"
}
case "$1" in
-i)
  [ "$#" = 1 ] || refuses "more than -i"
  IFS= read -r line || refuses "no whole line"
  [ "${#line}" -lt 4096 ] || refuses "a line that is cut"
  if IFS= read -r more || [ -n "$more" ]; then refuses "a second line"; fi
  eval "set -- $line"
  [ "$#" = 9 ] && [ "$1 $2 $3 $5 $7" = "add-generic-password -U -s -a -w" ] || refuses "no add"
  at "$4" "$6" "$9"
  printf '%s\n' "$8" > "$item"
  ;;
find-generic-password)
  [ "$#" = 7 ] && [ "$2 $4 $6" = "-s -a -w" ] || refuses "no find"
  at "$3" "$5" "$7"
  [ -f "$item" ] || exit 44
  cat "$item"
  ;;
delete-generic-password)
  [ "$#" = 6 ] && [ "$2 $4" = "-s -a" ] || refuses "no delete"
  at "$3" "$5" "$6"
  [ -f "$item" ] || exit 44
  rm "$item"
  ;;
*) refuses "no such command" ;;
esac
"#;

    /// Runs `case` on a keychain of its own that the script keeps.
    fn holds(case: fn(&Keychain)) {
        let scratch = tempfile::tempdir().unwrap();
        let program = scratch.path().join("security");
        std::fs::write(&program, SCRIPT).unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        let path = scratch.path().join("test.keychain-db");
        std::fs::write(&path, b"").unwrap();
        case(&Keychain::at(&path).run_by(program));
    }

    #[test]
    fn a_key_kept_and_read_back() {
        holds(super::cases::a_key_kept_and_read_back);
    }

    #[test]
    fn no_key_kept_under_a_name() {
        holds(super::cases::no_key_kept_under_a_name);
    }

    #[test]
    fn a_secret_kept_and_read_back() {
        holds(super::cases::a_secret_kept_and_read_back);
    }

    #[test]
    fn no_secret_kept_under_a_name() {
        holds(super::cases::no_secret_kept_under_a_name);
    }

    #[test]
    fn the_largest_secret() {
        holds(super::cases::the_largest_secret);
    }

    #[test]
    fn another_tool_another_name_and_another_folder() {
        holds(super::cases::another_tool_another_name_and_another_folder);
    }

    #[test]
    fn a_secret_and_a_hosts_key_in_one_folder() {
        holds(super::cases::a_secret_and_a_hosts_key_in_one_folder);
    }

    #[test]
    fn id_key_an_id_key_kept_read_back_and_deleted() {
        holds(super::cases::id_key_an_id_key_kept_read_back_and_deleted);
    }

    #[test]
    fn id_key_a_delete_of_no_key() {
        holds(super::cases::id_key_a_delete_of_no_key);
    }
}

/// The cases on a real keychain. The merge queue shuts macOS's key store to
/// every check (a-check-never-reaches-a-credential-of-its-host), so each is
/// ignored there: the task `test-keychain` runs them outside of a sandbox,
/// and each fails where `security` makes no keychain.
#[cfg(target_os = "macos")]
mod real {
    use crate::Keychain;

    /// A keychain made for a test in a scratch folder, with a random password
    /// given through `security -i`, and deleted when it drops. It never
    /// touches the login keychain.
    struct TestKeychain {
        _scratch: tempfile::TempDir,
        path: std::path::PathBuf,
    }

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
                "this test asks the real key store, so run it outside of a sandbox (test-keychain): security create-keychain ended with {status}"
            );
            assert!(path.is_file(), "no keychain at {}", path.display());
            TestKeychain {
                _scratch: scratch,
                path,
            }
        }
    }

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

    /// Runs `case` on a real keychain of its own.
    fn holds(case: fn(&Keychain)) {
        let keychain = TestKeychain::make();
        case(&Keychain::at(&keychain.path));
    }

    #[test]
    #[ignore = "asks the real key store, which refuses a sandbox"]
    fn a_key_kept_and_read_back() {
        holds(super::cases::a_key_kept_and_read_back);
    }

    #[test]
    #[ignore = "asks the real key store, which refuses a sandbox"]
    fn no_key_kept_under_a_name() {
        holds(super::cases::no_key_kept_under_a_name);
    }

    #[test]
    #[ignore = "asks the real key store, which refuses a sandbox"]
    fn a_secret_kept_and_read_back() {
        holds(super::cases::a_secret_kept_and_read_back);
    }

    #[test]
    #[ignore = "asks the real key store, which refuses a sandbox"]
    fn no_secret_kept_under_a_name() {
        holds(super::cases::no_secret_kept_under_a_name);
    }

    #[test]
    #[ignore = "asks the real key store, which refuses a sandbox"]
    fn the_largest_secret() {
        holds(super::cases::the_largest_secret);
    }

    #[test]
    #[ignore = "asks the real key store, which refuses a sandbox"]
    fn another_tool_another_name_and_another_folder() {
        holds(super::cases::another_tool_another_name_and_another_folder);
    }

    #[test]
    #[ignore = "asks the real key store, which refuses a sandbox"]
    fn a_secret_and_a_hosts_key_in_one_folder() {
        holds(super::cases::a_secret_and_a_hosts_key_in_one_folder);
    }

    #[test]
    #[ignore = "asks the real key store, which refuses a sandbox"]
    fn id_key_an_id_key_kept_read_back_and_deleted() {
        holds(super::cases::id_key_an_id_key_kept_read_back_and_deleted);
    }

    #[test]
    #[ignore = "asks the real key store, which refuses a sandbox"]
    fn id_key_a_delete_of_no_key() {
        holds(super::cases::id_key_a_delete_of_no_key);
    }
}
