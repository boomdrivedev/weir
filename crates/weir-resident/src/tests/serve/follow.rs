//! The follower gives each event of a store's log once and in the log's
//! order, whatever is committed between its looks, and says from where the
//! events that its caller holds were numbered again (store-serving, "A
//! subscriber learns which events were numbered again", "Each answer gives
//! the number up to which numbers are final").

use std::path::Path;
use std::time::Duration;

use proptest::prelude::*;
use tokio_util::task::TaskTracker;

use super::super::ahead::{client, within};
use super::super::runtime;
use super::{a_note, local, put, WRITTEN};
use crate::kit::Cloud;
use crate::serve::follow::{Follower, Look, Unfollowed};
use crate::serve::wire::At;
use crate::store::{OpenStore, PAGE};

/// The token of the tests' client.
const TOKEN: &str = "token-followed";

/// How long a test waits for a step of its order.
const STEP: Duration = Duration::from_secs(10);

/// The number and the note's id of each event of `look`.
fn given(look: &Look) -> Vec<(u64, &str)> {
    look.events
        .iter()
        .map(|event| (event.number, event.args["id"].as_str().expect("an id")))
        .collect()
}

/// The last and the settled number of the log of `store`.
fn at(store: &OpenStore) -> At {
    let mut follower = Follower::start(store, None).expect("the log reads");
    follower.look(store).expect("the log reads").at
}

/// Opens a synced store that holds `count` settled events of another host.
async fn synced(root: &Path, count: u64, tasks: &TaskTracker) -> (Cloud, OpenStore) {
    let object = Cloud::serve().await;
    for number in 1..=count {
        object.write(WRITTEN, a_note(&format!("cloud-{number}")).1);
    }
    let store = client(root, &object, TOKEN, tasks).await;
    let ends = At {
        last: count,
        settled: count,
    };
    within(STEP, || at(&store) == ends, "the object's events").await;
    (object, store)
}

#[test]
fn an_event_that_waits_to_go() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let (object, store) = synced(root.path(), 2, &tasks).await;
        object.hold_pushes_of(TOKEN);
        put(&store, &["own"]).await;
        let mut follower = Follower::start(&store, Some(0)).unwrap();
        let look = follower.look(&store).unwrap();
        assert_eq!(given(&look), [(1, "cloud-1"), (2, "cloud-2"), (3, "own")]);
        assert_eq!(
            look.at,
            At {
                last: 3,
                settled: 2
            }
        );
        assert!(look.ended);
        assert_eq!(look.renumbered, None);
        store.shut().await.unwrap();
        assert_eq!(follower.look(&store), Err(Unfollowed::Shut));
    });
}

#[test]
fn an_event_of_another_host_at_a_waiting_events_number() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let (object, store) = synced(root.path(), 3, &tasks).await;
        object.hold_pushes_of(TOKEN);
        put(&store, &["own"]).await;
        // One caller got the event by a look, and one read it before it
        // asked.
        let mut looked = Follower::start(&store, Some(0)).unwrap();
        assert_eq!(looked.look(&store).unwrap().events.len(), 4);
        let mut held = Follower::start(&store, Some(4)).unwrap();
        // One holds only settled events, so nothing it holds changes.
        let mut settled = Follower::start(&store, Some(3)).unwrap();

        object.write(WRITTEN, a_note("other").1);
        within(STEP, || at(&store).settled == 4, "the other host's event").await;
        for follower in [&mut looked, &mut held] {
            let look = follower.look(&store).unwrap();
            assert_eq!(look.renumbered, Some(3));
            assert_eq!(given(&look), [(4, "other"), (5, "own")]);
            assert_eq!(
                look.at,
                At {
                    last: 5,
                    settled: 4
                }
            );
        }
        let look = settled.look(&store).unwrap();
        assert_eq!(look.renumbered, None);
        assert_eq!(given(&look), [(4, "other"), (5, "own")]);
        store.shut().await.unwrap();
    });
}

#[test]
fn two_renumberings_in_a_row() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let (object, store) = synced(root.path(), 1, &tasks).await;
        object.hold_pushes_of(TOKEN);
        put(&store, &["own-1", "own-2"]).await;
        let mut each = Follower::start(&store, Some(3)).unwrap();
        let mut late = Follower::start(&store, Some(3)).unwrap();

        object.write(WRITTEN, a_note("other-1").1);
        within(STEP, || at(&store).settled == 2, "the first event").await;
        let look = each.look(&store).unwrap();
        assert_eq!(look.renumbered, Some(1));
        assert_eq!(given(&look), [(2, "other-1"), (3, "own-1"), (4, "own-2")]);

        object.write(WRITTEN, a_note("other-2").1);
        within(STEP, || at(&store).settled == 3, "the second event").await;
        let look = each.look(&store).unwrap();
        assert_eq!(look.renumbered, Some(2));
        assert_eq!(given(&look), [(3, "other-2"), (4, "own-1"), (5, "own-2")]);

        // A caller that is behind finds both at one look.
        let look = late.look(&store).unwrap();
        assert_eq!(look.renumbered, Some(1));
        assert_eq!(
            given(&look),
            [(2, "other-1"), (3, "other-2"), (4, "own-1"), (5, "own-2")]
        );
        store.shut().await.unwrap();
    });
}

#[test]
fn waiting_events_that_the_object_takes() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let (object, store) = synced(root.path(), 1, &tasks).await;
        object.hold_pushes_of(TOKEN);
        put(&store, &["own-1", "own-2"]).await;
        let mut follower = Follower::start(&store, Some(0)).unwrap();
        let look = follower.look(&store).unwrap();
        assert_eq!(look.events.len(), 3);
        assert_eq!(look.at.settled, 1);

        object.let_pushes_go(TOKEN);
        within(STEP, || at(&store).settled == 3, "the object's take").await;
        let look = follower.look(&store).unwrap();
        assert_eq!(look.renumbered, None);
        assert_eq!(given(&look), []);
        assert_eq!(
            look.at,
            At {
                last: 3,
                settled: 3
            }
        );
        store.shut().await.unwrap();
    });
}

#[test]
fn a_number_past_the_last_event() {
    let root = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = TaskTracker::new();
        let store = local(root.path(), "notes", &tasks).await;
        put(&store, &["n1"]).await;
        for after in [2, u64::MAX] {
            assert_eq!(
                Follower::start(&store, Some(after)).unwrap_err(),
                Unfollowed::PastEnd { last: 1 }
            );
        }
        store.shut().await.unwrap();
    });
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    /// A follower gives each event of a store with no backend once and in
    /// the log's order, from the number that its caller names, whatever
    /// commits grow the log between its looks
    /// (a-rule-over-every-input-is-one-property-test).
    #[test]
    fn any_log_followed(
        before in 0usize..230,
        after in any::<prop::sample::Index>(),
        grows in proptest::collection::vec(prop_oneof![Just(0usize), 1usize..130], 0..6),
    ) {
        let root = tempfile::tempdir().unwrap();
        let (given, last, after) = runtime().block_on(async {
            let tasks = TaskTracker::new();
            let store = local(root.path(), "notes", &tasks).await;
            let mut last = 0;
            let mut grow = async |count: usize| {
                if count > 0 {
                    let ids: Vec<String> = (last + 1..=last + count).map(|n| format!("n{n}")).collect();
                    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
                    put(&store, &ids).await;
                    last += count;
                }
                last
            };
            let mut last = grow(before).await;
            let after = after.index(before + 1) as u64;
            let mut follower = Follower::start(&store, Some(after)).unwrap();
            let mut given = Vec::new();
            let mut grows = grows.into_iter();
            loop {
                let grown = grows.next();
                let more = grown.is_some();
                last = grow(grown.unwrap_or(0)).await.max(last);
                let look = follower.look(&store).unwrap();
                assert_eq!(look.renumbered, None);
                assert!(look.events.len() <= PAGE);
                let ends = At { last: last as u64, settled: last as u64 };
                assert_eq!(look.at, ends);
                given.extend(look.events.into_iter().map(|event| {
                    assert_eq!(event.parent + 1, event.number);
                    assert_eq!(event.args["id"], format!("n{}", event.number));
                    event.number
                }));
                if look.ended && !more {
                    break;
                }
            }
            store.shut().await.unwrap();
            (given, last as u64, after)
        });
        prop_assert_eq!(given, (after + 1..=last).collect::<Vec<u64>>());
    }
}
