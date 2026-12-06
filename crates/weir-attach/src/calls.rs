//! The version 1 calls to the cloud's Worker: attach, sync token and forge
//! token. Each is an async call on its caller's tokio runtime, of one
//! thread or of several. The crate starts no runtime and no thread, and runs
//! no part of a call as a blocking task of its own
//! (weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy,
//! no-crate-keeps-state-or-outlives-its-call).
//!
//! Each call posts a JSON body to `<origin>/host/v1/<call>` through one
//! `reqwest` client built for that call and dropped with it. The client
//! follows no redirect, so a 3xx answer is read as any other status. It
//! takes no proxy, from the environment or the system, since the crate
//! reads no environment. It keeps no idle connection, so the task that
//! drives a connection on the caller's runtime ends with the call's last
//! answer and no connection outlives the call. Its TLS is rustls on ring
//! with webpki's roots, the provider and the roots of the store's socket
//! (weir-resident-builds-on-livestore-tokio-and-tokio-tungstenite), given
//! to the client whole for the call: the crate installs no process-wide
//! provider. A name is looked up by the client's resolver on the runtime's
//! blocking pool, which the try's limit and the halt abandon.
//!
//! Each try's request times out at `weir_bounded::TRY_FOR`
//! (no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit), and its
//! answer is read chunk by chunk to 64 KiB. The halt is read before each
//! try, and a halted call sends nothing; the try then runs against
//! [`Halt::wait`], so a halt set while the try is in flight ends it at once
//! (an-in-process-call-to-a-remote-reads-its-halt-before-its-try,
//! a-halt-can-be-awaited-on-tokios-notify).
//!
//! Each request body is checked against its version 1 schema before it is
//! sent, and each answer before it is read. No error contains a code, a
//! statement, a signature, a token or a header, and the crate prints
//! nothing.

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use reqwest::header::{HeaderValue, AUTHORIZATION, CONTENT_TYPE, RETRY_AFTER};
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
use crate::policy::LONGEST_WAIT;
use crate::statement::{attach_signature, sendable_code, statement, CallLabels};

/// The largest answer weir reads, in bytes.
const ANSWER_LIMIT: usize = 64 * 1024;

/// The statuses of a Worker, or an edge in front of it, that cannot answer
/// now: a call that holds a policy tries again after each, whatever its
/// body.
const BUSY: [u16; 4] = [429, 502, 503, 504];

/// Attaches the host to the cloud at `address`, using `code`, an attach
/// code that a member of the account obtained, the host's key and the
/// machine's name. Returns the attachment that the Worker answers, with
/// the cloud's origin. The caller writes it to `host.toml` after checking
/// that it may.
pub async fn attach(
    labels: &CallLabels,
    address: &str,
    code: &str,
    key: &HostKey,
    machine: &str,
    halt: &Halt,
) -> Result<Attachment, CallError> {
    attach_within(labels, address, code, key, machine, halt, TRY_FOR).await
}

/// [`attach`] with the request's timeout set to `limit`, so a test can
/// use a shorter one.
pub(crate) async fn attach_within(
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
    )
    .await?;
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
/// `origin` with the header `authorization` in one try that times out at
/// `limit` and ends at `halt`, and reads the answer after checking it
/// against the schema of `answer`.
pub(crate) async fn post<T: Serialize, A: DeserializeOwned>(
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
    let mut authorization = HeaderValue::from_str(authorization).map_err(|_| {
        CallError::Given(format!(
            "{}'s authorization cannot be sent in a header",
            call.words()
        ))
    })?;
    authorization.set_sensitive(true);
    let body = serde_json::to_vec(&request).map_err(|error| {
        CallError::Given(format!(
            "{}'s body cannot be written: {error}",
            call.words()
        ))
    })?;
    let client = client().map_err(failed)?;
    let sent = Sent {
        client: &client,
        call,
        origin,
        authorization: &authorization,
        body: &body,
        limit,
    };
    let answered = sent.try_once(halt).await.map_err(failed)?;
    read_answer(&answered, answer).map_err(failed)
}

/// The one `reqwest` client of a call: no redirect, no proxy, no idle
/// connection, and rustls on ring with webpki's roots, given whole.
fn client() -> Result<reqwest::Client, Failure> {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let roots = webpki_roots::TLS_SERVER_ROOTS
        .iter()
        .cloned()
        .collect::<rustls::RootCertStore>();
    let tls = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|_| Failure::Unreached("no TLS could be set up for the call".into()))?
        .with_root_certificates(roots)
        .with_no_client_auth();
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .no_proxy()
        .pool_max_idle_per_host(0)
        .tls_backend_preconfigured(tls)
        .build()
        .map_err(|_| Failure::Unreached("no HTTP client could be made for the call".into()))
}

/// One request of a call, as each of its tries sends it.
pub(crate) struct Sent<'a> {
    pub client: &'a reqwest::Client,
    pub call: Call,
    pub origin: &'a Origin,
    pub authorization: &'a HeaderValue,
    pub body: &'a [u8],
    pub limit: Duration,
}

/// What a try was answered: the status, the wait its `Retry-After` names,
/// and at most 64 KiB of the body, which is not read for a busy status.
pub(crate) struct Answered {
    pub status: u16,
    pub retry_after: Option<Duration>,
    pub bytes: Vec<u8>,
}

impl Sent<'_> {
    /// Sends the request once, unless `halt` is set, and runs the try
    /// against `halt`'s wait, so a halt in flight fails it `Halted`.
    pub(crate) async fn try_once(&self, halt: &Halt) -> Result<Answered, Failure> {
        if halt.halted() {
            return Err(Failure::Halted);
        }
        tokio::select! {
            biased;
            () = halt.wait() => Err(Failure::Halted),
            answered = self.send() => answered,
        }
    }

    /// Sends the request, its timeout `limit`, and reads the answer chunk
    /// by chunk, failing past 64 KiB.
    async fn send(&self) -> Result<Answered, Failure> {
        let url = format!("{}/host/v1/{}", self.origin.as_str(), self.call.path());
        let failure = |error: reqwest::Error| failure_of(&error, self.limit);
        let mut response = self
            .client
            .post(url)
            .header(AUTHORIZATION, self.authorization.clone())
            .header(CONTENT_TYPE, "application/json")
            .timeout(self.limit)
            .body(self.body.to_vec())
            .send()
            .await
            .map_err(failure)?;
        let status = response.status().as_u16();
        let retry_after = retry_after(
            response
                .headers()
                .get(RETRY_AFTER)
                .and_then(|value| value.to_str().ok()),
        );
        let mut bytes = Vec::new();
        if BUSY.contains(&status) {
            return Ok(Answered {
                status,
                retry_after,
                bytes,
            });
        }
        while let Some(chunk) = response.chunk().await.map_err(failure)? {
            if bytes.len() + chunk.len() > ANSWER_LIMIT {
                return Err(Failure::Unreadable(format!(
                    "its answer is longer than {} KiB",
                    ANSWER_LIMIT / 1024
                )));
            }
            bytes.extend_from_slice(&chunk);
        }
        Ok(Answered {
            status,
            retry_after,
            bytes,
        })
    }
}

/// A `reqwest` error as a [`Failure`], in words of weir's own that hold
/// no header and no URL: the kind of the I/O error under it, where one is.
fn failure_of(error: &reqwest::Error, limit: Duration) -> Failure {
    if error.is_timeout() {
        return Failure::Stopped { limit };
    }
    let mut io = None;
    let mut source = std::error::Error::source(error);
    while let Some(under) = source {
        if let Some(found) = under.downcast_ref::<std::io::Error>() {
            io = Some(found.kind());
            break;
        }
        source = under.source();
    }
    if error.is_connect() {
        return Failure::Unreached(match io {
            Some(kind) => format!("no connection was made: {kind}"),
            None => "no connection was made".into(),
        });
    }
    Failure::Unreached(match io {
        Some(kind) => format!("the connection failed: {kind}"),
        None => "the connection failed before an answer".into(),
    })
}

/// The wait an answer's `Retry-After` names: a value in whole seconds,
/// once the spaces around it are trimmed, gives that wait. Any other value
/// gives none, as no header does: an HTTP date, which would compare the
/// cloud's clock with the host's, a fraction, a sign, or a number past
/// `u64`. The cloud's Worker and its edge send seconds.
pub(crate) fn retry_after(value: Option<&str>) -> Option<Duration> {
    let value = value?.trim();
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse::<u64>().ok().map(Duration::from_secs)
}

/// Reads the answer: a busy status fails `Busy`, naming the wait the cloud
/// asked for where it is past the policy's bound; a 200 answer is checked
/// against the schema of `answer` and parsed; any other status is read as
/// the Worker's refusal.
fn read_answer<A: DeserializeOwned>(answered: &Answered, answer: Body) -> Result<A, Failure> {
    let status = answered.status;
    if BUSY.contains(&status) {
        return Err(Failure::Busy {
            status,
            wait: answered.retry_after.filter(|wait| *wait > LONGEST_WAIT),
        });
    }
    let value: Option<Value> = serde_json::from_slice(&answered.bytes).ok();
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
pub(crate) async fn ask_sync_token(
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
    .await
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
pub(crate) async fn ask_forge_token(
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
    )
    .await?;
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
