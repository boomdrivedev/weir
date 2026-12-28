//! What a host says of itself to a store it syncs, and who else is
//! connected to that store: the forms of version 1 of the calls `sync`,
//! the header in which a connect carries the facts, the call that changes
//! them, and the read of the hosts connected now.
//!
//! The types are weir's own, spelled as the forms spell them. The pinned
//! published copy stands at what production speaks, which holds none of
//! these forms yet, so weir's generator can write nothing of them
//! (each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published). A
//! test holds the types to each example of the forms.
//!
//! Both calls go to `/sync/hosts?storeId=<id>` at the cloud's origin, on the
//! store's sync token that the caller holds, with no statement and no key,
//! each to the family's limit for a try and its caller's halt
//! (no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit). No error
//! holds the token (no-record-of-weirs-holds-a-secret), and weir keeps
//! nothing of an answer past the call
//! (no-crate-keeps-state-or-outlives-its-call).

use std::time::Duration;

use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use serde::de::Error as _;
use serde::ser::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use time::format_description::parse_borrowed;
use time::format_description::well_known::Rfc3339;
use time::{OffsetDateTime, UtcOffset};
use weir_bounded::{Halt, TRY_FOR};

use crate::calls::{fetched, fetched_status, Answered, Fetch};
use crate::error::{Call, CallError, Failure};
use crate::origin::Origin;
use crate::policy::Policy;
use crate::statement::{field, CallLabels};
use crate::tokens::SyncToken;

/// The most bytes that the cloud takes of a host's facts, as their JSON
/// ([`HostFacts::json`]), before the header's encoding. weir sends longer
/// facts as they are, and the cloud refuses them: the tool measures its own.
pub const HOST_FACTS_BYTES: usize = 2_048;

/// The largest whole number that JSON's readers all hold exactly, below
/// which a number of cores is written as a whole number where it is one.
const WHOLE: f64 = 9_007_199_254_740_991.0;

/// What a host says of itself to a store it syncs, `HostFacts` of the calls
/// `sync`. The cloud takes at most [`HOST_FACTS_BYTES`] of it as JSON.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HostFacts {
    /// The host, by the name it attached under, which the cloud holds for
    /// it.
    pub host: String,
    /// The signer its results are signed by, by its name in the branch's
    /// policy, or none where it has none.
    #[serde(deserialize_with = "Option::deserialize")]
    pub signer: Option<String>,
    /// The SHA-256 fingerprint of the public key that its results are
    /// signed with, such as `SHA256:...`, or none where it has no signer.
    #[serde(deserialize_with = "Option::deserialize")]
    pub signer_key_fingerprint: Option<String>,
    /// The platforms it runs, by the names the branch's policy gives them.
    pub platforms: Vec<String>,
    /// How many CPU cores it has free for new work.
    #[serde(serialize_with = "cores")]
    pub free_cpu_cores: f64,
    /// How much memory it has free for new work, in bytes.
    pub free_memory_bytes: u64,
    /// Whether it takes no new work.
    pub is_draining: bool,
    /// The drive's repositories whose remote takes no push from this host,
    /// by their names, `owner/name`. The one entry `*` stands for every
    /// repository of the drive. The tool writes it where the names would
    /// make the facts too long, and weir passes the list on as it is.
    pub unpushable_repositories: Vec<String>,
}

impl HostFacts {
    /// The facts as the JSON that the cloud reads. Two facts are the same
    /// to the cloud where their JSON is.
    pub fn json(&self) -> String {
        // Each field is a text, a number, a boolean or a list of texts, and
        // none of them fails to write.
        serde_json::to_string(self).unwrap_or_default()
    }

    /// The header that carries the facts at a connect: its name, the word
    /// of `labels` that begins each signed statement and `-host-facts`, and
    /// the facts' JSON, percent-encoded.
    pub fn header(&self, labels: &CallLabels) -> (String, String) {
        let name = format!("{}-host-facts", labels.statement_prefix());
        let value = utf8_percent_encode(&self.json(), NON_ALPHANUMERIC).to_string();
        (name, value)
    }
}

/// Writes a whole number of cores as a whole number, as the forms write it.
fn cores<S: Serializer>(cores: &f64, to: S) -> Result<S::Ok, S::Error> {
    if cores.fract() == 0.0 && (0.0..=WHOLE).contains(cores) {
        to.serialize_u64(*cores as u64)
    } else {
        to.serialize_f64(*cores)
    }
}

/// A host connected to a store, as `ConnectedHostsAnswer` lists it: its
/// facts, and when the cloud last saw it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConnectedHost {
    /// What the host says of itself.
    #[serde(flatten)]
    pub facts: HostFacts,
    /// The time of its socket's last automatic reply, on the cloud's clock.
    #[serde(serialize_with = "to_millis", deserialize_with = "of_rfc3339")]
    pub last_seen_at: OffsetDateTime,
}

/// Writes a time as the cloud writes one: in UTC, to the millisecond.
fn to_millis<S: Serializer>(at: &OffsetDateTime, to: S) -> Result<S::Ok, S::Error> {
    let form =
        parse_borrowed::<2>("[year]-[month]-[day]T[hour]:[minute]:[second].[subsecond digits:3]Z")
            .map_err(S::Error::custom)?;
    let text = at
        .to_offset(UtcOffset::UTC)
        .format(&form)
        .map_err(S::Error::custom)?;
    to.serialize_str(&text)
}

/// Reads a time in RFC 3339.
fn of_rfc3339<'de, D: Deserializer<'de>>(from: D) -> Result<OffsetDateTime, D::Error> {
    let text = String::deserialize(from)?;
    OffsetDateTime::parse(&text, &Rfc3339).map_err(D::Error::custom)
}

/// The hosts connected to a store, `ConnectedHostsAnswer` of the calls
/// `sync`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConnectedHostsAnswer {
    /// The store's id, as the ask named it.
    pub store: String,
    /// Each host connected now, once, ordered by its name.
    pub hosts: Vec<ConnectedHost>,
}

/// The cloud's refusal of a connect or a call for the facts it carries,
/// `Refusal` of the calls `sync`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FactsRefusal {
    /// The check that refused it: `facts`, `size` or `host`.
    pub refused: String,
    /// Why, in the cloud's words for a person.
    pub words: String,
}

/// The path of both calls for the store of `token`.
fn path_of(token: &SyncToken) -> Result<String, CallError> {
    let store = token.store();
    field("store id", store)?;
    let query: String = url::form_urlencoded::byte_serialize(store.as_bytes()).collect();
    Ok(format!("/sync/hosts?storeId={query}"))
}

/// Changes what the host says of itself to the store of `token`, in the
/// cloud at `origin`: `facts`, whole, take the place of those that each of
/// the host's open connections carried. The cloud's refusal of the facts is
/// [`Failure::Refused`], in its own words.
///
/// The call makes one try, since only its caller knows whether the facts
/// are still the newest when a try has failed. The caller tries again on a
/// backoff of its own
/// (an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff).
pub async fn change_host_facts(
    origin: &Origin,
    token: &SyncToken,
    facts: &HostFacts,
    halt: &Halt,
) -> Result<(), CallError> {
    let authorization = format!("Bearer {}", token.token());
    let path = path_of(token)?;
    let post = Fetch::new(
        Call::HostFacts,
        origin,
        &path,
        Some(&authorization),
        TRY_FOR,
    )?
    .posting(facts.json());
    fetched(post, changed, halt, None).await
}

/// Reads the answer to a change of the facts: 204 where the cloud took
/// them, and 400 with a [`FactsRefusal`] where it refused them.
fn changed(answered: &Answered) -> Result<(), Failure> {
    match answered.status() {
        204 => Ok(()),
        status @ 400 => match serde_json::from_slice::<FactsRefusal>(answered.bytes()) {
            Ok(FactsRefusal { refused, words }) => Err(Failure::Refused {
                status,
                refused,
                words,
            }),
            Err(_) => fetched_status(answered),
        },
        200 => Err(Failure::Unreadable(
            "it answered 200, and a change of a host's facts is answered 204".into(),
        )),
        _ => fetched_status(answered),
    }
}

/// The hosts connected now to the store of `token`, asked of the cloud at
/// `origin`. The ask wakes the store's object, so its caller asks only when
/// it needs the answer. It tries again under the sync token call's policy
/// (every-call-to-a-remote-runs-under-one-retry-policy).
pub async fn connected_hosts(
    origin: &Origin,
    token: &SyncToken,
    halt: &Halt,
) -> Result<ConnectedHostsAnswer, CallError> {
    connected_hosts_within(origin, token, halt, TRY_FOR, &Policy::default()).await
}

/// [`connected_hosts`] with each try's timeout set to `limit` and its policy
/// `policy`, so a test can use shorter ones.
pub(crate) async fn connected_hosts_within(
    origin: &Origin,
    token: &SyncToken,
    halt: &Halt,
    limit: Duration,
    policy: &Policy,
) -> Result<ConnectedHostsAnswer, CallError> {
    let authorization = format!("Bearer {}", token.token());
    let path = path_of(token)?;
    let fetch = Fetch::new(
        Call::ConnectedHosts,
        origin,
        &path,
        Some(&authorization),
        limit,
    )?;
    let read = |answered: &Answered| {
        fetched_status(answered)?;
        let answer: ConnectedHostsAnswer =
            serde_json::from_slice(answered.bytes()).map_err(|error| {
                Failure::Unreadable(format!(
                    "its 200 answer does not read as ConnectedHostsAnswer: {error}"
                ))
            })?;
        if answer.store == token.store() {
            Ok(answer)
        } else {
            Err(Failure::Unreadable(format!(
                "it gives the hosts of the store {}, and the ask was for {}",
                answer.store,
                token.store()
            )))
        }
    };
    fetched(fetch, read, halt, Some(policy)).await
}
