//! A rule's item is named for its rule and its window's close
//! (weir-policy-holds-the-facts-and-the-policy-and-a-rules-move-is-formed-at-the-tip-its-write-lands-on).

use crate::{Policy, Rule};
use jiff::tz::{TimeZone, TimeZoneDatabase};
use jiff::Timestamp;
use proptest::prelude::*;
use weir_words::{clean, find, first_secret_in_written, Known};

const C9: &str = include_str!("../../tests/c9.toml");

fn instant(text: &str) -> Timestamp {
    text.parse().expect(text)
}

fn c9_rule(name: &str) -> Rule {
    Policy::read(C9)
        .expect("C.9's policy")
        .rules()
        .iter()
        .find(|rule| rule.name == name)
        .cloned()
        .expect(name)
}

fn windowed(window: &str) -> Rule {
    let settings = format!(
        "[[rules]]\nname = \"mornings\"\nmatch = {{ all = [] }}\nperson = \"a look\"\npriority = \"normal\"\nwindow = \"{window}\"\n"
    );
    Policy::read(&settings).expect("a policy").rules()[0].clone()
}

#[test]
fn an_item_named_for_its_windows_next_time() {
    assert_eq!(
        c9_rule("point-releases").item_name(instant("2026-11-12T10:05:00Z"), &TimeZone::UTC),
        "point-releases-20261112T103000Z"
    );
}

#[test]
fn an_item_of_a_rule_with_no_window_is_named_for_its_making() {
    assert_eq!(
        c9_rule("a-clients-ask").item_name(instant("2026-11-12T10:05:07Z"), &TimeZone::UTC),
        "a-clients-ask-20261112T100507Z"
    );
}

#[test]
fn a_window_read_in_the_machines_zone() {
    let zone = TimeZoneDatabase::bundled()
        .get("America/New_York")
        .expect("a zone");
    let name = windowed("0 9 * * *").item_name(instant("2026-11-12T15:00:00Z"), &zone);
    assert!(name.ends_with("-20261113T140000Z"), "{name}");
    let name = windowed("0 9 * * *").item_name(instant("2026-11-12T15:00:00Z"), &TimeZone::UTC);
    assert!(name.ends_with("-20261113T090000Z"), "{name}");
}

#[test]
fn a_window_that_names_no_later_time() {
    let name = windowed("0 0 30 2 *").item_name(instant("2026-11-12T10:05:07Z"), &TimeZone::UTC);
    assert_eq!(name, "mornings-20261112T100507Z");
}

/// The windows that give each form of an item's name: none, for its making; one
/// that closes, for its close; and one that names no later time, for its making.
const WINDOWS: [&str; 3] = ["", "window = \"*/30 * * * *\"", "window = \"0 0 30 2 *\""];

/// The name that a rule called `name` with `window` gives an item made at
/// `made_at`.
fn item_of(name: &str, window: &str, made_at: Timestamp) -> String {
    let settings = format!(
        "[[rules]]\nname = \"{name}\"\nmatch = {{ all = [] }}\nperson = \"a look\"\npriority = \"normal\"\n{window}\n"
    );
    let policy = Policy::read(&settings).expect("a policy");
    policy.rules()[0].item_name(made_at, &TimeZone::UTC)
}

/// Holds `item` to being no secret in any words, and to staying as it is where
/// words are cleaned.
fn passes(item: &str) {
    assert_eq!(find(item), None, "{item}");
    assert_eq!(first_secret_in_written(item), None, "{item}");
    assert!(!clean(item, &Known::default()).changed, "{item}");
}

/// A policy sets no most length for a rule's name, so the longest here is far
/// past any that a person writes.
#[test]
fn an_items_name_is_no_secret_at_any_length() {
    let words = "acme-patches-v2-".repeat(256);
    let made_at = instant("2026-11-19T10:10:00Z");
    for long in 1..=80 {
        for window in &WINDOWS[..2] {
            passes(&item_of(&words[..long], window, made_at));
        }
    }
    // To find that a window names no later time takes long, so it is asked for
    // few lengths.
    for long in [1, 12, 15, 16, 32, words.len()] {
        for window in WINDOWS {
            passes(&item_of(&words[..long], window, made_at));
        }
    }
}

proptest! {
    // Any rule's name, an issuer's prefix among its parts, at any time. A name
    // that reads as a secret itself, as a token does, stays one in its item's.
    #[test]
    fn an_items_name_holds_a_secret_only_where_its_rules_does(
        parts in prop::collection::vec(
            prop_oneof![
                "[a-z]{1,12}",
                "[a-z0-9]{0,20}",
                "[0-9]{1,8}",
                prop::sample::select(vec!["glpat", "xapp", "xoxb", "sk", "pypi", "npm", "bearer"])
                    .prop_map(str::to_string),
            ],
            1..8,
        ),
        second in 0..4_102_444_800_i64,
    ) {
        let name = parts.join("-");
        prop_assume!(!name.is_empty());
        let made_at = Timestamp::from_second(second).expect("a time");
        for window in &WINDOWS[..2] {
            let item = item_of(&name, window, made_at);
            match find(&name) {
                None => passes(&item),
                held => prop_assert_eq!(find(&item), held, "{}", item),
            }
        }
    }
}
