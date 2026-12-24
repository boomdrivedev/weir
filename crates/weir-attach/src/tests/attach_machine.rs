//! The one flow that attaches a machine, by a code: the check of the
//! machine, the choice and the keep of the key, the attach, and the write of
//! the account's `host.toml`
//! (a-machine-attaches-once-through-weir-attach-for-every-tool,
//! an-enrollment-checks-the-host-before-it-sends-the-token,
//! flume-host-attach-makes-a-new-key-only-on-the-persons-ask,
//! flume-host-attach-writes-only-host-toml).

use std::future::Future;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::time::Duration;

use serde_json::{json, Value};
use weir_bounded::Halt;
use weir_drive_id::check_join;

use super::attach_code::{holds_no_part, of_another_form};
use super::calls::LIMIT;
use super::drives::{account_text, drive, written};
use super::id_key::random_id_key;
use super::key::MemoryStore;
use super::sign_in_calls::{attach_code, refusal};
use super::statement::example;
use super::worker::{Answer, Worker};
use super::MemoryIdKeys;
use crate::attach_machine::{attach_machine_within, Bounds};
use crate::policy::Policy;
use crate::{
    make_drive, read_attachment, AttachRefused, Attached, CannotJoin, HostFolder, HostKey,
    KeyError, KeyName, KeyStore, Login, Machine, Step, Unfinished, ATTACH_LINE,
};

/// A machine in a scratch folder of its own, with its stores in memory.
pub(crate) struct Scene {
    scratch: tempfile::TempDir,
    pub(crate) folder: HostFolder,
    pub(crate) keys: MemoryStore,
    pub(crate) id_keys: MemoryIdKeys,
    pub(crate) halt: Halt,
    pub(crate) bounds: Bounds,
}

impl Scene {
    /// A machine that is not attached, whose folder is not there.
    pub(crate) fn new() -> Scene {
        let scratch = tempfile::tempdir().unwrap();
        let folder = HostFolder::at(&scratch.path().join("weir")).unwrap();
        Scene {
            scratch,
            folder,
            keys: MemoryStore::default(),
            id_keys: MemoryIdKeys::default(),
            halt: Halt::default(),
            bounds: Bounds {
                limit: LIMIT,
                policy: Policy::fixed(2, Duration::from_millis(10)),
                interval: Some(Duration::from_millis(60)),
                sign_in_for: Duration::from_secs(20),
            },
        }
    }

    /// The path of the file of `account`.
    pub(crate) fn file(&self, account: &str) -> PathBuf {
        self.folder.account(account).unwrap()
    }

    /// The bytes of the file of `account`, or none where it is not there.
    pub(crate) fn bytes(&self, account: &str) -> Option<Vec<u8>> {
        std::fs::read(self.file(account)).ok()
    }

    /// The key kept for the file of `account`.
    pub(crate) async fn key(&self, account: &str) -> Option<HostKey> {
        let name = KeyName::of(&self.file(account)).unwrap();
        self.keys.read(&name, &Halt::default()).await.unwrap()
    }

    /// Runs the flow with the stores `keys` and the scene's own, `tell`
    /// given each step.
    pub(crate) async fn run(
        &self,
        keys: &dyn KeyStore,
        login: Login<'_>,
        tell: impl FnMut(Step) + Send,
    ) -> Result<Attached, AttachRefused> {
        let labels = example();
        let machine = Machine {
            labels: &labels,
            folder: &self.folder,
            name: "studio",
            keys,
            id_keys: &self.id_keys,
            halt: &self.halt,
        };
        sent(attach_machine_within(&machine, &login, tell, &self.bounds)).await
    }

    /// Attaches the machine at `worker` with `code`, and gives each step.
    async fn attach(
        &self,
        worker: &Worker,
        code: &str,
        new_key: bool,
    ) -> (Result<Attached, AttachRefused>, Vec<Step>) {
        let mut steps = Vec::new();
        let login = Login {
            address: &worker.origin,
            code: Some(code),
            new_key,
        };
        let attached = self.run(&self.keys, login, |step| steps.push(step)).await;
        (attached, steps)
    }

    /// Attaches the machine to `account` at a Worker of its own, and gives
    /// its host's id.
    async fn attached_to(&self, account: &str) -> String {
        let worker = Worker::start(vec![taken(account)]);
        let (attached, _) = self.attach(&worker, &attach_code(account), false).await;
        attached.unwrap().attachment.host_id
    }
}

/// `future`, which a caller may spawn: the flow's future is `Send`.
fn sent<F: Future + Send>(future: F) -> F {
    future
}

/// The Worker's answer that takes an attach to `account`, naming the host
/// of the key sent and one drive.
pub(crate) fn taken(account: &str) -> Answer {
    taken_with(
        account,
        json!([{"id": "d-1", "name": "atlas", "stores": ["notes"]}]),
    )
}

/// As [`taken`], with `drives`.
fn taken_with(account: &str, drives: Value) -> Answer {
    Answer::Attached(json!({"account": account, "drives": drives}))
}

/// The host whose key an attach sent, from the request's body.
fn host_sent(worker: &Worker, request: usize) -> String {
    super::worker::host_of(&worker.requests()[request].json())
}

/// A store of host keys that runs `on_keep` after each keep, and gives no
/// key back once it kept one where `forgets` says so.
struct Faulty<'a> {
    inner: &'a MemoryStore,
    on_keep: Box<dyn Fn() + Send + Sync>,
    forgets: bool,
}

impl KeyStore for Faulty<'_> {
    fn keep(&self, name: &KeyName, key: &HostKey) -> Result<(), KeyError> {
        (self.on_keep)();
        if self.forgets {
            return Ok(());
        }
        self.inner.keep(name, key)
    }

    fn read<'a>(
        &'a self,
        name: &'a KeyName,
        halt: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = Result<Option<HostKey>, KeyError>> + Send + 'a>> {
        self.inner.read(name, halt)
    }
}

#[tokio::test]
async fn a_machine_attached_by_a_code() {
    let scene = Scene::new();
    let worker = Worker::start(vec![taken("acct-1")]);
    let (attached, steps) = scene.attach(&worker, &attach_code("acct-1"), false).await;
    let attached = attached.unwrap();
    assert_eq!(steps, []);
    let requests = worker.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].path, "/host/v7/attach");
    assert_eq!(requests[0].json()["machine"], "studio");
    assert_eq!(attached.file, scene.file("acct-1"));
    let read = read_attachment(&attached.file).unwrap().unwrap();
    assert_eq!(read, attached.attachment);
    assert_eq!(read.host_id, scene.key("acct-1").await.unwrap().id());
    assert_eq!(read.account_id, "acct-1");
    assert_eq!(read.cloud_origin.as_str(), worker.origin);
    assert_eq!(read.drives.len(), 1);
    assert_eq!(read.drives[0].id, "d-1");
    assert_eq!(read.drives[0].stores, ["notes"]);
}

#[tokio::test]
async fn codes_of_another_form() {
    let scene = Scene::new();
    let worker = Worker::start(Vec::new());
    for (what, code) in of_another_form() {
        let refused = scene.attach(&worker, &code, false).await.0.unwrap_err();
        assert!(
            matches!(refused, AttachRefused::Code),
            "{what}: {refused:?}"
        );
        holds_no_part(&format!("{refused} {refused:?}"), &code);
    }
    assert_eq!(worker.connections(), 0);
}

/// Attaches the scene's machine at `worker` with the code `code`, or by a
/// sign-in, which must be refused with no request sent.
async fn refused_unsent(scene: &Scene, code: Option<&str>) -> AttachRefused {
    let worker = Worker::start(Vec::new());
    let login = Login {
        address: &worker.origin,
        code,
        new_key: false,
    };
    let refused = scene.run(&scene.keys, login, |_| {}).await.unwrap_err();
    assert_eq!(worker.connections(), 0, "a request reached the Worker");
    refused
}

#[tokio::test]
async fn a_host_toml_that_does_not_read() {
    let scene = Scene::new();
    let path = written(
        scene.folder.path(),
        "accounts/acct-2/host.toml",
        "format = \"weir-attachment/2\"\n",
    );
    let refused = refused_unsent(&scene, None).await;
    let words = refused.to_string();
    assert!(words.contains(&path.display().to_string()), "{words}");
}

#[tokio::test]
async fn a_file_that_a_person_wrote() {
    let scene = Scene::new();
    let text = account_text("acct-1", "drives = []\n");
    let path = written(scene.folder.path(), "accounts/acct-1/host.toml", &text);
    let refused = refused_unsent(&scene, Some(&attach_code("acct-1"))).await;
    let words = refused.to_string();
    assert!(words.contains(&path.display().to_string()), "{words}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
}

#[tokio::test]
async fn a_store_that_gives_another_key_back() {
    let mut scene = Scene::new();
    scene.id_keys = MemoryIdKeys::giving_back(random_id_key());
    let code = attach_code("acct-1");
    for code in [Some(code.as_str()), None] {
        let refused = refused_unsent(&scene, code).await;
        assert!(
            refused.to_string().contains("credential store"),
            "{refused}"
        );
        assert_eq!(scene.id_keys.count(), 0);
    }
}

#[tokio::test]
async fn the_key_of_the_check() {
    let scene = Scene::new();
    let worker = Worker::start(vec![taken("acct-1"), refusal("lapsed", "It lapsed.")]);
    let code = attach_code("acct-1");
    scene.attach(&worker, &code, false).await.0.unwrap();
    assert!(
        !scene.id_keys.asks().is_empty(),
        "the store was not checked"
    );
    assert_eq!(scene.id_keys.count(), 0);
    scene.attach(&worker, &code, false).await.0.unwrap_err();
    assert_eq!(scene.id_keys.count(), 0);
}

/// The faults of the machine that the scenarios leave out: an address that
/// is no origin, a machine's name of another length, and a folder that
/// cannot be written.
#[tokio::test]
async fn the_other_checks_of_the_machine() {
    let scene = Scene::new();
    let worker = Worker::start(Vec::new());
    let login = |address| Login {
        address,
        code: None,
        new_key: false,
    };
    let refused = scene.run(&scene.keys, login("cloud"), |_| {}).await;
    assert!(matches!(refused, Err(AttachRefused::Address(_))));
    let labels = example();
    for (name, characters) in [(String::new(), 0), ("é".repeat(256), 256)] {
        let machine = Machine {
            labels: &labels,
            folder: &scene.folder,
            name: &name,
            keys: &scene.keys,
            id_keys: &scene.id_keys,
            halt: &scene.halt,
        };
        let refused =
            attach_machine_within(&machine, &login(&worker.origin), |_| {}, &scene.bounds).await;
        assert!(
            matches!(refused, Err(AttachRefused::MachineName(n)) if n == characters),
            "{refused:?}"
        );
    }
    let mode = |mode| {
        let mode = std::fs::Permissions::from_mode(mode);
        std::fs::set_permissions(scene.scratch.path(), mode).unwrap();
    };
    mode(0o500);
    let refused = scene.run(&scene.keys, login(&worker.origin), |_| {}).await;
    mode(0o700);
    assert!(
        matches!(refused, Err(AttachRefused::Files(_))),
        "{refused:?}"
    );
    assert!(!scene.folder.path().exists());
    assert_eq!(worker.connections(), 0);
}

#[tokio::test]
async fn a_machine_attached_again() {
    let scene = Scene::new();
    let host = scene.attached_to("acct-1").await;
    let worker = Worker::start(vec![taken("acct-1")]);
    let (attached, _) = scene.attach(&worker, &attach_code("acct-1"), false).await;
    assert_eq!(host_sent(&worker, 0), host);
    assert_eq!(attached.unwrap().attachment.host_id, host);
    assert_eq!(scene.key("acct-1").await.unwrap().id(), host);
}

#[tokio::test]
async fn a_cloud_that_moved() {
    let scene = Scene::new();
    let host = scene.attached_to("acct-1").await;
    let path = scene.file("acct-1");
    let mut standing = read_attachment(&path).unwrap().unwrap();
    standing.cloud_origin = crate::Origin::read("https://old.example").unwrap();
    crate::write_attachment(&path, &standing).unwrap();
    let worker = Worker::start(vec![taken("acct-1")]);
    let (attached, _) = scene.attach(&worker, &attach_code("acct-1"), false).await;
    attached.unwrap();
    assert_eq!(host_sent(&worker, 0), host);
    let read = read_attachment(&path).unwrap().unwrap();
    assert_eq!(read.host_id, host);
    assert_eq!(read.cloud_origin.as_str(), worker.origin);
}

#[tokio::test]
async fn a_second_account() {
    let scene = Scene::new();
    let host = scene.attached_to("acct-1").await;
    let before = scene.bytes("acct-1");
    let second = scene.attached_to("acct-2").await;
    assert_ne!(second, host);
    assert_eq!(scene.key("acct-2").await.unwrap().id(), second);
    assert_eq!(scene.bytes("acct-1"), before);
    assert_eq!(scene.key("acct-1").await.unwrap().id(), host);
}

#[tokio::test]
async fn a_new_key_asked_for() {
    let scene = Scene::new();
    let host = scene.attached_to("acct-1").await;
    let worker = Worker::start(vec![taken("acct-1")]);
    let (attached, steps) = scene.attach(&worker, &attach_code("acct-1"), true).await;
    let new = attached.unwrap().attachment.host_id;
    assert_ne!(new, host);
    assert_eq!(host_sent(&worker, 0), new);
    assert_eq!(scene.key("acct-1").await.unwrap().id(), new);
    let read = read_attachment(&scene.file("acct-1")).unwrap().unwrap();
    assert_eq!(read.host_id, new);
    assert_eq!(steps, []);
}

#[tokio::test]
async fn a_refused_attach() {
    let scene = Scene::new();
    let host = scene.attached_to("acct-1").await;
    let before = scene.bytes("acct-1");
    let words = "The key is another account's.";
    let worker = Worker::start(vec![refusal("another-account", words)]);
    let (refused, _) = scene.attach(&worker, &attach_code("acct-1"), true).await;
    let refused = refused.unwrap_err().to_string();
    assert!(refused.contains(words), "{refused}");
    assert_eq!(worker.requests().len(), 1);
    assert_eq!(scene.bytes("acct-1"), before);
    assert_eq!(scene.key("acct-1").await.unwrap().id(), host);
}

/// Attaches the scene's machine again to `acct-1` with a new key asked for
/// and the store `keys`, at a Worker that takes it. The flow must be
/// refused, naming the host taken, the account and the file, and leave the
/// file as it was and the key `host` kept.
async fn unfinished(scene: &Scene, keys: &dyn KeyStore, host: &str) -> Unfinished {
    let before = scene.bytes("acct-1");
    let worker = Worker::start(vec![taken("acct-1")]);
    let code = attach_code("acct-1");
    let login = Login {
        address: &worker.origin,
        code: Some(&code),
        new_key: true,
    };
    let refused = scene.run(keys, login, |_| {}).await.unwrap_err();
    let words = refused.to_string();
    let file = scene.file("acct-1");
    for part in [
        host_sent(&worker, 0),
        "acct-1".into(),
        file.display().to_string(),
    ] {
        assert!(words.contains(&part), "{words} names no {part}");
    }
    assert_eq!(scene.bytes("acct-1"), before);
    assert_eq!(scene.key("acct-1").await.unwrap().id(), host);
    let AttachRefused::NotFinished {
        why, not_put_back, ..
    } = refused
    else {
        panic!("{refused:?}");
    };
    assert_eq!(not_put_back, None);
    why
}

#[tokio::test]
async fn a_file_that_cannot_be_written_after_the_attach() {
    let scene = Scene::new();
    let host = scene.attached_to("acct-1").await;
    let folder = scene.file("acct-1").parent().unwrap().to_path_buf();
    let mode = |folder: &Path, mode| {
        std::fs::set_permissions(folder, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    let shut = folder.clone();
    let keys = Faulty {
        inner: &scene.keys,
        on_keep: Box::new(move || mode(&shut, 0o500)),
        forgets: false,
    };
    let why = unfinished(&scene, &keys, &host).await;
    mode(&folder, 0o700);
    assert!(matches!(why, Unfinished::File(_)), "{why:?}");
}

#[tokio::test]
async fn a_key_that_does_not_read_back() {
    let scene = Scene::new();
    let host = scene.attached_to("acct-1").await;
    let keys = Faulty {
        inner: &scene.keys,
        on_keep: Box::new(|| {}),
        forgets: true,
    };
    let why = unfinished(&scene, &keys, &host).await;
    assert!(
        matches!(&why, Unfinished::Key(KeyError::NotGivenBack(path)) if *path == scene.file("acct-1")),
        "{why:?}"
    );
}

#[tokio::test]
async fn another_account_named() {
    let scene = Scene::new();
    let worker = Worker::start(vec![taken("acct-2")]);
    let (refused, _) = scene.attach(&worker, &attach_code("acct-1"), false).await;
    let words = refused.unwrap_err().to_string();
    assert!(
        words.contains("acct-1") && words.contains("acct-2"),
        "{words}"
    );
    for account in ["acct-1", "acct-2"] {
        assert_eq!(scene.key(account).await, None);
        assert_eq!(scene.bytes(account), None);
    }
}

#[tokio::test]
async fn a_removed_machine_attached_again() {
    let scene = Scene::new();
    let host = scene.attached_to("acct-1").await;
    let worker = Worker::start(vec![refusal("removed", "It was removed."), taken("acct-1")]);
    let (attached, steps) = scene.attach(&worker, &attach_code("acct-1"), false).await;
    let new = attached.unwrap().attachment.host_id;
    let requests = worker.requests();
    assert_eq!(requests.len(), 2);
    assert_eq!(
        requests[0].header("authorization"),
        requests[1].header("authorization")
    );
    assert_eq!(host_sent(&worker, 0), host);
    assert_eq!(host_sent(&worker, 1), new);
    assert_ne!(new, host);
    assert_eq!(scene.key("acct-1").await.unwrap().id(), new);
    let read = read_attachment(&scene.file("acct-1")).unwrap().unwrap();
    assert_eq!(read.host_id, new);
    assert_eq!(steps, [Step::JoinsAgain]);
}

#[tokio::test]
async fn a_machine_refused_twice() {
    let scene = Scene::new();
    let host = scene.attached_to("acct-1").await;
    let before = scene.bytes("acct-1");
    let removed = || refusal("removed", "It was removed.");
    let worker = Worker::start(vec![removed(), removed(), taken("acct-1")]);
    let (refused, steps) = scene.attach(&worker, &attach_code("acct-1"), false).await;
    let words = refused.unwrap_err().to_string();
    assert!(words.contains("It was removed."), "{words}");
    assert_eq!(worker.requests().len(), 2);
    assert_eq!(scene.bytes("acct-1"), before);
    assert_eq!(scene.key("acct-1").await.unwrap().id(), host);
    assert_eq!(steps, []);
}

#[tokio::test]
async fn a_machine_with_two_drives_of_its_own() {
    let scene = Scene::new();
    let folder = scene.folder.path();
    let made = make_drive(folder, "work", &[], &scene.id_keys).unwrap();
    let text = std::fs::read_to_string(scene.folder.own()).unwrap();
    written(
        folder,
        "host.toml",
        &format!("{text}{}", drive("0193-c2", "")),
    );
    // The account lists the made drive after the attach, so its id key has
    // done its work.
    let drives = json!([{"id": made.id, "name": "work", "stores": []}]);
    let worker = Worker::start(vec![taken_with("acct-1", drives)]);
    let (attached, _) = scene.attach(&worker, &attach_code("acct-1"), false).await;
    let joins = attached.unwrap().joins;
    assert_eq!(joins.len(), 2);
    assert_eq!(joins[0].drive, made.id);
    assert_eq!(joins[0].name.as_deref(), Some("work"));
    let proof = joins[0].join.as_ref().unwrap();
    assert_eq!(
        check_join(&made.id, "acct-1", &proof.key, &proof.proof),
        Ok(())
    );
    assert_eq!(joins[1].drive, "0193-c2");
    assert_eq!(joins[1].join, Err(CannotJoin::NoHostDrive));
    assert_eq!(scene.id_keys.count(), 0);
}

#[tokio::test]
async fn a_tools_keys_kept_through_an_attach() {
    let scene = Scene::new();
    scene.attached_to("acct-1").await;
    let path = scene.file("acct-1");
    let table = "[registered_repositories]\nd-1 = [\"example/notes\"]\n";
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, format!("{text}\n{table}")).unwrap();
    scene.attached_to("acct-1").await;
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.ends_with(table), "{text}");
    let tools = read_attachment(&path).unwrap().unwrap().tools;
    assert_eq!(tools, toml::from_str::<toml::Table>(table).unwrap());
}

#[tokio::test]
async fn the_files_of_a_folder_after_an_attach() {
    let scene = Scene::new();
    let folder = scene.folder.path();
    let own = "format = \"weir-host-drives/1\"\n# By hand.\n";
    let second = format!("{ATTACH_LINE}\n{}", account_text("acct-2", "drives = []\n"));
    written(folder, "host.toml", own);
    written(folder, "accounts/acct-2/host.toml", &second);
    scene.attached_to("acct-1").await;
    assert_eq!(files(folder).len(), 3, "{:?}", files(folder));
    assert!(scene.bytes("acct-1").is_some());
    assert_eq!(std::fs::read(scene.folder.own()).unwrap(), own.as_bytes());
    assert_eq!(scene.bytes("acct-2").unwrap(), second.as_bytes());
}

/// Every file under `folder`.
fn files(folder: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(files(&path));
        } else {
            found.push(path);
        }
    }
    found
}

#[tokio::test]
async fn two_attaches_at_once() {
    let scene = Scene::new();
    let worker = Worker::start(vec![taken("acct-1"), taken("acct-1")]);
    let (one, two) = (
        attach_code("acct-1"),
        attach_code("acct-1").replace("code-1", "code-2"),
    );
    let ((one, _), (two, _)) = tokio::join!(
        scene.attach(&worker, &one, true),
        scene.attach(&worker, &two, true)
    );
    let hosts = [one, two].map(|attached| attached.unwrap().attachment.host_id);
    assert_ne!(hosts[0], hosts[1]);
    let read = read_attachment(&scene.file("acct-1")).unwrap().unwrap();
    assert_eq!(scene.key("acct-1").await.unwrap().id(), read.host_id);
}

#[tokio::test]
async fn a_halt_while_another_writer_holds_the_folder() {
    let scene = Scene::new();
    let _held = crate::lock::lock(scene.folder.path()).unwrap();
    let worker = Worker::start(Vec::new());
    let halt = scene.halt.clone();
    let code = attach_code("acct-1");
    let (attached, ()) = tokio::join!(scene.attach(&worker, &code, false), async {
        tokio::time::sleep(Duration::from_millis(20)).await;
        halt.halt();
    });
    assert!(matches!(attached.0, Err(AttachRefused::Halted)));
    assert_eq!(worker.connections(), 0);
}
