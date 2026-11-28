//! The command run as a unit: `run` over its arguments, its standard
//! output and error written into memory, with the status the process
//! would exit with, so a test reads it as it reads a process's output.

/// What a run of the command wrote, and how it would exit.
pub struct Output {
    pub status: Status,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

/// The status the process would exit with.
pub struct Status(u8);

impl Status {
    pub fn code(&self) -> Option<i32> {
        Some(self.0.into())
    }
}

/// `weir <args>`, run in this process.
pub fn weir(args: &[&str]) -> Output {
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    let exit = crate::run(args, &mut stdout, &mut stderr);
    Output {
        status: Status(exit.code()),
        stdout,
        stderr,
    }
}
