use crate::clean::clean_words;
use crate::look::Look;
use crate::row::{push_words, Row};
use crate::style::Weight;

/// Words in one weight, wrapped under themselves.
#[derive(Clone, Debug)]
pub struct Words {
    weight: Weight,
    text: String,
    inset: usize,
}

impl Words {
    /// `text` in `weight`.
    pub fn new(weight: Weight, text: impl AsRef<str>) -> Self {
        Self {
            weight,
            text: clean_words(text.as_ref()).unwrap_or_default(),
            inset: 0,
        }
    }

    /// Moves the words `columns` columns in.
    #[must_use]
    pub fn inset(mut self, columns: usize) -> Self {
        self.inset = columns;
        self
    }

    pub(crate) fn lay_out(&self, look: &Look, rows: &mut Vec<Row>) {
        push_words(rows, Row::at(self.inset), self.weight, &self.text, look);
    }
}
