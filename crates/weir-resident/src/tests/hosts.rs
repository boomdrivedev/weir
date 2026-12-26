//! What a host says of itself goes with each connect of a store's sync and
//! by a call at each change, one at a time and always the newest; a refusal
//! is shown and waits longer each time; a store without facts says nothing;
//! and a tool that asks who is connected gets the cloud's list, or words
//! within its bound (store-sync, store-sync-health).
//!
//! Each store syncs with the kit's fake cloud on 127.0.0.1, on the clock of
//! the system, as a paused clock would jump past a connect's limit while its
//! answer is on the way.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use time::OffsetDateTime;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tokio::time::{sleep, Instant};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::{write_attachment, CallLabels, ConnectedHost, FactsRefusal, HostFacts};

use super::backend::attachment;
use super::commit::failing_on_the_leader;
use super::health::{cloud as sync_of, once};
use super::sync::within;
use super::{build, folders, note, runtime, schema, spoken, HOST};
use crate::hosts::{refused_wait, CloudSide, HostsError, OpeningFacts, REFUSED_AT_MOST};
use crate::kit::Cloud;
use crate::store::{open, OpenStore, Opening};

const DRIVE: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";

/// The token by which the fake cloud names the tests' client.
const TOKEN: &str = "secret-token-1";

/// The facts of the host `deneb` with `cores` free.
fn facts(cores: u32) -> HostFacts {
    HostFacts {
        host: "deneb".to_string(),
        signer: Some("deneb".to_string()),
        signer_key_fingerprint: Some("SHA256:abc".to_string()),
        platforms: vec!["aarch64-darwin".to_string()],
        free_cpu_cores: f64::from(cores),
        free_memory_bytes: 1 << 30,
        is_draining: false,
        unpushable_repositories: Vec::new(),
    }
}

/// The cloud's refusal of the name that the facts give.
fn refusal() -> FactsRefusal {
    FactsRefusal {
        refused: "host".to_string(),
        words: "the cloud holds this host as vega".to_string(),
    }
}

/// Opens `notes_<drive>` in `root`, synced with `cloud`, whose host says
/// `said`.
async fn opened(
    root: &Path,
    cloud: &Cloud,
    said: Option<HostFacts>,
    tasks: &TaskTracker,
) -> Arc<OpenStore> {
    let mut opening = Opening::new(&folders(root), "notes", DRIVE, schema(), spoken(), build());
    opening.attached = Some(cloud.attached_drive(root, HOST, DRIVE, &["notes"], TOKEN));
    opening.facts = said.map(|facts| OpeningFacts {
        labels: CallLabels::new("example", "ExampleHost").unwrap(),
        facts,
    });
    let store = open(opening, tasks, CancellationToken::new()).await;
    Arc::new(store.expect("the store opens"))
}

/// Runs `test` with a fake cloud, a scratch folder and a tracker.
fn with_cloud<F: std::future::Future<Output = ()>>(
    test: impl FnOnce(Arc<Cloud>, std::path::PathBuf, TaskTracker) -> F,
) {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let cloud = Arc::new(Cloud::serve().await);
        test(cloud, root.path().to_path_buf(), TaskTracker::new()).await;
    });
}

/// Waits until a connection of `store` with a number past `after` stands,
/// and gives its number.
async fn connection_after(store: &OpenStore, after: u64) -> u64 {
    let mut stands = store.connection();
    let next = stands.wait_for(|stands| stands.is_some_and(|stands| stands.number > after));
    let next = tokio::time::timeout(Duration::from_secs(10), next).await;
    let next = next.expect("a connection within ten seconds").unwrap();
    next.expect("a connection").number
}

/// Long enough for a call that should not go to have gone.
const QUIET: Duration = Duration::from_millis(300);

#[test]
fn a_connect_and_a_reconnect_carry_the_facts_of_their_moment() {
    with_cloud(|cloud, root, tasks| async move {
        let store = opened(&root, &cloud, Some(facts(1)), &tasks).await;
        let first = connection_after(&store, 0).await;
        cloud.close_sockets_of(TOKEN);
        let mut stands = store.connection();
        stands.wait_for(Option::is_none).await.unwrap();
        // The sync waits most of a second before it connects again.
        assert!(store.change_facts(facts(2)));
        assert!(connection_after(&store, first).await > first);
        assert_eq!(
            cloud.facts_carried_by(TOKEN),
            [Some(facts(1)), Some(facts(2))]
        );
        sleep(QUIET).await;
        assert_eq!(cloud.changes_of(TOKEN), []);
        store.shut().await.unwrap();
        let ended = tokio::time::timeout(Duration::from_secs(10), stands.wait_for(Option::is_none));
        ended.await.expect("no connection after the shut").unwrap();
    });
}

#[test]
fn a_change_while_a_connect_is_on_its_way_arrives() {
    with_cloud(|cloud, root, tasks| async move {
        let store = opened(&root, &cloud, Some(facts(1)), &tasks).await;
        let first = connection_after(&store, 0).await;
        let changes = store.clone();
        cloud.at_next_upgrade_of(TOKEN, move || {
            changes.change_facts(facts(2));
        });
        cloud.close_sockets_of(TOKEN);
        connection_after(&store, first).await;
        within(|| cloud.changes_of(TOKEN) == [facts(2)], "the change").await;
        assert_eq!(
            cloud.facts_carried_by(TOKEN),
            [Some(facts(1)), Some(facts(1))]
        );
        store.shut().await.unwrap();
    });
}

#[test]
fn equal_facts_make_no_call() {
    with_cloud(|cloud, root, tasks| async move {
        let store = opened(&root, &cloud, Some(facts(1)), &tasks).await;
        connection_after(&store, 0).await;
        store.change_facts(facts(1));
        sleep(QUIET).await;
        assert_eq!(cloud.changes_of(TOKEN), []);
        store.change_facts(facts(2));
        within(|| cloud.changes_of(TOKEN).len() == 1, "the change").await;
        store.change_facts(facts(2));
        sleep(QUIET).await;
        assert_eq!(cloud.changes_of(TOKEN), [facts(2)]);
        store.shut().await.unwrap();
    });
}

#[test]
fn a_call_that_fails_is_tried_again_with_the_newest_facts() {
    with_cloud(|cloud, root, tasks| async move {
        let store = opened(&root, &cloud, Some(facts(1)), &tasks).await;
        connection_after(&store, 0).await;
        cloud.fail_changes_of(TOKEN, 1, 503);
        store.change_facts(facts(2));
        within(|| cloud.changes_of(TOKEN).len() == 1, "the first try").await;
        store.change_facts(facts(3));
        within(|| cloud.changes_of(TOKEN).len() == 2, "the second try").await;
        sleep(QUIET).await;
        assert_eq!(cloud.changes_of(TOKEN), [facts(2), facts(3)]);
        store.shut().await.unwrap();
    });
}

#[test]
fn a_call_that_fails_after_a_refusals_wait_waits_too() {
    let (mut cloud, at) = (CloudSide::default(), Instant::now());
    cloud.refuses(&facts(2), at);
    let until = cloud.waits(&facts(2)).unwrap();
    assert_eq!(cloud.due(&facts(2), at), Some(until));
    let again = until + Duration::from_secs(1);
    assert_eq!(cloud.due(&facts(2), again), Some(again));
}

#[test]
fn a_new_connect_ends_the_tries() {
    with_cloud(|cloud, root, tasks| async move {
        let store = opened(&root, &cloud, Some(facts(1)), &tasks).await;
        let first = connection_after(&store, 0).await;
        cloud.fail_changes_of(TOKEN, usize::MAX, 503);
        store.change_facts(facts(2));
        // After two failures, the next try is at least 1.6 seconds away.
        within(|| cloud.changes_of(TOKEN).len() == 2, "two tries").await;
        cloud.close_sockets_of(TOKEN);
        connection_after(&store, first).await;
        let tries = cloud.changes_of(TOKEN).len();
        sleep(Duration::from_millis(2_600)).await;
        assert_eq!(cloud.changes_of(TOKEN).len(), tries, "a try after it");
        assert_eq!(
            cloud.facts_carried_by(TOKEN),
            [Some(facts(1)), Some(facts(2))]
        );
        store.shut().await.unwrap();
    });
}

#[test]
fn a_refused_connect_shows_its_words_and_goes_at_once_after_a_change() {
    with_cloud(|cloud, root, tasks| async move {
        cloud.refuse_facts_of(TOKEN, Some(refusal()));
        let began = Instant::now();
        let store = opened(&root, &cloud, Some(facts(1)), &tasks).await;
        let mut at = Vec::new();
        for count in 1..=3 {
            within(|| cloud.upgrades_of(TOKEN) >= count, "a connect").await;
            at.push(began.elapsed());
        }
        assert_eq!(cloud.upgrades_of(TOKEN), 3, "two connects at once");
        let waits: Vec<Duration> = at.windows(2).map(|two| two[1] - two[0]).collect();
        assert!(
            waits[0] >= Duration::from_millis(700) && waits[1] > waits[0],
            "{waits:?}"
        );
        let sync = once(&store, "the refusal", |sync| sync.facts_refusal.is_some()).await;
        let shown = sync.facts_refusal.clone().unwrap();
        assert_eq!((shown.refused, shown.words), {
            let refusal = refusal();
            (refusal.refused, refusal.words)
        });
        assert_eq!(sync.token_refusal, None);
        assert!(!format!("{sync:?}").contains(TOKEN), "{sync:?}");
        // The next connect is three seconds away or more.
        cloud.refuse_facts_of(TOKEN, None);
        let changed = Instant::now();
        store.change_facts(facts(2));
        connection_after(&store, 0).await;
        assert!(changed.elapsed() < Duration::from_secs(2));
        assert_eq!(sync_of(&store).facts_refusal, None);
        assert_eq!(cloud.facts_carried_by(TOKEN).last(), Some(&Some(facts(2))));
        store.shut().await.unwrap();
    });
}

#[test]
fn the_wait_after_a_refusal_grows_to_ten_minutes() {
    for tries in 1..10 {
        assert!(refused_wait(tries) < refused_wait(tries + 1), "{tries}");
    }
    for tries in [11, 40, u32::MAX] {
        let wait = refused_wait(tries);
        assert!(
            wait <= REFUSED_AT_MOST && wait >= REFUSED_AT_MOST.mul_f64(0.8),
            "{wait:?}"
        );
    }
}

#[test]
fn a_store_without_facts_says_nothing() {
    with_cloud(|cloud, root, tasks| async move {
        let store = opened(&root, &cloud, None, &tasks).await;
        connection_after(&store, 0).await;
        assert!(!store.change_facts(facts(1)));
        sleep(QUIET).await;
        assert_eq!(cloud.facts_carried_by(TOKEN), [None]);
        assert_eq!(cloud.changes_of(TOKEN), []);
        assert_eq!(cloud.asks_who_is_connected(TOKEN), 0);
        store.shut().await.unwrap();
    });
}

#[test]
fn who_is_connected_with_the_moment_of_the_ask() {
    with_cloud(|cloud, root, tasks| async move {
        let store = opened(&root, &cloud, Some(facts(1)), &tasks).await;
        connection_after(&store, 0).await;
        let seen = |facts, at| ConnectedHost {
            facts,
            last_seen_at: OffsetDateTime::from_unix_timestamp(at).unwrap(),
        };
        let mut vega = facts(8);
        vega.host = "vega".to_string();
        let hosts = vec![seen(facts(1), 1_798_278_005), seen(vega, 1_798_278_009)];
        cloud.say_connected(hosts.clone());
        let before = Instant::now();
        let list = store.connected_hosts(Duration::from_secs(5)).await.unwrap();
        assert_eq!(list.hosts, hosts);
        assert!(before <= list.asked && list.asked <= Instant::now());
        assert_eq!(cloud.asks_who_is_connected(TOKEN), 1);
        store.shut().await.unwrap();
    });
}

/// Serves on 127.0.0.1 a cloud that answers each request 503. Gives its
/// origin and the count of the asks who is connected.
async fn failing_cloud() -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let asks: Arc<AtomicUsize> = Arc::default();
    let counted = asks.clone();
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let counted = counted.clone();
            tokio::spawn(async move {
                let mut stream = BufReader::new(stream);
                let mut line = String::new();
                while matches!(stream.read_line(&mut line).await, Ok(1..)) && line != "\r\n" {
                    if line.starts_with("GET /sync/hosts?") {
                        counted.fetch_add(1, Ordering::SeqCst);
                    }
                    line.clear();
                }
                let answer =
                    "HTTP/1.1 503 Failed\r\ncontent-length: 0\r\nconnection: close\r\n\r\n";
                let _ = stream.write_all(answer.as_bytes()).await;
            });
        }
    });
    (origin, asks)
}

#[test]
fn an_ask_to_a_cloud_that_fails_ends_in_words_within_the_bound() {
    with_cloud(|cloud, root, tasks| async move {
        let (origin, asks) = failing_cloud().await;
        let attached = cloud.attached_drive(&root, HOST, DRIVE, &["notes"], TOKEN);
        write_attachment(&attached.host_toml, &attachment(&origin, &[DRIVE])).unwrap();
        let mut opening =
            Opening::new(&folders(&root), "notes", DRIVE, schema(), spoken(), build());
        opening.attached = Some(attached);
        let store = open(opening, &tasks, CancellationToken::new())
            .await
            .unwrap();
        // The call waits a second or more after a 503 before it tries again.
        let limit = Duration::from_millis(700);
        let began = Instant::now();
        let failed = store.connected_hosts(limit).await.unwrap_err();
        assert!(began.elapsed() < limit * 3, "{:?}", began.elapsed());
        assert_eq!(asks.load(Ordering::SeqCst), 1);
        let id = store.id().to_string();
        assert_eq!(
            failed,
            HostsError::AtLimit {
                store: id.clone(),
                limit
            }
        );
        let words = failed.to_string();
        assert!(
            words.contains(&id) && words.contains("was stopped"),
            "{words}"
        );
        assert!(!words.contains(TOKEN), "{words}");
        store.shut().await.unwrap();
    });
}

/// An ask that waits, and one after it, say why LiveStore shut the store.
#[test]
fn an_ask_of_a_store_that_closes_by_itself_ends_with_the_cause() {
    with_cloud(|cloud, root, tasks| async move {
        // It takes each connection and never answers.
        let silent = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let origin = format!("http://{}", silent.local_addr().unwrap());
        let attached = cloud.attached_drive(&root, HOST, DRIVE, &["notes"], TOKEN);
        write_attachment(&attached.host_toml, &attachment(&origin, &[DRIVE])).unwrap();
        let schema = failing_on_the_leader();
        let mut opening = Opening::new(&folders(&root), "notes", DRIVE, schema, spoken(), build());
        opening.attached = Some(attached);
        opening.facts = Some(OpeningFacts {
            labels: CallLabels::new("example", "ExampleHost").unwrap(),
            facts: facts(1),
        });
        let store = open(opening, &tasks, CancellationToken::new())
            .await
            .unwrap();
        let limit = Duration::from_secs(60);
        let breaks = store.commit(vec![note("note-1", "Milk.").into()]);
        // The ask begins first.
        let (waited, broke) = tokio::join!(biased; store.connected_hosts(limit), breaks);
        broke.unwrap_err();
        let closed = store.closed().expect("LiveStore shut it").clone();
        assert!(closed.cause.contains("the leader's materializer fails"));
        for failed in [waited, store.connected_hosts(limit).await] {
            assert_eq!(failed.unwrap_err(), HostsError::Closed(closed.clone()));
        }
        // The connect that carries the facts still waited, and holds no end.
        store.shut().await.unwrap();
    });
}
