//! A limit gives its permits, and counts one taken past it.

use futures::poll;

use crate::kit::{self, Setup};
use crate::queues::Limit;

#[test]
fn a_limit_gives_no_more_permits_than_its_count() {
    kit::run(Setup::default(), |_| async move {
        let limit = Limit::new("agents", 2);
        let _first = limit.permit().await;
        let _second = limit.clone().permit().await;
        assert_eq!(limit.held(), 2);
        let mut third = Box::pin(limit.permit());
        assert!(poll!(third.as_mut()).is_pending());
        assert_eq!(limit.held(), 2);
    });
}

#[test]
fn a_dropped_permit_lets_the_next_in() {
    kit::run(Setup::default(), |_| async move {
        let limit = Limit::new("agents", 1);
        let first = limit.permit().await;
        assert_eq!(first.limit().name(), "agents");
        let (mut second, mut third) = (Box::pin(limit.permit()), Box::pin(limit.permit()));
        assert!(poll!(second.as_mut()).is_pending());
        assert!(poll!(third.as_mut()).is_pending());
        drop(first);
        let _second = second.await;
        assert!(poll!(third.as_mut()).is_pending());
        assert_eq!(limit.held(), 1);
    });
}

#[test]
fn a_permit_taken_past_the_limit_counts() {
    kit::run(Setup::default(), |_| async move {
        let limit = Limit::new("agents", 1);
        let (first, second) = (limit.take(), limit.take());
        assert_eq!(limit.held(), 2);
        let mut next = Box::pin(limit.permit());
        assert!(poll!(next.as_mut()).is_pending());
        drop(first);
        assert!(poll!(next.as_mut()).is_pending());
        drop(second);
        let _next = next.await;
        assert_eq!(limit.held(), 1);
    });
}
