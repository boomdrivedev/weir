//! The words of the read's refusals and its stop, as a line of a terminal or a
//! page takes them. They quote what an entry holds, and nothing proves the
//! words of an entry that the read refuses or stops at.

use std::fmt::{self, Write};

/// A formatter that writes each character that ends a line, controls a
/// terminal or turns the direction of the text as its escape, such as `\n`
/// and `\u{1b}`, and every other as it is.
pub(crate) struct Plain<'a, 'b>(pub(crate) &'a mut fmt::Formatter<'b>);

impl Write for Plain<'_, '_> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for c in text.chars() {
            if c.is_control() || steers(c) {
                write!(self.0, "{}", c.escape_default())?;
            } else {
                self.0.write_char(c)?;
            }
        }
        Ok(())
    }
}

/// Whether `c`, no control character, ends a line or is one of the twelve
/// marks of text direction.
fn steers(c: char) -> bool {
    matches!(
        c,
        '\u{2028}' | '\u{2029}' | '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'
            ..='\u{202e}' | '\u{2066}'..='\u{2069}'
    )
}
