//! A decision is checked whole, for both stores, before either takes any of
//! it, and an event goes to the store that speaks it (resident-queues).

use super::both_stores::with_host;
use super::*;
use crate::kit::{self, Setup};

#[test]
fn the_things_event_does_not_pass() {
    kit::run(Setup::default(), |kit| async move {
        let (mut tool, host) = with_host(&kit).await;
        let ask = Ask::SayOnHost(act("push-1"), token());
        let words = failed(tool.ask("a", ask).await);
        assert!(words.contains("`v1.Stepped`"), "{words}");
        assert!(words.contains("a secret in its field `/words`"), "{words}");
        assert!(!words.contains(&token()), "{words}");
        assert_eq!(steps(&host, "here"), []);
        assert_eq!(tool.steps("a"), []);
        tool.queues.idle().await;
        assert!(tool.no_run(), "the act ran");
    });
}

#[test]
fn the_second_of_two_events_does_not_pass() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let tool = Tool::on(&store, kit.tasks()).await;
        let says = vec!["milk".to_string(), "see /Users/someone/notes".to_string()];
        let words = failed(tool.ask("a", Ask::Say(says)).await);
        assert!(words.contains("its event `2`"), "{words}");
        assert!(words.contains("a path of the computer"), "{words}");
        assert_eq!(store.head().unwrap().size, 0);
    });
}

#[test]
fn an_event_of_the_hosts_store_given_to_the_things() {
    kit::run(Setup::default(), |kit| async move {
        let folders = crate::store::Folders {
            data: kit.data().to_path_buf(),
            state: kit.state().to_path_buf(),
        };
        let opening = Opening::new(&folders, "host", "local", schema(), spoken(), build());
        let stop = kit.tasks().token().child_token();
        let host = open(opening, kit.tasks().tracker(), stop).await.unwrap();
        let host = Arc::new(host);
        let other = Spoken {
            names: &["v1.Other"],
            ..spoken()
        };
        let store = Arc::new(kit.store(schema(), other).await);
        let stores = Stores {
            store: store.clone(),
            host: Some(host.clone()),
        };
        let tool = Tool::open(stores, Steps::default(), vec![], kit.tasks()).await;
        let words = failed(tool.ask("a", Ask::Count).await);
        for named in ["`v1.Stepped`", store.id(), host.id()] {
            assert!(words.contains(named), "{words}");
        }
        assert_eq!(store.head().unwrap().size, 0);
        assert_eq!(host.head().unwrap().size, 0);
    });
}
