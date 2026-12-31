//! A client whose resident ends while it answers: a read is asked once more,
//! and a commit is looked for by its events' ids before it is sent again
//! (resident-client). A thread stands in for the resident, so that it ends at
//! the line that the test names.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::thread::JoinHandle;
use std::time::Duration;

use serde_json::{json, Value};

use crate::client::{Client, Commit, Unanswered};
use crate::serve::wire::{CallerHello, Code, NewEvent};

/// The longest that a test waits for a line or for the next resident.
const STEP: Duration = Duration::from_secs(10);

/// The answers of one connection to its asks, the hello's apart, each its
/// lines. The connection ends after the last.
type Talk = Vec<Vec<Value>>;

/// A resident that has each of `talks` in turn and then ends, and the asks
/// that each heard.
fn resident(path: &Path, talks: Vec<Talk>) -> JoinHandle<Vec<Vec<Value>>> {
    let listener = UnixListener::bind(path).unwrap();
    std::thread::spawn(move || {
        talks
            .into_iter()
            .map(|talk| heard(&listener, talk))
            .collect()
    })
}

/// The asks of the next connection of `listener`, which gets the answers of
/// `talk`.
fn heard(listener: &UnixListener, talk: Talk) -> Vec<Value> {
    let (stream, _) = listener.accept().unwrap();
    let mut lines = BufReader::new(stream);
    let mut asks = Vec::new();
    let hello = vec![json!({"hello": {"version": "1.3.0"}})];
    for answer in std::iter::once(hello).chain(talk) {
        let mut ask = String::new();
        lines.read_line(&mut ask).unwrap();
        asks.push(serde_json::from_str(&ask).unwrap());
        for line in answer {
            lines
                .get_mut()
                .write_all(format!("{line}\n").as_bytes())
                .unwrap();
        }
    }
    asks.remove(0);
    asks
}

/// A folder for a socket, and the client of the resident there.
fn client() -> (tempfile::TempDir, Client) {
    let folder = tempfile::tempdir().unwrap();
    let client = of(folder.path().join("r.sock"));
    (folder, client)
}

/// The client of the resident at `path`.
fn of(path: PathBuf) -> Client {
    Client {
        path,
        hello: CallerHello {
            client: "notes".to_string(),
            version: "1.2.0".to_string(),
        },
        within: STEP,
        next: STEP,
    }
}

/// The line of the event `number`, which writes the note `id`.
fn event(number: u64, id: &str) -> Value {
    json!({"event": {"number": number, "parent": number - 1, "name": "v1.NoteWritten",
        "args": {"id": id, "text": "Milk."}, "client": "c", "session": "s"}})
}

/// The line of a log that ends at `last`.
fn at(last: u64) -> Value {
    json!({"at": {"last": last, "settled": last}})
}

/// The refusal of a commit since the log ends at `last`.
fn moved(last: u64) -> Value {
    json!({"refused": {"code": "moved", "why": "it moved", "last": last}})
}

/// The event that writes the note `id`.
fn note(id: &str) -> NewEvent {
    NewEvent {
        name: "v1.NoteWritten".to_string(),
        args: json!({"id": id, "text": "Milk."}),
    }
}

/// The id of a note's event.
fn id_of(_: &str, args: &Value) -> Option<String> {
    args.get("id")?.as_str().map(str::to_string)
}

/// The commit of `events` to `notes_local`, onto the event `last`.
fn commit(events: &[NewEvent], last: Option<u64>) -> Commit<'_> {
    Commit {
        store: "notes_local",
        events,
        last,
        since: 1,
        id: &id_of,
    }
}

/// The ask that commits the one event `event` onto the event `last`.
fn sent(event: &NewEvent, last: Option<u64>) -> Value {
    let mut ask = json!({"op": "commit", "store": "notes_local",
        "event": {"name": event.name, "args": event.args}});
    if let Some(last) = last {
        ask["last"] = last.into();
    }
    ask
}

/// The ask for the events after `after`.
fn after(after: u64) -> Value {
    json!({"op": "after", "store": "notes_local", "after": after})
}

/// The ids of `events`' notes, each with its number.
fn ids(events: &[crate::serve::wire::Event]) -> Vec<(u64, &str)> {
    events
        .iter()
        .map(|event| (event.number, event.args["id"].as_str().unwrap()))
        .collect()
}

#[test]
fn a_read_whose_resident_ends_in_the_middle_is_asked_once_more() {
    let (_folder, client) = client();
    let resident = resident(
        &client.path,
        vec![
            vec![vec![event(1, "n1")]],
            vec![vec![event(1, "n1"), event(2, "n2"), at(2)]],
        ],
    );
    let (events, end) = client.after("notes_local", 0).unwrap();
    assert_eq!(ids(&events), [(1, "n1"), (2, "n2")]);
    assert_eq!((end.last, end.settled), (2, 2));
    assert_eq!(resident.join().unwrap(), [[after(0)], [after(0)]]);
}

#[test]
fn a_read_of_the_tools_own_is_asked_once_more_and_no_third_time() {
    let (_folder, client) = client();
    let half = || vec![vec![json!({"row": 1})]];
    let resident = resident(&client.path, vec![half(), half()]);
    let ask = json!({"ask": "rows"});
    let ended = client.read(&ask, |line| line.get("end").is_some());
    assert!(matches!(ended, Err(Unanswered::Ended)), "{ended:?}");
    assert_eq!(resident.join().unwrap(), [[ask.clone()], [ask]]);
}

#[test]
fn a_read_waits_for_the_next_resident_and_for_its_store() {
    let (_folder, client) = client();
    let path = client.path.clone();
    let first = UnixListener::bind(&path).unwrap();
    let residents = std::thread::spawn(move || {
        heard(&first, vec![vec![event(1, "n1")]]);
        drop(first);
        std::fs::remove_file(&path).unwrap();
        std::thread::sleep(Duration::from_millis(100));
        let unserved = json!({"refused": {"code": "unserved", "why": "not yet"}});
        let talks = vec![vec![vec![unserved]], vec![vec![event(1, "n1"), at(1)]]];
        resident(&path, talks).join().unwrap()
    });
    let (events, _) = client.after("notes_local", 0).unwrap();
    assert_eq!(ids(&events), [(1, "n1")]);
    assert_eq!(residents.join().unwrap(), [[after(0)], [after(0)]]);
}

#[test]
fn a_client_that_no_resident_answers_says_so_at_once() {
    let (_folder, client) = client();
    let absent = client.after("notes_local", 0);
    assert!(matches!(absent, Err(Unanswered::Absent(_))), "{absent:?}");
    // The socket that an ended resident left.
    drop(UnixListener::bind(&client.path).unwrap());
    let events = [note("n2")];
    let absent = client.commit(&commit(&events, None));
    assert!(matches!(absent, Err(Unanswered::Absent(_))), "{absent:?}");
}

#[test]
fn a_change_of_the_tools_own_is_never_asked_twice() {
    let (_folder, client) = client();
    let resident = resident(&client.path, vec![vec![vec![]]]);
    let ask = json!({"ask": "release"});
    let ended = client.once(&ask, |_| true);
    assert!(matches!(ended, Err(Unanswered::Ended)), "{ended:?}");
    assert_eq!(resident.join().unwrap(), [[ask]]);
}

#[test]
fn a_commit_that_the_store_took_is_not_sent_again() {
    let (_folder, client) = client();
    let look = vec![event(2, "other"), event(3, "n2"), event(4, "n3"), at(4)];
    let resident = resident(&client.path, vec![vec![vec![]], vec![look]]);
    let events = [note("n2"), note("n3")];
    assert_eq!(client.commit(&commit(&events, None)).unwrap(), [3, 4]);
    let asks = resident.join().unwrap();
    assert_eq!(asks[0][0]["op"], "commit");
    assert_eq!(asks[1], [after(1)]);
}

#[test]
fn a_commit_that_the_store_did_not_take_is_sent_onto_its_last_event() {
    let (_folder, client) = client();
    let next = vec![vec![at(1)], vec![json!({"committed": [2]})]];
    let resident = resident(&client.path, vec![vec![vec![]], next]);
    let events = [note("n2")];
    assert_eq!(client.commit(&commit(&events, None)).unwrap(), [2]);
    assert_eq!(
        resident.join().unwrap(),
        [
            vec![sent(&events[0], None)],
            vec![after(1), sent(&events[0], Some(1))]
        ]
    );
}

#[test]
fn a_store_that_moves_after_the_look_is_looked_at_again() {
    let (_folder, client) = client();
    let next = vec![vec![at(1)], vec![moved(2)], vec![event(2, "n2"), at(2)]];
    let resident = resident(&client.path, vec![vec![vec![]], next]);
    let events = [note("n2")];
    assert_eq!(client.commit(&commit(&events, None)).unwrap(), [2]);
    assert_eq!(resident.join().unwrap()[1].len(), 3);
}

#[test]
fn a_commit_that_names_its_last_event_is_never_sent_onto_another() {
    let (_folder, client) = client();
    let look = || vec![event(2, "other"), at(2)];
    let next = vec![look(), vec![moved(2)], look(), vec![moved(2)]];
    let resident = resident(&client.path, vec![vec![vec![]], next]);
    let events = [note("n2")];
    match client.commit(&commit(&events, Some(1))) {
        Err(Unanswered::Refused(refusal)) => assert_eq!(refusal.code, Code::Moved),
        other => panic!("{other:?}"),
    }
    let onto_1 = sent(&events[0], Some(1));
    let asks = resident.join().unwrap();
    assert_eq!(asks[1], [after(1), onto_1.clone(), after(1), onto_1]);
}

#[test]
fn a_commit_that_no_next_resident_answers_is_not_known() {
    let (_folder, mut client) = client();
    client.next = Duration::from_millis(100);
    let resident = resident(&client.path, vec![vec![vec![]]]);
    let events = [note("n2")];
    let unknown = client.commit(&commit(&events, None));
    match unknown {
        Err(Unanswered::Unknown(why)) => assert!(matches!(*why, Unanswered::Ended), "{why:?}"),
        other => panic!("{other:?}"),
    }
    assert_eq!(resident.join().unwrap().len(), 1);
}

#[test]
fn a_commit_whose_events_hold_no_id_of_their_own_is_not_sent() {
    let (_folder, client) = client();
    let nameless = NewEvent {
        name: "v1.NoteWritten".to_string(),
        args: json!({"text": "Milk."}),
    };
    // No resident listens, so an ask would be answered `Absent`.
    for events in [[note("n2"), nameless], [note("n2"), note("n2")]] {
        match client.commit(&commit(&events, None)) {
            Err(Unanswered::Unread(why)) => assert!(why.contains("the event 2"), "{why}"),
            other => panic!("{other:?}"),
        }
    }
}

#[test]
fn an_answer_that_is_numbered_again_gives_each_event_once() {
    let (_folder, client) = client();
    let answer = vec![
        event(1, "n1"),
        event(2, "own"),
        json!({"renumbered": 1}),
        event(2, "cloud"),
        event(3, "own"),
        at(3),
    ];
    let resident = resident(&client.path, vec![vec![answer]]);
    let (events, _) = client.after("notes_local", 0).unwrap();
    assert_eq!(ids(&events), [(1, "n1"), (2, "cloud"), (3, "own")]);
    resident.join().unwrap();
}

#[test]
fn a_resident_that_stands_still_is_late_and_not_asked_again() {
    let (_folder, mut client) = client();
    client.within = Duration::from_millis(100);
    // It listens and takes no connection.
    let _listener = UnixListener::bind(&client.path).unwrap();
    let late = client.after("notes_local", 0);
    assert!(matches!(late, Err(Unanswered::Late)), "{late:?}");
}
