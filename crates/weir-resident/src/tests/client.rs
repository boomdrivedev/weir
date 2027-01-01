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
    heard_by(listener, json!({"version": "1.3.0"}), talk)
}

/// [`heard`] by a resident that says `hello` of itself.
fn heard_by(listener: &UnixListener, hello: Value, talk: Talk) -> Vec<Value> {
    let (stream, _) = listener.accept().unwrap();
    let mut lines = BufReader::new(stream);
    let mut asks = Vec::new();
    let hello = vec![json!({"hello": hello})];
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

/// The refusal with `code`.
fn refused(code: &str) -> Value {
    json!({"refused": {"code": code, "why": "not now"}})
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
        let talks = vec![
            vec![vec![refused("unserved")]],
            vec![vec![event(1, "n1"), at(1)]],
        ];
        resident(&path, talks).join().unwrap()
    });
    let (events, _) = client.after("notes_local", 0).unwrap();
    assert_eq!(ids(&events), [(1, "n1")]);
    assert_eq!(residents.join().unwrap(), [[after(0)], [after(0)]]);
}

#[test]
fn a_read_of_a_store_that_an_ending_resident_has_shut_waits_for_the_next() {
    let (_folder, client) = client();
    // The second connection is to the resident that ends still, and is cut.
    let resident = resident(
        &client.path,
        vec![
            vec![vec![refused("unserved")]],
            vec![vec![]],
            vec![vec![event(1, "n1"), at(1)]],
        ],
    );
    let (events, _) = client.after("notes_local", 0).unwrap();
    assert_eq!(ids(&events), [(1, "n1")]);
    assert_eq!(resident.join().unwrap().len(), 3);
}

#[test]
fn a_store_that_no_resident_serves_is_refused_once_the_wait_ends() {
    let (_folder, mut client) = client();
    client.next = Duration::ZERO;
    let unserved = || vec![vec![refused("unserved")]];
    let resident = resident(&client.path, vec![unserved(), unserved()]);
    match client.after("notes_local", 0) {
        Err(Unanswered::Refused(refusal)) => assert_eq!(refusal.code, Code::Unserved),
        other => panic!("{other:?}"),
    }
    resident.join().unwrap();
}

#[test]
fn a_commit_is_no_read() {
    let (_folder, client) = client();
    // No resident listens, so an ask would be answered `Absent`.
    let asked = client.read(&sent(&note("n2"), None), |_| true);
    assert!(matches!(asked, Err(Unanswered::Unread(_))), "{asked:?}");
}

/// What a client gets whose resident says `ended` of itself and ends in the
/// middle, and whose next one says `next`, with the asks that this one heard.
fn after_one_of(ended: Value, next: Value) -> (Result<usize, Unanswered>, usize) {
    let (_folder, client) = client();
    let listener = UnixListener::bind(&client.path).unwrap();
    let residents = std::thread::spawn(move || {
        heard_by(&listener, ended, vec![vec![event(1, "n1")]]);
        let (stream, _) = listener.accept().unwrap();
        let mut lines = BufReader::new(stream);
        let mut ask = String::new();
        lines.read_line(&mut ask).unwrap();
        let hello = json!({"hello": next});
        lines
            .get_mut()
            .write_all(format!("{hello}\n").as_bytes())
            .unwrap();
        ask.clear();
        if lines.read_line(&mut ask).unwrap() == 0 {
            return 0;
        }
        let answer = format!("{}\n{}\n", event(1, "n1"), at(1));
        lines.get_mut().write_all(answer.as_bytes()).unwrap();
        1
    });
    let answered = client.after("notes_local", 0);
    let asks = residents.join().unwrap();
    (answered.map(|(events, _)| events.len()), asks)
}

#[test]
fn a_next_resident_of_another_version_is_asked_only_where_it_can_be() {
    let hello = |version: &str, stores: u32| json!({"version": version, "stores": stores});
    let (newer, asks) = after_one_of(hello("1.3.0", 1), hello("1.4.0", 1));
    assert_eq!((newer.unwrap(), asks), (1, 1));

    let (older, asks) = after_one_of(hello("1.3.0", 1), hello("1.2.0", 1));
    let older = older.unwrap_err();
    assert!(matches!(older, Unanswered::Older { .. }), "{older:?}");
    let words = older.to_string();
    assert!(
        words.contains("1.2.0") && words.contains("1.3.0"),
        "{words}"
    );
    assert_eq!(asks, 0);

    let (changed, asks) = after_one_of(hello("1.3.0", 1), hello("2.0.0", 2));
    let changed = changed.unwrap_err();
    assert!(matches!(changed, Unanswered::Changed { .. }), "{changed:?}");
    assert_eq!(asks, 0);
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
fn a_commit_that_may_still_be_written_is_not_known_and_never_refused() {
    let events = [note("n2")];
    // At the first send, and at the send after a look.
    let first = vec![vec![vec![refused("unheld")]]];
    let second = vec![vec![vec![]], vec![vec![at(1)], vec![refused("unheld")]]];
    for talks in [first, second] {
        let (_folder, client) = client();
        let residents = talks.len();
        let resident = resident(&client.path, talks);
        match client.commit(&commit(&events, None)) {
            Err(Unanswered::Unknown(why)) => match *why {
                Unanswered::Refused(refusal) => assert_eq!(refusal.code, Code::Unheld),
                other => panic!("{other:?}"),
            },
            other => panic!("{other:?}"),
        }
        assert_eq!(resident.join().unwrap().len(), residents);
    }
}

#[test]
fn a_commit_that_a_stopped_leader_or_a_strange_answer_ends_is_not_known() {
    let events = [note("n2")];
    for answer in [refused("stopped"), at(1)] {
        let (_folder, client) = client();
        let resident = resident(&client.path, vec![vec![vec![answer]]]);
        let unknown = client.commit(&commit(&events, None));
        assert!(
            matches!(unknown, Err(Unanswered::Unknown(_))),
            "{unknown:?}"
        );
        resident.join().unwrap();
    }
}

#[test]
fn a_commit_that_the_store_refuses_is_refused() {
    let (_folder, client) = client();
    let resident = resident(&client.path, vec![vec![vec![refused("busy")]]]);
    let events = [note("n2")];
    match client.commit(&commit(&events, None)) {
        Err(Unanswered::Refused(refusal)) => assert_eq!(refusal.code, Code::Busy),
        other => panic!("{other:?}"),
    }
    resident.join().unwrap();
}

#[test]
fn a_commit_to_a_store_that_shuts_is_looked_for_at_the_next_resident() {
    let (_folder, client) = client();
    let resident = resident(
        &client.path,
        vec![
            vec![vec![refused("unserved")]],
            vec![vec![event(2, "n2"), at(2)]],
        ],
    );
    let events = [note("n2")];
    assert_eq!(client.commit(&commit(&events, None)).unwrap(), [2]);
    assert_eq!(resident.join().unwrap()[1], [after(1)]);
}

#[test]
fn another_event_with_the_id_is_not_the_commits() {
    let mut other_text = event(2, "n2");
    other_text["event"]["args"]["text"] = "Bread.".into();
    let mut other_name = event(2, "n2");
    other_name["event"]["name"] = "v1.NoteArchived".into();
    for other in [other_text, other_name] {
        let (_folder, client) = client();
        let resident = resident(&client.path, vec![vec![vec![]], vec![vec![other, at(2)]]]);
        let events = [note("n2")];
        match client.commit(&commit(&events, None)) {
            Err(Unanswered::Unknown(why)) => {
                assert!(why.to_string().contains("another event"), "{why}");
            }
            other => panic!("{other:?}"),
        }
        // It looked, and sent nothing more.
        assert_eq!(resident.join().unwrap()[1], [after(1)]);
    }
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
