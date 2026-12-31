//! What a resident of the computer has of the user's own in place of its
//! waker's: the folders where it finds programs by their names, and the XDG
//! folders that lie in no folder of a run (resident-wake). A waker's own `PATH`
//! can name a folder that goes with its run, and what stands there is the
//! run's, so no resident of the computer gets it.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use nix::unistd::{getuid, User};

/// The folders of programs under the home folder of the user's account, before
/// those of [`SYSTEMS`]: a program's own installer's, and Nix's for one user.
const HOMES: [&str; 3] = [
    ".local/bin",
    ".nix-profile/bin",
    ".local/state/nix/profile/bin",
];

/// The computer's folders of programs, in the order in which they are looked
/// at: Nix's, Homebrew's on a Mac and on Linux, and the system's own.
const SYSTEMS: [&str; 11] = [
    "/run/wrappers/bin",
    "/run/current-system/sw/bin",
    "/nix/var/nix/profiles/default/bin",
    "/opt/homebrew/bin",
    "/opt/homebrew/sbin",
    "/home/linuxbrew/.linuxbrew/bin",
    "/usr/local/bin",
    "/usr/bin",
    "/bin",
    "/usr/sbin",
    "/sbin",
];

/// The system's temporary folders, where any run may keep its scratch.
const TEMPORARIES: [&str; 2] = ["/tmp", "/var/tmp"];

/// The user's account, as the system holds it: a run can have a `HOME` of its
/// own, which is no folder of the user's.
fn account() -> Option<User> {
    User::from_uid(getuid()).ok().flatten()
}

/// The `PATH` for a user whose session says none.
pub(crate) fn fixed_path() -> OsString {
    let account = account();
    path_of(account.as_ref().map(|user| (&*user.dir, &*user.name)))
}

/// [`fixed_path`] for the account with this home folder and this name.
pub(crate) fn path_of(account: Option<(&Path, &str)>) -> OsString {
    let mut folders = Vec::new();
    if let Some((home, name)) = account {
        folders.extend(HOMES.map(|folder| home.join(folder)));
        folders.push(Path::new("/etc/profiles/per-user").join(name).join("bin"));
    }
    // A folder with a colon in its name would be read as two.
    folders.retain(|folder| !folder.as_os_str().to_string_lossy().contains(':'));
    folders.extend(SYSTEMS.map(PathBuf::from));
    let folders: Vec<_> = folders.into_iter().map(PathBuf::into_os_string).collect();
    folders.join(OsStr::new(":"))
}

/// Whether the variable `name` gives an XDG folder, or a list of them.
pub(crate) fn is_xdg(name: &OsStr) -> bool {
    let name = name.to_string_lossy();
    name.strip_prefix("XDG_").is_some_and(|rest| {
        ["HOME", "DIR", "DIRS"].iter().any(|end| {
            rest.strip_suffix(end)
                .is_some_and(|kind| kind.ends_with('_'))
        })
    })
}

/// The temporary folders that a run can keep its own folders in, each by its
/// whole path.
pub(crate) struct Runs(Vec<PathBuf>);

impl Runs {
    /// Those of a waker with the temporary folder `waker`, beside the user's
    /// own, `user`, and the system's. One that holds the home folder of the
    /// user's account is no run's.
    pub(crate) fn of(waker: Option<&OsStr>, user: Option<&OsStr>) -> Runs {
        let home = account().and_then(|user| whole(&user.dir));
        let folders = waker.into_iter().chain(user).map(Path::new);
        let folders = folders
            .chain(TEMPORARIES.map(Path::new))
            .filter(|folder| folder.is_absolute())
            .filter_map(whole)
            .filter(|folder| !home.as_ref().is_some_and(|home| home.starts_with(folder)));
        Runs(folders.collect())
    }

    /// Whether `value`, of an XDG folder or of a list of them, names folders by
    /// their whole paths, none of which lies in a folder of a run.
    pub(crate) fn hold_none_of(&self, value: &OsStr) -> bool {
        let mut folders = std::env::split_paths(value)
            .filter(|folder| !folder.as_os_str().is_empty())
            .peekable();
        folders.peek().is_some()
            && folders.all(|folder| folder.is_absolute() && !self.hold(&folder))
    }

    /// Whether the folder `folder` lies in a temporary folder or in a linked
    /// worktree of git, which is made for one work and goes with it. A path
    /// that cannot be followed counts as one that does.
    fn hold(&self, folder: &Path) -> bool {
        let Some(folder) = whole(folder) else {
            return true;
        };
        self.0.iter().any(|run| folder.starts_with(run)) || folder.ancestors().any(is_linked)
    }
}

/// `path` with each link followed, as far as it stands: none where what does
/// not stand goes up again.
fn whole(path: &Path) -> Option<PathBuf> {
    if let Ok(whole) = path.canonicalize() {
        return Some(whole);
    }
    Some(whole(path.parent()?)?.join(path.file_name()?))
}

/// Whether `folder` is the top of a linked worktree of git, whose `.git` is a
/// file that names its own folder in the repository's `worktrees`. A
/// submodule's names one in `modules`.
pub(crate) fn is_linked(folder: &Path) -> bool {
    let git = folder.join(".git");
    if !git.is_file() {
        return false;
    }
    let text = std::fs::read_to_string(git).unwrap_or_default();
    let named = text.trim_end().strip_prefix("gitdir: ").map(Path::new);
    let holds = named.and_then(Path::parent).and_then(Path::file_name);
    holds == Some(OsStr::new("worktrees"))
}
