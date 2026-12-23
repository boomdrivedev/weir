//! A connection to a resident: one JSON object on each line, each line
//! bounded in its length and in its time, with a process of the resident's
//! own user at the other end (residents-speak-json-lines-over-a-unix-socket,
//! no-wait-on-another-tool-holds-a-resident-past-its-bounds).

use std::fmt;
use std::io;
use std::time::Duration;

use futures::{SinkExt, StreamExt};
use serde::Serialize;
use serde_json::Value;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::UnixStream;
use tokio::time::timeout;
use tokio_util::codec::{Encoder, Framed, LinesCodec, LinesCodecError};
use tokio_util::sync::CancellationToken;

use super::wire::{CallerHello, Code, Line, Refusal, Unread};

/// The longest line that a caller may send, in bytes.
pub const LONGEST_LINE: usize = 16 * 1024 * 1024;

/// How long a caller has to send its hello.
pub const HELLO_WITHIN: Duration = Duration::from_secs(60);

/// How long a caller has to take one line.
pub const TAKEN_WITHIN: Duration = Duration::from_secs(60);

/// The user that this process runs as, whose processes alone it answers.
pub(crate) fn own_user() -> u32 {
    nix::unistd::geteuid().as_raw()
}

/// A connection of a caller. It ends when it is dropped, and gives and
/// takes nothing more once a line did not read, once the caller did not
/// take a line in time, or once the caller is gone.
pub struct Connection<S = UnixStream> {
    lines: Framed<S, LinesCodec>,
    /// The caller's process id, where the operating system gives it.
    pid: Option<u32>,
    /// A line that came while an answer was being given: the next ask.
    kept: Option<Value>,
    /// Whether the refusal that ends the connection waits to go.
    refusing: bool,
    ended: bool,
}

impl<S> fmt::Debug for Connection<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The lines can hold an argument's value.
        f.debug_struct("Connection")
            .field("pid", &self.pid)
            .field("ended", &self.ended)
            .finish_non_exhaustive()
    }
}

impl Connection {
    /// The connection of `stream`, which the tool took on a socket of its
    /// own. It fails, and the stream closes with nothing read or written,
    /// where the process at its other end is of another user than this
    /// process, or of a user that the operating system does not give.
    pub fn new(stream: UnixStream) -> io::Result<Connection> {
        Connection::of_user(stream, own_user())
    }

    /// The connection of `stream`, where the process at its other end is of
    /// `user`.
    pub(crate) fn of_user(stream: UnixStream, user: u32) -> io::Result<Connection> {
        let peer = stream.peer_cred()?;
        if peer.uid() != user {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "the process at the other end is another user's",
            ));
        }
        let pid = peer.pid().and_then(|pid| u32::try_from(pid).ok());
        Ok(Connection::over(stream, pid))
    }
}

impl<S: AsyncRead + AsyncWrite + Unpin> Connection<S> {
    /// The connection over `stream`, whose user is checked, to the process
    /// `pid`.
    pub(crate) fn over(stream: S, pid: Option<u32>) -> Connection<S> {
        Connection {
            lines: Framed::new(stream, LinesCodec::new_with_max_length(LONGEST_LINE)),
            pid,
            kept: None,
            refusing: false,
            ended: false,
        }
    }

    /// The caller's process id, where the operating system gives it.
    pub fn pid(&self) -> Option<u32> {
        self.pid
    }

    /// The caller's next line, a JSON object, or none once the connection
    /// has ended. A line that is no JSON object, or is longer than
    /// [`LONGEST_LINE`], is refused with [`Code::Unread`] and ends the
    /// connection. It waits without a limit, and a call that is dropped
    /// before it returns loses no line.
    pub async fn next(&mut self) -> Option<Value> {
        if let Some(kept) = self.kept.take() {
            return Some(kept);
        }
        loop {
            if self.refusing {
                let _ = self.flush().await;
                self.ended = true;
            }
            if self.ended {
                return None;
            }
            match self.lines.next().await {
                Some(Ok(line)) => match serde_json::from_str(&line) {
                    Ok(line @ Value::Object(_)) => return Some(line),
                    _ => self.refuse_last("the line is not a JSON object".to_string()),
                },
                Some(Err(LinesCodecError::MaxLineLengthExceeded)) => {
                    self.refuse_last(format!("the line is longer than {LONGEST_LINE} bytes"));
                }
                Some(Err(LinesCodecError::Io(error)))
                    if error.kind() == io::ErrorKind::InvalidData =>
                {
                    self.refuse_last("the line is not UTF-8".to_string());
                }
                Some(Err(LinesCodecError::Io(_))) | None => self.ended = true,
            }
        }
    }

    /// Writes `line` as one line, within [`TAKEN_WITHIN`]. Where the caller
    /// does not take it in that time, or is gone, it fails and the
    /// connection has ended.
    pub async fn write<T: Serialize + Sync + ?Sized>(&mut self, line: &T) -> io::Result<()> {
        self.queue(line)?;
        self.flush().await
    }

    /// Writes `line` as [`Connection::write`] does, and, once `stop` is
    /// cancelled, for at most `grace` more. A line that goes at once goes
    /// after a stop too.
    pub(crate) async fn send<T: Serialize + Sync + ?Sized>(
        &mut self,
        line: &T,
        stop: &CancellationToken,
        grace: Duration,
    ) -> io::Result<()> {
        self.queue(line)?;
        let sent = tokio::select! {
            biased;
            sent = self.flush() => Some(sent),
            () = past(stop, grace) => None,
        };
        sent.unwrap_or_else(|| {
            self.ended = true;
            Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "the resident stopped before the caller took the line",
            ))
        })
    }

    /// The caller's hello, its first line, or none where the connection
    /// ended: it sent none within [`HELLO_WITHIN`], or its first line is
    /// not one, which is refused.
    pub(crate) async fn hello(&mut self) -> Option<CallerHello> {
        let Ok(line) = timeout(HELLO_WITHIN, self.next()).await else {
            self.ended = true;
            return None;
        };
        match CallerHello::read(&line?) {
            Ok(hello) => Some(hello),
            Err(Unread { why }) => {
                self.refuse_last(why);
                self.next().await;
                None
            }
        }
    }

    /// Whether a line waits as the next ask.
    pub(crate) fn has_kept(&self) -> bool {
        self.kept.is_some()
    }

    /// Keeps `line`, which came while an answer was being given, as the
    /// next that [`Connection::next`] gives.
    pub(crate) fn keep(&mut self, line: Value) {
        self.kept = Some(line);
    }

    /// Queues the refusal of a line that did not read, with which the
    /// connection ends.
    fn refuse_last(&mut self, why: String) {
        self.refusing = self
            .queue(&Line::Refused(Refusal::new(Code::Unread, why)))
            .is_ok();
        self.ended = !self.refusing;
    }

    /// Adds `line` to what waits to go.
    fn queue<T: Serialize + ?Sized>(&mut self, line: &T) -> io::Result<()> {
        if self.ended {
            return Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "the connection has ended",
            ));
        }
        let text = serde_json::to_string(line)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "the line is not JSON"))?;
        LinesCodec::new()
            .encode(text, self.lines.write_buffer_mut())
            .map_err(|_| io::Error::other("the line was not queued"))
    }

    /// Sends what waits to go, within [`TAKEN_WITHIN`].
    async fn flush(&mut self) -> io::Result<()> {
        let sent = match timeout(TAKEN_WITHIN, SinkExt::<String>::flush(&mut self.lines)).await {
            Ok(Ok(())) => return Ok(()),
            Ok(Err(LinesCodecError::Io(error))) => error,
            Ok(Err(LinesCodecError::MaxLineLengthExceeded)) => {
                io::Error::other("the line is too long")
            }
            Err(_) => io::Error::new(
                io::ErrorKind::TimedOut,
                "the caller did not take the line in time",
            ),
        };
        self.ended = true;
        Err(sent)
    }
}

/// Returns `grace` after `stop` is cancelled.
pub(crate) async fn past(stop: &CancellationToken, grace: Duration) {
    stop.cancelled().await;
    tokio::time::sleep(grace).await;
}
