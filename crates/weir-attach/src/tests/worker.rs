//! A stand-in for the cloud's Worker: an HTTP server on 127.0.0.1 inside
//! the test, which records each request, when it came and when it was
//! answered, and returns the answers the test sets, in order. It runs on a thread. The crate's own code starts no
//! thread (no-crate-keeps-state-or-outlives-its-call), but that rule is
//! about the crate, not this test double.

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use serde_json::Value;

use crate::key::host_id_of;

/// One request the Worker received.
#[derive(Debug, Clone)]
pub(crate) struct Request {
    pub method: String,
    pub path: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    /// When it came.
    pub at: Instant,
    /// When its answer was written.
    pub answered: Option<Instant>,
}

impl Request {
    /// The value of the header `name`, in any case.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    /// The body, as JSON.
    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap()
    }
}

/// An answer the Worker gives.
#[derive(Debug, Clone)]
pub(crate) enum Answer {
    /// A status and a body of JSON.
    Json(u16, Value),
    /// A 200 answer to an attach, of JSON, with the host of the key that
    /// the request sent, as the cloud names it.
    Attached(Value),
    /// A status, headers and a body as given.
    Raw(u16, Vec<(String, String)>, Vec<u8>),
    /// The connection is accepted and never answered.
    Silent,
}

/// The Worker, serving on 127.0.0.1 until the test ends.
pub(crate) struct Worker {
    pub origin: String,
    requests: Arc<Mutex<Vec<Request>>>,
    connections: Arc<Mutex<usize>>,
}

impl Worker {
    /// A Worker that returns `answers`, one per request in order, and 500
    /// once they run out.
    pub fn start(answers: Vec<Answer>) -> Worker {
        Worker::given(|_| answers)
    }

    /// As [`Worker::start`], with the answers that `answers` gives for the
    /// Worker's own origin, as those that name an address of the cloud's.
    pub fn given(answers: impl FnOnce(&str) -> Vec<Answer>) -> Worker {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let requests = Arc::new(Mutex::new(Vec::new()));
        let mut answers = VecDeque::from(answers(&origin));
        let connections = Arc::new(Mutex::new(0));
        let (kept, counted) = (Arc::clone(&requests), Arc::clone(&connections));
        std::thread::spawn(move || {
            let mut held = Vec::new();
            for stream in listener.incoming() {
                let Ok(stream) = stream else { continue };
                *counted.lock().unwrap() += 1;
                let answer = answers.pop_front();
                if let Some(stream) = serve(stream, answer, &kept) {
                    held.push(stream);
                }
            }
        });
        Worker {
            origin,
            requests,
            connections,
        }
    }

    /// How many connections reached the Worker.
    pub fn connections(&self) -> usize {
        *self.connections.lock().unwrap()
    }

    /// Each request received, in order.
    pub fn requests(&self) -> Vec<Request> {
        self.requests.lock().unwrap().clone()
    }
}

/// The id of the host whose key the body `attach` of an attach sends.
pub(crate) fn host_of(attach: &Value) -> String {
    let key = URL_SAFE_NO_PAD
        .decode(attach["key"].as_str().unwrap())
        .unwrap();
    host_id_of(&key.try_into().unwrap())
}

/// Reads one request from `stream`, records it, and sends `answer`. For a
/// silent answer, it returns the stream so that the caller can hold it
/// open.
fn serve(
    stream: TcpStream,
    answer: Option<Answer>,
    requests: &Mutex<Vec<Request>>,
) -> Option<TcpStream> {
    if matches!(answer, Some(Answer::Silent)) {
        return Some(stream);
    }
    let mut reader = BufReader::new(stream.try_clone().ok()?);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let mut parts = line.split_whitespace();
    let (method, path) = (parts.next()?.to_string(), parts.next()?.to_string());
    let mut headers = Vec::new();
    loop {
        let mut header = String::new();
        reader.read_line(&mut header).ok()?;
        let header = header.trim_end();
        if header.is_empty() {
            break;
        }
        let (name, value) = header.split_once(':')?;
        headers.push((name.trim().to_string(), value.trim().to_string()));
    }
    let length = headers
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, value)| value.parse::<usize>().ok())
        .unwrap_or(0);
    let mut body = vec![0; length];
    reader.read_exact(&mut body).ok()?;
    let answer = match answer {
        Some(Answer::Attached(mut value)) => {
            value["host"] = host_of(&serde_json::from_slice(&body).ok()?).into();
            Some(Answer::Json(200, value))
        }
        other => other,
    };
    requests.lock().unwrap().push(Request {
        method,
        path,
        headers,
        body,
        at: Instant::now(),
        answered: None,
    });
    let (status, extra, body) = match answer {
        Some(Answer::Json(status, value)) => {
            (status, Vec::new(), serde_json::to_vec(&value).unwrap())
        }
        Some(Answer::Raw(status, headers, body)) => (status, headers, body),
        Some(Answer::Attached(_) | Answer::Silent) | None => (500, Vec::new(), b"{}".to_vec()),
    };
    let mut stream = stream;
    // An answer whose headers name its type is of that type alone.
    let typed = extra
        .iter()
        .any(|(name, _)| name.eq_ignore_ascii_case("content-type"));
    let mut head = format!(
        "HTTP/1.1 {status} Answer\r\ncontent-length: {}\r\nconnection: close\r\n",
        body.len()
    );
    if !typed {
        head.push_str("content-type: application/json\r\n");
    }
    for (name, value) in extra {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str("\r\n");
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(&body);
    let _ = stream.flush();
    if let Some(request) = requests.lock().unwrap().last_mut() {
        request.answered = Some(Instant::now());
    }
    None
}
