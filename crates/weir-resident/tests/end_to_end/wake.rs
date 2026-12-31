//! A resident that a command wakes belongs to the computer, and holds
//! nothing of the command that woke it (resident-wake). The test binary runs
//! again as the waker, in a session of its own, and wakes a script that
//! stands in for a tool's resident. The script ends by itself once the
//! test's scratch folder goes, so no end of a test leaves it. Its job's label
//! holds the scratch folder's own number, and a test removes that job alone.
//!
//! The merge queue runs the tests in a sandbox, where launchd refuses each
//! job. So what a resident holds is tested with no service manager, and each
//! test that asks the real one is ignored there: the task `test-manager` runs
//! them outside of a sandbox, and each fails where the service manager does
//! not take its job.

use std::fs::{File, Permissions};
use std::os::fd::AsRawFd as _;
use std::os::unix::fs::PermissionsExt as _;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Instant;

use nix::sys::signal::{killpg, Signal};
use nix::unistd::{getpgid, getsid, setsid, Pid};
use weir_resident::kit;
use weir_resident::wake::{
    label_of, wake, wake_with_no_manager, Children, Held, Serves, Unwoken, Wake, Woken,
};

use crate::support::{appears, ended, parent, runs, LOOK};

/// The variable that names the scratch folder of the waker.
const WAKES: &str = "WEIR_RESIDENT_TEST_WAKES";

/// The variable that names which [`How`] the waker takes.
const HOW: &str = "WEIR_RESIDENT_TEST_HOW";

/// How the waker wakes its resident.
#[derive(Clone, Copy, Debug)]
enum How {
    /// As a resident of its run.
    Sealed,
    /// As a resident of the computer, with no service manager.
    Alone,
    /// As a resident of the computer, by the real service manager.
    Managed,
}

/// The test that the test binary runs as the waker.
const WAKER: &str = "wake::a_waker";

/// The variables of the waker's run: a mark, a port and a made-up key.
const OF_THE_RUN: [(&str, &str); 3] = [
    ("WEIR_RESIDENT_TEST_MARK", "run-7"),
    ("WEIR_RESIDENT_TEST_PORT", "port-4242"),
    ("WEIR_RESIDENT_TEST_KEY", "a-made-up-key"),
];

/// The variable that the tool names, and its value.
const NEEDED: (&str, &str) = ("WEIR_RESIDENT_TEST_NEEDED", "needed");

/// The number under which the waker holds a file that it inherited.
const INHERITED: i32 = 9;

/// The resident, with the scratch folder as `$1`: it writes what it holds,
/// then answers each `ask` until `stop` is there or the folder goes.
const RESIDENT: &str = r#"
cd_at=$(pwd -P)
{
  echo "mark=${WEIR_RESIDENT_TEST_MARK-none}"
  echo "port=${WEIR_RESIDENT_TEST_PORT-none}"
  echo "key=${WEIR_RESIDENT_TEST_KEY-none}"
  echo "needed=${WEIR_RESIDENT_TEST_NEEDED-none}"
  if ( : >&9 ) 2>/dev/null; then echo "file=held"; else echo "file=none"; fi
  if [ "${TMPDIR-}" = "$1/scratch" ]; then echo "scratch=held"; else echo "scratch=none"; fi
  if command -v weir-tool-of-a-checkout >/dev/null; then echo "checkout=held"; else echo "checkout=none"; fi
  echo "folder=$cd_at"
} > "$1/held.part"
mv "$1/held.part" "$1/held"
echo "the resident's own line"
while [ -d "$1" ] && [ ! -e "$1/stop" ]; do
  if [ -e "$1/ask" ]; then rm "$1/ask"; : > "$1/answer"; fi
  sleep 0.05
done
"#;

/// A waker with its resident, in a scratch folder.
struct Scene {
    waker: Child,
    resident: u32,
    folder: tempfile::TempDir,
    /// The resident's job, where the real service manager starts it.
    _job: Option<Job>,
}

impl Scene {
    /// Runs the waker as the leader of a session of its own, with the run's
    /// variables and an inherited file, until its resident says what it
    /// holds.
    fn new(how: How) -> Scene {
        let folder = tempfile::tempdir().unwrap();
        let at = folder.path();
        std::fs::create_dir(at.join("home")).unwrap();
        std::fs::create_dir(at.join("state")).unwrap();
        std::fs::create_dir(at.join("scratch")).unwrap();
        std::fs::write(at.join("resident.sh"), RESIDENT).unwrap();
        // The waker finds a program of its checkout before the computer's.
        let checkout = at.join("checkout");
        std::fs::create_dir(&checkout).unwrap();
        let tool = checkout.join("weir-tool-of-a-checkout");
        std::fs::write(&tool, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&tool, Permissions::from_mode(0o700)).unwrap();
        let path = std::env::var_os("PATH").unwrap_or_default();
        let folders = std::iter::once(checkout).chain(std::env::split_paths(&path));
        let path = std::env::join_paths(folders).unwrap();
        let job = matches!(how, How::Managed).then(|| Job::of(&at.join("state")));
        let inherited = File::create(at.join("inherited")).unwrap();
        let mut waker = Command::new(std::env::current_exe().unwrap());
        waker
            .args(["--exact", WAKER, "--ignored", "--test-threads=1", "-q"])
            .env(WAKES, at)
            .env(HOW, format!("{how:?}"))
            .env("HOME", at.join("home"))
            .env("TMPDIR", at.join("scratch"))
            .env("PATH", path)
            .envs(OF_THE_RUN)
            .env(NEEDED.0, NEEDED.1)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        // SAFETY: the hook calls only setsid and dup2, each safe between a
        // fork and an exec. The file lives until the waker has started.
        unsafe {
            let inherited = inherited.as_raw_fd();
            waker.pre_exec(move || {
                setsid()?;
                match libc::dup2(inherited, INHERITED) {
                    -1 => Err(std::io::Error::last_os_error()),
                    _ => Ok(()),
                }
            });
        }
        let mut scene = Scene {
            waker: waker.spawn().unwrap(),
            resident: 0,
            folder,
            _job: job,
        };
        assert!(appears(&scene.file("answered")), "the wake gave no answer");
        if let Ok(why) = std::fs::read_to_string(scene.file("refused")) {
            panic!("{NOT_TAKEN}: {why}");
        }
        scene.resident = scene.read("woken").parse().unwrap();
        assert!(appears(&scene.file("held")), "the resident does not run");
        scene
    }

    fn file(&self, name: &str) -> PathBuf {
        self.folder.path().join(name)
    }

    fn read(&self, name: &str) -> String {
        std::fs::read_to_string(self.file(name)).unwrap()
    }

    /// The names of the variables that the first line of the resident's log
    /// says it was given. Holds the log to that line and the resident's own,
    /// with the waker's program and no value of the run.
    fn logged(&self) -> Vec<String> {
        assert!(appears(&self.file("held")));
        let log = loop {
            let log = self.read("state/log");
            if log.lines().count() >= 2 {
                break log;
            }
            std::thread::sleep(LOOK);
        };
        for (_, value) in OF_THE_RUN {
            assert!(!log.contains(value), "{log}");
        }
        let (first, own) = log.split_once('\n').unwrap();
        assert_eq!(own, "the resident's own line\n");
        let exe = std::env::current_exe().unwrap();
        let by = exe.file_name().unwrap().to_str().unwrap();
        let (at, words) = first.split_once(' ').unwrap();
        assert!(at.ends_with('Z'), "{first}");
        let names = words
            .strip_prefix(&format!("tool host: woken by {by}, given "))
            .unwrap_or_else(|| panic!("{first}"));
        let (names, _) = names
            .split_once(", and by the service manager ")
            .unwrap_or((names, ""));
        let names: Vec<String> = names.split(", ").map(str::to_string).collect();
        for name in ["HOME", NEEDED.0] {
            assert!(names.contains(&name.to_string()), "{first}");
        }
        names
    }

    /// Ends the waker's group, which is its whole session, by the number of
    /// the waker that this test started.
    fn end_waker(&mut self) {
        let _ = killpg(Pid::from_raw(self.waker.id() as i32), Signal::SIGKILL);
        let _ = self.waker.wait();
    }

    /// Whether the resident answers an ask made now.
    fn answers(&self) -> bool {
        std::fs::write(self.file("ask"), "").unwrap();
        appears(&self.file("answer"))
    }

    /// Has the resident end by itself, and waits for it.
    fn stop(self) {
        std::fs::write(self.file("stop"), "").unwrap();
        assert!(ended(self.resident), "the resident still runs");
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        // A waker that was waited on has given its number back.
        if matches!(self.waker.try_wait(), Ok(None)) {
            self.end_waker();
        }
    }
}

/// What a test says whose job the real service manager does not take.
const NOT_TAKEN: &str =
    "this test asks the real service manager, so run it outside of a sandbox (test-manager)";

/// The name of the tests' resident.
const NAME: &str = "tool host";

/// The job of a test's resident, which goes from the service manager as this
/// drops, by its own label, however the test ended.
struct Job(String);

impl Job {
    /// The job of the resident whose state folder is `state`.
    fn of(state: &Path) -> Job {
        Job(label_of(NAME, state).unwrap())
    }

    /// The job's names: on a Mac one in each of launchd's domains of the user.
    fn names(&self) -> Vec<String> {
        if cfg!(target_os = "macos") {
            let user = nix::unistd::getuid();
            return ["gui", "user"]
                .map(|domain| format!("{domain}/{user}/{}", self.0))
                .to_vec();
        }
        vec![format!("{}.service", self.0)]
    }

    /// Whether the service manager holds the job still.
    fn stands(&self) -> bool {
        self.names().iter().any(|name| {
            if cfg!(target_os = "macos") {
                return asks("/bin/launchctl", &["print", name]).0;
            }
            let shows = ["--user", "show", "--property=LoadState", "--value", name];
            asks("systemctl", &shows).1.trim() != "not-found"
        })
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        for name in self.names() {
            if cfg!(target_os = "macos") {
                asks("/bin/launchctl", &["bootout", &name]);
            } else {
                asks("systemctl", &["--user", "stop", &name]);
            }
        }
    }
}

/// Whether `program` with `args` succeeds, and what it prints.
fn asks(program: &str, args: &[&str]) -> (bool, String) {
    let ended = Command::new(program).args(args).output();
    ended.map_or((false, String::new()), |ended| {
        let printed = String::from_utf8_lossy(&ended.stdout).into_owned();
        (ended.status.success(), printed)
    })
}

/// The whole path of the home folder of the scene in `folder`.
fn home(folder: &Path) -> PathBuf {
    folder.join("home").canonicalize().unwrap()
}

#[test]
fn a_resident_of_the_computer_holds_nothing_of_its_waker_and_outlives_it() {
    let scene = Scene::new(How::Alone);
    let by = scene.read("by");
    assert!(by.contains("by no service manager: "), "{by}");
    holds_nothing_and_outlives(scene);
}

/// Holds the resident of `scene` to nothing of its waker's, and to its run
/// past the end of the waker's group and session.
fn holds_nothing_and_outlives(mut scene: Scene) {
    let held = scene.read("held");
    assert_eq!(
        held,
        format!(
            "mark=none\nport=none\nkey=none\nneeded=needed\nfile=none\nscratch=none\ncheckout=none\nfolder={}\n",
            home(scene.folder.path()).display()
        )
    );
    let pid = Pid::from_raw(scene.resident as i32);
    assert_eq!(getpgid(Some(pid)), Ok(pid), "its group is not its own");
    let waker = Pid::from_raw(scene.waker.id() as i32);
    assert_ne!(getsid(Some(pid)), Ok(waker), "it is in the waker's session");
    let named = scene.logged();
    for (name, _) in OF_THE_RUN {
        assert!(!named.contains(&name.to_string()), "{named:?}");
    }

    scene.end_waker();
    assert!(runs(scene.resident), "the resident ended with its waker");
    assert!(scene.answers(), "the resident answers no more");
    scene.stop();
}

/// A script that stands in for a resident: it writes its process id, then
/// runs until `stop` is there or the folder `$1` goes.
const LASTS: &str = r#"
echo "$$" >> "$1/started"
while [ -d "$1" ] && [ ! -e "$1/stop" ]; do sleep 0.05; done
"#;

/// The tests that ask the real service manager.
mod managed {
    use super::*;

    /// The wake of the script `script` for the scratch folder `at`.
    fn wakes(at: &Path, script: &Path, children: Children) -> Result<Woken, Unwoken> {
        wake(&Wake {
            name: NAME,
            program: Path::new("/bin/sh"),
            args: &[script.as_os_str(), at.as_os_str()],
            state: &at.join("state"),
            log: Path::new("log"),
            needs: &[],
            serves: Serves::Computer,
            children,
        })
    }

    /// The resident that the real service manager started, or the test fails.
    fn managed(woken: Result<Woken, Unwoken>) -> Woken {
        let woken = woken.unwrap_or_else(|why| panic!("{NOT_TAKEN}: {why}"));
        let taken = matches!(woken.held(), Held::Service(_));
        assert!(taken, "{NOT_TAKEN}: it started {}", woken.held());
        woken
    }

    /// Returns once `woken` has ended.
    fn waits_for(woken: &mut Woken) {
        assert!(ended(woken.pid()), "the resident still runs");
        while woken.runs().unwrap() {
            std::thread::sleep(LOOK);
        }
    }

    /// Whether the service manager drops `job` in time.
    fn dropped(job: &Job) -> bool {
        let until = Instant::now() + kit::LIMIT;
        while job.stands() {
            if Instant::now() >= until {
                return false;
            }
            std::thread::sleep(LOOK);
        }
        true
    }

    /// A scratch folder with a state folder and the script `script`, and the
    /// job of a resident there.
    fn scratch(script: &str) -> (Job, tempfile::TempDir, PathBuf) {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("resident.sh");
        std::fs::write(&file, script).unwrap();
        std::fs::create_dir(folder.path().join("state")).unwrap();
        (Job::of(&folder.path().join("state")), folder, file)
    }

    #[test]
    #[ignore = "asks the real service manager, which refuses a sandbox"]
    fn a_resident_descends_from_no_command_and_outlives_its_waker() {
        let scene = Scene::new(How::Managed);
        let by = scene.read("by");
        assert!(by.starts_with("as the service "), "{NOT_TAKEN}: {by}");
        assert_ne!(parent(scene.resident), Some(scene.waker.id()), "{by}");
        holds_nothing_and_outlives(scene);
    }

    #[test]
    #[ignore = "asks the real service manager, which refuses a sandbox"]
    fn two_wakes_at_once_are_one_resident_and_an_ended_one_is_woken_again() {
        let (job, folder, script) = scratch(LASTS);
        let at = folder.path();
        let wakes = || wakes(at, &script, Children::EndWithIt);
        let (one, other) = std::thread::scope(|scope| {
            let one = scope.spawn(wakes);
            let other = scope.spawn(wakes);
            (one.join().unwrap(), other.join().unwrap())
        });
        let (mut one, mut other) = (managed(one), managed(other));
        assert_eq!(one.pid(), other.pid());
        assert_eq!(one.held(), other.held());
        // launchd's job file goes with the wake.
        assert!(!at.join("state/resident/wake.plist").exists());
        assert!(one.runs().unwrap() && other.runs().unwrap());
        assert!(appears(&at.join("started")));
        std::fs::write(at.join("stop"), "").unwrap();
        waits_for(&mut one);
        waits_for(&mut other);
        assert!(dropped(&job), "the ended resident's job stands");

        std::fs::remove_file(at.join("stop")).unwrap();
        let mut again = managed(wakes());
        assert_ne!(again.pid(), one.pid());
        let started = || std::fs::read_to_string(at.join("started")).unwrap();
        while started().lines().count() < 2 {
            std::thread::sleep(LOOK);
        }
        assert_eq!(started(), format!("{}\n{}\n", one.pid(), again.pid()));
        std::fs::write(at.join("stop"), "").unwrap();
        waits_for(&mut again);
        assert!(dropped(&job), "the ended resident's job stands");
    }

    /// A script that stands in for a resident that works on for a while once it
    /// is told to end, and else lasts as [`LASTS`].
    #[cfg(target_os = "macos")]
    const LINGERS: &str = r#"
trap 'sleep 2; exit 0' TERM
echo "$$" >> "$1/started"
while [ -d "$1" ] && [ ! -e "$1/stop" ]; do sleep 0.05; done
"#;

    #[test]
    #[cfg(target_os = "macos")]
    #[ignore = "asks the real service manager, which refuses a sandbox"]
    fn a_resident_that_launchd_still_ends_is_waited_for_and_the_next_one_starts() {
        let (job, folder, script) = scratch(LINGERS);
        let at = folder.path();
        let wakes = || managed(wakes(at, &script, Children::EndWithIt));
        let one = wakes();
        let Held::Service(name) = one.held() else {
            unreachable!("managed() saw it");
        };
        assert!(appears(&at.join("started")));
        assert!(asks("/bin/launchctl", &["bootout", name]).0);
        assert!(runs(one.pid()), "it ended at once, so this shows nothing");
        let mut next = wakes();
        assert_ne!(next.pid(), one.pid());
        assert!(!runs(one.pid()), "two residents run");
        std::fs::write(at.join("stop"), "").unwrap();
        waits_for(&mut next);
        assert!(dropped(&job), "the ended resident's job stands");
    }

    /// A script that stands in for a resident that starts a terminal: it
    /// writes the terminal's process id and ends once `stop` is there. The
    /// terminal ends by itself once the folder `$1` goes.
    const STARTS: &str = r#"
( while [ -d "$1" ]; do sleep 0.05; done ) &
echo "$!" > "$1/terminal.part"
mv "$1/terminal.part" "$1/terminal"
while [ -d "$1" ] && [ ! -e "$1/stop" ]; do sleep 0.05; done
"#;

    #[test]
    #[ignore = "asks the real service manager, which refuses a sandbox"]
    fn a_residents_children_outlive_it_where_its_tool_says_so() {
        for children in [Children::OutliveIt, Children::EndWithIt] {
            let (job, folder, script) = scratch(STARTS);
            let at = folder.path();
            let mut resident = managed(wakes(at, &script, children));
            assert!(appears(&at.join("terminal")));
            let terminal = std::fs::read_to_string(at.join("terminal")).unwrap();
            let terminal: u32 = terminal.trim().parse().unwrap();
            std::fs::write(at.join("stop"), "").unwrap();
            waits_for(&mut resident);
            // Whatever the service manager ends goes before the job does.
            assert!(cfg!(target_os = "linux") || dropped(&job));
            match children {
                Children::OutliveIt => assert!(runs(terminal), "the terminal ended"),
                Children::EndWithIt => assert!(ended(terminal), "the terminal runs on"),
            }
            drop(folder);
            assert!(ended(terminal), "the terminal still runs");
        }
    }

    #[test]
    #[ignore = "asks the real service manager, which refuses a sandbox"]
    fn a_program_that_cannot_be_run_is_no_resident() {
        let (job, folder, script) = scratch(LASTS);
        // The script's own mode lets nobody run it.
        let failed = wake(&Wake {
            name: NAME,
            program: &script,
            args: &[],
            state: &folder.path().join("state"),
            log: Path::new("log"),
            needs: &[],
            serves: Serves::Computer,
            children: Children::EndWithIt,
        });
        match failed {
            Err(Unwoken::Failed(_)) => {}
            Err(why) => panic!("{NOT_TAKEN}: {why}"),
            Ok(woken) => panic!("it started {}", woken.held()),
        }
        assert!(dropped(&job), "its job stands");
    }
}

#[test]
fn a_resident_of_a_run_keeps_all_of_the_run() {
    let scene = Scene::new(How::Sealed);
    assert_eq!(
        scene.read("held"),
        format!(
            "mark=run-7\nport=port-4242\nkey=a-made-up-key\nneeded=needed\nfile=held\nscratch=held\ncheckout=held\nfolder={}\n",
            home(scene.folder.path()).display()
        )
    );
    assert_eq!(scene.read("by"), "in the run that woke it");
    let named = scene.logged();
    for (name, _) in OF_THE_RUN {
        assert!(named.contains(&name.to_string()), "{named:?}");
    }
    let pid = Pid::from_raw(scene.resident as i32);
    let waker = Pid::from_raw(scene.waker.id() as i32);
    assert_eq!(getsid(Some(pid)), Ok(waker), "it left the run's session");
    assert_eq!(getpgid(Some(pid)), Ok(pid), "its group is not its own");
    scene.stop();
}

#[test]
#[ignore = "a helper of the tests above, run by them alone"]
fn a_waker() {
    let Some(folder) = std::env::var_os(WAKES).map(PathBuf::from) else {
        return;
    };
    let script = folder.join("resident.sh");
    let how = std::env::var(HOW).unwrap();
    let asked = Wake {
        name: NAME,
        program: Path::new("/bin/sh"),
        args: &[script.as_os_str(), folder.as_os_str()],
        state: &folder.join("state"),
        log: Path::new("log"),
        needs: &[NEEDED.0],
        serves: match how.as_str() {
            "Sealed" => Serves::Run,
            _ => Serves::Computer,
        },
        children: Children::EndWithIt,
    };
    let woken = match how.as_str() {
        "Alone" => wake_with_no_manager(&asked),
        _ => wake(&asked),
    };
    match &woken {
        Ok(woken) => {
            std::fs::write(folder.join("by"), woken.held().to_string()).unwrap();
            std::fs::write(folder.join("woken"), woken.pid().to_string()).unwrap();
        }
        Err(why @ Unwoken::Refused(_)) => {
            std::fs::write(folder.join("refused"), why.to_string()).unwrap();
        }
        Err(Unwoken::Failed(error)) => panic!("{error}"),
    }
    std::fs::write(folder.join("answered"), "").unwrap();
    std::thread::sleep(kit::LIMIT);
}

#[test]
fn a_program_that_is_not_there_is_named() {
    let state = tempfile::tempdir().unwrap();
    let program = state.path().join("absent");
    let refused = wake(&Wake {
        name: NAME,
        program: &program,
        args: &[],
        state: state.path(),
        log: Path::new("log"),
        needs: &[],
        serves: Serves::Computer,
        children: Children::EndWithIt,
    })
    .unwrap_err();
    assert!(
        refused.to_string().contains(&program.display().to_string()),
        "{refused}"
    );
    assert!(!state.path().join("log").exists(), "a log was made");
}
