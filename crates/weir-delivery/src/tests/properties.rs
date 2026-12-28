//! The rules over every store's events, each one property test over
//! generated calls and numberings that skip
//! (a-rule-over-every-input-is-one-property-test): the store's numbers
//! change no answer but its numbers (a-reader-keeps-its-own-position,
//! the-delivery-calls-are-functions-over-records-and-times), and a prune
//! names only done deliveries
//! (a-prune-keeps-each-readers-position-and-the-logs-last-number).

use std::collections::HashMap;

use proptest::prelude::*;

use crate::{
    confirm, deliver, pending, prune, read_after, record, Confirmation, Confirmed, Delivered,
    Delivery, Event, Key, Message, Number, Numbered, Pending, Position, ReadAfter, Reader,
    Recorded, Refusal, Span, Time,
};

const READERS: [&str; 3] = ["ops", "planner", "reviewer"];
const NOW: &str = "2026-11-12T09:00:00-05:00";

/// The readers a mask names, at least one.
fn readers(mask: u8) -> Vec<&'static str> {
    READERS
        .iter()
        .enumerate()
        .filter(|(place, _)| mask & (1 << place) != 0)
        .map(|(_, reader)| *reader)
        .collect()
}

/// The `n`th time, a minute apart.
fn time(n: usize) -> String {
    format!("2026-11-08T{:02}:{:02}:00-05:00", 11 + n / 60, n % 60)
}

fn key(key: usize) -> String {
    format!("place/7f3a/end/{key}")
}

/// One call a deliverer makes, or one event committed past the calls, by
/// the place of its key among a few and of its reader among `READERS`.
#[derive(Clone, Debug)]
enum Call {
    Record {
        key: usize,
        readers: u8,
    },
    Hand {
        key: usize,
        reader: usize,
        confirms: bool,
    },
    Confirm {
        key: usize,
        reader: usize,
    },
    /// A delivery committed under a key held or not, as two records made
    /// before either settled commit.
    Delivery {
        key: usize,
        readers: u8,
    },
    /// A confirmation committed whatever the events hold before it.
    Confirmation {
        key: usize,
        reader: usize,
    },
}

fn call() -> impl Strategy<Value = Call> {
    prop_oneof![
        3 => (0..8usize, 1..8u8).prop_map(|(key, readers)| Call::Record { key, readers }),
        2 => (0..8usize, 0..3usize, any::<bool>())
            .prop_map(|(key, reader, confirms)| Call::Hand { key, reader, confirms }),
        3 => (0..8usize, 0..3usize).prop_map(|(key, reader)| Call::Confirm { key, reader }),
        1 => (0..8usize, 1..8u8).prop_map(|(key, readers)| Call::Delivery { key, readers }),
        1 => (0..8usize, 0..3usize).prop_map(|(key, reader)| Call::Confirmation { key, reader }),
    ]
}

/// What one call gave.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Answer {
    Recorded(Recorded),
    Delivered(Delivered),
    Confirmed(Confirmed),
    Refused(Refusal),
    Committed,
}

/// A store numbering each event it commits `gaps` past the one before, in
/// turn: every gap 1 numbers each event by its place.
struct Store<'g> {
    events: Vec<Numbered>,
    gaps: &'g [u64],
    /// Each number's place among the events, from 1.
    places: HashMap<u64, u64>,
}

impl<'g> Store<'g> {
    fn new(gaps: &'g [u64]) -> Store<'g> {
        Store {
            events: Vec::new(),
            gaps,
            places: HashMap::from([(0, 0)]),
        }
    }

    fn commit(&mut self, add: Vec<Event>) {
        for event in add {
            let place = self.events.len() as u64 + 1;
            let gap = self.gaps[self.events.len() % self.gaps.len()];
            let number = self.events.last().map_or(0, |last| last.number.get()) + gap;
            self.places.insert(number, place);
            self.events.push(Numbered {
                number: Number::new(number).unwrap(),
                writer: super::WRITER.to_string(),
                event,
            });
        }
    }

    /// The store's number of the event at `place`, 0 before every event.
    fn number(&self, place: u64) -> u64 {
        match place {
            0 => 0,
            place => self.events[place as usize - 1].number.get(),
        }
    }

    fn place(&self, number: Number) -> Number {
        Number::new(self.places[&number.get()]).unwrap()
    }

    fn placed_position(&self, position: &Position) -> Position {
        Position {
            number: self.place(position.number),
            ..position.clone()
        }
    }

    /// `answer` with each number read back as its event's place.
    fn placed(&self, answer: Answer) -> Answer {
        match answer {
            Answer::Recorded(Recorded::Held { number, delivery }) => {
                Answer::Recorded(Recorded::Held {
                    number: self.place(number),
                    delivery,
                })
            }
            Answer::Delivered(Delivered::AlreadyConfirmed(position)) => {
                Answer::Delivered(Delivered::AlreadyConfirmed(self.placed_position(&position)))
            }
            Answer::Confirmed(Confirmed::AlreadyConfirmed(position)) => {
                Answer::Confirmed(Confirmed::AlreadyConfirmed(self.placed_position(&position)))
            }
            other => other,
        }
    }

    /// What `pending` gives, each number read back as its event's place.
    fn pending(&self) -> Pending {
        let mut pending = pending(&self.events, NOW).unwrap();
        for reader in &mut pending.readers {
            for delivery in &mut reader.deliveries {
                delivery.number = self.place(delivery.number);
            }
        }
        for position in &mut pending.positions {
            position.number = self.place(position.number);
        }
        pending
    }

    /// What `read_after` gives after the event at `place`, each number read
    /// back as its event's place.
    fn read_after(&self, place: u64, reader: Option<&str>) -> ReadAfter {
        let mut read = read_after(&self.events, self.number(place), reader).unwrap();
        for delivery in &mut read.deliveries {
            delivery.number = self.place(delivery.number);
        }
        read.last = self.places[&read.last];
        read
    }

    /// Makes `call` over the events, commits what it gives, and gives what
    /// it answered.
    fn call(&mut self, n: usize, call: &Call) -> Answer {
        let at = time(n);
        let answer = match *call {
            Call::Record {
                key: k,
                readers: mask,
            } => match record(&self.events, &key(k), "m", &readers(mask), &at, 86400) {
                Ok(recorded) => Answer::Recorded(recorded),
                Err(refused) => Answer::Refused(refused),
            },
            Call::Hand {
                key: k,
                reader,
                confirms,
            } => match deliver(
                &self.events,
                &key(k),
                READERS[reader],
                "notice",
                &at,
                confirms,
            ) {
                Ok(delivered) => Answer::Delivered(delivered),
                Err(refused) => Answer::Refused(refused),
            },
            Call::Confirm { key: k, reader } => {
                match confirm(&self.events, &key(k), READERS[reader], &at) {
                    Ok(confirmed) => Answer::Confirmed(confirmed),
                    Err(refused) => Answer::Refused(refused),
                }
            }
            Call::Delivery {
                key: k,
                readers: mask,
            } => {
                let delivery = Delivery::new(
                    Key::parse(&key(k)).unwrap(),
                    Message::parse("a later message").unwrap(),
                    readers(mask)
                        .into_iter()
                        .map(|name| Reader::parse(name).unwrap())
                        .collect(),
                    Time::parse(&at, "at").unwrap(),
                    Span::seconds(60).unwrap(),
                )
                .unwrap();
                self.commit(vec![delivery.into()]);
                return Answer::Committed;
            }
            Call::Confirmation { key: k, reader } => {
                self.commit(vec![Confirmation {
                    key: Key::parse(&key(k)).unwrap(),
                    reader: Reader::parse(READERS[reader]).unwrap(),
                    at: Time::parse(&at, "at").unwrap(),
                }
                .into()]);
                return Answer::Committed;
            }
        };
        let add = match &answer {
            Answer::Recorded(Recorded::Add(delivery)) => vec![delivery.clone().into()],
            Answer::Delivered(Delivered::Add(add)) | Answer::Confirmed(Confirmed::Add(add)) => {
                add.clone()
            }
            _ => Vec::new(),
        };
        self.commit(add);
        self.placed(answer)
    }
}

/// The store `calls` leave, numbering its events `gaps` apart in turn, and
/// what each call answered.
fn called<'g>(calls: &[Call], gaps: &'g [u64]) -> (Store<'g>, Vec<Answer>) {
    let mut store = Store::new(gaps);
    let answers = calls
        .iter()
        .enumerate()
        .map(|(n, call)| store.call(n, call))
        .collect();
    (store, answers)
}

proptest! {
    #[test]
    fn the_stores_numbers_change_no_answer(
        calls in prop::collection::vec(call(), 0..32),
        gaps in prop::collection::vec(1..12u64, 1..6),
    ) {
        let (by_place, placed) = called(&calls, &[1]);
        let (skipping, answers) = called(&calls, &gaps);
        prop_assert_eq!(&answers, &placed, "each call answers alike, but for its numbers");
        let events = |store: &Store| -> Vec<Event> {
            store.events.iter().map(|numbered| numbered.event.clone()).collect()
        };
        prop_assert_eq!(events(&skipping), events(&by_place));
        prop_assert_eq!(skipping.pending(), by_place.pending());
        for place in 0..=by_place.events.len() as u64 {
            for reader in [None, Some("planner")] {
                prop_assert_eq!(
                    skipping.read_after(place, reader),
                    by_place.read_after(place, reader),
                    "after {}, for {:?}", place, reader
                );
            }
        }
    }

    #[test]
    fn a_prune_names_only_done_deliveries(
        calls in prop::collection::vec(call(), 0..32),
        gaps in prop::collection::vec(1..12u64, 1..6),
    ) {
        let (store, _) = called(&calls, &gaps);
        let before = pending(&store.events, NOW).unwrap();
        let done: Vec<&str> = before.done.iter().map(Key::as_str).collect();
        let numbers: HashMap<String, Number> = read_after(&store.events, 0, None)
            .unwrap()
            .deliveries
            .into_iter()
            .map(|delivery| (delivery.event.key().to_string(), delivery.number))
            .collect();
        let pruned = prune(&store.events, &done).unwrap();
        let named: Vec<(&str, Number)> =
            pruned.iter().map(|pruned| (pruned.key.as_str(), pruned.number)).collect();
        let expected: Vec<(&str, Number)> =
            done.iter().map(|key| (*key, numbers[*key])).collect();
        prop_assert_eq!(named, expected, "each done delivery, at its number, in number order");
        for key in numbers.keys() {
            let alone = prune(&store.events, &[key.as_str()]);
            if done.contains(&key.as_str()) {
                prop_assert!(alone.is_ok(), "{} is done: {:?}", key, alone);
            } else {
                let refused = alone.unwrap_err();
                prop_assert_eq!(&refused.field, "keys");
                prop_assert!(refused.reason.contains("is not done"), "{}", refused);
            }
        }
        prop_assert_eq!(pending(&store.events, NOW).unwrap(), before, "nothing is dropped");
    }
}
