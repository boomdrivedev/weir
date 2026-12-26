//! A decision's events for the host's own store are written first, and the
//! commit to the thing's own store makes the decision count
//! (resident-queues).

use super::*;
use crate::kit::{self, Setup};
use crate::queues::Unanswered;

/// A store of the host beside the kit's.
pub(super) async fn hosts(kit: &Kit) -> Arc<OpenStore> {
    hosts_of(kit, schema()).await
}

/// [`hosts`], of the schema `schema`.
pub(super) async fn hosts_of(kit: &Kit, schema: SchemaBuilder) -> Arc<OpenStore> {
    let folders = crate::store::Folders {
        data: kit.data().to_path_buf(),
        state: kit.state().to_path_buf(),
    };
    let opening = Opening::new(&folders, "host", "local", schema, spoken(), build());
    let stop = kit.tasks().token().child_token();
    let host = open(opening, kit.tasks().tracker(), stop).await.unwrap();
    Arc::new(host)
}

/// A tool with a store of its host beside the kit's, and that store.
pub(super) async fn with_host(kit: &Kit) -> (Tool, Arc<OpenStore>) {
    let host = hosts(kit).await;
    let stores = Stores {
        store: kits(kit).await,
        host: Some(host.clone()),
    };
    let tool = Tool::open(stores, Steps::default(), vec![], kit.tasks()).await;
    (tool, host)
}

#[test]
fn a_decision_for_both_stores() {
    kit::run(Setup::default(), |kit| async move {
        let (mut tool, host) = with_host(&kit).await;
        let answer = tool
            .queues
            .request("a".into(), new_id(), Ask::BeginOnHost(act("push-1")));
        let run = tool.run().await;
        assert_eq!(run.act, "push-1");
        assert_eq!(steps(&host, "here"), [step("fact", "")]);
        assert_eq!(tool.steps("a"), [step("began", "")]);
        assert_eq!(answer.await.unwrap().len(), 2);
    });
}

#[test]
fn the_things_own_store_refuses() {
    kit::run(Setup::default(), |kit| async move {
        let (mut tool, host) = with_host(&kit).await;
        *tool.store.fault.lock().unwrap() = Some(crate::store::Fault::Busy);
        let failed = tool.ask("a", Ask::BeginOnHost(act("push-1"))).await;
        let Err(Unanswered::Failed(words)) = failed else {
            panic!("the commit did not fail");
        };
        assert!(words.contains("still writing another commit"), "{words}");
        assert_eq!(steps(&host, "here"), [step("fact", "")]);
        assert_eq!(tool.steps("a"), []);
        tool.queues.idle().await;
        assert!(tool.no_run(), "the act ran");
    });
}
