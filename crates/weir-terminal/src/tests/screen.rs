use std::io;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use indicatif::{ProgressDrawTarget, TermLike};

use super::print::Output;
use super::{page, tagged};
use crate::screen::Screen;
use crate::{Line, LiveLine, Look, Page, State};

/// A small terminal: the lines that it shows, and where its cursor stands.
#[derive(Clone, Debug, Default)]
struct Terminal(Arc<Mutex<Shown>>);

#[derive(Debug, Default)]
struct Shown {
    lines: Vec<String>,
    line: usize,
    /// Whether the cursor stands behind the text of its line, and not at the
    /// line's start.
    behind_text: bool,
    writes: usize,
}

impl Terminal {
    const WIDTH: u16 = 92;

    fn target(&self) -> Option<ProgressDrawTarget> {
        Some(ProgressDrawTarget::term_like(Box::new(self.clone())))
    }

    /// The lines that hold something, each code as its tag.
    fn lines(&self) -> Vec<String> {
        let shown = self.0.lock().expect("the terminal");
        shown
            .lines
            .iter()
            .map(|line| tagged(line.trim_end()))
            .filter(|line| !line.is_empty())
            .collect()
    }

    fn change(&self, change: impl FnOnce(&mut Shown)) -> io::Result<()> {
        let mut shown = self.0.lock().expect("the terminal");
        change(&mut shown);
        let line = shown.line;
        if shown.lines.len() <= line {
            shown.lines.resize(line + 1, String::new());
        }
        Ok(())
    }

    fn cursor(&self) -> (usize, bool) {
        let shown = self.0.lock().expect("the terminal");
        (shown.line, shown.behind_text)
    }

    fn writes(&self) -> usize {
        self.0.lock().expect("the terminal").writes
    }
}

impl TermLike for Terminal {
    fn width(&self) -> u16 {
        Self::WIDTH
    }

    fn move_cursor_up(&self, n: usize) -> io::Result<()> {
        self.change(|shown| shown.line -= n)
    }

    fn move_cursor_down(&self, n: usize) -> io::Result<()> {
        self.change(|shown| shown.line += n)
    }

    fn move_cursor_right(&self, n: usize) -> io::Result<()> {
        panic!("the cursor went {n} right");
    }

    fn move_cursor_left(&self, n: usize) -> io::Result<()> {
        panic!("the cursor went {n} left");
    }

    fn write_line(&self, text: &str) -> io::Result<()> {
        self.write_str(text)?;
        self.change(|shown| {
            shown.line += 1;
            shown.behind_text = false;
        })
    }

    fn write_str(&self, text: &str) -> io::Result<()> {
        self.change(|shown| {
            let line = shown.line;
            shown
                .lines
                .resize(shown.lines.len().max(line + 1), String::new());
            shown.lines[line] += text;
            shown.behind_text |= !text.is_empty();
            shown.writes += 1;
        })
    }

    fn clear_line(&self) -> io::Result<()> {
        self.change(|shown| {
            let line = shown.line;
            if let Some(line) = shown.lines.get_mut(line) {
                line.clear();
            }
            shown.behind_text = false;
            shown.writes += 1;
        })
    }

    fn flush(&self) -> io::Result<()> {
        Ok(())
    }
}

/// A standard output that is the same terminal as the standard error, as in
/// a run that a person sees.
struct SameTerminal(Terminal, Output);

impl io::Write for SameTerminal {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.1.write(bytes)?;
        for text in String::from_utf8_lossy(bytes).split_inclusive('\n') {
            match text.strip_suffix('\n') {
                Some(line) => self.0.write_line(line)?,
                None => self.0.write_str(text)?,
            }
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn line() -> LiveLine {
    LiveLine::new("1 at work for", ", 1 asks you")
}

fn minutes(minutes: u64) -> Duration {
    Duration::from_secs(minutes * 60)
}

fn list() -> Page {
    page(Line::state("4:02", State::Done, "landed"))
}

#[test]
fn the_time_goes_on() {
    let terminal = Terminal::default();
    let mut screen = Screen::over(
        Look::color(92),
        Output::default().stream(),
        terminal.target(),
    );
    screen.live(&line(), minutes(13) - Duration::from_secs(1));
    assert_eq!(
        terminal.lines(),
        [" <cyan>⠋</> 1 at work for 12 min, 1 asks you"]
    );
    screen.live(&line(), minutes(13));
    assert_eq!(
        terminal.lines(),
        [" <cyan>⠙</> 1 at work for 13 min, 1 asks you"]
    );
    screen.live(&LiveLine::new("2 at work for", ""), minutes(14));
    assert_eq!(terminal.lines(), [" <cyan>⠹</> 2 at work for 14 min"]);
}

#[test]
fn where_it_shows() {
    let both = Terminal::default();
    let plain = Terminal::default();
    for (look, target) in [
        (Look::color(92), both.target()),
        (Look::plain(92), plain.target()),
        (Look::color(92), None),
    ] {
        let output = Output::default();
        let mut screen = Screen::over(look, output.stream(), target);
        screen.live(&line(), minutes(13));
        assert_eq!(output.text(), "");
        screen.print(&list()).expect("a page printed");
        screen.live(&line(), minutes(14));
        screen.end_live();
        assert_eq!(output.text(), list().render(&look));
    }
    assert!(both.writes() > 0);
    assert_eq!(plain.writes(), 0);
}

#[test]
fn a_page_while_work_goes_on() {
    let terminal = Terminal::default();
    let output = Output::default();
    let stream: Box<dyn io::Write + Send> =
        Box::new(SameTerminal(terminal.clone(), output.clone()));
    let mut screen = Screen::over(Look::color(92), stream, terminal.target());
    screen.live(&line(), minutes(13));
    screen.print(&list()).expect("a page printed");
    // The line stands again below the page before its next turn.
    assert_eq!(
        terminal.lines(),
        [
            " <dim>4:02</>  <green>✓</> landed",
            " <cyan>⠋</> 1 at work for 13 min, 1 asks you",
        ]
    );
    screen.live(&line(), minutes(14));
    assert_eq!(
        terminal.lines(),
        [
            " <dim>4:02</>  <green>✓</> landed",
            " <cyan>⠙</> 1 at work for 14 min, 1 asks you",
        ]
    );
    assert_eq!(output.text(), list().render(&Look::color(92)));
}

#[test]
fn both_ends() {
    let terminal = Terminal::default();
    let screen = || {
        Screen::over(
            Look::color(92),
            Output::default().stream(),
            terminal.target(),
        )
    };
    let mut ended = screen();
    ended.live(&line(), minutes(13));
    ended.end_live();
    assert_eq!(terminal.lines(), Vec::<String>::new());
    assert_eq!(terminal.cursor(), (0, false));

    // A line can follow one that ended.
    ended.live(&line(), minutes(14));
    assert_eq!(terminal.lines().len(), 1);
    ended.end_live();
    assert_eq!(terminal.lines(), Vec::<String>::new());

    let mut dropped = screen();
    dropped.live(&line(), minutes(13));
    assert_eq!(terminal.lines().len(), 1);
    drop(dropped);
    assert_eq!(terminal.lines(), Vec::<String>::new());
    assert_eq!(terminal.cursor(), (0, false));

    // Nor does a screen that never had a line write anything.
    let writes = terminal.writes();
    drop(screen());
    assert_eq!(terminal.writes(), writes);
}
