use anstyle::Style;
use textwrap::core::display_width;
use textwrap::{Options, WordSplitter};

use crate::look::Look;
use crate::style::{State, Weight};

/// The columns of a state's word in plain output, the length of the longest
/// one, and the two spaces that part it from the words beside it, since the
/// word holds spaces itself.
const WORD_COLUMNS: usize = 13 + 2;

/// The columns of a state's mark and its space.
const MARK_COLUMNS: usize = 2;

/// One line of a page: texts beside one another, each in one style, so no
/// style crosses the end of a line, and no code counts as width.
#[derive(Debug, Default)]
pub(crate) struct Row {
    spans: Vec<(Style, String)>,
    width: usize,
}

impl Row {
    /// An empty line whose first text stands `column` columns in.
    pub(crate) fn at(column: usize) -> Self {
        let mut row = Self::default();
        row.go_to(column);
        row
    }

    /// Fills the line with spaces up to `column`, where it is shorter.
    pub(crate) fn go_to(&mut self, column: usize) {
        if column > self.width {
            self.push(Style::new(), &" ".repeat(column - self.width));
        }
    }

    /// Adds `text` behind the others, in the span of the last one where it
    /// has the same style.
    pub(crate) fn push(&mut self, style: Style, text: &str) {
        self.width += display_width(text);
        match self.spans.last_mut() {
            _ if text.is_empty() => {}
            Some((last, span)) if *last == style => *span += text,
            _ => self.spans.push((style, text.to_owned())),
        }
    }

    /// `state`'s mark, or its word in plain, and the space behind it.
    pub(crate) fn push_state(&mut self, state: State, look: &Look) {
        let column = self.width + state_columns(look);
        if look.has_color() {
            self.push(state.style(), state.mark());
        } else {
            self.push(Style::new(), state.word());
        }
        self.go_to(column);
    }

    pub(crate) fn width(&self) -> usize {
        self.width
    }

    /// The line as text behind the page's empty first column, with no end of
    /// a line and no space at its end.
    pub(crate) fn render(&self, look: &Look) -> String {
        let shown = self
            .spans
            .iter()
            .rposition(|(_, text)| !text.trim_matches(' ').is_empty())
            .map_or(0, |last| last + 1);
        let mut line = String::from(" ");
        for (at, (style, text)) in self.spans[..shown].iter().enumerate() {
            let text = if at + 1 == shown {
                text.trim_end_matches(' ')
            } else {
                text
            };
            if look.has_color() {
                line += &format!("{style}{text}{style:#}");
            } else {
                line += text;
            }
        }
        if shown == 0 {
            line.clear();
        }
        line
    }
}

/// The columns that a state takes in front of its words.
pub(crate) fn state_columns(look: &Look) -> usize {
    if look.has_color() {
        MARK_COLUMNS
    } else {
        WORD_COLUMNS
    }
}

/// `text` in lines of `width` columns, broken at spaces alone, so that a
/// name with hyphens stays whole. A word longer than a line has a line of
/// its own.
pub(crate) fn wrap(text: &str, width: usize) -> Vec<String> {
    let options = Options::new(width)
        .break_words(false)
        .word_splitter(WordSplitter::NoHyphenation);
    textwrap::wrap(text, options)
        .into_iter()
        .map(|line| line.into_owned())
        .collect()
}

/// Adds `text` to the page: its first line behind what `first` holds, and
/// each next line in the column where that one starts.
pub(crate) fn push_words(
    rows: &mut Vec<Row>,
    mut first: Row,
    weight: Weight,
    text: &str,
    look: &Look,
) {
    let column = first.width();
    let mut lines = wrap(text, look.room().saturating_sub(column)).into_iter();
    first.push(weight.style(), &lines.next().unwrap_or_default());
    rows.push(first);
    for line in lines {
        let mut row = Row::at(column);
        row.push(weight.style(), &line);
        rows.push(row);
    }
}
