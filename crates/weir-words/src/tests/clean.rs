//! The cleaning of words by the same patterns.

use proptest::prelude::*;

use super::{mixed, pgp_key, private_key, token, web_token};
use crate::secrets::SEARCHES;
use crate::{clean, find, holds_folder, Folder, Known};

/// The folders of a computer, one inside another.
const FOLDERS: [(&str, Folder); 3] = [
    ("/Users/ada", Folder::Home),
    ("/Users/ada/places/one", Folder::Place),
    ("/Users/ada/code/notes", Folder::Repository),
];

/// `words` cleaned by a caller that knows [`FOLDERS`].
fn cleaned(words: &str) -> String {
    let known = Known {
        folders: &FOLDERS,
        secrets: &[],
    };
    clean(words, &known).words
}

#[test]
fn known_folders() {
    for (given, words) in [
        (
            "see /Users/ada/a.txt and /Users/ada/places/one/src/lib.rs.",
            "see <home>/a.txt and <place>/src/lib.rs.",
        ),
        ("/Users/ada/code/notes:12", "<repository>:12"),
        ("~/a.txt", "<home>/a.txt"),
        ("/Users/adam/a.txt", "<path>"),
        ("/Users/ada.old/a.txt", "<path>"),
        ("a list: /Users/ada,/Users/ada/b", "a list: <home>,<home>/b"),
    ] {
        assert_eq!(cleaned(given), words, "{given}");
    }
}

/// A folder that the caller names goes whatever stands before it.
#[test]
fn a_known_folder_behind_a_mark() {
    for before in [
        "**",
        "@",
        "_",
        "-I",
        "x",
        "$",
        ".",
        "`",
        "unix://",
        "//",
        "\\n",
        "\u{1b}[36m",
        "</b>",
    ] {
        let given = format!("{before}/Users/ada/a.txt");
        assert_eq!(cleaned(&given), format!("{before}<home>/a.txt"), "{given}");
    }
    // A longer name beside it is another folder, whose whole path goes.
    assert_eq!(cleaned("x/Users/adam/a.txt, b"), "x<path>, b");
    assert_eq!(
        cleaned("-I/Users/ada/places/ones/a"),
        "-I<home>/places/ones/a"
    );
}

/// The folders of a computer whose work is right under its root.
const SHORT: [(&str, Folder); 2] = [("/root", Folder::Home), ("/work", Folder::Place)];

#[test]
fn a_known_folder_of_one_name() {
    let known = Known {
        folders: &SHORT,
        secrets: &[],
    };
    for (given, words) in [
        ("see /root/a and /work", "see <home>/a and <place>"),
        ("**/work/a**", "**<place>/a**"),
        ("\u{1b}[36m/work/a", "\u{1b}[36m<place>/a"),
        ("a\\n/work/a", "a\\n<place>/a"),
        ("//work/a", "/<place>/a"),
        // A cut could leave the folder of a longer name.
        ("@/works/a, b", "@<path>, b"),
        ("~/work/a", "<home>/work/a"),
        ("fix/root-cause", "fix/root-cause"),
        ("chroot/rootfs", "chroot/rootfs"),
        ("https://host/root/repo", "https://host/root/repo"),
    ] {
        let cleaned = clean(given, &known);
        assert_eq!(cleaned.words, words, "{given}");
        assert_eq!(cleaned.changed, given != words, "{given}");
    }
}

/// The words are searched for fingerprints as often with many paths as with
/// few.
#[test]
fn many_paths_in_one_text() {
    let searches = |paths: usize| {
        let before = SEARCHES.get();
        let cleaned = clean(&"see /opt/tool\n".repeat(paths), &Known::default());
        assert_eq!(cleaned.words, "see <path>\n".repeat(paths));
        SEARCHES.get() - before
    };
    assert_eq!(searches(2), searches(200));
}

#[test]
fn a_path_and_a_secret_that_nobody_named() {
    let given = format!("run /opt/tool with {} (or ~eve/key).", token("ghp_"));
    let cleaned = clean(&given, &Known::default());
    assert_eq!(cleaned.words, "run <path> with <secret> (or <path>).");
    assert!(cleaned.changed);
    for (given, words) in [
        (private_key("", true), "<secret>"),
        (private_key("", false), "<secret>"),
        (pgp_key(), "<secret>"),
        ("**/Users/bo/x**".to_string(), "**<path>"),
        ("@~/Code/x".to_string(), "@<home>/Code/x"),
        ("**~bo/x".to_string(), "**<path>"),
        ("//Users/bo/x".to_string(), "/<path>"),
        (format!("\\{}", token("npm_")), "\\<secret>"),
        (web_token(), "<secret>"),
        (mixed(), "<secret>"),
        (format!("Bearer {}", token("")), "Bearer <secret>"),
        ("file:///etc/hosts, then".to_string(), "<path>, then"),
    ] {
        assert_eq!(clean(&given, &Known::default()).words, words);
    }
}

#[test]
fn a_secret_of_the_callers_own() {
    let known = Known {
        folders: &[],
        secrets: &["", "open", "open sesame"],
    };
    let cleaned = clean("say open sesame, then open", &known);
    assert_eq!(cleaned.words, "say <secret>, then <secret>");
}

/// A secret that a stand-in holds can never go, so the whole gives way.
#[test]
fn words_that_no_round_cleans() {
    let known = Known {
        folders: &[],
        secrets: &["secret"],
    };
    assert_eq!(clean("a secret kept", &known).words, "<secret>");
}

#[test]
fn words_with_nothing_to_clean() {
    let words = "Milk and bread, see src/lib.rs";
    let cleaned = clean(words, &Known::default());
    assert_eq!(cleaned.words, words);
    assert!(!cleaned.changed);
}

/// A piece of words: a form of a secret or a path, whole or cut, a stand-in,
/// a mark that joins two pieces, or any text.
fn piece() -> impl Strategy<Value = String> {
    let whole = prop::sample::select(vec![
        token("ghp_"),
        token("sk-"),
        token("ya29."),
        private_key("RSA ", true),
        web_token(),
        mixed(),
        format!("bearer {}", token("")),
        "/Users/ada/a.txt".to_string(),
        "/Users/ada/places/one".to_string(),
        "/etc/hosts".to_string(),
        "~/a".to_string(),
        "~eve/a".to_string(),
        "file:///etc".to_string(),
        "open sesame".to_string(),
        "SHA256:/Ab1Cd2Ef3Gh4Ij5Kl6Mn7Op8Qr9St0Uv1Wx2Yz3Ab4C".to_string(),
        "https://example.com/a".to_string(),
        "sk-ecdsa-sha2-nistp256@openssh.com".to_string(),
        "sha256-/Ab1Cd2Ef3Gh4Ij5Kl6Mn7Op8Qr9St0Uv1Wx2Yz3Ab4C=".to_string(),
        pgp_key(),
        "/Users/bo/x".to_string(),
        "</summary>".to_string(),
        "/root/x".to_string(),
        "/work/x".to_string(),
        "/work-cause".to_string(),
        "fix/root-cause".to_string(),
        "chroot/rootfs".to_string(),
        "https://host/root/repo".to_string(),
        "@~/Code/x".to_string(),
        "**~/x".to_string(),
        "**~bo/x".to_string(),
        "//Users/bo/x".to_string(),
        "20261119T101000Z".to_string(),
        "glpat-rotation-20261119T101000Z".to_string(),
        "the-patches-of-acme-20261119T101000Z".to_string(),
        format!("\\{}", token("npm_")),
        format!("\\{}", token("rk_live_")),
    ]);
    let cut = (whole.clone(), any::<prop::sample::Index>()).prop_map(|(words, at)| {
        let at = at.index(words.len() + 1);
        words[..at].to_string()
    });
    let mark = prop::sample::select(vec![
        " ",
        "\n",
        "/",
        "//",
        ":",
        ".",
        "~",
        "-",
        "<",
        ">",
        ",",
        "(",
        "<home>",
        "<path>",
        "<secret>",
        "bearer ",
        "SHA256:",
        "sha512-",
        "-----BEGIN ",
        "**",
        "@",
        "_",
        "%",
        "$",
        ")",
        "}",
        "]",
        "+",
        "\u{2026}",
        "\\n",
        "\\",
        "\u{1b}[36m",
        "\\u001b[36m",
    ])
    .prop_map(str::to_string);
    prop_oneof![whole, cut, mark, any::<String>()]
}

proptest! {
    // Any pieces, joined in any order, and cut anywhere after the cleaning
    // (a-rule-over-every-input-is-one-property-test).
    #[test]
    fn any_words(pieces in prop::collection::vec(piece(), 0..8)) {
        let words = pieces.concat();
        let folders = [&FOLDERS[..], &SHORT[..]].concat();
        let known = Known { folders: &folders, secrets: &["open sesame"] };
        let cleaned = clean(&words, &known);
        prop_assert_eq!(cleaned.changed, cleaned.words != words);
        let ends = cleaned.words.char_indices().map(|(at, _)| at);
        for end in ends.chain([cleaned.words.len()]) {
            let left = &cleaned.words[..end];
            prop_assert_eq!(find(left), None, "{:?} of {:?}", left, words);
            prop_assert!(!left.contains("open sesame"), "{:?}", left);
            for (folder, _) in FOLDERS {
                prop_assert!(!left.contains(folder), "{:?} of {:?}", left, words);
            }
            for (folder, _) in SHORT {
                prop_assert!(!holds_folder(left, folder), "{:?} of {:?}", left, words);
            }
        }
        prop_assert_eq!(clean(&cleaned.words, &known).words, cleaned.words);
    }

    // A branch, a joined name or a web address in which `/root` is a part.
    #[test]
    fn any_name_that_holds_a_folder_of_one_name(
        scheme in prop::sample::select(vec!["", "https://"]),
        before in "[a-z0-9]{1,8}([.-][a-z0-9]{1,8})?",
        after in "(-?[a-z0-9]{1,8})?(/[a-z0-9]{1,8}){0,2}",
    ) {
        let name = format!("{scheme}{before}/root{after}");
        let known = Known { folders: &SHORT[..1], secrets: &[] };
        prop_assert!(!holds_folder(&name, "/root"), "{}", name);
        let cleaned = clean(&name, &known);
        prop_assert!(!cleaned.changed, "{} for {}", cleaned.words, name);
        prop_assert_eq!(cleaned.words, name);
    }
}
