use crate::command::Command;
use crate::heading::Heading;
use crate::item::Item;
use crate::line::Line;
use crate::look::Look;
use crate::row::Row;
use crate::words::Words;

/// The parts to print, in their order. [`Screen::print`](crate::Screen::print)
/// prints a page, and [`Page::render`] gives it as text.
#[derive(Clone, Debug, Default)]
pub struct Page {
    /// Each part, or nothing for an empty line.
    parts: Vec<Option<Part>>,
}

impl Page {
    /// A page with nothing on it.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a part below the others.
    pub fn push(&mut self, part: impl Into<Part>) {
        self.parts.push(Some(part.into()));
    }

    /// Adds an empty line below the others.
    pub fn blank(&mut self) {
        self.parts.push(None);
    }

    /// The page as text in `look`, each line with its end.
    pub fn render(&self, look: &Look) -> String {
        let mut rows = Vec::new();
        for part in &self.parts {
            match part {
                None => rows.push(Row::default()),
                Some(Part::Heading(part)) => part.lay_out(look, &mut rows),
                Some(Part::Item(part)) => part.lay_out(look, &mut rows),
                Some(Part::Line(part)) => part.lay_out(look, &mut rows),
                Some(Part::Command(part)) => part.lay_out(look, &mut rows),
                Some(Part::Words(part)) => part.lay_out(look, &mut rows),
            }
        }
        rows.iter().map(|row| row.render(look) + "\n").collect()
    }
}

/// One part of a [`Page`], which each kind of part turns into.
#[derive(Clone, Debug)]
pub enum Part {
    /// A heading, with a note at the right edge.
    Heading(Heading),
    /// A state or a number with a title, a note and words.
    Item(Item),
    /// A line with a time in front.
    Line(Line),
    /// A command to copy, or several.
    Command(Command),
    /// Words in one weight.
    Words(Words),
}

impl From<Heading> for Part {
    fn from(part: Heading) -> Self {
        Self::Heading(part)
    }
}

impl From<Item> for Part {
    fn from(part: Item) -> Self {
        Self::Item(part)
    }
}

impl From<Line> for Part {
    fn from(part: Line) -> Self {
        Self::Line(part)
    }
}

impl From<Command> for Part {
    fn from(part: Command) -> Self {
        Self::Command(part)
    }
}

impl From<Words> for Part {
    fn from(part: Words) -> Self {
        Self::Words(part)
    }
}
