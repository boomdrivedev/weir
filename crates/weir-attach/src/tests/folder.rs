//! The one folder of the host's `host.toml` files, formed from two values,
//! and the paths in it
//! (a-hosts-attachment-lies-in-flumes-configuration-folder,
//! weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller).

use std::ffi::OsStr;
use std::path::Path;

use crate::{FolderError, HostFolder};

/// The folder formed from the two values.
fn of(xdg_config_home: Option<&str>, home: Option<&str>) -> Result<HostFolder, FolderError> {
    HostFolder::of(xdg_config_home.map(OsStr::new), home.map(OsStr::new))
}

#[test]
fn the_folder_of_each_pair_of_values() {
    let home = Some("/home/example");
    for (xdg_config_home, folder) in [
        (Some("/x/config"), "/x/config/weir"),
        (None, "/home/example/.config/weir"),
        (Some(""), "/home/example/.config/weir"),
        (Some("config"), "/home/example/.config/weir"),
    ] {
        let formed = of(xdg_config_home, home).unwrap();
        assert_eq!(formed.path(), Path::new(folder), "{xdg_config_home:?}");
    }
}

#[test]
fn neither_value_is_an_absolute_path() {
    for (xdg_config_home, home) in [(Some("config"), None), (None, Some("home"))] {
        let words = of(xdg_config_home, home).unwrap_err().to_string();
        for part in ["XDG_CONFIG_HOME", "HOME"]
            .into_iter()
            .chain(xdg_config_home)
            .chain(home)
        {
            assert!(words.contains(part), "{words} names no {part}");
        }
        assert!(words.contains(", and HOME "), "{words}");
    }
}

#[test]
fn the_files_of_a_folder() {
    let folder = HostFolder::at(Path::new("/x/config/weir")).unwrap();
    assert_eq!(folder.own(), Path::new("/x/config/weir/host.toml"));
    assert_eq!(folder.accounts(), Path::new("/x/config/weir/accounts"));
    assert_eq!(
        folder.account("acct-1").unwrap(),
        Path::new("/x/config/weir/accounts/acct-1/host.toml")
    );
    let relative = HostFolder::at(Path::new("config/weir")).unwrap_err();
    assert_eq!(relative, FolderError::RelativePath("config/weir".into()));
}

#[test]
fn an_accounts_id_that_names_no_folder() {
    let folder = HostFolder::at(Path::new("/x/config/weir")).unwrap();
    for id in ["../acct", ""] {
        let error = folder.account(id).unwrap_err();
        assert_eq!(error, FolderError::NoAccount(id.into()));
        let words = error.to_string();
        assert!(words.contains(&format!("{id:?}")), "{words}");
    }
}
