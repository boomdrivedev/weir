use textwrap::core::display_width;

use crate::clean::clean_words;
use crate::look::Look;
use crate::row::{push_words, wrap, Row};
use crate::style::{State, Weight};

/// The width of the terminal from which an item's note stands at the right
/// edge.
const NOTE_BESIDE_FROM: usize = 70;

/// The columns of a number and the spaces behind it.
const NUMBER_COLUMNS: usize = 3;

/// A state's mark or a number, then a title, a note at the right edge of the
/// title's first line, and lines of words under the title. The note stands
/// below the title in a terminal under 70 columns, and at any width where
/// it is longer than half of the line.
///
/// The title of a numbered item is bold, and that of an item that is done
/// is dim. The note is dim, but bold for an item that waits for the person
/// or that failed.
#[derive(Clone, Debug)]
pub struct Item {
    lead: Lead,
    title: String,
    note: Option<String>,
    words: Vec<String>,
    inset: usize,
    bold: bool,
}

#[derive(Clone, Copy, Debug)]
enum Lead {
    State(State),
    Number(usize),
}

impl Item {
    /// An item in `state`. Where `title` is empty, or empty once it is
    /// cleaned, the state's own word stands in its place.
    pub fn new(state: State, title: impl AsRef<str>) -> Self {
        let title = clean_words(title.as_ref()).unwrap_or_else(|| state.word().to_owned());
        Self::with_lead(Lead::State(state), title)
    }

    /// An item with `number` in front.
    pub fn numbered(number: usize, title: impl AsRef<str>) -> Self {
        let title = clean_words(title.as_ref()).unwrap_or_default();
        Self::with_lead(Lead::Number(number), title)
    }

    fn with_lead(lead: Lead, title: String) -> Self {
        Self {
            lead,
            title,
            note: None,
            words: Vec::new(),
            inset: 0,
            bold: false,
        }
    }

    /// Gives the item its note.
    #[must_use]
    pub fn note(mut self, note: impl AsRef<str>) -> Self {
        self.note = clean_words(note.as_ref());
        self
    }

    /// Adds words under the title and under the words given before.
    #[must_use]
    pub fn words(mut self, words: impl AsRef<str>) -> Self {
        self.words.extend(clean_words(words.as_ref()));
        self
    }

    /// Moves the item `columns` columns in: two, under a heading.
    #[must_use]
    pub fn inset(mut self, columns: usize) -> Self {
        self.inset = columns;
        self
    }

    /// Makes the title bold, as for what waits for the person above a list.
    /// The title of an item that is done stays dim.
    #[must_use]
    pub fn bold(mut self) -> Self {
        self.bold = true;
        self
    }

    pub(crate) fn lay_out(&self, look: &Look, rows: &mut Vec<Row>) {
        let mut first = Row::at(self.inset);
        match self.lead {
            Lead::State(state) => first.push_state(state, look),
            Lead::Number(number) => {
                let number = number.to_string();
                let columns = NUMBER_COLUMNS.max(number.len() + 1);
                // In the color of a mark, since it stands in a mark's place.
                first.push(State::AtWork.style(), &number);
                first.go_to(self.inset + columns);
            }
        }
        let column = first.width();
        let room = look.room().saturating_sub(column);
        match &self.note {
            Some(note) if self.note_fits_beside(note, room, look) => {
                let note_width = display_width(note);
                for (at, line) in wrap(&self.title, room - note_width - 2).iter().enumerate() {
                    let mut row = if at == 0 {
                        std::mem::take(&mut first)
                    } else {
                        Row::at(column)
                    };
                    row.push(self.title_weight().style(), line);
                    if at == 0 {
                        row.go_to(look.room() - note_width);
                        row.push(self.note_weight().style(), note);
                    }
                    rows.push(row);
                }
            }
            note => {
                push_words(rows, first, self.title_weight(), &self.title, look);
                if let Some(note) = note {
                    push_words(rows, Row::at(column), self.note_weight(), note, look);
                }
            }
        }
        for words in &self.words {
            push_words(rows, Row::at(column), Weight::Plain, words, look);
        }
    }

    /// Whether `note` stands at the right edge, `room` being the columns
    /// from the title's start: the terminal is wide enough, the note is no
    /// longer than half of the line, and no word of the title is so long
    /// that it would run into the note or under it.
    fn note_fits_beside(&self, note: &str, room: usize, look: &Look) -> bool {
        let note = display_width(note);
        if look.width() < NOTE_BESIDE_FROM || note * 2 > look.room() || note + 2 >= room {
            return false;
        }
        wrap(&self.title, room - note - 2)
            .iter()
            .all(|line| display_width(line) + 2 + note <= room)
    }

    fn title_weight(&self) -> Weight {
        match self.lead {
            Lead::State(State::Done) => Weight::Dim,
            Lead::State(_) if !self.bold => Weight::Plain,
            _ => Weight::Bold,
        }
    }

    fn note_weight(&self) -> Weight {
        match self.lead {
            Lead::State(State::Waits | State::Failed) => Weight::Bold,
            _ => Weight::Dim,
        }
    }
}
