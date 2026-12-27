use textwrap::core::display_width;

use crate::clean::clean_words;
use crate::look::Look;
use crate::row::{push_words, state_columns, Row};
use crate::style::{State, Weight};

/// The columns of a time and the space behind it.
const TIME_COLUMNS: usize = 6;

/// A line with a time in front, in a column of its own, which stays empty
/// where the time is an empty text. Behind it stands a title, a state with
/// its words, or words alone, which start where a state's words do.
#[derive(Clone, Debug)]
pub struct Line {
    time: String,
    lead: Lead,
    text: String,
}

#[derive(Clone, Copy, Debug)]
enum Lead {
    Title,
    State(State),
    Words,
}

impl Line {
    /// A title in bold behind `time`.
    pub fn title(time: impl AsRef<str>, title: impl AsRef<str>) -> Self {
        Self::new(time.as_ref(), Lead::Title, title.as_ref())
    }

    /// A state and its words behind `time`, the words in bold where they
    /// wait for the person. Where `words` is empty, or empty once it is
    /// cleaned, the state's own word stands in its place.
    pub fn state(time: impl AsRef<str>, state: State, words: impl AsRef<str>) -> Self {
        let mut line = Self::new(time.as_ref(), Lead::State(state), words.as_ref());
        if line.text.is_empty() {
            line.text = state.word().to_owned();
        }
        line
    }

    /// Words alone behind `time`, in the column of a state's words.
    pub fn words(time: impl AsRef<str>, words: impl AsRef<str>) -> Self {
        Self::new(time.as_ref(), Lead::Words, words.as_ref())
    }

    fn new(time: &str, lead: Lead, text: &str) -> Self {
        Self {
            time: clean_words(time).unwrap_or_default(),
            lead,
            text: clean_words(text).unwrap_or_default(),
        }
    }

    pub(crate) fn lay_out(&self, look: &Look, rows: &mut Vec<Row>) {
        let mut row = Row::default();
        row.push(Weight::Dim.style(), &self.time);
        row.go_to(TIME_COLUMNS.max(display_width(&self.time) + 1));
        let weight = match self.lead {
            Lead::Title => Weight::Bold,
            Lead::State(state) => {
                row.push_state(state, look);
                if state == State::Waits {
                    Weight::Bold
                } else {
                    Weight::Plain
                }
            }
            Lead::Words => {
                row.go_to(row.width() + state_columns(look));
                Weight::Plain
            }
        };
        push_words(rows, row, weight, &self.text, look);
    }
}
