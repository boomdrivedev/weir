//! The delivery cases: each holds one call and a store's starting events
//! and names one thing that must come of its call, and together they hold
//! each thing that the statement's section on deliveries names
//! (every-pack-case-is-one-folder-under-its-shape-and-cites-what-it-exercises,
//! a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).

use crate::{read_delivery_case, Pack, Shape};

/// The case `delivery/<name>` of a pack holding `files`, each by its path
/// from the case's folder.
fn case_of(name: &str, files: &[(&str, &str)]) -> crate::Case {
    let pack = Pack::from_files(
        files
            .iter()
            .map(|(path, text)| (format!("delivery/{name}/{path}"), text.as_bytes().to_vec())),
    );
    pack.case(Shape::Delivery, name).expect("the case")
}

const START: &str = "format: weir-delivery/3\n\
                     key: place/7f3a/end/2\n\
                     reader: planner\n\
                     message: construct ended.\n\
                     recorded_at: 2026-11-08T10:02:00-05:00\n\
                     expires_at: 2026-11-15T10:02:00-05:00\n";

const ADDED: &str = "format: weir-confirmation/3\n\
                     key: place/7f3a/end/2\n\
                     reader: planner\n\
                     at: 2026-11-08T10:40:12-05:00\n";

#[test]
fn a_misspelt_call() {
    let case = case_of(
        "a-misspelt-call",
        &[(
            "case.toml",
            "satisfies = [102]\n\n[call.confrim]\nkey = \"place/7f3a/end/2\"\nreader = \"planner\"\n\
             at = \"2026-11-08T10:40:12-05:00\"\n",
        )],
    );
    let why = read_delivery_case(&case).unwrap_err();
    assert!(why.starts_with("delivery/a-misspelt-call: "), "{why}");
    assert!(why.contains("confrim"), "{why}");
    let misplaced = case_of(
        "a-field-under-the-call",
        &[(
            "case.toml",
            "satisfies = [105]\n\n[call.pending]\nnow = \"2026-11-08T10:40:12-05:00\"\ndone = []\n",
        )],
    );
    assert!(read_delivery_case(&misplaced).unwrap_err().contains("done"));
}

/// Deliveries at the places 1 and 3 for `planner`, and 2 for `reviewer`.
const THREE: &str = "format: weir-delivery/3\nkey: a\nreader: planner\nmessage: m\n\
                     recorded_at: 2026-11-08T10:02:00-05:00\nexpires_at: 2026-11-15T10:02:00-05:00\n\n\
                     format: weir-delivery/3\nkey: b\nreader: reviewer\nmessage: m\n\
                     recorded_at: 2026-11-08T10:03:00-05:00\nexpires_at: 2026-11-15T10:03:00-05:00\n\n\
                     format: weir-delivery/3\nkey: c\nreader: planner\nmessage: m\n\
                     recorded_at: 2026-11-08T10:04:00-05:00\nexpires_at: 2026-11-15T10:04:00-05:00\n";

#[test]
fn a_case_that_calls_read_after() {
    let toml = "satisfies = [105]\n\n[call.read_after]\nafter = 1\nreader = \"planner\"\n\n\
                [read_after]\nkeys = [\"c\"]\nlast = 3\n";
    let case = read_delivery_case(&case_of(
        "read_after",
        &[("case.toml", toml), ("start.rec", THREE)],
    ))
    .unwrap();
    assert_eq!(
        case.call,
        crate::Call::ReadAfter {
            after: 1,
            reader: Some("planner".into())
        }
    );
    assert_eq!(
        case.expected,
        crate::Outcome::ReadAfter {
            keys: vec!["c".into()],
            last: 3
        }
    );
    crate::run_delivery_case(&case, &mut stores::List::default()).unwrap();
    let every = read_delivery_case(&case_of(
        "read-after-for-every-reader",
        &[
            (
                "case.toml",
                "satisfies = [105]\n\n[call.read_after]\nafter = 1\n\n[read_after]\nkeys = [\"c\"]\nlast = 2\n",
            ),
            ("start.rec", THREE),
        ],
    ))
    .unwrap();
    assert_eq!(
        every.call,
        crate::Call::ReadAfter {
            after: 1,
            reader: None
        }
    );
    let said = crate::run_delivery_case(&every, &mut stores::List::default()).unwrap_err();
    assert_eq!(
        said,
        [
            "`read_after` gave [b, c], and the case expects [c]",
            "`read_after` gave the last number 3, and the case expects 2"
        ]
    );
    let past = read_delivery_case(&case_of(
        "read-after-past-every-event",
        &[
            (
                "case.toml",
                "satisfies = [105]\n\n[call.read_after]\nafter = 4\n\n[read_after]\nkeys = []\nlast = 4\n",
            ),
            ("start.rec", THREE),
        ],
    ))
    .unwrap();
    let said = crate::run_delivery_case(&past, &mut stores::List::default()).unwrap_err();
    assert_eq!(
        said,
        ["the case names the place 4, and the store holds 3 events"]
    );
}

#[test]
fn a_case_that_expects_what_its_call_never_gives() {
    let why = read_delivery_case(&case_of(
        "pending-and-read-after",
        &[
            (
                "case.toml",
                "satisfies = [105]\n\n[call.pending]\nnow = \"2026-11-08T12:00:00-05:00\"\n\n\
                 [read_after]\nkeys = []\nlast = 1\n",
            ),
            ("start.rec", START),
        ],
    ))
    .unwrap_err();
    assert!(
        why.starts_with("delivery/pending-and-read-after: "),
        "{why}"
    );
    assert!(why.contains("`pending`"), "{why}");
    let prune = "satisfies = [107]\n\n[call.prune]\nkeys = [\"place/7f3a/end/2\"]\n";
    let position = case_of(
        "prune-and-a-position",
        &[(
            "case.toml",
            &format!("{prune}\n[position]\nnumber = 1\nkey = \"place/7f3a/end/2\"\n"),
        )],
    );
    assert!(read_delivery_case(&position)
        .unwrap_err()
        .contains("`prune`"));
    let kept = case_of(
        "a-kept-file",
        &[
            ("case.toml", prune),
            ("start.rec", START),
            ("kept.rec", START),
        ],
    );
    assert!(read_delivery_case(&kept).unwrap_err().contains("kept.rec"));
}

#[test]
fn a_case_that_expects_both_records_and_a_refusal() {
    let toml =
        "satisfies = [102]\n\n[call.confirm]\nkey = \"place/7f3a/end/2\"\nreader = \"planner\"\n\
                at = \"2026-11-08T10:40:12-05:00\"\n";
    let both = case_of(
        "both",
        &[
            (
                "case.toml",
                &format!("{toml}\n[refused]\nfield = \"key\"\nreason_holds = \"no delivery\"\n"),
            ),
            ("start.rec", START),
            ("added.rec", ADDED),
        ],
    );
    let why = read_delivery_case(&both).unwrap_err();
    assert!(why.starts_with("delivery/both: "), "{why}");
    let none = case_of("none", &[("case.toml", toml), ("start.rec", START)]);
    assert!(read_delivery_case(&none)
        .unwrap_err()
        .starts_with("delivery/none: "));
    let one = case_of(
        "one",
        &[
            ("case.toml", toml),
            ("start.rec", START),
            ("added.rec", ADDED),
        ],
    );
    let read = read_delivery_case(&one).unwrap();
    assert_eq!(read.id, "delivery/one");
    assert_eq!(read.start.len(), 1);
    assert!(matches!(&read.expected, crate::Outcome::Added(added) if added.len() == 1));
}

#[test]
fn a_prune_case_read() {
    let toml = "satisfies = [107]\n\n[call.prune]\nkeys = [\"place/7f3a/end/5\"]\n\n\
                [prune]\nkeys = [\"place/7f3a/end/5\"]\n";
    let start = "format: weir-delivery/3\nkey: place/7f3a/end/5\nreader: planner\nmessage: m\n\
                 recorded_at: 2026-11-08T10:05:00-05:00\nexpires_at: 2026-11-15T10:05:00-05:00\n\n\
                 format: weir-confirmation/3\nkey: place/7f3a/end/5\nreader: planner\n\
                 at: 2026-11-08T11:00:00-05:00\n";
    let case = read_delivery_case(&case_of(
        "a-prune",
        &[("case.toml", toml), ("start.rec", start)],
    ))
    .unwrap();
    assert_eq!(
        case.call,
        crate::Call::Prune {
            keys: vec!["place/7f3a/end/5".into()]
        }
    );
    assert_eq!(
        case.expected,
        crate::Outcome::Pruned(vec!["place/7f3a/end/5".into()])
    );
    crate::run_delivery_case(&case, &mut stores::List::default()).unwrap();
    let other = read_delivery_case(&case_of(
        "a-prune-of-another",
        &[
            (
                "case.toml",
                &toml.replace(
                    "[prune]\nkeys = [\"place/7f3a/end/5\"]",
                    "[prune]\nkeys = [\"place/7f3a/end/4\"]",
                ),
            ),
            ("start.rec", start),
        ],
    ))
    .unwrap();
    let said = crate::run_delivery_case(&other, &mut stores::List::default()).unwrap_err();
    assert_eq!(
        said,
        [
            "`prune` did not name: `place/7f3a/end/4`",
            "`prune` named, and the case does not: `place/7f3a/end/5`"
        ]
    );
}

#[test]
fn a_case_out_of_its_shape() {
    let toml =
        "satisfies = [101]\nheld = true\n\n[call.confirm]\nkey = \"k\"\nreader = \"planner\"\n\
                at = \"2026-11-08T10:40:12-05:00\"\n";
    for (name, files, says) in [
        ("held-of-confirm", vec![("case.toml", toml)], "never gives"),
        (
            "a-stray-file",
            vec![("case.toml", toml), ("notes.md", "a note")],
            "notes.md",
        ),
        (
            "records-out-of-their-format",
            vec![
                ("case.toml", toml),
                ("start.rec", "format: weir-delivery/2\n"),
            ],
            "start.rec",
        ),
        (
            "two-calls",
            vec![(
                "case.toml",
                "satisfies = [105]\ndone = []\n\n[call.pending]\nnow = \"x\"\n\n[call.confirm]\n\
                 key = \"k\"\nreader = \"r\"\nat = \"x\"\n",
            )],
            "exactly one of `call.record`",
        ),
    ] {
        let why = read_delivery_case(&case_of(name, &files)).unwrap_err();
        assert!(why.starts_with(&format!("delivery/{name}: ")), "{why}");
        assert!(why.contains(says), "{why}");
    }
}

/// The delivery cases: each case's name, its call, the outcome it names
/// and the clauses it cites.
const THE_CASES: [(&str, &str, &str, &[u32]); 26] = [
    (
        "a-delivery-recorded-for-two-readers",
        "record",
        "added",
        &[100, 104],
    ),
    ("a-delivery-with-no-reader", "record", "refused", &[100]),
    ("a-reader-named-twice", "record", "refused", &[100]),
    ("a-delivery-with-no-message", "record", "refused", &[100]),
    ("a-span-of-no-seconds", "record", "refused", &[104]),
    ("one-key-recorded-twice", "record", "held", &[101]),
    (
        "a-later-delivery-under-a-held-key-is-passed-over",
        "pending",
        "pending",
        &[101, 105],
    ),
    (
        "a-reader-confirms-by-its-key",
        "confirm",
        "added",
        &[102, 106],
    ),
    (
        "a-confirmation-at-the-position",
        "confirm",
        "position",
        &[102],
    ),
    (
        "a-confirmation-of-a-key-no-delivery-is-under",
        "confirm",
        "refused",
        &[102],
    ),
    (
        "a-confirmation-by-a-reader-not-named",
        "confirm",
        "refused",
        &[102],
    ),
    ("deliver-confirms-nothing", "deliver", "added", &[103]),
    (
        "delivered-and-still-pending",
        "pending",
        "pending",
        &[102, 103, 105],
    ),
    (
        "a-reader-confirms-on-receipt",
        "deliver",
        "added",
        &[103, 106],
    ),
    ("deliver-at-the-position", "deliver", "position", &[103]),
    (
        "deliver-to-a-reader-not-named",
        "deliver",
        "refused",
        &[103],
    ),
    (
        "an-expired-delivery-is-shown",
        "pending",
        "pending",
        &[104, 105, 106],
    ),
    (
        "an-expired-delivery-confirmed",
        "confirm",
        "added",
        &[102, 104],
    ),
    (
        "pending-in-the-order-recorded",
        "pending",
        "pending",
        &[105],
    ),
    ("a-name-stays-known", "pending", "pending", &[106]),
    (
        "a-delivery-done-when-every-reader-confirms",
        "pending",
        "pending",
        &[107],
    ),
    (
        "a-delivery-not-done-while-a-reader-has-not-confirmed",
        "pending",
        "pending",
        &[107],
    ),
    (
        "a-later-key-passes-the-earlier",
        "pending",
        "pending",
        &[102, 105, 107],
    ),
    ("read-after-a-position", "read_after", "read_after", &[105]),
    ("a-prune-of-a-done-delivery", "prune", "prune", &[107]),
    ("a-prune-of-a-delivery-not-done", "prune", "refused", &[107]),
];

fn outcome(outcome: &crate::Outcome) -> &'static str {
    match outcome {
        crate::Outcome::Added(_) => "added",
        crate::Outcome::Held => "held",
        crate::Outcome::Position { .. } => "position",
        crate::Outcome::Refused { .. } => "refused",
        crate::Outcome::Pending { .. } => "pending",
        crate::Outcome::ReadAfter { .. } => "read_after",
        crate::Outcome::Pruned(_) => "prune",
    }
}

/// Each thing that the statement's section on deliveries names, and the
/// case that holds it.
const THE_THINGS: [(&str, &str); 21] = [
    ("a delivery recorded", "a-delivery-recorded-for-two-readers"),
    ("a delivery refused", "a-delivery-with-no-reader"),
    ("a key held", "one-key-recorded-twice"),
    (
        "a later delivery under a held key passed over",
        "a-later-delivery-under-a-held-key-is-passed-over",
    ),
    ("a confirmation taken", "a-reader-confirms-by-its-key"),
    (
        "a confirmation at the position",
        "a-confirmation-at-the-position",
    ),
    (
        "a confirmation refused",
        "a-confirmation-of-a-key-no-delivery-is-under",
    ),
    (
        "a later key passing the earlier",
        "a-later-key-passes-the-earlier",
    ),
    (
        "a delivery with a confirmation",
        "a-reader-confirms-on-receipt",
    ),
    (
        "a delivery without a confirmation",
        "deliver-confirms-nothing",
    ),
    ("a delivery at the position", "deliver-at-the-position"),
    ("an expired delivery shown", "an-expired-delivery-is-shown"),
    (
        "an expired delivery confirmed",
        "an-expired-delivery-confirmed",
    ),
    ("the store's order", "pending-in-the-order-recorded"),
    ("a name known", "a-name-stays-known"),
    ("a name not known", "an-expired-delivery-is-shown"),
    (
        "a delivery done",
        "a-delivery-done-when-every-reader-confirms",
    ),
    (
        "a delivery not done",
        "a-delivery-not-done-while-a-reader-has-not-confirmed",
    ),
    ("a read after a position", "read-after-a-position"),
    ("a prune", "a-prune-of-a-done-delivery"),
    ("a prune refused", "a-prune-of-a-delivery-not-done"),
];

#[test]
fn the_cases_named() {
    use crate::Clause;
    use std::collections::BTreeSet;

    let pack = Pack::embedded();
    let names: BTreeSet<String> = pack
        .cases(Shape::Delivery)
        .into_iter()
        .map(|case| case.name)
        .collect();
    let named: BTreeSet<String> = THE_CASES
        .iter()
        .map(|(name, ..)| name.to_string())
        .collect();
    assert_eq!(names, named, "the pack's delivery cases are the design's");
    for (thing, name) in THE_THINGS {
        assert!(names.contains(name), "no case of {thing}: `{name}`");
    }
    let mut cited = BTreeSet::new();
    for (name, call, expects, cites) in THE_CASES {
        let case = pack.case(Shape::Delivery, name).expect("the case");
        let read = read_delivery_case(&case).unwrap_or_else(|why| panic!("{why}"));
        assert_eq!(read.call.name(), call, "{name}");
        assert_eq!(outcome(&read.expected), expects, "{name}");
        let satisfies: Vec<Clause> = cites.iter().copied().map(Clause::number).collect();
        assert_eq!(read.satisfies, satisfies, "{name}");
        cited.extend(satisfies);
    }
    for clause in 100..=107 {
        assert!(
            cited.contains(&Clause::number(clause)),
            "no delivery case cites {clause}"
        );
    }
}

mod stores {
    //! The stores weir's tests hold to the cases: one of each spelling of
    //! a delivery's events, one whose numbers skip, and three that break it
    //! (weir-delivery-alone-spells-a-deliverys-records,
    //! a-reader-keeps-its-own-position).

    use std::cell::Cell;
    use std::convert::Infallible;

    use weir_delivery::{json, rec, Event, Number, Numbered, Refusal, Store, Time};

    /// The writer of every event of a test's store.
    const WRITER: &str = "local";

    /// `events` numbered by their place, from 1.
    fn by_place(events: Vec<Event>) -> Vec<Numbered> {
        events
            .into_iter()
            .enumerate()
            .map(|(place, event)| Numbered {
                number: Number::new(place as u64 + 1).unwrap(),
                writer: WRITER.to_string(),
                event,
            })
            .collect()
    }

    /// A store over a list of events, numbering each by its place.
    #[derive(Default)]
    pub struct List {
        pub events: Vec<Event>,
        pub adds: usize,
        pub reads: Cell<usize>,
    }

    impl Store for List {
        type Error = Infallible;

        fn read(&self) -> Result<Vec<Numbered>, Infallible> {
            self.reads.set(self.reads.get() + 1);
            Ok(by_place(self.events.clone()))
        }

        fn add(&mut self, events: &[Event]) -> Result<(), Infallible> {
            self.adds += 1;
            self.events.extend_from_slice(events);
            Ok(())
        }
    }

    /// A store over recutils text, numbering each event by its place.
    #[derive(Default)]
    pub struct Recutils {
        pub text: String,
    }

    impl Store for Recutils {
        type Error = Refusal;

        fn read(&self) -> Result<Vec<Numbered>, Refusal> {
            rec::read(&self.text).map(by_place)
        }

        fn add(&mut self, events: &[Event]) -> Result<(), Refusal> {
            if events.is_empty() {
                return Ok(());
            }
            if !self.text.is_empty() {
                self.text.push('\n');
            }
            self.text.push_str(&rec::write(events));
            Ok(())
        }
    }

    /// A store over JSON lines, each an event's arguments, numbering each
    /// event by its place.
    #[derive(Default)]
    pub struct JsonLines {
        pub text: String,
    }

    impl Store for JsonLines {
        type Error = Refusal;

        fn read(&self) -> Result<Vec<Numbered>, Refusal> {
            json::read_lines(&self.text).map(by_place)
        }

        fn add(&mut self, events: &[Event]) -> Result<(), Refusal> {
            self.text.push_str(&json::write_lines(events));
            Ok(())
        }
    }

    /// A store over a list of its own, numbering each event it adds 10 past
    /// the one before, as a store numbers its other events between
    /// deliveries.
    #[derive(Default)]
    pub struct Skipping {
        pub events: Vec<Numbered>,
        pub adds: usize,
        pub reads: Cell<usize>,
    }

    impl Store for Skipping {
        type Error = Infallible;

        fn read(&self) -> Result<Vec<Numbered>, Infallible> {
            self.reads.set(self.reads.get() + 1);
            Ok(self.events.clone())
        }

        fn add(&mut self, events: &[Event]) -> Result<(), Infallible> {
            self.adds += 1;
            for event in events {
                let last = self.events.last().map_or(0, |last| last.number.get());
                self.events.push(Numbered {
                    number: Number::new(last + 10).unwrap(),
                    writer: WRITER.to_string(),
                    event: event.clone(),
                });
            }
            Ok(())
        }
    }

    /// A store that leaves out of its reads every delivery expiring before
    /// 2026-11-10T00:00:00Z.
    #[derive(Default)]
    pub struct DropsExpired(pub List);

    impl Store for DropsExpired {
        type Error = Infallible;

        fn read(&self) -> Result<Vec<Numbered>, Infallible> {
            let cut = Time::parse("2026-11-10T00:00:00Z", "cut")
                .unwrap()
                .instant();
            Ok(self
                .0
                .read()?
                .into_iter()
                .filter(|numbered| {
                    !matches!(&numbered.event, Event::Delivery(delivery)
                        if delivery.expires_at().instant() < cut)
                })
                .collect())
        }

        fn add(&mut self, events: &[Event]) -> Result<(), Infallible> {
            self.0.add(events)
        }
    }

    /// A store that adds no `weir-known/1` event.
    #[derive(Default)]
    pub struct LosesKnownNames(pub List);

    impl Store for LosesKnownNames {
        type Error = Infallible;

        fn read(&self) -> Result<Vec<Numbered>, Infallible> {
            self.0.read()
        }

        fn add(&mut self, events: &[Event]) -> Result<(), Infallible> {
            let kept: Vec<Event> = events
                .iter()
                .filter(|event| !matches!(event, Event::Known(_)))
                .cloned()
                .collect();
            self.0.add(&kept)
        }
    }

    /// A store that numbers every event 1.
    #[derive(Default)]
    pub struct NumbersEveryOne(pub List);

    impl Store for NumbersEveryOne {
        type Error = Infallible;

        fn read(&self) -> Result<Vec<Numbered>, Infallible> {
            Ok(self
                .0
                .read()?
                .into_iter()
                .map(|numbered| Numbered {
                    number: Number::new(1).unwrap(),
                    ..numbered
                })
                .collect())
        }

        fn add(&mut self, events: &[Event]) -> Result<(), Infallible> {
            self.0.add(events)
        }
    }
}

/// Every case's verdict, the failures said in full.
fn failed(verdicts: &[(String, Result<(), Vec<String>>)]) -> Vec<String> {
    verdicts
        .iter()
        .filter_map(|(name, verdict)| {
            verdict
                .as_ref()
                .err()
                .map(|said| format!("{name}:\n  {}", said.join("\n  ")))
        })
        .collect()
}

/// The verdict of the case `name` among `verdicts`.
fn verdict_of<'a>(
    verdicts: &'a [(String, Result<(), Vec<String>>)],
    name: &str,
) -> &'a Result<(), Vec<String>> {
    &verdicts
        .iter()
        .find(|(id, _)| id == &format!("delivery/{name}"))
        .unwrap_or_else(|| panic!("no verdict for {name}"))
        .1
}

/// The JSON line of the first event of `format` in the case's file.
fn json_of(name: &str, file: &str, format: &str) -> String {
    let case = Pack::embedded()
        .case(Shape::Delivery, name)
        .expect("the case");
    let events = weir_delivery::rec::read(case.text(file).unwrap()).unwrap();
    let event = events
        .iter()
        .find(|event| event.format() == format)
        .expect("an event of the format");
    weir_delivery::json::write(event)
}

#[test]
fn the_cases_through_a_store_of_each_spelling() {
    let pack = Pack::embedded();
    for (store, verdicts) in [
        (
            "a list",
            crate::conform_deliveries(&pack, stores::List::default),
        ),
        (
            "recutils",
            crate::conform_deliveries(&pack, stores::Recutils::default),
        ),
        (
            "JSON lines",
            crate::conform_deliveries(&pack, stores::JsonLines::default),
        ),
        (
            "numbers that skip",
            crate::conform_deliveries(&pack, stores::Skipping::default),
        ),
    ] {
        assert_eq!(verdicts.len(), THE_CASES.len(), "{store}");
        let failed = failed(&verdicts);
        assert!(failed.is_empty(), "through {store}:\n{}", failed.join("\n"));
    }
}

#[test]
fn a_store_that_drops_expired_deliveries() {
    let verdicts = crate::conform_deliveries(&Pack::embedded(), stores::DropsExpired::default);
    let said = verdict_of(&verdicts, "an-expired-delivery-is-shown")
        .as_ref()
        .expect_err("the case fails");
    let delivery = json_of(
        "an-expired-delivery-is-shown",
        "start.rec",
        "weir-delivery/3",
    );
    assert!(
        said.contains(&format!("not read back: {delivery}")),
        "{said:#?}"
    );
}

#[test]
fn a_store_that_loses_known_names() {
    let verdicts = crate::conform_deliveries(&Pack::embedded(), stores::LosesKnownNames::default);
    let said = verdict_of(&verdicts, "a-name-stays-known")
        .as_ref()
        .expect_err("the case fails");
    let known = json_of("a-name-stays-known", "start.rec", "weir-known/1");
    assert!(
        said.contains(&format!("not read back: {known}")),
        "{said:#?}"
    );
}

#[test]
fn a_case_read_from_its_folder() {
    let name = "an-expired-delivery-is-shown";
    let built_in = Pack::embedded().case(Shape::Delivery, name).unwrap();
    let dir = tempfile::tempdir().unwrap();
    built_in
        .write_to(&dir.path().join("delivery").join(name))
        .unwrap();
    let pack = Pack::read(dir.path()).unwrap();
    assert_eq!(pack.files().len(), built_in.files.len(), "its folder alone");
    let first = crate::conform_deliveries(&pack, stores::List::default);
    let second = crate::conform_deliveries(&pack, stores::Recutils::default);
    assert_eq!(first, [(format!("delivery/{name}"), Ok(()))]);
    assert_eq!(first, second, "the same verdict from its own files alone");
}

#[test]
fn a_store_implemented_outside_the_crate() {
    let case = Pack::embedded()
        .case(Shape::Delivery, "a-reader-confirms-on-receipt")
        .unwrap();
    let case = read_delivery_case(&case).unwrap();
    let mut store = stores::Skipping::default();
    crate::run_delivery_case(&case, &mut store).unwrap();
    assert_eq!(
        store.adds, 2,
        "the starting events, then what the call gave"
    );
    assert!(store.reads.get() >= 2, "read back after each add");
    let numbered: Vec<(u64, &str)> = store
        .events
        .iter()
        .map(|numbered| (numbered.number.get(), numbered.event.format()))
        .collect();
    let start = case.start.len();
    assert_eq!(
        numbered[start..],
        [
            (10 * start as u64 + 10, "weir-handover/1"),
            (10 * start as u64 + 20, "weir-confirmation/3"),
            (10 * start as u64 + 30, "weir-known/1")
        ]
    );
}

#[test]
fn every_case_through_weirs_crate() {
    let verdicts = crate::conform_deliveries(&Pack::embedded(), stores::List::default);
    assert_eq!(verdicts.len(), THE_CASES.len());
    let failed = failed(&verdicts);
    assert!(failed.is_empty(), "every case:\n{}", failed.join("\n"));
    for name in [
        "pending-in-the-order-recorded",
        "a-later-delivery-under-a-held-key-is-passed-over",
        "a-later-key-passes-the-earlier",
        "a-confirmation-at-the-position",
        "deliver-at-the-position",
        "read-after-a-position",
        "a-prune-of-a-done-delivery",
        "a-prune-of-a-delivery-not-done",
    ] {
        assert_eq!(verdict_of(&verdicts, name), &Ok(()), "{name}");
    }
}

#[test]
fn a_case_through_a_store_whose_numbers_skip() {
    let case = Pack::embedded()
        .case(Shape::Delivery, "read-after-a-position")
        .unwrap();
    let case = read_delivery_case(&case).unwrap();
    assert_eq!(
        case.call,
        crate::Call::ReadAfter {
            after: 1,
            reader: Some("planner".into())
        }
    );
    assert_eq!(
        case.expected,
        crate::Outcome::ReadAfter {
            keys: vec!["place/7f3a/end/3".into()],
            last: 3
        }
    );
    let mut store = stores::Skipping::default();
    crate::run_delivery_case(&case, &mut store).unwrap();
    let numbers: Vec<u64> = store
        .events
        .iter()
        .map(|numbered| numbered.number.get())
        .collect();
    assert_eq!(
        numbers,
        [10, 20, 30],
        "read after 10, the last number 30 read back as 3"
    );
}

#[test]
fn a_store_whose_numbers_do_not_rise() {
    let pack = Pack::embedded();
    let verdicts = crate::conform_deliveries(&pack, stores::NumbersEveryOne::default);
    assert_eq!(verdicts.len(), THE_CASES.len());
    for (name, ..) in THE_CASES {
        let case = read_delivery_case(&pack.case(Shape::Delivery, name).unwrap()).unwrap();
        let added = match &case.expected {
            crate::Outcome::Added(added) => added.len(),
            _ => 0,
        };
        match verdict_of(&verdicts, name) {
            Err(said) if case.start.len() + added >= 2 => assert!(
                said.iter().any(|said| said.starts_with("`number`: ")),
                "{name}: {said:#?}"
            ),
            Ok(()) if case.start.len() + added < 2 => {}
            verdict => panic!(
                "{name}, holding {} events: {verdict:?}",
                case.start.len() + added
            ),
        }
    }
}

#[test]
fn a_case_whose_answer_differs() {
    let built_in = Pack::embedded()
        .case(Shape::Delivery, "delivered-and-still-pending")
        .unwrap();
    let mut files: Vec<(&str, String)> = built_in
        .files
        .iter()
        .map(|(path, bytes)| (path.as_str(), String::from_utf8(bytes.clone()).unwrap()))
        .collect();
    for (path, text) in &mut files {
        if *path == "case.toml" {
            *text = text.replace("delivered = [\"notice\"]", "delivered = [\"wait\"]");
        }
    }
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (*path, text.as_str()))
        .collect();
    let case = read_delivery_case(&case_of("delivered-and-still-pending", &files)).unwrap();
    let said = crate::run_delivery_case(&case, &mut stores::List::default()).unwrap_err();
    assert_eq!(said.len(), 1, "{said:#?}");
    assert!(
        said[0].starts_with(
            "`pending` gave `planner`, not known: `place/7f3a/end/2` pending, delivered by notice"
        ),
        "{said:#?}"
    );
}
