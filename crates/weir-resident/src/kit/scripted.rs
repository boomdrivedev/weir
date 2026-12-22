//! The kit's fake of the child call: it answers each call by the program,
//! the arguments and the answer that the test scripts, starts no process,
//! and keeps each call for the test to read.

use std::io;
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::children::{unrun, Call, Ended, Halt, Run, Stopped};

/// The answer that the test scripts for a call: its exit code, its output
/// and its errors.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Answer {
    /// The exit code.
    pub code: i32,
    /// What it prints on its standard output.
    pub stdout: Vec<u8>,
    /// What it prints on its standard error.
    pub stderr: Vec<u8>,
}

impl Answer {
    /// The answer that exits with `code` and prints nothing.
    pub fn code(code: i32) -> Answer {
        Answer {
            code,
            ..Answer::default()
        }
    }

    /// The answer with `stdout` on its standard output.
    pub fn stdout(mut self, stdout: impl Into<Vec<u8>>) -> Answer {
        self.stdout = stdout.into();
        self
    }

    /// The answer with `stderr` on its standard error.
    pub fn stderr(mut self, stderr: impl Into<Vec<u8>>) -> Answer {
        self.stderr = stderr.into();
        self
    }
}

/// A call that the code under test made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Called {
    /// The word for what the child is.
    pub what: String,
    /// The program.
    pub program: String,
    /// Its arguments.
    pub arguments: Vec<String>,
    /// Its input, where it had one.
    pub input: Option<Vec<u8>>,
}

/// The scripted child call. Its clones share one script and one list of
/// calls.
#[derive(Clone, Debug, Default)]
pub struct Scripted(Arc<Mutex<Script>>);

#[derive(Debug, Default)]
struct Script {
    answers: Vec<(String, Vec<String>, Answer)>,
    calls: Vec<Called>,
}

impl Scripted {
    /// The script, though a thread panicked holding it.
    fn script_of(&self) -> MutexGuard<'_, Script> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Scripts `answer` for each call of `program` with `arguments`.
    pub fn script(&self, program: &str, arguments: &[&str], answer: Answer) {
        self.script_of().answers.push((
            program.to_string(),
            arguments.iter().map(ToString::to_string).collect(),
            answer,
        ));
    }

    /// Each call made, in order.
    pub fn calls(&self) -> Vec<Called> {
        self.script_of().calls.clone()
    }
}

impl Run for Scripted {
    /// The answer scripted for the call's program and arguments, with no
    /// process started; else a failure that names them. A call whose halt
    /// is set is said halted with no exit, and is not kept, as no process
    /// would run for it.
    fn output(&self, call: Call, halt: &Halt) -> io::Result<Ended> {
        if halt.halted() {
            return Ok(unrun(Stopped::Halted));
        }
        let command = call.command();
        let program = command.get_program().to_string_lossy().into_owned();
        let arguments: Vec<String> = command
            .get_args()
            .map(|argument| argument.to_string_lossy().into_owned())
            .collect();
        let mut script = self.script_of();
        script.calls.push(Called {
            what: call.what().to_string(),
            program: program.clone(),
            arguments: arguments.clone(),
            input: call.input().map(<[u8]>::to_vec),
        });
        let answer = script
            .answers
            .iter()
            .find(|(scripted, given, _)| *scripted == program && *given == arguments)
            .map(|(_, _, answer)| answer.clone());
        let Some(answer) = answer else {
            let mut words = program;
            for argument in &arguments {
                words.push(' ');
                words.push_str(argument);
            }
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("the call `{words}` was not scripted"),
            ));
        };
        Ok(Ended {
            status: Some(ExitStatus::from_raw((answer.code & 0xff) << 8)),
            stopped: None,
            stdout: answer.stdout,
            stderr: answer.stderr,
            stdout_cut: false,
            stderr_cut: false,
        })
    }
}
