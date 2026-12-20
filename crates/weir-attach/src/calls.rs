//! The six version 4 calls to the cloud's Worker: attach, sync token,
//! forge token, file uploads, file downloads and the follow's read of
//! releases. Each is an async call on its caller's tokio runtime, of one
//! thread or of several. The crate starts no runtime and no thread, and
//! runs no part of a call as a blocking task of its own
//! (weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy,
//! no-crate-keeps-state-or-outlives-its-call).
//!
//! Each call posts a JSON body to `<origin>/host/v<N>/<call>`, `<N>` the
//! version of the calls that `bodies::VERSION` gives, 4, the newest, whose
//! bodies alone the crate sends and reads
//! (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format).
//! The statement keeps its form, `<word>.v1 <name>`, at every version of
//! the calls, and the socket's upgrade keeps `/host/v1/connect`. Each call
//! goes through one `reqwest` client built for that call and dropped with
//! it. The client follows no
//! redirect, so a 3xx answer is read as any other status. It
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
//! try, and a halted call sends nothing more; the call then runs against
//! [`Halt::wait`], so a halt set while a try is in flight, or while the
//! call waits between two, ends it at once
//! (an-in-process-call-to-a-remote-reads-its-halt-before-its-try,
//! a-halt-can-be-awaited-on-tokios-notify).
//!
//! The sync token, forge token, file uploads and file downloads calls and
//! the follow's read try again under one policy, `backon`'s exponential
//! backoff with jitter, slept on tokio
//! (weirs-retry-policy-is-the-familys-backon,
//! every-call-to-a-remote-runs-under-one-retry-policy,
//! an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff). They
//! try again after a try that reached no Worker, a try stopped at its
//! limit, and an answer of 429, 502, 503 or 504, whatever its body: the
//! follow's read so tries again while the followed drive's releases are
//! behind, 503, and while the cloud cannot reach the repository's forge,
//! 502. Each try of a token call or of the follow's read signs a statement
//! of its own, with a fresh nonce, at the caller's time with the time the
//! call has run added on tokio's clock, since the cloud takes each nonce
//! once
//! (a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach).
//! Each try of the file uploads and file downloads calls sends the same
//! sync token, since the cloud takes the token again and keeps no nonce for
//! the ask.
//! A wait is the larger of the policy's draw and the answer's
//! `Retry-After`, in whole seconds; a `Retry-After` past thirty seconds ends
//! the call at once. Any other answer ends the call at once: a refusal of
//! the host, its key, its statement or its drive is never tried again. The
//! attach makes one try, since its code works once and a person runs the
//! attach again.
//!
//! The file uploads and file downloads calls sign no statement: each is
//! made on a store's sync token, sent as `Authorization: Bearer <token>`,
//! the token its caller holds
//! (a-store-syncs-with-its-object-while-host-toml-names-its-drive). The
//! file uploads call asks for the uploads of the store's files and reads
//! them; it sends no file's bytes and makes no request to an upload's URL.
//! The file downloads call asks for the downloads of the store's files and
//! reads them; it fetches no file's bytes and makes no request to a
//! download's URL
//! (files-go-to-r2-by-presigned-url-and-logs-stay-on-the-host, the
//! cloud's).
//!
//! Each request body is checked against its version 4 schema before it is
//! sent, and each answer before it is read
//! (each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published). No error
//! contains a code, a statement, a signature, a token, a header, an
//! upload's URL or a download's URL, and the crate prints nothing
//! (no-record-of-weirs-holds-a-secret).

use std::fmt;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use backon::Retryable;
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
use crate::bodies::{check, v4, Body, VERSION};
use crate::downloads::FileDownloads;
use crate::error::{Call, CallError, Failure};
use crate::files::StoreFile;
use crate::follows::FollowReleases;
use crate::key::HostKey;
use crate::origin::Origin;
use crate::policy::{Policy, LONGEST_WAIT};
use crate::statement::{attach_signature, sendable_code, statement, CallLabels};
use crate::tokens::SyncToken;
use crate::uploads::FileUploads;
use crate::{downloads, uploads};

/// The largest answer weir reads, in bytes.
const ANSWER_LIMIT: usize = 64 * 1024;

/// The statuses of a Worker, or an edge in front of it, that cannot answer
/// now: a call that holds a policy tries again after each, whatever its
/// body.
const BUSY: [u16; 4] = [429, 502, 503, 504];

/// Attaches the host to the cloud at `address`, using `code`, an attach
/// code that a member of the account obtained, the host's key and the
/// machine's name. Returns the attachment that the Worker answers, with
/// the cloud's origin, each drive with the stores that the cloud keeps for
/// it and none where it keeps none: those stores alone of the drive sync
/// (a-store-syncs-with-its-object-while-host-toml-names-its-drive). The
/// caller writes it to `host.toml` after checking that it may.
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
    let request = v4::AttachRequest {
        key: URL_SAFE_NO_PAD.encode(key.public()),
        machine: machine.to_string(),
        signature: attach_signature(labels, key, origin.as_str(), code),
    };
    let id = key.id();
    let authorization = format!("Bearer {code}");
    let answer = asked(
        Ask::new(
            Call::Attach,
            &origin,
            (Body::AttachRequest, &request),
            limit,
        )?,
        |_| Ok(authorization.clone()),
        |answer: v4::AttachAnswer| {
            if answer.host == id {
                Ok(answer)
            } else {
                Err(format!(
                    "it names the host {}, and the key sent is the host {id}",
                    answer.host
                ))
            }
        },
        halt,
        None,
    )
    .await?;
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
                // Each store that the cloud keeps for the drive, in the
                // answer's order, and none where it lists none: host.toml
                // names them as the cloud wrote them at the attach
                // (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
                stores: drive.stores.into_iter().map(|store| store.0).collect(),
            })
            .collect(),
        tools: toml::Table::new(),
    })
}

/// One call's request, ready for its tries: its body checked against its
/// schema, and the one client that sends each try.
pub(crate) struct Ask<'a> {
    client: reqwest::Client,
    call: Call,
    origin: &'a Origin,
    body: Vec<u8>,
    limit: Duration,
}

/// Why a try did not give the call its answer.
enum Missed {
    /// Something the caller gave was refused before the try was sent.
    Given(CallError),
    /// The try failed, its answer naming the wait `retry_after`.
    Failed {
        failure: Failure,
        retry_after: Option<Duration>,
    },
}

impl Missed {
    /// Whether the policy tries the call again after this try: one that
    /// reached no Worker, one stopped at its limit, and a busy answer that
    /// asked for no wait past the policy's bound.
    fn tried_again(&self) -> bool {
        matches!(
            self,
            Missed::Failed {
                failure: Failure::Unreached(_)
                    | Failure::Stopped { .. }
                    | Failure::Busy { wait: None, .. },
                ..
            }
        )
    }

    /// The wait the try's answer named in `Retry-After`.
    fn retry_after(&self) -> Option<Duration> {
        match self {
            Missed::Failed { retry_after, .. } => *retry_after,
            Missed::Given(_) => None,
        }
    }
}

impl From<Failure> for Missed {
    fn from(failure: Failure) -> Missed {
        Missed::Failed {
            failure,
            retry_after: None,
        }
    }
}

/// Asks `ask` of the Worker, and reads its answer with `read`. Each try
/// reads `halt`, then sends the `authorization` it is given for the whole
/// seconds the call has run, measured on tokio's clock. With no policy the
/// call makes one try; under `policy` it tries again as the policy's
/// backoff draws, each wait the larger of the draw and the answer's
/// `Retry-After`. The whole call runs against `halt`'s wait.
pub(crate) async fn asked<A: DeserializeOwned, R>(
    ask: Ask<'_>,
    authorization: impl Fn(i64) -> Result<String, CallError> + Sync,
    read: impl Fn(A) -> Result<R, String> + Sync,
    halt: &Halt,
    policy: Option<&Policy>,
) -> Result<R, CallError> {
    let began = tokio::time::Instant::now();
    let sent = AtomicUsize::new(0);
    let (ask, sent, authorization, read) = (&ask, &sent, &authorization, &read);
    let tried = move || async move {
        if halt.halted() {
            return Err(Missed::from(Failure::Halted));
        }
        let run = i64::try_from(began.elapsed().as_secs()).unwrap_or(i64::MAX);
        let header = sendable(ask.call, &authorization(run).map_err(Missed::Given)?)
            .map_err(Missed::Given)?;
        sent.fetch_add(1, Ordering::SeqCst);
        ask.try_once(&header, read).await
    };
    let ended = match policy {
        None => {
            tokio::select! {
                biased;
                () = halt.wait() => Err(Missed::from(Failure::Halted)),
                ended = tried() => ended,
            }
        }
        Some(policy) => {
            let retried = tried
                .retry(policy.backoff())
                .sleep(tokio::time::sleep)
                .when(Missed::tried_again)
                .adjust(|missed, drawn| {
                    drawn.map(|drawn| drawn.max(missed.retry_after().unwrap_or_default()))
                });
            tokio::select! {
                biased;
                () = halt.wait() => Err(Missed::from(Failure::Halted)),
                ended = retried => ended,
            }
        }
    };
    ended.map_err(|missed| match missed {
        Missed::Given(error) => error,
        Missed::Failed { failure, .. } => ask.failed(failure).after(sent.load(Ordering::SeqCst)),
    })
}

/// The body of `call`'s answer.
fn answer_of(call: Call) -> Body {
    match call {
        Call::Attach => Body::AttachAnswer,
        Call::SyncToken => Body::SyncTokenAnswer,
        Call::ForgeToken => Body::ForgeTokenAnswer,
        Call::FileUploads => Body::FileUploadsAnswer,
        Call::FileDownloads => Body::FileDownloadsAnswer,
        Call::FollowReleases => Body::FollowReleasesAnswer,
    }
}

/// `authorization` as a header's value, marked sensitive so no debug
/// output shows it.
fn sendable(call: Call, authorization: &str) -> Result<HeaderValue, CallError> {
    let mut header = HeaderValue::from_str(authorization).map_err(|_| {
        CallError::Given(format!(
            "{}'s authorization cannot be sent in a header",
            call.words()
        ))
    })?;
    header.set_sensitive(true);
    Ok(header)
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

/// What a try was answered: the status, the wait its `Retry-After` names,
/// and at most 64 KiB of the body, which is not read for a busy status.
struct Answered {
    status: u16,
    retry_after: Option<Duration>,
    bytes: Vec<u8>,
}

impl<'a> Ask<'a> {
    /// `call` to `origin` with `request`, checked against the schema of
    /// `body`, each try's request timed out at `limit`.
    pub(crate) fn new<T: Serialize>(
        call: Call,
        origin: &'a Origin,
        (body, request): (Body, &T),
        limit: Duration,
    ) -> Result<Ask<'a>, CallError> {
        let unwritten = |error: serde_json::Error| {
            CallError::Given(format!(
                "{}'s body cannot be written: {error}",
                call.words()
            ))
        };
        let request = serde_json::to_value(request).map_err(unwritten)?;
        check(body, &request).map_err(|why| {
            CallError::Given(format!(
                "{}'s body is refused before it is sent: {why}",
                call.words()
            ))
        })?;
        let body = serde_json::to_vec(&request).map_err(unwritten)?;
        let client =
            client().map_err(|failure| CallError::failed(call, origin.as_str(), failure))?;
        Ok(Ask {
            client,
            call,
            origin,
            body,
            limit,
        })
    }

    /// The call's failure `failure`, on its one try.
    fn failed(&self, failure: Failure) -> CallError {
        CallError::failed(self.call, self.origin.as_str(), failure)
    }

    /// Sends one try with `authorization`, and reads its answer, checked
    /// against the schema of `A`'s body, with `read`.
    async fn try_once<A: DeserializeOwned, R>(
        &self,
        authorization: &HeaderValue,
        read: &impl Fn(A) -> Result<R, String>,
    ) -> Result<R, Missed> {
        let answered = self.send(authorization).await?;
        let answer =
            read_answer(&answered, answer_of(self.call)).map_err(|failure| Missed::Failed {
                failure,
                retry_after: answered.retry_after,
            })?;
        read(answer).map_err(|why| Missed::from(Failure::Unreadable(why)))
    }

    /// Sends the request, its timeout `limit`, and reads the answer chunk
    /// by chunk, failing past 64 KiB.
    async fn send(&self, authorization: &HeaderValue) -> Result<Answered, Failure> {
        let url = format!(
            "{}/host/v{VERSION}/{}",
            self.origin.as_str(),
            self.call.path()
        );
        let failure = |error: reqwest::Error| failure_of(&error, self.limit);
        let mut response = self
            .client
            .post(url)
            .header(AUTHORIZATION, authorization.clone())
            .header(CONTENT_TYPE, "application/json")
            .timeout(self.limit)
            .body(self.body.clone())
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
            .and_then(|value| serde_json::from_value::<v4::Refusal>(value).ok());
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
fn refused_name(refused: &v4::RefusalRefused) -> String {
    serde_json::to_value(refused)
        .ok()
        .and_then(|value| value.as_str().map(str::to_string))
        .unwrap_or_default()
}

/// Asks the Worker at `origin` for a sync token for the store `store_id`
/// under `policy`, each try signing a fresh statement with `key` at `time`,
/// in whole Unix seconds, with the time the call has run added, and
/// timed out at `limit`.
pub(crate) async fn ask_sync_token(
    labels: &CallLabels,
    origin: &Origin,
    key: &HostKey,
    store_id: &str,
    time: i64,
    halt: &Halt,
    limit: Duration,
    policy: &Policy,
) -> Result<SyncToken, CallError> {
    let call = Call::SyncToken;
    let request = v4::SyncTokenRequest {
        store: store_id.to_string(),
    };
    asked(
        Ask::new(call, origin, (Body::SyncTokenRequest, &request), limit)?,
        |run| {
            statement(
                labels,
                key,
                origin.as_str(),
                time.saturating_add(run),
                call,
                &[("store id", store_id)],
            )
        },
        |answer: v4::SyncTokenAnswer| SyncToken::of_answer(answer, store_id),
        halt,
        Some(policy),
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
/// `owner/name`, under `policy`, each try signing a fresh statement with
/// `key` at `time` with the time the call has run added, and timed out at
/// `limit`.
pub(crate) async fn ask_forge_token(
    labels: &CallLabels,
    origin: &Origin,
    key: &HostKey,
    repository: &str,
    time: i64,
    halt: &Halt,
    limit: Duration,
    policy: &Policy,
) -> Result<ForgeToken, CallError> {
    let call = Call::ForgeToken;
    let request = v4::ForgeTokenRequest {
        repository: repository.to_string().into(),
    };
    asked(
        Ask::new(call, origin, (Body::ForgeTokenRequest, &request), limit)?,
        |run| {
            statement(
                labels,
                key,
                origin.as_str(),
                time.saturating_add(run),
                call,
                &[("repository", repository)],
            )
        },
        |answer: v4::ForgeTokenAnswer| forge_token_of(answer, repository),
        halt,
        Some(policy),
    )
    .await
}

/// The token in the Worker's answer to an ask for `repository`. Refused if
/// the answer names another repository or its expiry does not parse.
fn forge_token_of(answer: v4::ForgeTokenAnswer, repository: &str) -> Result<ForgeToken, String> {
    if !answer.repository.eq_ignore_ascii_case(repository) {
        return Err(format!(
            "it names the repository {}, and the ask was for {repository}",
            answer.repository.as_str()
        ));
    }
    let ends = OffsetDateTime::parse(&answer.expires_at, &Rfc3339).map_err(|_| {
        format!(
            "its end, `{}`, is not in RFC 3339",
            answer.expires_at.as_str()
        )
    })?;
    Ok(ForgeToken {
        repository: answer.repository.0,
        token: answer.token,
        ends,
    })
}

/// Asks the Worker at `origin` for the uploads of `files`, each a file of
/// the store that `token` is for, under `policy`, each try sending
/// `Authorization: Bearer <token>` and timed out at `limit`. The ask signs
/// no statement, and its body is checked against its schema before any
/// try.
pub(crate) async fn ask_file_uploads(
    origin: &Origin,
    token: &SyncToken,
    files: &[StoreFile],
    halt: &Halt,
    limit: Duration,
    policy: &Policy,
) -> Result<FileUploads, CallError> {
    let call = Call::FileUploads;
    let request = uploads::request(token.store(), files)?;
    let authorization = format!("Bearer {}", token.token());
    asked(
        Ask::new(call, origin, (Body::FileUploadsRequest, &request), limit)?,
        |_| Ok(authorization.clone()),
        |answer: v4::FileUploadsAnswer| FileUploads::of_answer(answer, token.store(), files),
        halt,
        Some(policy),
    )
    .await
}

/// Asks the Worker at `origin` for the downloads of `files`, each a file of
/// the store that `token` is for, under `policy`, each try sending
/// `Authorization: Bearer <token>` and timed out at `limit`. The ask signs
/// no statement, and its body is checked against its schema before any
/// try.
pub(crate) async fn ask_file_downloads(
    origin: &Origin,
    token: &SyncToken,
    files: &[StoreFile],
    halt: &Halt,
    limit: Duration,
    policy: &Policy,
) -> Result<FileDownloads, CallError> {
    let call = Call::FileDownloads;
    let request = downloads::request(token.store(), files)?;
    let authorization = format!("Bearer {}", token.token());
    asked(
        Ask::new(call, origin, (Body::FileDownloadsRequest, &request), limit)?,
        |_| Ok(authorization.clone()),
        |answer: v4::FileDownloadsAnswer| FileDownloads::of_answer(answer, token.store(), files),
        halt,
        Some(policy),
    )
    .await
}

/// Asks the Worker at `origin` for the releases of `repository`, an
/// `owner/name`, that the follow `follow` of the drive `drive` reads, under
/// `policy`, each try signing a statement of its own with `key` over the
/// drive, the follow and the repository, at `time` with the time the call
/// has run added, and timed out at `limit`. The request is held to its
/// schema before any try, and the answer is given whole, no move checked.
pub(crate) async fn ask_follow_releases(
    labels: &CallLabels,
    origin: &Origin,
    key: &HostKey,
    drive: &str,
    follow: &str,
    repository: &str,
    time: i64,
    halt: &Halt,
    limit: Duration,
    policy: &Policy,
) -> Result<FollowReleases, CallError> {
    let call = Call::FollowReleases;
    let request = v4::FollowReleasesRequest {
        drive: drive.to_string().into(),
        follow: follow.to_string().into(),
        repository: repository.to_string().into(),
    };
    asked(
        Ask::new(call, origin, (Body::FollowReleasesRequest, &request), limit)?,
        |run| {
            statement(
                labels,
                key,
                origin.as_str(),
                time.saturating_add(run),
                call,
                &[
                    ("drive", drive),
                    ("follow", follow),
                    ("repository", repository),
                ],
            )
        },
        |answer: v4::FollowReleasesAnswer| FollowReleases::of_answer(answer, repository),
        halt,
        Some(policy),
    )
    .await
}
