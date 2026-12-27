//! The crate's unit tests, each named for its scenario
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

use textwrap::core::display_width;

use self::pages::tagged;
use crate::{Look, Page, Part};

mod any_page;
mod clean;
mod command;
mod heading;
mod item;
mod line;
mod live_line;
mod look;
mod names;
mod pages;
mod print;
mod screen;
mod wrap;

/// A page of one part.
fn page(part: impl Into<Part>) -> Page {
    let mut page = Page::new();
    page.push(part);
    page
}

/// The lines of one part with color, each code as its tag.
fn colored(part: impl Into<Part>, width: usize) -> Vec<String> {
    lines(&tagged(&page(part).render(&Look::color(width))))
}

/// The lines of one part in plain.
fn plain(part: impl Into<Part>, width: usize) -> Vec<String> {
    lines(&page(part).render(&Look::plain(width)))
}

fn lines(text: &str) -> Vec<String> {
    text.lines().map(str::to_owned).collect()
}

/// The column of `line` where `words` start, from the first that can hold a
/// letter.
fn column(line: &str, words: &str) -> usize {
    let at = line
        .find(words)
        .unwrap_or_else(|| panic!("{words:?} is not in {line:?}"));
    display_width(&line[..at]) - 1
}
