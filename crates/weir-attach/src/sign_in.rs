//! The two calls of a device sign-in: the ask for a sign-in code, which a
//! person confirms on the cloud's confirm page, and the ask for the attach
//! code that the confirm gives
//! (a-machine-attaches-once-through-weir-attach-for-every-tool). The one
//! flow, `attach_machine`, makes both.
//!
//! The machine holds no credential of the cloud yet, so neither call sends
//! an `Authorization` or a statement: the second sends the sign-in's
//! secret, which only this machine holds, as its body's one field. Each is
//! async on its caller's tokio runtime, and tries again under the sync
//! token call's policy, since a second sign-in code is harmless and an
//! attach code is asked for again until it is given
//! (weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy,
//! no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit).
//!
//! The confirm page's link carries the sign-in code, so weir refuses a page
//! at another origin than the one asked. weir reads no clock: the cloud
//! alone refuses a sign-in code that lapsed. The secret and the attach code
//! are held in memory that is wiped, and no error and no debug form holds a
//! byte of either (no-record-of-weirs-holds-a-secret).

use std::fmt;
use std::time::Duration;

use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use url::Url;
use weir_bounded::Halt;
use zeroize::Zeroizing;

use crate::bodies::{v7, Body};
use crate::calls::{asked, Ask};
use crate::error::{Call, CallError};
use crate::origin::Origin;
use crate::policy::Policy;

/// What a person confirms to sign a machine in, which the caller shows
/// them: the code, and the cloud's page that takes it. Its debug form holds
/// neither the code nor the link, which carries it.
#[derive(Clone, PartialEq, Eq)]
pub struct Confirm {
    /// The sign-in code, as a person reads it: two groups of four letters
    /// joined by `-`.
    pub code: String,
    /// The address of the confirm page, at the cloud's origin.
    pub address: String,
    /// The confirm page with the code, which a caller may open in the
    /// person's browser.
    pub link: String,
    /// When the code lapses, by the cloud's clock.
    pub lapses: OffsetDateTime,
}

impl fmt::Debug for Confirm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Confirm")
            .field("address", &self.address)
            .field("lapses", &self.lapses)
            .finish_non_exhaustive()
    }
}

/// A sign-in that waits for a person: what they confirm, and the secret and
/// the interval of the asks for its attach code. Its debug form holds no
/// byte of the secret.
pub(crate) struct SignIn {
    confirm: Confirm,
    secret: Zeroizing<String>,
    interval: Duration,
}

impl SignIn {
    /// What a person confirms.
    pub(crate) fn confirm(&self) -> &Confirm {
        &self.confirm
    }

    /// The wait before each ask for the attach code.
    pub(crate) fn interval(&self) -> Duration {
        self.interval
    }

    /// The sign-in in the Worker's answer to the ask at `origin`. Refused
    /// where its page or its link is at another origin, naming both, or its
    /// lapse does not read.
    fn of_answer(answer: v7::SignInCodeAnswer, origin: &Origin) -> Result<SignIn, String> {
        let secret = Zeroizing::new(answer.secret.0);
        for (what, at) in [("page", &answer.address), ("link", &answer.link)] {
            // The words name the origin alone, since the link carries the
            // code.
            let found = Url::parse(at).map(|url| url.origin().ascii_serialization());
            if found.as_deref() != Ok(origin.as_str()) {
                return Err(format!(
                    "its confirm {what} is at {}, and the ask was of {origin}",
                    found.as_deref().unwrap_or("no origin")
                ));
            }
        }
        let lapses = OffsetDateTime::parse(&answer.lapses_at, &Rfc3339)
            .map_err(|_| "its lapse is not in RFC 3339".to_string())?;
        let interval = u64::try_from(answer.interval)
            .map_err(|_| format!("its interval, {}, is below 0", answer.interval))?;
        Ok(SignIn {
            confirm: Confirm {
                code: answer.code.0,
                address: answer.address,
                link: answer.link,
                lapses,
            },
            secret,
            interval: Duration::from_secs(interval),
        })
    }
}

impl fmt::Debug for SignIn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SignIn")
            .field("confirm", &self.confirm)
            .field("interval", &self.interval)
            .finish_non_exhaustive()
    }
}

/// Asks the Worker at `origin` for a sign-in code for the machine named
/// `machine`, 1 to 255 characters, under `policy`, each try timed out at
/// `limit`.
pub(crate) async fn ask_sign_in_code(
    origin: &Origin,
    machine: &str,
    halt: &Halt,
    limit: Duration,
    policy: &Policy,
) -> Result<SignIn, CallError> {
    let request = v7::SignInCodeRequest {
        machine: machine.to_string(),
    };
    asked(
        Ask::new(
            Call::SignInCode,
            origin,
            (Body::SignInCodeRequest, &request),
            limit,
        )?,
        |_| Ok(None),
        |answer: v7::SignInCodeAnswer| SignIn::of_answer(answer, origin),
        halt,
        Some(policy),
    )
    .await
}

/// Asks the Worker at `origin` for the attach code of `sign_in`, under
/// `policy`, each try timed out at `limit`: the code once a person
/// confirmed the sign-in, and `None` while it waits.
pub(crate) async fn ask_attach_code(
    origin: &Origin,
    sign_in: &SignIn,
    halt: &Halt,
    limit: Duration,
    policy: &Policy,
) -> Result<Option<Zeroizing<String>>, CallError> {
    let request = v7::AttachCodeRequest {
        secret: sign_in.secret.to_string().into(),
    };
    asked(
        Ask::new(
            Call::AttachCode,
            origin,
            (Body::AttachCodeRequest, &request),
            limit,
        )?,
        |_| Ok(None),
        |answer: v7::AttachCodeAnswer| Ok(answer.code.map(Zeroizing::new)),
        halt,
        Some(policy),
    )
    .await
}
