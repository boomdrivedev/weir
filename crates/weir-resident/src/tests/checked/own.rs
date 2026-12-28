//! A tool's own check comes last (checked-events).

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use super::*;

/// A check that takes at most two lines, and counts how often it is asked.
#[derive(Default)]
struct TwoLines(AtomicU32);

impl OwnCheck for TwoLines {
    fn check(&self, _: &str, args: &Value) -> Result<(), Fault> {
        self.0.fetch_add(1, Ordering::Relaxed);
        match args["lines"].as_array() {
            Some(lines) if lines.len() > 2 => Err(Fault {
                field: "/lines",
                why: "holds more than two lines",
            }),
            _ => Ok(()),
        }
    }
}

/// Fields with the check `own` alone.
fn with_own(own: &Arc<TwoLines>) -> Fields {
    Fields {
        own: Some(own.clone()),
        ..Fields::default()
    }
}

/// The event with three lines.
fn three() -> Kept {
    Kept {
        lines: vec!["milk".to_string(); 3],
        ..Kept::default()
    }
}

#[test]
fn a_tools_own_bound() {
    let own = Arc::new(TwoLines::default());
    with(with_own(&own), |store| async move {
        let (at, why) = refuses(&store, vec![text("milk"), three()]).await;
        assert_eq!(at, 2);
        assert_eq!(
            why,
            Unfit::Own {
                field: "/lines",
                why: "holds more than two lines"
            }
        );
        assert_eq!(
            why.to_string(),
            "its field `/lines` holds more than two lines"
        );
    });
}

#[test]
fn an_event_that_weir_refuses() {
    let own = Arc::new(TwoLines::default());
    with(with_own(&own), |store| async move {
        let kept = Kept {
            text: token(),
            ..three()
        };
        assert_eq!(refuses(&store, vec![kept]).await.1, secret("/text"));
    });
    assert_eq!(
        own.0.load(Ordering::Relaxed),
        0,
        "the tool's check was asked"
    );
}
