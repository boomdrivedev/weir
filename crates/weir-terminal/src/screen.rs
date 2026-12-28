use std::ffi::OsString;
use std::fmt;
use std::io::{self, IsTerminal, Write};
use std::time::Duration;

use anstream::stream::{AsLockedWrite, RawStream};
use anstream::{AutoStream, ColorChoice};
use indicatif::{ProgressBar, ProgressDrawTarget, ProgressStyle};

use crate::live_line::LiveLine;
use crate::look::Look;
use crate::page::Page;

/// The terminal of one run of a tool. It prints each [`Page`] to the
/// standard output and keeps the live line on the standard error, and as
/// the one way to print, it keeps a page from landing in the live line.
pub struct Screen {
    look: Look,
    out: Box<dyn Write + Send>,
    /// The live line's drawer, or nothing where no person would see it.
    bar: Option<ProgressBar>,
    /// Whether a live line stands now.
    live: bool,
    /// How often the live line was turned, which gives its mark's form.
    turns: usize,
}

impl Screen {
    /// The screen of this process, given its variables `NO_COLOR` and
    /// `TERM`, which the crate does not read itself
    /// (no-crate-keeps-state-or-outlives-its-call):
    ///
    /// ```
    /// use weir_terminal::Screen;
    ///
    /// let screen = Screen::new(std::env::var_os("NO_COLOR"), std::env::var_os("TERM"));
    /// ```
    ///
    /// It prints plain, with no live line, where the standard output is no
    /// terminal, where `NO_COLOR` is set and not empty, or where `TERM` is
    /// `dumb`.
    pub fn new(no_color: Option<OsString>, term: Option<OsString>) -> Self {
        let terminal = io::stdout().is_terminal().then(textwrap::termwidth);
        let look = Look::decide(terminal, no_color.as_deref(), term.as_deref());
        let live = io::stderr().is_terminal().then(ProgressDrawTarget::stderr);
        Self::over(look, io::stdout(), live)
    }

    /// A screen in `look` that prints to `out` and draws its live line on
    /// `live`, or on nothing where the standard error is no terminal.
    pub(crate) fn over<S>(look: Look, out: S, live: Option<ProgressDrawTarget>) -> Self
    where
        S: RawStream + AsLockedWrite + Send + 'static,
    {
        // The look has decided, so the stream never decides for itself.
        let choice = if look.has_color() {
            ColorChoice::Always
        } else {
            ColorChoice::Never
        };
        let bar = live.filter(|_| look.has_color()).map(|target| {
            let style = ProgressStyle::with_template("{msg}").expect("a template of one key");
            ProgressBar::with_draw_target(None, target).with_style(style)
        });
        Self {
            look,
            out: Box::new(AutoStream::new(out, choice)),
            bar,
            live: false,
            turns: 0,
        }
    }

    /// The look that this screen prints in.
    pub fn look(&self) -> Look {
        self.look
    }

    /// Prints `page` to the standard output, above the live line where one
    /// stands.
    ///
    /// The error is that of the write, a closed pipe among them, which is no
    /// fault of the tool: the tool decides what it does about it.
    pub fn print(&mut self, page: &Page) -> io::Result<()> {
        let text = page.render(&self.look);
        let out = &mut self.out;
        let mut write = || {
            out.write_all(text.as_bytes())?;
            out.flush()
        };
        match &self.bar {
            Some(bar) if self.live => bar.suspend(write),
            _ => write(),
        }
    }

    /// Turns the live line: draws `line` with the time so far, `elapsed`,
    /// and the next form of its mark, in the place of the one that stands.
    /// It draws nothing where the standard error is no terminal or the
    /// output is plain.
    ///
    /// The crate starts no thread and no timer
    /// (no-crate-keeps-state-or-outlives-its-call), so the line stands still
    /// until the tool calls again. Call it about ten times a second, from
    /// the loop in which the tool waits for its work:
    ///
    /// ```no_run
    /// # use std::sync::mpsc::{Receiver, RecvTimeoutError};
    /// # use std::time::{Duration, Instant};
    /// # use weir_terminal::{LiveLine, Page, Screen};
    /// # fn follow(work: Receiver<Page>, screen: &mut Screen) -> std::io::Result<()> {
    /// let since = Instant::now();
    /// let line = LiveLine::new("1 at work for", "").note("Ctrl-C: nothing new starts");
    /// loop {
    ///     match work.recv_timeout(Duration::from_millis(100)) {
    ///         Ok(page) => screen.print(&page)?,
    ///         Err(RecvTimeoutError::Timeout) => screen.live(&line, since.elapsed()),
    ///         Err(RecvTimeoutError::Disconnected) => break,
    ///     }
    /// }
    /// screen.end_live();
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// The crate handles no signal, since that is the process's own. A tool
    /// that takes Ctrl-C calls [`Screen::end_live`] before it ends. Without
    /// that, the last form of the line stays on the terminal.
    pub fn live(&mut self, line: &LiveLine, elapsed: Duration) {
        let Some(bar) = &self.bar else {
            return;
        };
        let text = line.render(&self.look, self.turns, elapsed);
        self.turns += 1;
        bar.set_message(text);
        if !self.live {
            // A line that ended before starts again.
            bar.reset();
            bar.force_draw();
            self.live = true;
        }
    }

    /// Clears the live line, and leaves the cursor at the start of the line
    /// where it stood. The screen does the same when it is dropped.
    pub fn end_live(&mut self) {
        if let Some(bar) = self.bar.as_ref().filter(|_| self.live) {
            bar.finish_and_clear();
        }
        self.live = false;
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        self.end_live();
    }
}

impl fmt::Debug for Screen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Screen")
            .field("look", &self.look)
            .field("live", &self.live)
            .finish_non_exhaustive()
    }
}
