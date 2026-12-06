//! The policy's waits, drawn many times over
//! (weirs-retry-policy-is-the-familys-backon,
//! a-rule-over-every-input-is-one-property-test).

use std::time::Duration;

use backon::BackoffBuilder;
use proptest::prelude::*;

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
