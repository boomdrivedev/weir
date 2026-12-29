//! The child call that the tests give a store of host keys or of secrets: it runs the
//! program and waits on it, or answers from a script and runs nothing.

use std::collections::VecDeque;
use std::future::Future;
use std::io::{self, Write as _};
use std::pin::Pin;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

use weir_bounded::{Halt, Stopped};
use zeroize::Zeroizing;

use crate::{HostKey, KeyError, KeyName, KeyStore, Runs, StoreEnd, StoreRun};

/// The tests' child call. Each run is answered by the script's next word,
/// or, once the script holds none, by the program itself.
#[derive(Default)]
pub(crate) struct TestRuns {
    script: Mutex<VecDeque<Stopped>>,
    asked: Mutex<Vec<StoreRun>>,
}

impl TestRuns {
    /// The child call that runs each program.
    pub(crate) fn real() -> Arc<TestRuns> {
        Arc::default()
    }

    /// The child call that says each of its first runs stopped by `script`,
    /// in turn, and runs nothing for them.
    pub(crate) fn stopped(script: impl IntoIterator<Item = Stopped>) -> Arc<TestRuns> {
        Arc::new(TestRuns {
            script: Mutex::new(script.into_iter().collect()),
            asked: Mutex::default(),
        })
    }

    /// Each run asked for, in turn.
    pub(crate) fn asked(&self) -> Vec<StoreRun> {
        self.asked.lock().unwrap().clone()
    }

    /// The end of `run`, which `halt` was given with.
    fn end(&self, run: StoreRun, halt: &Halt) -> io::Result<StoreEnd> {
        self.asked.lock().unwrap().push(run.clone());
        let scripted = self.script.lock().unwrap().pop_front();
        let halted = halt.halted().then_some(Stopped::Halted);
        if let Some(stopped) = scripted.or(halted) {
            return Ok(StoreEnd {
                status: None,
                stopped: Some(stopped),
                output: Zeroizing::default(),
                cut: false,
            });
        }
        let mut child = Command::new(&run.program)
            .args(&run.args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        // The input is far smaller than a pipe's buffer, and the pipe closes
        // before the wait.
        let given = match (child.stdin.take(), &run.input) {
            (Some(mut stdin), Some(input)) => stdin.write_all(input.as_bytes()),
            _ => Ok(()),
        };
        let ended = child.wait_with_output()?;
        given?;
        let mut output = Zeroizing::new(ended.stdout);
        let cut = output.len() > run.kept;
        output.truncate(run.kept);
        Ok(StoreEnd {
            status: Some(ended.status),
            stopped: None,
            output,
            cut,
        })
    }
}

impl Runs for TestRuns {
    fn run<'a>(
        &'a self,
        run: StoreRun,
        halt: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = io::Result<StoreEnd>> + Send + 'a>> {
        Box::pin(std::future::ready(self.end(run, halt)))
    }
}

/// Awaits `future` on a runtime of the test's own thread.
pub(crate) fn awaited<T>(future: impl Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(future)
}

/// The key that `store` keeps under `name`, read with a halt never set.
pub(crate) fn read(store: &dyn KeyStore, name: &KeyName) -> Result<Option<HostKey>, KeyError> {
    awaited(store.read(name, &Halt::default()))
}
