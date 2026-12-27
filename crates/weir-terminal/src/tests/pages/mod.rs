//! A plan, a run and a list, each whole as text at 92 and at 58 columns,
//! with color and plain. In a text with color, each code is a tag, so that a
//! person can read it.

use crate::{Look, Page};

mod follow;
mod list;
mod plan;

/// Each code of the look, with the tag that a test's text has for it.
const TAGS: [(&str, &str); 7] = [
    ("\u{1b}[0m", "</>"),
    ("\u{1b}[1m", "<bold>"),
    ("\u{1b}[2m", "<dim>"),
    ("\u{1b}[31m", "<red>"),
    ("\u{1b}[32m", "<green>"),
    ("\u{1b}[33m", "<yellow>"),
    ("\u{1b}[36m", "<cyan>"),
];

/// `text` with each code of the terminal as its tag. A code that is none of
/// the look's own fails the test.
pub(super) fn tagged(text: &str) -> String {
    let tagged = TAGS
        .iter()
        .fold(text.to_owned(), |text, (code, tag)| text.replace(code, tag));
    assert!(
        !tagged.contains('\u{1b}'),
        "a code that has no tag: {tagged:?}"
    );
    tagged
}

/// Holds `page` to `text`, whose first line only starts the text in its
/// file.
fn hold(page: &Page, look: Look, text: &str) {
    let text = text.strip_prefix('\n').expect("a text on lines of its own");
    let printed = tagged(&page.render(&look));
    assert!(printed == text, "the page is now:\n{printed}");
}
