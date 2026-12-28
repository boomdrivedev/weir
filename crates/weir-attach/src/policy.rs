//! The one retry policy of the sync token, forge token, file uploads and
//! file downloads calls, of the follow's read and of the two sign-in calls,
//! each try of the two file
//! calls sending the same sync token, and each try of the follow's read,
//! as of each token call, under a statement of its own: `backon`'s
//! exponential backoff with jitter, the family's retry crate, which every
//! call that sluice makes to a remote runs under
//! (weirs-retry-policy-is-the-familys-backon,
//! every-call-to-a-remote-runs-under-one-retry-policy,
//! weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy,
//! an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff).
//!
//! A call makes at most five tries, so the backoff gives at most four
//! waits. The wait after the n-th try is drawn from 2^(n-1) seconds up to
//! twice that, its base never past thirty seconds, and the waits a call
//! draws add up to thirty seconds at most. With five tries of `TRY_FOR`
//! and four waits of thirty seconds at most, a `Retry-After` among them, a
//! call ends within four and a half minutes. The policy reads no clock: the
//! backoff only draws, and tokio sleeps.

use std::time::Duration;

use backon::ExponentialBuilder;

/// The longest base of a wait, the waits' bound in all, and the longest
/// wait a call takes from the cloud's `Retry-After`.
pub(crate) const LONGEST_WAIT: Duration = Duration::from_secs(30);

/// The most waits a call takes, so it makes five tries at most.
const WAITS: usize = 4;

/// A call's retry policy: the backoff its waits are drawn from. The
/// family's is [`Policy::default`]; a test passes a shorter one, as it
/// passes a shorter limit.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Policy(ExponentialBuilder);

impl Default for Policy {
    /// The family's policy: from one second, twice as long after each try,
    /// with jitter, four waits at most and thirty seconds in all.
    fn default() -> Policy {
        Policy(
            ExponentialBuilder::new()
                .with_jitter()
                .with_factor(2.0)
                .with_min_delay(Duration::from_secs(1))
                .with_max_delay(LONGEST_WAIT)
                .with_max_times(WAITS)
                .with_total_delay(Some(LONGEST_WAIT)),
        )
    }
}

impl Policy {
    /// A test's policy: `tries` tries at most, with the one wait `wait`
    /// between each two and no jitter.
    #[cfg(test)]
    pub(crate) fn fixed(tries: usize, wait: Duration) -> Policy {
        Policy(
            ExponentialBuilder::new()
                .with_factor(1.0)
                .with_min_delay(wait)
                .with_max_delay(wait)
                .with_max_times(tries.saturating_sub(1)),
        )
    }

    /// The builder of the backoff a call draws its waits from.
    pub(crate) fn backoff(&self) -> ExponentialBuilder {
        self.0
    }
}
