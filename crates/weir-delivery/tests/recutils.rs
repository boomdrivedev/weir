//! A delivery's records held to GNU recutils itself, the crate's seam with
//! a real tool: delivery-records' "The records are spelled in recutils"
//! (every-record-names-its-format-and-major,
//! records-are-recutils-at-rest-and-json-in-flight,
//! weir-delivery-alone-spells-a-deliverys-records). Every other
//! test of the crate is a unit in `src/tests`, starting no process
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

use std::io::Write as _;
use std::process::{Command, Stdio};

use weir_delivery::{
    rec, Confirmation, Delivery, Handover, Key, Known, Message, Number, Reader, Record, Span, Time,
    Way,
};

/// What `recfix --check` says of `text` where it refuses it, run as
/// weir-branch's tests run it (records-are-recutils-at-rest-and-json-in-flight).
fn recfix_says(text: &str) -> Option<String> {
    let mut child = Command::new("recfix")
        .arg("--check")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| panic!("recfix is not on PATH: {error}"));
    child
        .stdin
        .take()
        .expect("recfix's standard input")
        .write_all(text.as_bytes())
        .expect("recfix's standard input written");
    let output = child.wait_with_output().expect("recfix ran");
    (!output.status.success()).then(|| String::from_utf8_lossy(&output.stderr).into_owned())
}

fn at(text: &str) -> Time {
    Time::parse(text, "at").unwrap()
}

fn four() -> Vec<Record> {
    let key = Key::parse("place/7f3a/end/2").unwrap();
    let planner = Reader::parse("planner").unwrap();
    vec![
        Delivery::new(
            key.clone(),
            Number::new(3).unwrap(),
            Message::parse("construct ended: the change is written.\n\nRead its tasks next.")
                .unwrap(),
            vec![planner.clone(), Reader::parse("reviewer").unwrap()],
            at("2026-11-08T10:02:00-05:00"),
            Span::seconds(604800).unwrap(),
        )
        .unwrap()
        .into(),
        Handover {
            key: key.clone(),
            reader: planner.clone(),
            by: Way::parse("notice").unwrap(),
            at: at("2026-11-08T10:02:05-05:00"),
        }
        .into(),
        Confirmation {
            key,
            number: Number::new(3).unwrap(),
            reader: planner.clone(),
            at: at("2026-11-08T10:40:12-05:00"),
        }
        .into(),
        Known {
            reader: planner,
            known_at: at("2026-11-08T10:40:12-05:00"),
        }
        .into(),
    ]
}

#[test]
fn four_records_spelled_and_read_back() {
    let records = four();
    let text = rec::write(&records);
    assert_eq!(
        text,
        "format: weir-delivery/2\n\
         key: place/7f3a/end/2\n\
         number: 3\n\
         reader: planner\n\
         reader: reviewer\n\
         message: construct ended: the change is written.\n\
         +\n\
         + Read its tasks next.\n\
         recorded_at: 2026-11-08T10:02:00-05:00\n\
         expires_at: 2026-11-15T10:02:00-05:00\n\
         \n\
         format: weir-handover/1\n\
         key: place/7f3a/end/2\n\
         reader: planner\n\
         by: notice\n\
         at: 2026-11-08T10:02:05-05:00\n\
         \n\
         format: weir-confirmation/2\n\
         key: place/7f3a/end/2\n\
         number: 3\n\
         reader: planner\n\
         at: 2026-11-08T10:40:12-05:00\n\
         \n\
         format: weir-known/1\n\
         reader: planner\n\
         known_at: 2026-11-08T10:40:12-05:00\n"
    );
    assert_eq!(rec::read(&text).unwrap(), records);
    if let Some(said) = recfix_says(&text) {
        panic!("recfix refused:\n{text}\n{said}");
    }
    assert_eq!(rec::read("").unwrap(), []);
}
