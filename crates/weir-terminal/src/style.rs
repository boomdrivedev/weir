use anstyle::{AnsiColor, Effects, Style};

/// Where a thing stands: each state is one mark in one color, and one word
/// in plain output, the same in every tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// It is done: `✓` in green, `done` in plain.
    Done,
    /// Work on it goes on: `▶` in cyan, `at work` in plain.
    AtWork,
    /// It waits for the person: `?` in yellow, `waits for you` in plain.
    Waits,
    /// It failed: `✗` in red, `failed` in plain.
    Failed,
    /// It comes later: `·` in dim, `next` in plain.
    Next,
}

impl State {
    pub(crate) fn mark(self) -> &'static str {
        match self {
            Self::Done => "✓",
            Self::AtWork => "▶",
            Self::Waits => "?",
            Self::Failed => "✗",
            Self::Next => "·",
        }
    }

    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::Done => "done",
            Self::AtWork => "at work",
            Self::Waits => "waits for you",
            Self::Failed => "failed",
            Self::Next => "next",
        }
    }

    pub(crate) fn style(self) -> Style {
        match self {
            Self::Done => AnsiColor::Green.on_default(),
            Self::AtWork => AnsiColor::Cyan.on_default(),
            Self::Waits => AnsiColor::Yellow.on_default(),
            Self::Failed => AnsiColor::Red.on_default(),
            Self::Next => Weight::Dim.style(),
        }
    }
}

/// How much words stand out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weight {
    /// A title, and what waits for the person.
    Bold,
    /// Words to read.
    Plain,
    /// Words that can be skipped.
    Dim,
    /// A command to copy, in cyan.
    Command,
}

impl Weight {
    pub(crate) fn style(self) -> Style {
        match self {
            Self::Bold => Style::new().effects(Effects::BOLD),
            Self::Plain => Style::new(),
            Self::Dim => Style::new().effects(Effects::DIMMED),
            Self::Command => AnsiColor::Cyan.on_default(),
        }
    }
}
