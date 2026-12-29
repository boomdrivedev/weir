//! A resident keeps and reads a tool's secret in the macOS keychain through
//! its children: each run ends at its limit, its process ended and waited
//! for, and the secret goes through pipes (tool-secret).
//!
//! A script in the test's own folder runs in place of `/usr/bin/security`,
//! so the tests run on any host and reach no keychain. The secret is fixed
//! bytes that are no credential, and the script turns each letter of their
//! base64 into another, so no file holds them.

use std::fs::Permissions;
use std::future::Future;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use weir_attach::{
    keep_secret_and_read_back, KeyError, Keychain, KeychainSecrets, Runs, Secret, SecretName,
    SecretStore, StoreEnd, StoreRun,
};
use weir_resident::children::{record, Children, Halt};
use weir_resident::kit::{self, Kit, Setup};

use crate::support::{ends, pause, records};

/// A program that says it has begun and never answers, as `security` does
/// behind a locked keychain.
const HANGS: &str = ": > \"$dir/begun\"; exec sleep 600";

/// A program that keeps one item and gives it back, or ends with 44 where
/// it keeps none.
const KEEPS: &str = "case \"$1\" in\n\
     -i) sed 's/.* -w //' | tr A-Za-z N-ZA-Mn-za-m > \"$dir/item\" ;;\n\
     find-generic-password) [ -f \"$dir/item\" ] || exit 44; tr A-Za-z N-ZA-Mn-za-m < \"$dir/item\" ;;\n\
     esac";

/// The children, with `program` run in place of each run's own.
struct StandIn {
    children: Children,
    program: PathBuf,
}

impl Runs for StandIn {
    fn run<'a>(
        &'a self,
        mut run: StoreRun,
        halt: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = io::Result<StoreEnd>> + Send + 'a>> {
        assert_eq!(run.program, Path::new("/usr/bin/security"));
        run.program.clone_from(&self.program);
        self.children.run(run, halt)
    }
}

/// A tool whose secrets the script keeps through a resident's children.
struct Tool {
    folder: PathBuf,
    name: SecretName,
    secret: Secret,
    store: KeychainSecrets,
}

impl Tool {
    /// The tool in a folder of `kit`'s own, its script running `body`.
    fn new(kit: &Kit, children: &Children, body: &str) -> Tool {
        let folder = kit.state().join("tool");
        std::fs::create_dir(&folder).unwrap();
        let program = folder.join("security");
        let script = format!("#!/bin/sh\ndir=\"$(dirname \"$0\")\"\n{body}\n");
        std::fs::write(&program, script).unwrap();
        std::fs::set_permissions(&program, Permissions::from_mode(0o755)).unwrap();
        let children = children.clone();
        let store = Keychain::default_keychain().secrets(Arc::new(StandIn { children, program }));
        Tool {
            name: SecretName::of(&folder, "example", "sign-in").unwrap(),
            secret: Secret::new(b"no credential: a test's fixed bytes".to_vec()).unwrap(),
            folder,
            store,
        }
    }

    /// Waits until the script says it has begun.
    async fn begun(&self) {
        while !self.folder.join("begun").exists() {
            pause().await;
        }
    }
}

/// The pid of the one child that `children` hold, a run of `what`.
fn running(children: &Children, what: &str) -> u32 {
    let held = records(children.folder());
    let [file] = &held[..] else {
        panic!("the children hold {held:?}");
    };
    assert_eq!(record::read(file).unwrap().what, what);
    file.file_name().unwrap().to_str().unwrap().parse().unwrap()
}

#[test]
fn a_secret_kept_and_read_back_through_a_residents_children() {
    kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        let tool = Tool::new(&kit, &children, KEEPS);
        let halt = Halt::default();
        let none = tool.store.read_secret(&tool.name, &halt).await.unwrap();
        assert!(none.is_none(), "a secret was kept before the keep");
        keep_secret_and_read_back(&tool.name, &tool.secret, &tool.store, &halt)
            .await
            .unwrap();
        assert!(records(children.folder()).is_empty());
    });
}

#[test]
fn a_secrets_read_that_is_never_answered() {
    kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        let tool = Tool::new(&kit, &children, HANGS);
        let (store, name) = (tool.store.clone(), tool.name.clone());
        let reading = tokio::spawn(async move { store.read_secret(&name, &Halt::default()).await });
        tool.begun().await;
        let run = "security find-generic-password";
        let leader = running(&children, run);
        tokio::time::advance(Duration::from_secs(10)).await;
        assert_eq!(
            reading.await.unwrap().unwrap_err(),
            KeyError::SecretNotRead {
                run: run.into(),
                limit: Duration::from_secs(10),
            }
        );
        assert!(records(children.folder()).is_empty());
        ends(leader).await;
    });
}

#[test]
fn a_secrets_keep_that_is_never_answered() {
    kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        let tool = Tool::new(&kit, &children, HANGS);
        let (store, name, secret) = (tool.store.clone(), tool.name.clone(), tool.secret.clone());
        let keeping = tokio::spawn(async move {
            keep_secret_and_read_back(&name, &secret, &store, &Halt::default()).await
        });
        tool.begun().await;
        let run = "security add-generic-password";
        let leader = running(&children, run);
        tokio::time::advance(Duration::from_secs(10)).await;
        assert_eq!(
            keeping.await.unwrap().unwrap_err(),
            KeyError::SecretMaybeKept {
                run: run.into(),
                limit: Duration::from_secs(10),
            }
        );
        assert!(records(children.folder()).is_empty());
        ends(leader).await;
    });
}
