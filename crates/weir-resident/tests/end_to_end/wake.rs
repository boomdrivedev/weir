//! A resident that a command wakes belongs to the computer, and holds
//! nothing of the command that woke it (resident-wake). The test binary runs
//! again as the waker, in a session of its own, and wakes a script that
//! stands in for a tool's resident. The script ends by itself once the
//! test's scratch folder goes, so no end of a test leaves it. Its job's label
//! holds the scratch folder's own number, and a test removes that job alone.
//!
//! The merge queue runs the tests in a sandbox, where launchd refuses each
//! job. So what a resident holds is tested with no service manager, and a test
//! that asks the real one holds it to either answer.

use std::fs::File;
use std::os::fd::AsRawFd as _;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use nix::sys::signal::{killpg, Signal};
use nix::unistd::{getpgid, getsid, setsid, Pid};
use weir_resident::kit;
use weir_resident::wake::{wake, wake_with_no_manager, Children, Held, Serves, Unwoken, Wake};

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
}

impl Scene {
    /// Runs the waker as the leader of a session of its own, with the run's
    /// variables and an inherited file, until its resident says what it
    /// holds, or until the service manager refuses it.
    fn new(how: How) -> Scene {
        let folder = tempfile::tempdir().unwrap();
        let at = folder.path();
        std::fs::create_dir(at.join("home")).unwrap();
        std::fs::create_dir(at.join("state")).unwrap();
        std::fs::write(at.join("resident.sh"), RESIDENT).unwrap();
        let inherited = File::create(at.join("inherited")).unwrap();
        let mut waker = Command::new(std::env::current_exe().unwrap());
        waker
            .args(["--exact", WAKER, "--ignored", "--test-threads=1", "-q"])
            .env(WAKES, at)
            .env(HOW, format!("{how:?}"))
            .env("HOME", at.join("home"))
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
        };
        assert!(appears(&scene.file("answered")), "the wake gave no answer");
        if scene.file("refused").exists() {
            return scene;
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
        if let Ok(by) = std::fs::read_to_string(self.file("by")) {
            remove_job(&by);
        }
    }
}

/// Removes the job that `by`, the words of a wake's answer, names. launchd
/// keeps a job whose process ended, and systemd keeps none.
fn remove_job(by: &str) {
    let label = by.strip_prefix("as the service ");
    let Some(label) = label.filter(|_| cfg!(target_os = "macos")) else {
        return;
    };
    let user = nix::unistd::getuid();
    // The answer names its domain too.
    assert!(label.contains(&format!("/{user}/")), "{label}");
    let _ = Command::new("/bin/launchctl")
        .args(["bootout", label])
        .stderr(Stdio::null())
        .status();
}

/// The whole path of the home folder of the scene in `folder`.
fn home(folder: &Path) -> PathBuf {
    folder.join("home").canonicalize().unwrap()
}

#[test]
fn a_resident_of_the_computer_holds_nothing_of_its_waker_and_outlives_it() {
    holds_nothing_and_outlives(Scene::new(How::Alone));
}

#[test]
fn the_service_manager_starts_a_resident_of_the_computer_or_none_starts() {
    let scene = Scene::new(How::Managed);
    if !scene.file("refused").exists() {
        return holds_nothing_and_outlives(scene);
    }
    let why = scene.read("refused");
    assert!(why.starts_with("the service manager refuses"), "{why}");
    let log = scene.read("state/log");
    assert!(!log.contains("the resident's own line"), "{log}");
    assert!(!scene.file("held").exists(), "a resident started");
}

/// Holds the resident of `scene` to nothing of its waker's, and to its run
/// past the end of the waker's group and session.
fn holds_nothing_and_outlives(mut scene: Scene) {
    let held = scene.read("held");
    assert_eq!(
        held,
        format!(
            "mark=none\nport=none\nkey=none\nneeded=needed\nfile=none\nfolder={}\n",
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

    // The waker runs still, so a child of its would name it as its parent.
    let by = scene.read("by");
    if by.starts_with("as the service ") {
        assert_ne!(parent(scene.resident), Some(scene.waker.id()), "{by}");
    } else {
        assert!(by.contains("by no service manager: "), "{by}");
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

/// Removes the job of the label that it holds as it drops.
struct Jobs(Vec<String>);

impl Drop for Jobs {
    fn drop(&mut self) {
        for by in &self.0 {
            remove_job(by);
        }
    }
}

#[test]
fn two_wakes_at_once_are_one_resident_and_an_ended_one_is_woken_again() {
    // Before the folder, so that it drops after it.
    let mut jobs = Jobs(Vec::new());
    let folder = tempfile::tempdir().unwrap();
    let at = folder.path();
    std::fs::write(at.join("resident.sh"), LASTS).unwrap();
    std::fs::create_dir(at.join("state")).unwrap();
    let wakes = || {
        let script = at.join("resident.sh");
        wake(&Wake {
            name: "tool host",
            program: Path::new("/bin/sh"),
            args: &[script.as_os_str(), at.as_os_str()],
            state: &at.join("state"),
            log: Path::new("log"),
            needs: &[],
            serves: Serves::Computer,
            children: Children::EndWithIt,
        })
    };
    let (one, other) = std::thread::scope(|scope| {
        let one = scope.spawn(wakes);
        let other = scope.spawn(wakes);
        (one.join().unwrap(), other.join().unwrap())
    });
    if let (Err(Unwoken::Refused(_)), Err(Unwoken::Refused(_))) = (&one, &other) {
        assert!(!at.join("started").exists(), "a resident started");
        return;
    }
    let (mut one, mut other) = (one.unwrap(), other.unwrap());
    jobs.0.push(one.held().to_string());
    jobs.0.push(other.held().to_string());
    let managed = [&one, &other].map(|woken| matches!(woken.held(), Held::Service(_)));
    if managed == [true, true] {
        assert_eq!(one.pid(), other.pid());
        assert_eq!(one.held(), other.held());
    }
    // launchd's job file goes with the wake.
    let left = std::fs::read_dir(at.join("state")).unwrap();
    for entry in left {
        let name = entry.unwrap().file_name().into_string().unwrap();
        assert!(!name.ends_with(".plist"), "{name}");
    }
    assert!(one.runs().unwrap());
    std::fs::write(at.join("stop"), "").unwrap();
    while one.runs().unwrap() || other.runs().unwrap() {
        std::thread::sleep(LOOK);
    }
    if managed != [true, true] {
        // No service manager answers here, so no job is there to start again.
        return;
    }
    let started = || std::fs::read_to_string(at.join("started")).unwrap();
    assert_eq!(started(), format!("{}\n", one.pid()));
    std::fs::remove_file(at.join("stop")).unwrap();
    let mut again = wakes().unwrap();
    jobs.0.push(again.held().to_string());
    assert_ne!(again.pid(), one.pid());
    assert_eq!(again.held(), one.held());
    while started().lines().count() < 2 {
        std::thread::sleep(LOOK);
    }
    assert_eq!(started(), format!("{}\n{}\n", one.pid(), again.pid()));
    std::fs::write(at.join("stop"), "").unwrap();
    while again.runs().unwrap() {
        std::thread::sleep(LOOK);
    }
}

#[test]
fn a_resident_of_a_run_keeps_all_of_the_run() {
    let scene = Scene::new(How::Sealed);
    assert_eq!(
        scene.read("held"),
        format!(
            "mark=run-7\nport=port-4242\nkey=a-made-up-key\nneeded=needed\nfile=held\nfolder={}\n",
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
        name: "tool host",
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
        name: "tool host",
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
