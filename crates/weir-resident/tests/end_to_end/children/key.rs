//! A resident reads the host's key through its children: each run is a child
//! of the resident, beside the tool's limit, which blocks no thread of the
//! runtime, ends at its limit or its caller's halt, and gives the key
//! through a pipe (host-key, resident-children).
//!
//! A script in the test's own folder stands in for `systemd-creds`, so the
//! tests run on any host and reach no credential store. It seals the key's
//! hex digits by turning each into another letter, so no file holds them.

use std::fs::Permissions;
use std::io::ErrorKind;
use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use time::OffsetDateTime;
use weir_attach::{
    sync_token, write_attachment, Attachment, CallError, CallLabels, Failure, HostKey, KeyError,
    KeyName, KeyStore, Origin, SystemdCreds, SystemdKeys,
};
use weir_resident::children::{record, Children, Halt};
use weir_resident::kit::{self, Kit, Setup};

use crate::support::{ends, holder, one_child, pause, records, runs};

/// A `decrypt` that gives the key.
const GIVES: &str = "tr g-v 0-9a-f < \"$4\"";

/// A `decrypt` that says it has begun and never ends.
const HANGS: &str = ": > \"$dir/begun\"; exec sleep 600";

/// A `decrypt` that says in the file `output` what its standard output is,
/// and gives the key.
const LOOKS: &str = "if [ -p /dev/fd/1 ]; then is=pipe; elif [ -f /dev/fd/1 ]; then is=file; \
     else is=other; fi; echo \"$is\" > \"$dir/output\"; tr g-v 0-9a-f < \"$4\"";

/// A host whose key a script keeps, and the store that reads it through a
/// resident's children.
struct Host {
    folder: PathBuf,
    name: KeyName,
    key: HostKey,
    keys: SystemdKeys,
}

impl Host {
    /// The host in a folder of `kit`'s own, its script's `decrypt` running
    /// `decrypt`, its key kept, and its store opened through `children`.
    async fn new(kit: &Kit, children: &Children, decrypt: &str) -> Host {
        let folder = kit.state().join("host");
        std::fs::create_dir(&folder).unwrap();
        let program = folder.join("systemd-creds");
        let script = format!(
            "#!/bin/sh\n\
             dir=\"$(dirname \"$0\")\"\n\
             case \"$1\" in\n\
             --version) echo 'systemd 256 (256.8)' ;;\n\
             encrypt) tr 0-9a-f g-v > \"$5\" ;;\n\
             decrypt) {decrypt} ;;\n\
             esac\n"
        );
        std::fs::write(&program, script).unwrap();
        std::fs::set_permissions(&program, Permissions::from_mode(0o755)).unwrap();
        let creds = SystemdCreds::open_through(program, children, &Halt::default())
            .await
            .unwrap();
        let keys = creds.keys(Arc::new(children.clone()));
        let name = KeyName::of(&folder.join("host.toml")).unwrap();
        let key = HostKey::make().unwrap();
        keys.keep(&name, &key).unwrap();
        Host {
            folder,
            name,
            key,
            keys,
        }
    }

    /// Reads the key in a task of its own, to `halt`.
    fn reading(&self, halt: &Halt) -> tokio::task::JoinHandle<Result<Option<HostKey>, KeyError>> {
        let (keys, name, halt) = (self.keys.clone(), self.name.clone(), halt.clone());
        tokio::spawn(async move { keys.read(&name, &halt).await })
    }

    /// Waits until the script's `decrypt` says it has begun.
    async fn begun(&self) {
        while !self.folder.join("begun").exists() {
            pause().await;
        }
    }
}

/// The pid of the one child that `children` hold, which their one record
/// names, a run of `decrypt`.
fn decrypts(children: &Children) -> u32 {
    let held = records(children.folder());
    let [file] = &held[..] else {
        panic!("the children hold {held:?}");
    };
    assert_eq!(record::read(file).unwrap().what, "systemd-creds decrypt");
    file.file_name().unwrap().to_str().unwrap().parse().unwrap()
}

#[test]
fn a_key_read_through_a_residents_children() {
    kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        let host = Host::new(&kit, &children, GIVES).await;
        let read = host.keys.read(&host.name, &Halt::default()).await.unwrap();
        assert_eq!(read, Some(host.key));
        assert!(records(children.folder()).is_empty());
    });
}

#[test]
fn a_client_answered_while_the_keys_read_hangs() {
    kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        let host = Host::new(&kit, &children, HANGS).await;
        let (ask, mut asked) = tokio::sync::mpsc::channel::<tokio::sync::oneshot::Sender<u32>>(1);
        tokio::spawn(async move {
            while let Some(answer) = asked.recv().await {
                let _ = answer.send(7);
            }
        });
        let halt = Halt::default();
        let reading = host.reading(&halt);
        host.begun().await;
        let (answer, answered) = tokio::sync::oneshot::channel();
        ask.send(answer).await.unwrap();
        assert_eq!(answered.await.unwrap(), 7);
        assert!(!reading.is_finished(), "the read ended");
        decrypts(&children);
        halt.halt();
        assert!(reading.await.unwrap().is_err());
    });
}

#[test]
fn a_read_that_never_ends() {
    kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        let host = Host::new(&kit, &children, HANGS).await;
        let reading = host.reading(&Halt::default());
        host.begun().await;
        let leader = decrypts(&children);
        tokio::time::advance(Duration::from_secs(10)).await;
        let error = reading.await.unwrap().unwrap_err();
        assert_eq!(
            error,
            KeyError::Stopped {
                run: "systemd-creds decrypt".into(),
                limit: Duration::from_secs(10),
            }
        );
        let words = error.to_string();
        for part in ["systemd-creds decrypt", "10s"] {
            assert!(words.contains(part), "{words} names no {part}");
        }
        assert!(CallError::from(error).is_tried_again());
        assert!(records(children.folder()).is_empty());
        ends(leader).await;
    });
}

#[test]
fn a_halt_during_a_read() {
    kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        let host = Host::new(&kit, &children, HANGS).await;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let attachment = Attachment {
            host_id: host.key.id(),
            account_id: "acct-1".to_string(),
            cloud_origin: Origin::of_address(&origin).unwrap(),
            drives: Vec::new(),
            tools: Default::default(),
        };
        write_attachment(host.name.path(), &attachment).unwrap();
        let halt = Halt::default();
        let labels = CallLabels::new("example", "ExampleHost").unwrap();
        let asks = sync_token(
            &labels,
            host.name.path(),
            &host.keys,
            "test_atlas",
            None,
            OffsetDateTime::now_utc(),
            &halt,
        );
        let halts = async {
            host.begun().await;
            let leader = decrypts(&children);
            halt.halt();
            leader
        };
        let (asked, leader) = tokio::join!(asks, halts);
        let error = asked.unwrap_err();
        assert_eq!(error.failure(), Some(&Failure::Halted), "{error:?}");
        assert_eq!(
            error.to_string(),
            weir_bounded::halted("the sync token call", &origin)
        );
        assert!(records(children.folder()).is_empty());
        ends(leader).await;
        // A connection made to the listener waits there to be accepted, so
        // one look counts each that the ask made.
        let connected = listener.accept().map(|(_, from)| from);
        assert_eq!(
            connected.unwrap_err().kind(),
            ErrorKind::WouldBlock,
            "a connection reached the server"
        );
    });
}

#[test]
fn a_read_begun_with_its_halt_set() {
    kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        let host = Host::new(&kit, &children, HANGS).await;
        let mut count = children.count();
        count.mark_unchanged();
        let halt = Halt::default();
        halt.halt();
        let error = host.keys.read(&host.name, &halt).await.unwrap_err();
        assert_eq!(
            error,
            KeyError::Halted {
                run: "systemd-creds decrypt".into(),
            }
        );
        assert!(!count.has_changed().unwrap(), "a child started");
        assert!(!host.folder.join("begun").exists(), "the program ran");
    });
}

#[test]
fn a_key_read_while_every_place_is_taken() {
    kit::run(one_child(), |kit| async move {
        let children = kit.children().await;
        let mut first = holder(&children).await;
        let host = Host::new(&kit, &children, GIVES).await;
        let read = host.keys.read(&host.name, &Halt::default()).await.unwrap();
        assert_eq!(read, Some(host.key));
        assert!(runs(first.pid()), "the first child was ended");
        assert_eq!(*children.count().borrow(), 1);
        first.end().await.unwrap();
    });
}

#[test]
fn a_keys_output_is_a_pipe() {
    kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        let host = Host::new(&kit, &children, LOOKS).await;
        let read = host.keys.read(&host.name, &Halt::default()).await.unwrap();
        assert_eq!(read, Some(host.key));
        let output = std::fs::read_to_string(host.folder.join("output")).unwrap();
        assert_eq!(output, "pipe\n");
    });
}
