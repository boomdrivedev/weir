use std::ffi::OsStr;

/// The widest that a page is laid out: a longer line is hard to read.
const WIDEST: usize = 96;

/// The narrowest that a page is laid out, whatever the terminal says.
const NARROWEST: usize = 20;

/// The width of what is printed, and whether it has color or is plain.
///
/// [`Screen::new`](crate::Screen::new) finds the look of a run of a tool.
/// A tool's own tests make one with [`Look::color`] or [`Look::plain`], to
/// hold a page as text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    width: usize,
    color: bool,
}

impl Look {
    /// The look with color, `width` columns wide. A width over 96 counts as
    /// 96, and one under 20 as 20.
    pub fn color(width: usize) -> Self {
        Self::new(width, true)
    }

    /// The plain look, with no color and each state as its word, `width`
    /// columns wide. A width over 96 counts as 96, and one under 20 as 20.
    pub fn plain(width: usize) -> Self {
        Self::new(width, false)
    }

    /// The look of an output: `terminal` is the width of the terminal that
    /// the output is, or nothing where it is none, and the two others are
    /// the variables `NO_COLOR` and `TERM`. An output that is no terminal
    /// gets the widest page, so a script reads the same text on every host.
    pub(crate) fn decide(
        terminal: Option<usize>,
        no_color: Option<&OsStr>,
        term: Option<&OsStr>,
    ) -> Self {
        // An empty NO_COLOR counts as not set, as no-color.org has it.
        let refused = no_color.is_some_and(|value| !value.is_empty());
        let dumb = term.is_some_and(|value| value == "dumb");
        Self::new(
            terminal.unwrap_or(WIDEST),
            terminal.is_some() && !refused && !dumb,
        )
    }

    fn new(width: usize, color: bool) -> Self {
        Self {
            width: width.clamp(NARROWEST, WIDEST),
            color,
        }
    }

    /// The columns of the page, the empty one at each side among them.
    pub(crate) fn width(&self) -> usize {
        self.width
    }

    /// The columns that a line can hold, between the two empty ones.
    pub(crate) fn room(&self) -> usize {
        self.width - 2
    }

    pub(crate) fn has_color(&self) -> bool {
        self.color
    }
}
