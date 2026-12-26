//! A store that LiveStore shuts by itself ends its own turns and requests,
//! with the cause, and no other store's (resident-ends).

use super::both_stores::with_host;
use super::*;
use crate::kit::{self, Setup};
use crate::store::CommitError;

/// Whether `words` say that the store `id` closed as the event broke.
fn says(words: &str, id: &str) -> bool {
    words.contains(&format!("the store {id} is closed, as LiveStore shut it"))
        && words.contains("the step breaks")
        && words.contains("it stays closed until the resident starts again")
}

#[test]
fn one_of_two_stores_closes_by_itself() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let root = tempfile::tempdir().unwrap();
        let opening = Opening::new(
            &folders(root.path()),
            "other",
            "local",
            schema(),
            spoken(),
            build(),
        );
        let other = open(opening, tasks.tracker(), CancellationToken::new()).await;
        let other = Arc::new(other.unwrap());
        let beside = Tool::on(&other, &tasks).await;
        let mut tool = Tool::on(&store, &tasks).await;
        tool.ask("here", Ask::Begin(act("push-1"))).await.unwrap();
        let run = tool.run().await;
        // It waits for its event's place in the order, which never comes.
        let waits = tool.answers("a", Ask::Count);
        until(|| tool.steps("a").len() == 1, "the decision").await;

        let broke = failed(tool.ask("here-b", Ask::Break).await);
        assert!(broke.contains("the step breaks"), "{broke}");
        let words = failed(answered(waits).await);
        assert!(says(&words, store.id()), "{words}");
        // A new request, and the end of an act, which nobody tries again.
        let words = failed(answered(tool.answers("b", Ask::Count)).await);
        assert!(says(&words, store.id()), "{words}");
        run.done("pushed");
        tokio::time::timeout(STEP, tool.queues.idle())
            .await
            .expect("nothing of the closed store is left");
        let refused = store.commit(vec![]).await.unwrap_err();
        assert!(
            matches!(&refused, CommitError::Stopped { cause, .. } if cause.contains("the step breaks")),
            "{refused:?}"
        );
        let crate::health::SyncHealth::Cloud(health) = store.health() else {
            panic!("the store syncs");
        };
        let error = health.last_error.expect("the health says why");
        assert!(says(&error.words, store.id()), "{}", error.words);

        assert_eq!(beside.ask("here", Ask::Count).await.unwrap().len(), 1);
        assert_eq!(other.closed(), None);
        other.shut().await.unwrap();

        // The next start reads what the store's log holds.
        store.shut().await.unwrap();
        let state = store.folder().ancestors().nth(3).unwrap();
        let again = synced(state, &object).await;
        assert_eq!(again.id(), store.id());
        assert_eq!(steps(&again, "here"), [step("began", "")]);
        assert_eq!(steps(&again, "a"), [step("counted", "1")]);
        again.shut().await.unwrap();
    });
}

/// Has LiveStore shut `store` by itself.
async fn breaks(store: &OpenStore) {
    let breaks = Stepped {
        id: "breaks".to_string(),
        thing: "here".to_string(),
        after: String::new(),
        kind: "breaks".to_string(),
        act: String::new(),
        words: String::new(),
        request: String::new(),
    };
    store.commit(vec![breaks.into()]).await.unwrap_err();
    store.closes().await;
}

/// The thing's own store alone would give the caller half of the answer.
#[test]
fn a_repeat_of_an_answer_from_both_stores() {
    kit::run(Setup::default(), |kit| async move {
        let (mut tool, host) = with_host(&kit).await;
        let press = || tool.ask_as("a", "press-1", Ask::BeginOnHost(act("push-1")));
        assert_eq!(press().await.unwrap().len(), 2);
        breaks(&host).await;
        let words = failed(press().await);
        assert!(says(&words, host.id()), "{words}");
        tool.run().await.done("pushed");
    });
}

#[test]
fn the_hosts_store_closes_by_itself() {
    kit::run(Setup::default(), |kit| async move {
        let (mut tool, host) = with_host(&kit).await;
        tool.ask("here", Ask::Begin(act("push-1"))).await.unwrap();
        let run = tool.run().await;
        breaks(&host).await;
        let words = failed(tool.ask("a", Ask::BeginOnHost(act("push-2"))).await);
        assert!(says(&words, host.id()), "{words}");
        // What needs the thing's own store alone goes on.
        assert_eq!(tool.ask("b", Ask::Count).await.unwrap().len(), 1);
        run.done("pushed");
        tool.queues.idle().await;
        assert_eq!(tool.steps("here").last(), Some(&step("ended", "pushed")));
        assert_eq!(tool.store.closed(), None);
    });
}
