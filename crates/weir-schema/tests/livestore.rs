//! The test schema's generated Rust, built against LiveStore's Rust client
//! and weir-instance: each event is a LiveStore event under its name, reads
//! and writes its JSON as its schema gives it, and is held to its version
//! by the generated `check`, and the events marked skippable are listed
//! (each-stores-events-have-one-schema-and-one-generator,
//! weir-instance-holds-the-one-check-of-a-value-against-its-version,
//! each-event-is-critical-unless-its-schema-marks-it-skippable).

// The generated Rust as weir-schema wrote it, which its tests hold byte for
// byte, so the crate's format task leaves it as prettyplease laid it out.
// A tool's crate exports these types; this test reads some of them alone.
#[rustfmt::skip]
#[allow(dead_code)]
#[path = "fixtures/notes/rust/mod.rs"]
mod notes;

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use livestore_schema::Event;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;
use weir_instance::{Checker, Checkers, Refused};

/// The examples an event's file gives.
fn examples(version: u32, event: &str) -> Vec<Value> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
        "tests/fixtures/notes/schema/v{version}/{event}.schema.json"
    ));
    let schema: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    schema["examples"].as_array().unwrap().clone()
}

/// Reads each of an event's examples through `T` and writes it back.
fn reads_and_writes_back<T: Event + Serialize + DeserializeOwned>(version: u32, event: &str) {
    let examples = examples(version, event);
    assert!(!examples.is_empty(), "{event} gives no example");
    for example in examples {
        let read: T = serde_json::from_value(example.clone())
            .unwrap_or_else(|error| panic!("{} refuses {example}: {error}", T::NAME));
        assert_eq!(serde_json::to_value(&read).unwrap(), example, "{}", T::NAME);
    }
}

/// Holds an event's definition to its name, and its fields to its file's
/// properties, by their wire names.
fn defines<T: Event>(version: u32, event: &str) {
    let definition = T::def();
    assert_eq!(T::NAME, format!("v{version}.{event}"));
    assert_eq!(definition.name, T::NAME);
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
        "tests/fixtures/notes/schema/v{version}/{event}.schema.json"
    ));
    let schema: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let mut properties: Vec<&String> = schema["properties"].as_object().unwrap().keys().collect();
    properties.sort();
    let fields = definition.schema.as_ref().unwrap().fields();
    let mut names: Vec<&String> = fields.iter().map(|(name, _)| name).collect();
    names.sort();
    assert_eq!(names, properties, "{}", T::NAME);
}

#[test]
fn each_event_defines_its_name() {
    defines::<notes::v1::NoteWritten>(1, "NoteWritten");
    defines::<notes::v1::NoteArchived>(1, "NoteArchived");
    defines::<notes::v2::NoteWritten>(2, "NoteWritten");
}

#[test]
fn the_test_schemas_marked_events() {
    assert_eq!(notes::SKIPPABLE, ["v1.NoteArchived"]);
}

#[test]
fn each_example_reads_and_writes_back() {
    reads_and_writes_back::<notes::v1::NoteWritten>(1, "NoteWritten");
    reads_and_writes_back::<notes::v1::NoteArchived>(1, "NoteArchived");
    reads_and_writes_back::<notes::v2::NoteWritten>(2, "NoteWritten");
}

/// The first example of v1.NoteWritten, which gives every property.
fn written() -> Value {
    examples(1, "NoteWritten").remove(0)
}

#[test]
fn an_unknown_field() {
    let mut json = written();
    json["colour"] = Value::from("red");
    json["author"]["nickname"] = Value::from("A");
    json["body"]["language"] = Value::from("en");
    let read = <notes::v1::NoteWritten as Event>::def()
        .decode(&json)
        .unwrap();
    assert_eq!(serde_json::to_value(&read).unwrap(), written());
}

#[test]
fn a_property_not_required_is_left_out() {
    let mut note: notes::v1::NoteWritten = serde_json::from_value(written()).unwrap();
    note.summary = None;
    let json = serde_json::to_value(&note).unwrap();
    assert!(json.get("summary").is_none(), "{json}");
    // A property required that may be null is written as null.
    note.title = None;
    let json = serde_json::to_value(&note).unwrap();
    assert_eq!(json["title"], Value::Null);
}

#[test]
fn a_text_past_its_pattern_reads_in_rust() {
    let mut json = written();
    json["id"] = Value::from("not a note's identity");
    let note: notes::v1::NoteWritten = serde_json::from_value(json).unwrap();
    assert_eq!(note.id.as_str(), "not a note's identity");
}

/// The instances each event's file refuses, by the event's name.
fn refused() -> serde_json::Map<String, Value> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/notes/refused.json");
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

/// The instances each event's check refuses for a property that the event's
/// version lacks and for nothing else, by the event's name: each as given,
/// and as read, without the property.
fn ignored() -> BTreeMap<String, Vec<(Value, Value)>> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/notes/ignored.json");
    let events: BTreeMap<String, Vec<BTreeMap<String, Value>>> =
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    events
        .into_iter()
        .map(|(name, instances)| {
            let pairs = instances
                .into_iter()
                .map(|instance| (instance["given"].clone(), instance["read"].clone()))
                .collect();
            (name, pairs)
        })
        .collect()
}

/// The instances the file of `name` refuses for more than a property that
/// the event's version lacks.
fn refused_past_a_property(name: &str) -> Vec<Value> {
    let ignored = &ignored()[name];
    let mut instances = refused()[name].as_array().unwrap().clone();
    instances.retain(|instance| ignored.iter().all(|(given, _)| given != instance));
    instances
}

#[test]
fn the_test_schemas_lists() {
    assert_eq!(notes::VERSIONS, [1, 2]);
    assert_eq!(
        notes::NAMES,
        ["v1.NoteArchived", "v1.NoteWritten", "v2.NoteWritten"]
    );
}

#[test]
fn the_test_schemas_instances_in_rust() {
    let refused = refused();
    for name in notes::NAMES {
        let (version, event) = name.trim_start_matches('v').split_once('.').unwrap();
        for example in examples(version.parse().unwrap(), event) {
            let held = notes::check(name, &example);
            assert!(held.is_ok(), "{name} refuses {example}: {held:?}");
        }
        let instances = refused[*name].as_array().unwrap();
        assert!(!instances.is_empty(), "{name} has no refused instance");
        for instance in instances {
            let held = notes::check(name, instance);
            assert!(
                matches!(held, Err(weir_instance::Refused::Failed { .. })),
                "{name} does not refuse {instance}: {held:?}"
            );
        }
    }
}

#[test]
fn a_text_past_its_pattern_checked() {
    let mut json = written();
    json["id"] = Value::from("not a note's identity");
    assert_eq!(
        notes::check("v1.NoteWritten", &json),
        Err(weir_instance::Refused::Failed {
            name: "v1.NoteWritten".to_string(),
            failures: vec![weir_instance::Failure {
                at: "/id".to_string(),
                keyword: "pattern".to_string(),
            }],
        })
    );
}

/// The variant an `Event` takes, by its name in the enum. The match names
/// each variant, so a variant more or less does not build.
fn variant(event: &notes::Event) -> &'static str {
    match event {
        notes::Event::NoteArchived(_) => "NoteArchived",
        notes::Event::NoteWritten(_) => "NoteWritten",
        notes::Event::V2NoteWritten(_) => "V2NoteWritten",
    }
}

/// The first example of v1.NoteArchived.
fn archived() -> Value {
    examples(1, "NoteArchived").remove(0)
}

#[test]
fn the_test_schemas_variants() {
    let events = [
        notes::Event::NoteArchived(serde_json::from_value(archived()).unwrap()),
        notes::Event::NoteWritten(serde_json::from_value(written()).unwrap()),
        notes::Event::V2NoteWritten(
            serde_json::from_value(examples(2, "NoteWritten").remove(0)).unwrap(),
        ),
    ];
    let named: Vec<(&str, &str)> = events
        .iter()
        .map(|event| (variant(event), event.name()))
        .collect();
    assert_eq!(
        named,
        [
            ("NoteArchived", "v1.NoteArchived"),
            ("NoteWritten", "v1.NoteWritten"),
            ("V2NoteWritten", "v2.NoteWritten"),
        ]
    );
    assert_eq!(notes::Event::NAMES, notes::NAMES);
}

#[test]
fn an_events_parts() {
    let example = examples(2, "NoteWritten").remove(0);
    let note: notes::v2::NoteWritten = serde_json::from_value(example.clone()).unwrap();
    let event = notes::Event::from(note);
    assert_eq!(event.name(), "v2.NoteWritten");
    assert_eq!(event.version(), 2);
    assert_eq!(event.args(), example);
}

#[test]
fn an_example_read() {
    let event = notes::Event::read("v1.NoteWritten", written()).unwrap();
    assert_eq!(variant(&event), "NoteWritten");
    assert_eq!(event.args(), written());
}

#[test]
fn a_property_that_the_version_lacks() {
    let ignored = ignored();
    for name in notes::NAMES {
        let instances = &ignored[*name];
        assert!(!instances.is_empty(), "{name} has no ignored property");
        for (given, rest) in instances {
            let held = notes::check(name, given);
            assert!(
                matches!(held, Err(weir_instance::Refused::Failed { .. })),
                "{name} does not refuse {given}: {held:?}"
            );
            let event = notes::Event::read(name, given.clone())
                .unwrap_or_else(|error| panic!("{name} does not read {given}: {error}"));
            assert_eq!(event.name(), *name);
            assert_eq!(event.args(), *rest);
        }
    }
}

#[test]
fn a_refused_instance_not_read() {
    for name in notes::NAMES {
        let instances = refused_past_a_property(name);
        assert!(!instances.is_empty(), "{name} has no refused instance");
        for instance in instances {
            let checked = notes::check(name, &instance).unwrap_err();
            assert!(
                matches!(checked, weir_instance::Refused::Failed { .. }),
                "{checked:?}"
            );
            let read = notes::Event::read(name, instance);
            assert_eq!(read, Err(checked));
        }
    }
}

#[test]
fn a_name_of_no_event() {
    let read = notes::Event::read("v1.NoteDeleted", archived());
    let refused = read.unwrap_err();
    assert_eq!(
        refused,
        weir_instance::Refused::Unknown {
            name: "v1.NoteDeleted".to_string(),
        }
    );
    assert_eq!(refused.to_string(), "the schema holds no `v1.NoteDeleted`");
}

#[test]
fn an_event_made_past_its_limit() {
    let mut note: notes::v1::NoteWritten = serde_json::from_value(written()).unwrap();
    note.title = Some("t".repeat(201));
    let input = notes::Event::from(note).input();
    assert_eq!(
        input.unwrap_err(),
        weir_instance::Refused::Failed {
            name: "v1.NoteWritten".to_string(),
            failures: vec![weir_instance::Failure {
                at: "/title".to_string(),
                keyword: "maxLength".to_string(),
            }],
        }
    );
}

#[test]
fn an_event_that_passes() {
    let note: notes::v1::NoteWritten = serde_json::from_value(written()).unwrap();
    let input = notes::Event::from(note).input().unwrap();
    assert_eq!(input.name(), "v1.NoteWritten");
    assert_eq!(input.args(), &written());
}

#[test]
fn written_and_read_back() {
    let note: notes::v1::NoteArchived = serde_json::from_value(archived()).unwrap();
    let event = notes::Event::from(note);
    let form = serde_json::to_value(&event).unwrap();
    assert_eq!(
        form,
        serde_json::json!({"name": "v1.NoteArchived", "args": archived()})
    );
    let read: notes::Event = serde_json::from_value(form).unwrap();
    assert_eq!(read, event);
}

#[test]
fn a_written_form_of_refused_arguments() {
    let instances = refused_past_a_property("v1.NoteArchived");
    assert!(!instances.is_empty());
    for instance in instances {
        let form = serde_json::json!({"name": "v1.NoteArchived", "args": instance});
        let read = serde_json::from_value::<notes::Event>(form);
        assert!(read.is_err(), "{read:?}");
    }
}

#[test]
fn a_written_form_with_a_third_field() {
    let form = serde_json::json!({"name": "v1.NoteArchived", "args": archived(), "by": "Ada"});
    let read = serde_json::from_value::<notes::Event>(form);
    assert!(read.is_err(), "{read:?}");
}

/// `written` with a property `titel` that no version has.
fn misspelt() -> Value {
    let mut json = written();
    json["titel"] = Value::from("Groceries");
    json
}

#[test]
fn a_misspelt_field() {
    let refused = notes::Event::write("v1.NoteWritten", misspelt());
    assert_eq!(
        refused,
        Err(weir_instance::Refused::Lacking {
            name: "v1.NoteWritten".to_string(),
            fields: vec!["/titel".to_string()],
        })
    );
}

#[test]
fn an_example_made() {
    for name in notes::NAMES {
        let (version, event) = name.trim_start_matches('v').split_once('.').unwrap();
        for example in examples(version.parse().unwrap(), event) {
            let made = notes::Event::write(name, example.clone()).unwrap();
            assert_eq!((made.name(), made.args()), (*name, example));
        }
    }
}

#[test]
fn the_read_beside_it() {
    let read = notes::Event::read("v1.NoteWritten", misspelt()).unwrap();
    assert_eq!(read.args(), written());
}

/// The test's own holder: the checkers that it built, by their names, and
/// how many it built.
#[derive(Default)]
struct Counting {
    held: RefCell<BTreeMap<String, Arc<Checker>>>,
    built: Cell<usize>,
}

impl Checkers for Counting {
    fn checker(&self, name: &str) -> Result<Arc<Checker>, Refused> {
        if let Some(held) = self.held.borrow().get(name) {
            return Ok(held.clone());
        }
        let built = Arc::new(notes::checker(name)?);
        self.built.set(self.built.get() + 1);
        self.held
            .borrow_mut()
            .insert(name.to_string(), built.clone());
        Ok(built)
    }
}

/// Each example of the event `name`, and each instance that the test schema
/// holds as refused.
fn instances(name: &str) -> Vec<Value> {
    let (version, event) = name.trim_start_matches('v').split_once('.').unwrap();
    let mut instances = examples(version.parse().unwrap(), event);
    let refused = refused();
    let refused = refused[name].as_array().unwrap();
    assert!(!instances.is_empty(), "{name} has no example");
    assert!(!refused.is_empty(), "{name} has no refused instance");
    instances.extend(refused.iter().cloned());
    instances
}

#[test]
fn built_checkers_answer_as_the_check() {
    for name in notes::NAMES {
        let checker = notes::checker(name).unwrap();
        for instance in instances(name) {
            assert_eq!(
                checker.check(&instance),
                notes::check(name, &instance),
                "{name}: {instance}"
            );
        }
    }
}

#[test]
fn a_checker_of_a_name_of_no_event() {
    let refused = notes::checker("v1.NoteDeleted").unwrap_err();
    assert_eq!(refused.to_string(), "the schema holds no `v1.NoteDeleted`");
    assert_eq!(notes::check("v1.NoteDeleted", &archived()), Err(refused));
}

/// The event of `name` whose type reads `args`, unchecked, or none where the
/// type does not read them.
fn unchecked(name: &str, args: Value) -> Option<notes::Event> {
    match name {
        "v1.NoteArchived" => serde_json::from_value(args)
            .ok()
            .map(notes::Event::NoteArchived),
        "v1.NoteWritten" => serde_json::from_value(args)
            .ok()
            .map(notes::Event::NoteWritten),
        "v2.NoteWritten" => serde_json::from_value(args)
            .ok()
            .map(notes::Event::V2NoteWritten),
        other => panic!("no event {other}"),
    }
}

#[test]
fn held_checkers_answer_alike() {
    let held = Counting::default();
    let input = |given: Result<livestore_schema::EventInput, Refused>| {
        given.map(|input| (input.name().to_string(), input.args().clone()))
    };
    let mut refusals = 0;
    for name in notes::NAMES {
        for instance in instances(name) {
            assert_eq!(
                notes::Event::read_by(name, instance.clone(), &held),
                notes::Event::read(name, instance.clone()),
                "{name}: {instance}"
            );
            assert_eq!(
                notes::Event::write_by(name, instance.clone(), &held),
                notes::Event::write(name, instance.clone()),
                "{name}: {instance}"
            );
            let Some(event) = unchecked(name, instance) else {
                continue;
            };
            let checked = event.check();
            refusals += usize::from(checked.is_err());
            assert_eq!(event.check_by(&held), checked, "{event:?}");
            assert_eq!(
                input(event.input_by(&held)),
                input(event.input()),
                "{event:?}"
            );
        }
    }
    assert!(refusals > 0, "no typed event was refused");
    let none = "v1.NoteDeleted";
    assert_eq!(
        notes::Event::read_by(none, archived(), &held),
        notes::Event::read(none, archived())
    );
    assert_eq!(
        notes::Event::write_by(none, archived(), &held),
        notes::Event::write(none, archived())
    );
}

#[test]
fn one_checker_for_a_hundred_reads() {
    let held = Counting::default();
    for _ in 0..100 {
        let read = notes::Event::read_by("v1.NoteWritten", written(), &held).unwrap();
        assert_eq!(read.args(), written());
    }
    assert_eq!(held.built.get(), 1);
}
