use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use super::page;
use crate::screen::Screen;
use crate::{Item, Look, Page, State};

/// A standard output that a test reads after.
#[derive(Clone, Default)]
pub(super) struct Output(Arc<Mutex<Vec<u8>>>);

impl Output {
    pub(super) fn text(&self) -> String {
        String::from_utf8(self.0.lock().expect("the output").clone()).expect("a text")
    }

    /// The output as a stream that the screen takes.
    pub(super) fn stream(&self) -> Box<dyn Write + Send> {
        Box::new(self.clone())
    }
}

impl Write for Output {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().expect("the output").write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// An output whose reader is gone.
struct Closed;

impl Write for Closed {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::ErrorKind::BrokenPipe.into())
    }

    fn flush(&mut self) -> io::Result<()> {
        Err(io::ErrorKind::BrokenPipe.into())
    }
}

fn list() -> Page {
    page(Item::new(State::Failed, "a title").note("a note"))
}

#[test]
fn color_reaches_a_terminal() {
    let output = Output::default();
    let look = Look::color(58);
    let mut screen = Screen::over(look, output.stream(), None);
    screen.print(&list()).expect("a page printed");
    assert_eq!(
        output.text(),
        " \u{1b}[31m✗\u{1b}[0m a title\n   \u{1b}[1ma note\u{1b}[0m\n"
    );
    assert_eq!(output.text(), list().render(&look));
    assert_eq!(screen.look(), look);
}

#[test]
fn plain_holds_no_code() {
    let output = Output::default();
    let mut screen = Screen::over(Look::plain(58), output.stream(), None);
    screen.print(&list()).expect("a page printed");
    screen.print(&list()).expect("a page printed");
    let page = " failed         a title\n                a note\n";
    assert_eq!(output.text(), page.repeat(2));
}

#[test]
fn a_closed_pipe_is_an_error() {
    for look in [Look::color(58), Look::plain(58)] {
        let closed: Box<dyn Write + Send> = Box::new(Closed);
        let error = Screen::over(look, closed, None)
            .print(&list())
            .expect_err("a closed pipe");
        assert_eq!(error.kind(), io::ErrorKind::BrokenPipe);
    }
}
