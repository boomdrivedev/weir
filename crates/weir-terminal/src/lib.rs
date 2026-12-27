//! How a tool prints for a person, so that a plan, a run and a list read
//! the same way in every tool. The crate holds the look and none of a
//! tool's words.
//!
//! A tool fills a [`Page`] with parts, a [`Heading`], an [`Item`], a
//! [`Line`], a [`Command`] or [`Words`], and its [`Screen`] prints it, laid
//! out for the width of the terminal. Five [`State`]s each have one mark in
//! one color, and words have one of four [`Weight`]s, in the terminal's own
//! sixteen colors, so that a person's theme holds. While work goes on, the
//! screen keeps one [`LiveLine`] below all that is printed.
//!
//! Where no person sees color, the output is plain: no code of the
//! terminal, no live line, and each state as its word, which a script can
//! look for.
//!
//! Each part cleans the words that it is given, whoever wrote them: a code
//! of the terminal, a control character or a mark of text direction never
//! reaches the terminal from them.
//!
//! The crate reads no environment variable, starts no thread and keeps
//! nothing past its call (no-crate-keeps-state-or-outlives-its-call).

#![deny(missing_docs)]

mod clean;
mod command;
mod heading;
mod item;
mod line;
mod live_line;
mod look;
mod page;
mod row;
mod screen;
mod style;
mod words;

pub use command::Command;
pub use heading::Heading;
pub use item::Item;
pub use line::Line;
pub use live_line::LiveLine;
pub use look::Look;
pub use page::{Page, Part};
pub use screen::Screen;
pub use style::{State, Weight};
pub use words::Words;

#[cfg(test)]
mod tests;
