//! A name out of a repository: what is a path in it, and its cleaning.

use proptest::prelude::*;

use super::{mixed, token};
use crate::{clean, clean_name, holds, holds_folder, name_holds_path, Folder, Held, Known};

/// The home that a caller knows.
const HOME: [(&str, Folder); 1] = [("/Users/ann", Folder::Home)];

/// `name` cleaned by a caller that knows nothing.
fn cleaned(name: &str) -> String {
    clean_name(name, &Known::default()).words
}

#[test]
fn the_ten_cases() {
    for name in [
        "//home/web:test",
        "//opt/tools:test",
        "rootfs/{base}/etc/passwd",
        "fixtures/@/etc/hosts",
        "GET /api/users returns 200",
    ] {
        assert!(!name_holds_path(name), "{name}");
        assert_eq!(cleaned(name), name);
    }
    for (name, words) in [
        ("reads[/Users/ann/x.csv]", "reads[<path>]"),
        ("see /home/ann/x", "see <path>"),
        ("~ann/x", "<path>"),
        ("file:///Users/ann/x", "<path>"),
    ] {
        assert!(name_holds_path(name), "{name}");
        assert_eq!(cleaned(name), words, "{name}");
    }
    // Behind `-I` no word opens. So the path is found by the known home alone,
    // and where nobody knows that home, the name stays as it is.
    let name = "-I/Users/ann/include";
    assert!(!name_holds_path(name));
    assert_eq!(cleaned(name), name);
    assert!(holds_folder(name, HOME[0].0));
    let known = Known {
        folders: &HOME,
        secrets: &[],
    };
    assert_eq!(clean_name(name, &known).words, "-I<home>/include");
}

#[test]
fn a_path_opens_a_word_of_a_name() {
    for before in [
        "",
        "a ",
        "a\t",
        "a\n",
        "\"",
        "'",
        "`",
        "\u{201c}",
        "(",
        "[",
        "{",
        "<",
        "a=",
        "a:",
        "a,",
        "a\\n",
        "\u{1b}[36m",
    ] {
        for path in [
            "/Users/bo/x",
            "/home/bo/x",
            "/root/x",
            "/private/x",
            "/var/folders/x",
            "/tmp/x",
            "/Volumes/x",
            "~/x",
            "~bo/x",
            "file:/x",
            "FILE:///x",
        ] {
            let name = format!("{before}{path}");
            assert!(name_holds_path(&name), "{name}");
            let stands = if path == "~/x" { "<home>/x" } else { "<path>" };
            assert_eq!(cleaned(&name), format!("{before}{stands}"), "{name}");
        }
    }
}

#[test]
fn a_name_that_holds_no_path() {
    for name in [
        "//Users/a:test",
        "//tmp/a:test",
        "https://home/tmp/x",
        "unix:///tmp/s.sock",
        "a/home/b",
        "a@/tmp/b",
        "**/home/**",
        "/homework/a",
        "/var/log/a",
        "/etc/hosts",
        "/opt/a",
        "/nix/store/a",
        "HEAD~1/a",
        "~1/a",
        "profile:/a",
        "<home>/tmp/a",
    ] {
        assert!(!name_holds_path(name), "{name}");
        assert_eq!(cleaned(name), name);
    }
}

#[test]
fn a_secret_in_a_name() {
    let name = format!("test[{}]", token("ghp_"));
    assert_eq!(cleaned(&name), "test[<secret>]");
    // A long name can look like a mixed run.
    assert_eq!(cleaned(&mixed()), mixed());
    assert!(clean(&mixed(), &Known::default()).changed);
}

/// A piece of a name: a path, whole or cut, a name with a slash, a secret, a
/// mark that joins two pieces, or any text.
fn piece() -> impl Strategy<Value = String> {
    let whole = prop::sample::select(vec![
        "/Users/ann/x".to_string(),
        "/Users/anne/x".to_string(),
        "/home/bo/x".to_string(),
        "/var/folders/x".to_string(),
        "/tmp/x".to_string(),
        "~/x".to_string(),
        "~bo/x".to_string(),
        "file:///x".to_string(),
        "//home/web:test".to_string(),
        "/etc/hosts".to_string(),
        token("ghp_"),
        mixed(),
    ]);
    let cut = (whole.clone(), any::<prop::sample::Index>())
        .prop_map(|(name, at)| name[..at.index(name.len() + 1)].to_string());
    let mark = prop::sample::select(vec![
        " ",
        "\n",
        "/",
        ":",
        "=",
        ",",
        ".",
        "~",
        "(",
        "[",
        "{",
        "<",
        ">",
        "]",
        "\"",
        "\\n",
        "\u{1b}[36m",
        "<path>",
        "<home>",
        "-I",
        "file:",
        "bearer ",
    ])
    .prop_map(str::to_string);
    prop_oneof![whole, cut, mark, any::<String>()]
}

proptest! {
    // What the narrow form finds is what the cleaning takes out, wherever the
    // name is cut after it, and a name that it gave comes back as it was.
    #[test]
    fn any_name(pieces in prop::collection::vec(piece(), 0..8)) {
        let name = pieces.concat();
        for folders in [&[][..], &HOME[..]] {
            let known = Known { folders, secrets: &[] };
            let cleaned = clean_name(&name, &known);
            prop_assert_eq!(cleaned.changed, cleaned.words != name);
            let found = holds(&name, Held::Secret)
                || name_holds_path(&name)
                || folders.iter().any(|(folder, _)| holds_folder(&name, folder));
            prop_assert_eq!(cleaned.changed, found, "{:?}", name);
            let ends = cleaned.words.char_indices().map(|(at, _)| at);
            for end in ends.chain([cleaned.words.len()]) {
                let left = &cleaned.words[..end];
                prop_assert!(!name_holds_path(left), "{:?} of {:?}", left, name);
                prop_assert!(!holds(left, Held::Secret), "{:?} of {:?}", left, name);
                for (folder, _) in folders {
                    prop_assert!(!holds_folder(left, folder), "{:?} of {:?}", left, name);
                }
            }
            prop_assert_eq!(clean_name(&cleaned.words, &known).words, cleaned.words);
        }
    }
}
