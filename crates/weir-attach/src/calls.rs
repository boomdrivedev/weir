//! The version 1 calls to the cloud's Worker: attach, sync token and forge
//! token. Each is a single HTTP request.
//!
//! Each call posts a JSON body to `<origin>/host/v1/<call>` through a
//! `ureq` agent built for that call. The agent's overall timeout is
//! `weir_bounded::TRY_FOR`
//! (no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit). It
//! follows no redirect, treats a status other than 200 as an answer to
//! read rather than an error, reads at most 64 KiB, and ignores proxy
//! settings in the environment, since the crate reads no environment. A
//! call is attempted once and never retried here; a tool that wants a retry
//! uses its own backoff.
//!
//! The halt is checked before the request, and a halted call sends
//! nothing. A request already in flight runs until its timeout, not until
//! the halt: the call starts no process, so there is no process group to
//! end, and watching the halt during a blocking read would need a thread or
//! a runtime of the crate's own
//! (an-in-process-call-to-a-remote-reads-its-halt-before-its-try). `ureq`
//! resolves the host name on a short-lived thread within the same timeout,
//! so a name lookup that hangs is also stopped at the limit.
//!
//! Each request body is checked against its version 1 schema before it is
//! sent, and each answer before it is read. No error contains a code, a
//! statement, a signature or a token, and the crate prints nothing.

use std::fmt;
use std::time::Duration;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_bounded::{Halt, TRY_FOR};

use crate::attachment::{Attachment, Drive};
use crate::bodies::{check, v1, Body};
use crate::error::{Call, CallError, Failure};
use crate::key::HostKey;
use crate::origin::Origin;
use crate::statement::{attach_signature, sendable_code, statement, CallLabels};

/// The largest answer weir reads, in bytes.
const ANSWER_LIMIT: u64 = 64 * 1024;

/// Attaches the host to the cloud at `address`, using `code`, an attach
/// code that a member of the account obtained, the host's key and the
/// machine's name. Returns the attachment that the Worker answers, with
/// the cloud's origin. The caller writes it to `host.toml` after checking
/// that it may.
pub fn attach(
    labels: &CallLabels,
    address: &str,
    code: &str,
    key: &HostKey,
    machine: &str,
    halt: &Halt,
) -> Result<Attachment, CallError> {
    attach_within(labels, address, code, key, machine, halt, TRY_FOR)
}

/// [`attach`] with the request's timeout set to `limit`, so a test can
/// use a shorter one.
pub(crate) fn attach_within(
    labels: &CallLabels,
    address: &str,
    code: &str,
    key: &HostKey,
    machine: &str,
    halt: &Halt,
    limit: Duration,
) -> Result<Attachment, CallError> {
    let origin =
        Origin::of_address(address).map_err(|error| CallError::Given(error.to_string()))?;
    sendable_code(code)?;
    let request = v1::AttachRequest {
        key: URL_SAFE_NO_PAD.encode(key.public()),
        machine: machine.to_string(),
        signature: attach_signature(labels, key, origin.as_str(), code),
    };
    let answer: v1::AttachAnswer = post(
        Call::Attach,
        &origin,
        &format!("Bearer {code}"),
        (Body::AttachRequest, &request),
        Body::AttachAnswer,
        halt,
        limit,
    )?;
    let id = key.id();
    if answer.host != id {
        return Err(CallError::failed(
            Call::Attach,
            origin.as_str(),
            Failure::Unreadable(format!(
                "it names the host {}, and the key sent is the host {id}",
                answer.host
            )),
        ));
    }
    Ok(Attachment {
        host_id: answer.host,
        account_id: answer.account,
        cloud_origin: origin,
        drives: answer
            .drives
            .into_iter()
            .map(|drive| Drive {
                id: drive.id,
                name: drive.name,
            })
            .collect(),
        tools: toml::Table::new(),
    })
}

/// Checks `request` against its body's schema, posts it as `call` to
/// `origin` with the header `authorization` in a single request that times
/// out at `limit`, and reads the answer after checking it against the
/// schema of `answer`.
pub(crate) fn post<T: Serialize, A: DeserializeOwned>(
    call: Call,
    origin: &Origin,
    authorization: &str,
    (body, request): (Body, &T),
    answer: Body,
    halt: &Halt,
    limit: Duration,
) -> Result<A, CallError> {
    let failed = |failure| CallError::failed(call, origin.as_str(), failure);
    let request = serde_json::to_value(request).map_err(|error| {
        CallError::Given(format!(
            "{}'s body cannot be written: {error}",
            call.words()
        ))
    })?;
    check(body, &request).map_err(|why| {
        CallError::Given(format!(
            "{}'s body is refused before it is sent: {why}",
            call.words()
        ))
    })?;
    if halt.halted() {
        return Err(failed(Failure::Halted));
    }
    let (status, bytes) = try_once(call, origin, authorization, &request, limit).map_err(failed)?;
    read_answer(status, &bytes, answer).map_err(failed)
}

/// Sends `call` once and returns the status and at most 64 KiB of the
/// answer.
fn try_once(
    call: Call,
    origin: &Origin,
    authorization: &str,
    request: &Value,
    limit: Duration,
) -> Result<(u16, Vec<u8>), Failure> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(limit))
        .max_redirects(0)
        .max_redirects_will_error(false)
        .http_status_as_error(false)
        .proxy(None)
        .build()
        .into();
    let url = format!("{}/host/v1/{}", origin.as_str(), call.path());
    let body =
        serde_json::to_vec(request).map_err(|error| Failure::Unreadable(error.to_string()))?;
    let failure = |error: ureq::Error| failure_of(error, limit);
    let mut response = agent
        .post(&url)
        .header("authorization", authorization)
        .header("content-type", "application/json")
        .send(&body[..])
        .map_err(failure)?;
    let status = response.status().as_u16();
    let bytes = response
        .body_mut()
        .with_config()
        .limit(ANSWER_LIMIT)
        .read_to_vec()
        .map_err(failure)?;
    Ok((status, bytes))
}

/// Converts a `ureq` error into a [`Failure`] whose message contains no
/// header.
fn failure_of(error: ureq::Error, limit: Duration) -> Failure {
    match error {
        ureq::Error::Timeout(_) => Failure::Stopped { limit },
        ureq::Error::BodyExceedsLimit(_) => Failure::Unreadable(format!(
            "its answer is longer than {} KiB",
            ANSWER_LIMIT / 1024
        )),
        ureq::Error::ConnectionFailed => Failure::Unreached("no connection was made".into()),
        ureq::Error::HostNotFound => Failure::Unreached("the host's name was not found".into()),
        ureq::Error::Io(error) => {
            Failure::Unreached(format!("the connection failed: {}", error.kind()))
        }
        other => Failure::Unreached(other.to_string()),
    }
}

/// Reads the answer: a 200 answer is checked against the schema of
/// `answer` and parsed; any other status is read as the Worker's refusal.
fn read_answer<A: DeserializeOwned>(status: u16, bytes: &[u8], answer: Body) -> Result<A, Failure> {
    let value: Option<Value> = serde_json::from_slice(bytes).ok();
    if status != 200 {
        let refusal = value
            .filter(|value| check(Body::Refusal, value).is_ok())
            .and_then(|value| serde_json::from_value::<v1::Refusal>(value).ok());
        return Err(match refusal {
            Some(refusal) => Failure::Refused {
                status,
                refused: refused_name(&refusal.refused),
                words: refusal.words,
            },
            None => Failure::Unreadable(format!("it answered {status} with no refusal")),
        });
    }
    let value = value.ok_or_else(|| Failure::Unreadable("its 200 answer is not JSON".into()))?;
    check(answer, &value).map_err(Failure::Unreadable)?;
    serde_json::from_value(value).map_err(|error| {
        Failure::Unreadable(format!(
            "its 200 answer does not read as {}: {error}",
            answer.name()
        ))
    })
}

/// The name of the check that refused the call, as the Worker spells it.
fn refused_name(refused: &v1::RefusalRefused) -> String {
    serde_json::to_value(refused)
        .ok()
        .and_then(|value| value.as_str().map(str::to_string))
        .unwrap_or_default()
}

/// Asks the Worker at `origin` for a sync token for the store `store_id`,
/// signing a fresh statement with `key` at `time`, in whole Unix seconds.
pub(crate) fn ask_sync_token(
    labels: &CallLabels,
    origin: &Origin,
    key: &HostKey,
    store_id: &str,
    time: i64,
    halt: &Halt,
    limit: Duration,
) -> Result<v1::SyncTokenAnswer, CallError> {
    let call = Call::SyncToken;
    let header = statement(
        labels,
        key,
        origin.as_str(),
        time,
        call,
        "store id",
        store_id,
    )?;
    let request = v1::SyncTokenRequest {
        store: store_id.to_string(),
    };
    post(
        call,
        origin,
        &header,
        (Body::SyncTokenRequest, &request),
        Body::SyncTokenAnswer,
        halt,
        limit,
    )
}

/// A forge token for one repository. The caller uses it for one call to
/// the forge, and weir never stores it. Its debug output shows the
/// repository and the expiry, never the token.
#[derive(Clone, PartialEq, Eq)]
pub struct ForgeToken {
    repository: String,
    token: String,
    ends: OffsetDateTime,
}

impl ForgeToken {
    /// The repository, `owner/name`, as the Worker spelled it.
    pub fn repository(&self) -> &str {
        &self.repository
    }

    /// The token itself, which is a secret.
    pub fn token(&self) -> &str {
        &self.token
    }

    /// When the token expires, as the forge reported it.
    pub fn ends(&self) -> OffsetDateTime {
        self.ends
    }
}

impl fmt::Debug for ForgeToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ForgeToken")
            .field("repository", &self.repository)
            .field("ends", &self.ends)
            .finish_non_exhaustive()
    }
}

/// Asks the Worker at `origin` for a forge token for `repository`, an
/// `owner/name`, signing a fresh statement with `key` at `time`.
pub(crate) fn ask_forge_token(
    labels: &CallLabels,
    origin: &Origin,
    key: &HostKey,
    repository: &str,
    time: i64,
    halt: &Halt,
    limit: Duration,
) -> Result<ForgeToken, CallError> {
    let call = Call::ForgeToken;
    let header = statement(
        labels,
        key,
        origin.as_str(),
        time,
        call,
        "repository",
        repository,
    )?;
    let request = v1::ForgeTokenRequest {
        repository: repository.to_string().into(),
    };
    let answer: v1::ForgeTokenAnswer = post(
        call,
        origin,
        &header,
        (Body::ForgeTokenRequest, &request),
        Body::ForgeTokenAnswer,
        halt,
        limit,
    )?;
    let failed = |why: String| CallError::failed(call, origin.as_str(), Failure::Unreadable(why));
    if !answer.repository.eq_ignore_ascii_case(repository) {
        return Err(failed(format!(
            "it names the repository {}, and the ask was for {repository}",
            answer.repository.as_str()
        )));
    }
    let ends = OffsetDateTime::parse(&answer.expires_at, &Rfc3339).map_err(|_| {
        failed(format!(
            "its end, `{}`, is not in RFC 3339",
            answer.expires_at.as_str()
        ))
    })?;
    Ok(ForgeToken {
        repository: answer.repository.0,
        token: answer.token,
        ends,
    })
}
