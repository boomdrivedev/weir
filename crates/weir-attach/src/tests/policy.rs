//! The policy's waits, drawn many times over, and the forms of the cloud's
//! `Retry-After`
//! (weirs-retry-policy-is-the-familys-backon,
//! a-rule-over-every-input-is-one-property-test,
//! wrong-input-is-one-table-of-cases-for-each-input).

use std::time::Duration;

use backon::BackoffBuilder;
use proptest::prelude::*;

use crate::calls::retry_after;
use crate::policy::Policy;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1024))]

    #[test]
    fn the_policys_waits(seed in any::<u64>()) {
        let mut backoff = Policy::default().backoff().with_jitter_seed(seed).build();
        let waits: Vec<Duration> = backoff.by_ref().take(4).collect();
        prop_assert_eq!(waits.len(), 4, "{:?}", waits);
        prop_assert_eq!(backoff.next(), None, "a wait after the fifth try");
        for (after, wait) in waits.iter().enumerate() {
            let least = Duration::from_secs(1 << after);
            prop_assert!(
                least <= *wait && *wait <= least * 2,
                "the wait after try {} is {:?}", after + 1, wait
            );
        }
        let all: Duration = waits.iter().sum();
        prop_assert!(all <= Duration::from_secs(30), "{:?} in all", all);
    }
}

/// The forms of `Retry-After`, each with the wait it gives, or none
/// (wrong-input-is-one-table-of-cases-for-each-input).
#[test]
fn the_forms_of_retry_after() {
    let cases: [(Option<&str>, Option<u64>); 10] = [
        (Some("1"), Some(1)),
        (Some("120"), Some(120)),
        (Some("0"), Some(0)),
        (Some("  7 "), Some(7)),
        (Some("1.5"), None),
        (Some("-1"), None),
        (Some("Wed, 21 Oct 2026 07:28:00 GMT"), None),
        (Some(""), None),
        (None, None),
        (Some("18446744073709551616"), None),
    ];
    for (value, wait) in cases {
        assert_eq!(
            retry_after(value),
            wait.map(Duration::from_secs),
            "{value:?}"
        );
    }
}
