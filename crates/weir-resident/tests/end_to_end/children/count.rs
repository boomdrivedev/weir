//! A resident counts its live children: the count moves when a child
//! starts and when its group ends, and an idle check waits on it
//! (resident-children).

use weir_resident::kit::{self, Setup};

use crate::support::sh;

#[test]
fn a_count_that_follows_the_children() {
    kit::run(Setup::default(), |kit| async move {
        let children = kit.children().await;
        let mut count = children.count();
        assert_eq!(*count.borrow_and_update(), 0);
        let mut first = children
            .start(sh("first", "echo ready; sleep 600 & wait"))
            .await
            .unwrap();
        assert!(count.has_changed().unwrap(), "the count stood at a start");
        assert_eq!(*count.borrow_and_update(), 1);
        let mut second = children
            .start(sh("second", "echo ready; sleep 600 & wait"))
            .await
            .unwrap();
        assert_eq!(*count.borrow_and_update(), 2);
        first.end().await.unwrap();
        assert!(count.has_changed().unwrap(), "the count stood at an end");
        assert_eq!(*count.borrow_and_update(), 1);
        let idle = tokio::spawn({
            let mut count = children.count();
            async move { *count.wait_for(|count| *count == 0).await.unwrap() }
        });
        second.end().await.unwrap();
        assert_eq!(idle.await.unwrap(), 0);
        assert_eq!(*count.borrow_and_update(), 0);
    });
}
