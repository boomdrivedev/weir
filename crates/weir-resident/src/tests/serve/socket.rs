//! A resident takes its socket only where none answers on it, and its owner
//! alone reads and writes it (store-serving, "A resident takes its socket
//! only where none answers on it", "The socket's mode").

use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixListener;

use super::super::runtime;
use super::{about, Resident, Talk};
use crate::serve::{Serving, SocketError};
use crate::tasks::Tasks;

#[test]
fn the_sockets_mode() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let mode = std::fs::metadata(resident.path())
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
        resident.end().await;
    });
}

#[test]
fn a_socket_that_an_ended_resident_left() {
    runtime().block_on(async {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("r.sock");
        drop(UnixListener::bind(&path).unwrap());
        assert!(path.exists(), "the ended resident's socket stays");
        // Twice, so that weir's own socket is left once too.
        for _ in 0..2 {
            let tasks = Tasks::new();
            let serving = Serving::new(about(), &tasks);
            serving.listen(&path).await.unwrap();
            let stream = tokio::net::UnixStream::connect(&path).await.unwrap();
            assert_eq!(
                Talk::over(stream).greet().await["hello"]["version"],
                "1.3.0"
            );
            tasks.stop(super::STEP).await.unwrap();
        }
    });
}

#[test]
fn a_resident_that_still_answers() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let tasks = Tasks::new();
        let mut second = about();
        second.version = "2.0.0".to_string();
        let refusal = Serving::new(second, &tasks)
            .listen(&resident.path())
            .await
            .expect_err("the first answers");
        assert!(
            matches!(&refusal, SocketError::Answered { path } if *path == resident.path()),
            "{refusal:?}"
        );
        assert!(
            refusal
                .to_string()
                .contains(&resident.path().display().to_string()),
            "{refusal}"
        );
        let hello = resident.stranger().await.greet().await;
        assert_eq!(hello["hello"]["version"], "1.3.0");
        resident.end().await;
    });
}

#[test]
fn a_file_in_the_sockets_place() {
    runtime().block_on(async {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("r.sock");
        std::fs::write(&path, "kept").unwrap();
        // A link is no socket either, whatever it leads to.
        let link = root.path().join("l.sock");
        std::os::unix::fs::symlink(&path, &link).unwrap();
        let serving = Serving::new(about(), &Tasks::new());
        for path in [&path, &link] {
            let refusal = serving.listen(path).await.expect_err("no socket");
            assert!(
                matches!(&refusal, SocketError::NotASocket { path: named } if named == path),
                "{refusal:?}"
            );
            assert!(
                refusal.to_string().contains(&path.display().to_string()),
                "{refusal}"
            );
            assert_eq!(std::fs::read_to_string(path).unwrap(), "kept");
        }
    });
}

#[test]
fn two_residents_that_start_at_once() {
    runtime().block_on(async {
        for _ in 0..20 {
            let root = tempfile::tempdir().unwrap();
            let path = root.path().join("r.sock");
            drop(UnixListener::bind(&path).unwrap());
            let tasks = Tasks::new();
            let starts = ["1.0.0", "2.0.0"].map(|version| {
                let mut about = about();
                about.version = version.to_string();
                let (serving, path) = (Serving::new(about, &tasks), path.clone());
                tokio::spawn(async move { (version, serving.listen(&path).await) })
            });
            let mut taken = Vec::new();
            for start in starts {
                match start.await.unwrap() {
                    (version, Ok(())) => taken.push(version),
                    (_, Err(SocketError::Answered { .. })) => {}
                    (version, Err(error)) => panic!("{version}: {error}"),
                }
            }
            assert_eq!(taken.len(), 1, "{taken:?}");
            let stream = tokio::net::UnixStream::connect(&path).await.unwrap();
            assert_eq!(
                Talk::over(stream).greet().await["hello"]["version"],
                taken[0]
            );
            tasks.stop(super::STEP).await.unwrap();
        }
    });
}
