//! The one reader of a length of time as a person writes it, in a settings
//! file or a command (a-length-of-time-is-a-whole-number-and-one-unit): a
//! whole number and one unit, `s`, `m`, `h`, `d` or `w`, as `90m` or `2d`.
//!
//! [`parse_duration`] reads a text within the least and the greatest time
//! that its caller's [`DurationOptions`] give, and a [`DurationError`] says
//! what is wrong with any other text and what to write in its place. The
//! caller puts its file, table and key before the error's words.
//!
//! It needs no other package, reads no clock and keeps no state
//! (no-crate-keeps-state-or-outlives-its-call), so it builds for
//! wasm32-unknown-unknown.

#![deny(missing_docs)]

use std::fmt;
use std::time::Duration;

/// Each unit with its seconds, the shortest first.
const UNITS: [(char, u64); 5] = [
    ('s', 1),
    ('m', 60),
    ('h', 60 * 60),
    ('d', 24 * 60 * 60),
    ('w', 7 * 24 * 60 * 60),
];

/// The longest time held, in seconds, so that a time read always fits a
/// signed count of seconds.
const LONGEST: u64 = i64::MAX as u64;

/// The time given as the example of the form, where the limits allow it.
const EXAMPLE: u64 = 90 * 60;

/// Reads `text` as a length of time: a whole number, one unit and nothing
/// around them. The units are `s`, `m`, `h`, `d`, a day of twenty-four
/// hours, and `w`, a week of seven days. Nought of any unit is no time at
/// all.
///
/// Any other text is refused, and so is a time that `options` do not allow,
/// a bare number and a number with a needless zero. A time past `i64::MAX`
/// seconds is over the greatest time, whatever the options.
pub fn parse_duration(text: &str, options: &DurationOptions) -> Result<Duration, DurationError> {
    let Some((parts, bare)) = split(text) else {
        return Err(options.no_form(text));
    };
    match (parts.as_slice(), bare) {
        ([], Some(number)) => Err(options.no_unit(text, number)),
        ([part], None) => {
            let time = part.seconds();
            let number = without_needless_zeros(part.number);
            if number != part.number {
                let form = format!("{number}{}", part.unit);
                return Err(options.instead(text, "starts with a needless zero", form, time));
            }
            options
                .allow(time)
                .map(Duration::from_secs)
                .map_err(|range| DurationError::new(text, &format!("is {range}")))
        }
        ([_, _, ..], None) => {
            let sum = parts
                .iter()
                .try_fold(0, |sum, part| held(part.seconds()?.checked_add(sum)?));
            Err(match sum {
                Some(time) => {
                    options.instead(text, "has more than one part", spell(time), Some(time))
                }
                None => DurationError::new(text, &format!("is {}", options.over())),
            })
        }
        _ => Err(options.no_form(text)),
    }
}

/// What a key takes: its least and its greatest time, and whether a bare
/// number counted seconds. A key's options can be one `const`:
///
/// ```
/// use std::time::Duration;
/// use weir_duration::DurationOptions;
///
/// const INTERVAL: DurationOptions = DurationOptions::new()
///     .min(Duration::from_secs(1))
///     .suggest_seconds();
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DurationOptions {
    /// The least time in seconds, nought where the key has none.
    least: u64,
    greatest: Option<u64>,
    seconds: bool,
}

impl DurationOptions {
    /// A key with no least and no greatest time.
    pub const fn new() -> DurationOptions {
        DurationOptions {
            least: 0,
            greatest: None,
            seconds: false,
        }
    }

    /// The least time that the key takes, itself allowed. A part of a second
    /// is rounded up, and a time past `i64::MAX` seconds is taken as that.
    ///
    /// # Panics
    ///
    /// Where the least time is above the greatest, a mistake of the calling
    /// code. In a `const` it stops the build.
    pub const fn min(self, least: Duration) -> DurationOptions {
        let part = if least.subsec_nanos() > 0 { 1 } else { 0 };
        DurationOptions {
            least: at_longest(least.as_secs().saturating_add(part)),
            ..self
        }
        .in_order()
    }

    /// The greatest time that the key takes, itself allowed. A part of a
    /// second is rounded down, and a time past `i64::MAX` seconds is taken
    /// as that.
    ///
    /// # Panics
    ///
    /// Where the least time is above the greatest, a mistake of the calling
    /// code. In a `const` it stops the build.
    pub const fn max(self, greatest: Duration) -> DurationOptions {
        DurationOptions {
            greatest: Some(at_longest(greatest.as_secs())),
            ..self
        }
        .in_order()
    }

    /// Says that a bare number of the key counted seconds, so that the
    /// refusal of `30` gives `30s` to write. A bare number is refused with
    /// it and without it.
    pub const fn suggest_seconds(self) -> DurationOptions {
        DurationOptions {
            seconds: true,
            ..self
        }
    }

    const fn in_order(self) -> DurationOptions {
        if let Some(greatest) = self.greatest {
            assert!(
                self.least <= greatest,
                "the least time is above the greatest"
            );
        }
        self
    }

    /// The time, where the key takes it, and otherwise the words that say
    /// which limit it is past and what to write. `None` is a time too long
    /// to hold.
    fn allow(&self, time: Option<u64>) -> Result<u64, String> {
        match time {
            Some(time) if time < self.least => Err(self.under()),
            Some(time) if time <= self.greatest.unwrap_or(LONGEST) => Ok(time),
            _ => Err(self.over()),
        }
    }

    fn under(&self) -> String {
        let least = spell(self.least);
        let write = match self.greatest {
            Some(greatest) => format!("a time from `{least}` to `{}`", spell(greatest)),
            None => format!("`{least}` or more"),
        };
        format!("under the least time, `{least}`: write {write}")
    }

    fn over(&self) -> String {
        let greatest = spell(self.greatest.unwrap_or(LONGEST));
        let write = match self.least {
            0 => format!("`{greatest}` or less"),
            least => format!("a time from `{}` to `{greatest}`", spell(least)),
        };
        format!("over the greatest time, `{greatest}`: write {write}")
    }

    /// The refusal of a text whose one meaning is `form`, of `time`: the
    /// form to write, or, where the key does not take it, its limits.
    fn instead(&self, text: &str, wrong: &str, form: String, time: Option<u64>) -> DurationError {
        match self.allow(time) {
            Ok(_) => DurationError {
                suggestion: Some(form.clone()),
                ..DurationError::new(text, &format!("{wrong}: write `{form}`"))
            },
            Err(range) => DurationError::new(text, &format!("is `{form}`, which is {range}")),
        }
    }

    /// The refusal of `number`, a text with no unit.
    fn no_unit(&self, text: &str, number: &str) -> DurationError {
        let wrong = "has no unit";
        let number = without_needless_zeros(number);
        let form = |unit: char| format!("{number}{unit}");
        if self.seconds || number == "0" {
            return self.instead(text, wrong, form('s'), seconds(number, 1));
        }
        let forms: Vec<String> = UNITS
            .iter()
            .filter(|(_, unit)| self.allow(seconds(number, *unit)).is_ok())
            .map(|(unit, _)| form(*unit))
            .collect();
        match forms.as_slice() {
            [] => self.no_form(text),
            [form] => DurationError {
                suggestion: Some(form.clone()),
                ..DurationError::new(text, &format!("{wrong}: write `{form}`"))
            },
            [first @ .., last] => DurationError::new(
                text,
                &format!("{wrong}: write `{}` or `{last}`", first.join("`, `")),
            ),
        }
    }

    /// The refusal of a text with no one meaning, with an example of the
    /// form that the key takes.
    fn no_form(&self, text: &str) -> DurationError {
        let example = match self.allow(Some(EXAMPLE)) {
            Ok(example) => example,
            Err(_) => self.greatest.unwrap_or(self.least),
        };
        DurationError::new(
            text,
            &format!(
                "is not a whole number and one unit, `s`, `m`, `h`, `d` or `w`: write one such \
                 as `{}`",
                spell(example)
            ),
        )
    }
}

/// Why a text is no length of time that its key takes: one line for a
/// person, which names the text and says what is wrong with it and what to
/// write.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DurationError {
    message: String,
    suggestion: Option<String>,
}

impl DurationError {
    /// The refusal of `text` with no suggestion, `text` in backticks with
    /// each character that breaks a line or controls a terminal escaped.
    fn new(text: &str, wrong: &str) -> DurationError {
        let mut message = String::from("`");
        for c in text.chars() {
            if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') {
                message.extend(c.escape_default());
            } else {
                message.push(c);
            }
        }
        message.push_str("` ");
        message.push_str(wrong);
        DurationError {
            message,
            suggestion: None,
        }
    }

    /// The text to write in place of the one refused, where exactly one form
    /// means what was written and the key takes it. It reads under the same
    /// options.
    pub fn suggestion(&self) -> Option<&str> {
        self.suggestion.as_deref()
    }
}

impl fmt::Display for DurationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for DurationError {}

/// A number, as its digits are written, and its unit.
struct Part<'a> {
    number: &'a str,
    unit: char,
    unit_seconds: u64,
}

impl Part<'_> {
    fn seconds(&self) -> Option<u64> {
        seconds(self.number, self.unit_seconds)
    }
}

/// The parts of `text`, each a number and a unit, and the number with no
/// unit after them, or none where the text holds anything else.
fn split(text: &str) -> Option<(Vec<Part<'_>>, Option<&str>)> {
    let mut parts = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        let (number, after) = rest.split_at(digits);
        if number.is_empty() {
            return None;
        }
        let Some(written) = after.chars().next() else {
            return Some((parts, Some(number)));
        };
        let (unit, unit_seconds) = UNITS.into_iter().find(|(unit, _)| *unit == written)?;
        parts.push(Part {
            number,
            unit,
            unit_seconds,
        });
        rest = &after[unit.len_utf8()..];
    }
    Some((parts, None))
}

/// The seconds of `number` of a unit, or none where they are too many to
/// hold.
fn seconds(number: &str, unit_seconds: u64) -> Option<u64> {
    held(number.parse::<u64>().ok()?.checked_mul(unit_seconds)?)
}

/// `time` where it is no longer than the longest held.
fn held(time: u64) -> Option<u64> {
    (time <= LONGEST).then_some(time)
}

const fn at_longest(time: u64) -> u64 {
    if time > LONGEST {
        LONGEST
    } else {
        time
    }
}

fn without_needless_zeros(number: &str) -> &str {
    match number.trim_start_matches('0') {
        "" => "0",
        number => number,
    }
}

/// `time` in the largest unit that holds it whole, and nought as `0s`.
fn spell(time: u64) -> String {
    let (unit, unit_seconds) = UNITS
        .into_iter()
        .rev()
        .find(|(_, seconds)| time > 0 && time.is_multiple_of(*seconds))
        .unwrap_or(UNITS[0]);
    format!("{}{unit}", time / unit_seconds)
}

#[cfg(test)]
mod tests;
