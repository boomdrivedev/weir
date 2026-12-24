//! The readings every table of the format shares: a field's path, a flag,
//! a list of strings, and the keys the format does not name.

use std::time::Duration;

use toml::{Table, Value};
use weir_duration::{parse_duration, DurationOptions};

use crate::name::fault;
use crate::refusal::Problems;

/// A key as a field's path writes it: bare where TOML allows a bare key,
/// which is where the key is a name, quoted otherwise, so that
/// `kinds."a.b"` is never read as `kinds.a.b`.
pub(crate) fn key(name: &str) -> String {
    if fault(name).is_none() {
        name.to_owned()
    } else {
        Value::String(name.to_owned()).to_string()
    }
}

/// The path of the field `name` of the table at `at`.
pub(crate) fn field(at: &str, name: &str) -> String {
    format!("{at}.{}", key(name))
}

/// A flag that may be left out: `None` when left out, the boolean when it
/// is one, and otherwise `None` with the field refused, so that every flag
/// is refused in one place and in the same words
/// (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
pub(crate) fn flag(table: &Table, name: &str, at: &str, problems: &mut Problems) -> Option<bool> {
    match table.get(name)? {
        Value::Boolean(flag) => Some(*flag),
        _ => {
            problems.refuse(&field(at, name), "must be true or false");
            None
        }
    }
}

/// A flag the format gives a default: [`flag`], false when left out or
/// refused.
pub(crate) fn boolean(table: &Table, name: &str, at: &str, problems: &mut Problems) -> bool {
    flag(table, name, at, problems).unwrap_or(false)
}

/// A list of strings: empty when left out, refused when not an array of
/// strings.
pub(crate) fn strings(table: &Table, name: &str, at: &str, problems: &mut Problems) -> Vec<String> {
    let Some(value) = table.get(name) else {
        return Vec::new();
    };
    match value.as_array().and_then(|items| {
        items
            .iter()
            .map(|item| item.as_str().map(str::to_owned))
            .collect::<Option<Vec<_>>>()
    }) {
        Some(items) => items,
        None => {
            problems.refuse(&field(at, name), "must be an array of strings");
            Vec::new()
        }
    }
}

/// The length of time that `value` holds at `at`, as a stage's `quiet` and
/// a guard's `older` give one: a whole number and one unit
/// (a-length-of-time-is-a-whole-number-and-one-unit). Any other value is
/// `None` with the field refused, a bare number with the forms to write in
/// quotes.
pub(crate) fn duration(value: &Value, at: &str, problems: &mut Problems) -> Option<Duration> {
    let read = |text: &str| parse_duration(text, &DurationOptions::new());
    let refused = match value {
        Value::String(text) => match read(text) {
            Ok(time) => return Some(time),
            Err(error) => error.to_string(),
        },
        Value::Integer(number) => match read(&number.to_string()) {
            Ok(time) => return Some(time),
            Err(error) => format!("{error}, in quotes"),
        },
        _ => "must be a duration written as a string, such as \"45m\"".to_owned(),
    };
    problems.refuse(at, refused);
    None
}

/// Every key of `table` but those the format names, unread and as written
/// (the-kind-format-is-weirs-and-read-through-weir-kinds-alone).
pub(crate) fn unnamed(table: &Table, named: &[&str]) -> Table {
    table
        .iter()
        .filter(|(name, _)| !named.contains(&name.as_str()))
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect()
}
