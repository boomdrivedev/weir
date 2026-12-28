use textwrap::core::display_width;

use crate::clean::clean_words;
use crate::look::Look;
use crate::row::{push_words, Row};
use crate::style::Weight;

/// How far in a heading's note stands where it goes below the heading.
const NOTE_COLUMN: usize = 3;

/// A heading in bold, with a note in dim that ends at the right edge, or
/// stands below the heading where the two do not fit on one line.
#[derive(Clone, Debug)]
pub struct Heading {
    text: String,
    note: Option<String>,
}

impl Heading {
    /// A heading with no note.
    pub fn new(text: impl AsRef<str>) -> Self {
        Self {
            text: clean_words(text.as_ref()).unwrap_or_default(),
            note: None,
        }
    }

    /// Gives the heading its note.
    #[must_use]
    pub fn note(mut self, note: impl AsRef<str>) -> Self {
        self.note = clean_words(note.as_ref());
        self
    }

    pub(crate) fn lay_out(&self, look: &Look, rows: &mut Vec<Row>) {
        if let Some(note) = &self.note {
            let note_width = display_width(note);
            if display_width(&self.text) + 2 + note_width <= look.room() {
                let mut row = Row::default();
                row.push(Weight::Bold.style(), &self.text);
                row.go_to(look.room() - note_width);
                row.push(Weight::Dim.style(), note);
                rows.push(row);
                return;
            }
        }
        push_words(rows, Row::default(), Weight::Bold, &self.text, look);
        if let Some(note) = &self.note {
            push_words(rows, Row::at(NOTE_COLUMN), Weight::Dim, note, look);
        }
    }
}
