use std::time::Duration;

use textwrap::core::display_width;

use crate::clean::{clean, clean_words};
use crate::look::Look;
use crate::row::{wrap, Row};
use crate::style::{State, Weight};

/// The forms of the turning mark, one for each turn.
const FORMS: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

/// What ends the words where they do not all fit.
const CUT: &str = " ...";

/// The words of the live line: those before the time so far, those after
/// it, and a note at the right edge. [`Screen::live`](crate::Screen::live)
/// draws it.
#[derive(Clone, Debug)]
pub struct LiveLine {
    before: String,
    after: String,
    note: Option<String>,
}

impl LiveLine {
    /// The words before the time, which a space parts from it, and those
    /// after it, which start right behind it.
    pub fn new(before: impl AsRef<str>, after: impl AsRef<str>) -> Self {
        Self {
            before: clean_words(before.as_ref()).unwrap_or_default(),
            after: clean(after.as_ref()).trim_end_matches(' ').to_owned(),
            note: None,
        }
    }

    /// Gives the line a note, which is left out where it does not fit.
    #[must_use]
    pub fn note(mut self, note: impl AsRef<str>) -> Self {
        self.note = clean_words(note.as_ref());
        self
    }

    /// The line at its `turn`th turn, `elapsed` being the time so far.
    pub(crate) fn render(&self, look: &Look, turn: usize, elapsed: Duration) -> String {
        let mut row = Row::default();
        row.push(State::AtWork.style(), FORMS[turn % FORMS.len()]);
        row.go_to(2);
        let words = format!("{} {}{}", self.before, time_so_far(elapsed), self.after);
        let words = words.trim_start_matches(' ');
        row.push(
            Weight::Plain.style(),
            &cut(words, look.room() - row.width()),
        );
        if let Some(note) = &self.note {
            let note_width = display_width(note);
            if row.width() + 2 + note_width <= look.room() {
                row.go_to(look.room() - note_width);
                row.push(Weight::Dim.style(), note);
            }
        }
        row.render(look)
    }
}

/// The time so far in whole units: `59 s`, `12 min`, `1 h` or `2 h 5 min`.
pub(crate) fn time_so_far(elapsed: Duration) -> String {
    let seconds = elapsed.as_secs();
    let (hours, minutes) = (seconds / 3600, seconds / 60 % 60);
    match (hours, minutes) {
        (0, 0) => format!("{seconds} s"),
        (0, _) => format!("{minutes} min"),
        (_, 0) => format!("{hours} h"),
        _ => format!("{hours} h {minutes} min"),
    }
}

/// `words`, or as many of them as fit `width` columns with ` ...` behind. A
/// first word that does not fit is cut itself.
fn cut(words: &str, width: usize) -> String {
    if display_width(words) <= width {
        return words.to_owned();
    }
    let room = width - CUT.len();
    let first = wrap(words, room).into_iter().next().unwrap_or_default();
    let mut kept = String::new();
    for c in first.chars() {
        kept.push(c);
        if display_width(&kept) > room {
            kept.pop();
            break;
        }
    }
    kept + CUT
}
