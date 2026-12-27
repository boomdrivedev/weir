use textwrap::core::display_width;

use crate::clean::{clean, is_blank};
use crate::look::Look;
use crate::row::{wrap, Row};
use crate::style::Weight;

/// How far in from its label a command stands where it goes below it.
const BELOW_LABEL: usize = 3;

/// What stands at the end of each line of a command but its last.
const CONTINUES: &str = " \\";

/// A command to copy, in cyan, behind a label, in dim where the caller gives
/// it no other weight. A command that does
/// not fit beside its label stands below it, and one longer than a line
/// breaks between its pieces, with a backslash at each break, so that a
/// copy of it still runs.
///
/// A piece is printed as the shell is to read it, whole and never broken: a
/// word, or an option with its value. The crate adds no quotes. A caller
/// that puts a value from outside into a command, such as a name or a path,
/// quotes it for the shell first, or a person who copies the command runs
/// what the value says.
///
/// A label is printed with the spaces that the caller gave it, so a caller
/// lines commands up by padding their labels. Only the spaces in front of a
/// label that opens a line are dropped.
#[derive(Clone, Debug)]
pub struct Command {
    commands: Vec<(String, Vec<String>)>,
    label: Weight,
    inset: usize,
}

impl Command {
    /// The command of `pieces`, behind `label`, which can be empty.
    pub fn new<P: AsRef<str>>(label: impl AsRef<str>, pieces: impl IntoIterator<Item = P>) -> Self {
        Self {
            commands: Vec::new(),
            label: Weight::Dim,
            inset: 0,
        }
        .and(label, pieces)
    }

    /// Puts another command on the same line of the page, behind a label of
    /// its own. Where it does not fit there, it starts the next line with
    /// its label.
    #[must_use]
    pub fn and<P: AsRef<str>>(
        mut self,
        label: impl AsRef<str>,
        pieces: impl IntoIterator<Item = P>,
    ) -> Self {
        let pieces = pieces
            .into_iter()
            .map(|piece| clean(piece.as_ref()))
            .filter(|piece| !is_blank(piece))
            .collect();
        self.commands.push((clean(label.as_ref()), pieces));
        self
    }

    /// Prints each label in `weight`, as in plain where the label is what a
    /// person reads and not only the name of the command.
    #[must_use]
    pub fn label_weight(mut self, weight: Weight) -> Self {
        self.label = weight;
        self
    }

    /// Moves the label `columns` columns in.
    #[must_use]
    pub fn inset(mut self, columns: usize) -> Self {
        self.inset = columns;
        self
    }

    pub(crate) fn lay_out(&self, look: &Look, rows: &mut Vec<Row>) {
        let mut row = Row::at(self.inset);
        for (at, (label, pieces)) in self.commands.iter().enumerate() {
            let command = pieces.join(" ");
            if at > 0 {
                if row.width() + display_width(label) + display_width(&command) <= look.room() {
                    row.push(self.label.style(), label);
                    row.push(Weight::Command.style(), &command);
                    continue;
                }
                rows.push(std::mem::replace(&mut row, Row::at(self.inset)));
            }
            self.push_label(label, look, &mut row, rows);
            self.push_command(pieces, &command, look, &mut row, rows);
        }
        rows.push(row);
    }

    /// Puts a label that opens a line into `row`, the lines before its last
    /// one into `rows` where it is longer than a line.
    fn push_label(&self, label: &str, look: &Look, row: &mut Row, rows: &mut Vec<Row>) {
        let label = label.trim_start_matches(' ');
        let words = label.trim_end_matches(' ');
        let lines = wrap(words, look.room().saturating_sub(self.inset));
        for (at, line) in lines.iter().enumerate() {
            if at > 0 {
                rows.push(std::mem::replace(row, Row::at(self.inset)));
            }
            row.push(self.label.style(), line);
        }
        row.push(self.label.style(), &label[words.len()..]);
    }

    /// Puts a command behind the label that `row` holds, or on the lines
    /// below it, the last of which `row` holds after.
    fn push_command(
        &self,
        pieces: &[String],
        command: &str,
        look: &Look,
        row: &mut Row,
        rows: &mut Vec<Row>,
    ) {
        let style = Weight::Command.style();
        let width = display_width(command);
        if row.width() + width <= look.room() {
            row.push(style, command);
            return;
        }
        let below = self.inset + BELOW_LABEL;
        if below + width <= look.room() {
            rows.push(std::mem::replace(row, Row::at(below)));
            row.push(style, command);
            return;
        }
        let column = row.width();
        let lines = break_command(pieces, look.room().saturating_sub(column));
        for (at, line) in lines.iter().enumerate() {
            if at > 0 {
                rows.push(std::mem::replace(row, Row::at(column)));
            }
            row.push(style, line);
        }
    }
}

/// The command of `pieces` in lines of `width` columns, broken between the
/// pieces alone, each line but the last with its backslash.
fn break_command(pieces: &[String], width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for (at, piece) in pieces.iter().enumerate() {
        let end = if at + 1 == pieces.len() {
            ""
        } else {
            CONTINUES
        };
        match lines.last_mut() {
            Some(line) if display_width(line) + 1 + display_width(piece) + end.len() <= width => {
                *line += " ";
                *line += piece;
            }
            last => {
                if let Some(line) = last {
                    *line += CONTINUES;
                }
                lines.push(piece.clone());
            }
        }
    }
    lines
}
