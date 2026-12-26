//! A name out of a repository: what is a path in it, and its cleaning.

use proptest::prelude::*;

use super::{mixed, token, web_token};
use crate::{
    clean, clean_name, find, holds, name_holds_folder, name_holds_path, Folder, Held, Known,
};

/// The home that a caller knows.
const HOME: [(&str, Folder); 1] = [("/Users/ann", Folder::Home)];

/// A folder of a single name that a caller knows.
const WORK: &[(&str, Folder)] = &[("/work", Folder::Place)];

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
    assert!(name_holds_folder(name, HOME[0].0));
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
        "a;",
        "a|",
        "a&",
        "a>",
        "a-",
        "a_",
        "a\u{7}",
    ] {
        for path in [
            "/Users/bo/x",
            "/home/bo/x",
            "/var/home/bo/x",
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
        "@//tmp/a:test",
        "@@rules_x~1.2//tmp/a:test",
        "--at=@my_repo//tmp/a:test",
        "(//tmp/a:test,//home/b:test)",
        "a\\n//tmp/a:test",
        "\u{1b}[36m//tmp/a:test",
        "/var/homes/a",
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

/// A `//` that is no label's root, and what stays of a label beside a path.
#[test]
fn a_path_behind_two_slashes() {
    for (name, words) in [
        ("test_read[True-/Users/bo/x.csv]", "test_read[True-<path>]"),
        ("TestRead/open_/tmp/x", "TestRead/open_<path>"),
        ("TestRead//Users/bo/x", "TestRead/<path>"),
        ("sqlite:///Users/bo/x.db", "sqlite://<path>"),
        ("sqlite:////Users/bo/x.db", "sqlite:///<path>"),
        ("a@b//tmp/x", "a@b/<path>"),
        ("a-@b//tmp/x", "a-@b/<path>"),
        ("a;//tmp/x", "a;/<path>"),
        ("//home/web:test /tmp/x", "//home/web:test <path>"),
    ] {
        assert!(name_holds_path(name), "{name}");
        assert_eq!(cleaned(name), words, "{name}");
    }
    for name in [
        "//home/web:test",
        "@repo//home/web:test",
        "@my-repo//home/web:test",
        "@my_repo//home/web:test",
        "bazel test //tmp/x:y",
        "fix--PROJ-1234-sk-learn-upgrade-the-parser",
    ] {
        assert!(!name_holds_path(name), "{name}");
        assert_eq!(cleaned(name), name);
    }
}

/// A known folder right under the root counts only where a word opens.
#[test]
fn a_known_folder_of_one_name_in_a_name() {
    let folders = [("/root", Folder::Home), ("/work", Folder::Place)];
    let known = Known {
        folders: &folders,
        secrets: &[],
    };
    let holds = |name: &str| {
        folders
            .iter()
            .any(|(held, _)| name_holds_folder(name, held))
    };
    for name in [
        "//root/x:test",
        "@my-repo//work/x:test",
        "fix/root-cause",
        "a@/work/x",
        "**/work/**",
        "https://work/x",
    ] {
        assert!(!holds(name), "{name}");
        assert_eq!(clean_name(name, &known).words, name);
    }
    for (name, words) in [
        ("/root/x", "<home>/x"),
        ("reads[a-/work/x]", "reads[a-<place>/x]"),
        ("a//work/x", "a/<place>/x"),
        ("see /work", "see <place>"),
    ] {
        assert!(holds(name), "{name}");
        assert_eq!(clean_name(name, &known).words, words, "{name}");
    }
}

/// A token behind a `-` or a `_` is a secret in every kind of text, and the
/// words of a name behind a prefix are none.
#[test]
fn a_token_inside_a_run() {
    let token = format!("{}{}", "ghp_", "a1B2c3D4e5F6".repeat(3));
    assert_eq!(token.len(), 40);
    let web = web_token();
    for (name, words) in [
        (
            format!("test_login[ann-{token}]"),
            "test_login[ann-<secret>]",
        ),
        (format!("one-{token}"), "one-<secret>"),
        (format!("one_{token}"), "one_<secret>"),
        (
            format!("a-sk-learn-b-{}", super::token("ya29.")),
            "a-sk-learn-b-<secret>",
        ),
        (format!("a-{}", super::token("sk-proj-")), "a-<secret>"),
        (format!("one-{web}"), "one-<secret>"),
        (format!("one_two_{web}"), "one_two_<secret>"),
    ] {
        assert!(holds(&name, Held::Secret), "{name}");
        assert_eq!(cleaned(&name), words, "{name}");
        // In ordinary words the whole run can go, as a mixed run.
        assert_eq!(find(&name), Some(Held::Secret), "{name}");
        assert_eq!(find(&clean(&name, &Known::default()).words), None, "{name}");
    }
    for name in [
        "fix--PROJ-1234-sk-learn-upgrade-the-parser",
        "a-sk-internationalization-1",
        "a-sk-ssh-ed25519-cert-v01",
        "a-npm_a1b2c3d4e5f6g7h",
        "a-eyJhbGciOiJIUzI1NiJ9",
    ] {
        assert!(!holds(name, Held::Secret), "{name}");
        assert_eq!(cleaned(name), name);
    }
}

/// A UUID, whose pieces are each shorter than a token.
fn uuid() -> String {
    ["9b2f6c1e", "3d4a", "4f5b", "8c6d", "7e8f9a0b1c2d"].join("-")
}

/// Four prefixes open ordinary words too, and count only before what no name
/// holds. A token of any other issuer can hold a mark itself.
#[test]
fn a_prefix_that_opens_ordinary_words() {
    let known = Known::default();
    for words in [
        "npm_install_dependencies",
        "sk-learn-upgrade-the-parser",
        "pypi-publish-the-package",
        "hf_download_the_model_files",
        "hf_internationalization",
        "one-npm_install_dependencies_2",
        "sk-learn-regression-of-the-model",
        "sk-ecdsa-sha2-nistp256-cert-v01@openssh.com",
        "sk-ssh-ed25519@openssh.com",
        "npm_config_registry",
        "hf_hub_download",
        // Long names of steps and tests.
        "npm_run_build_and_check",
        "sk-learn-regression-of-the-model-v2",
        "hf_hub_download_large_files",
        "pypi-publish-of-each-package",
        // Under 16 characters, and a UUID that lacks its last digit.
        "sk-learn-Fix-2-a-b",
        &format!("sk-lf-{}", &uuid()[..35]),
        // Three kinds of character count behind `sk-` alone.
        "npm_config_Registry_of_2",
    ] {
        assert!(!holds(words, Held::Secret), "{words}");
        assert_eq!(cleaned(words), words);
        assert_eq!(find(words), None, "{words}");
        assert_eq!(clean(words, &known).words, words);
    }
    let npm = format!("{}{}", "npm_", "a1B2c3D4e5F6".repeat(3));
    assert_eq!(npm.len(), 4 + 36);
    // A token can have no digit.
    let letters = format!("{}{}", "npm_", "aBcDeFgHiJkL".repeat(3));
    assert_eq!(letters.len(), 4 + 36);
    let hugging = format!("{}{}", "hf_", "aBcDeFgHiJkLmNoPq".repeat(2));
    assert_eq!(hugging.len(), 3 + 34);
    // No piece of it is as long as a token.
    let gitlab = format!("{}{}", "glpat-", "a1B2c3D4e5-F6g7H8i9J");
    assert_eq!(gitlab.len(), 6 + 20);
    let claude = format!(
        "{}{}-{}_{}",
        "sk-ant-api03-",
        "a1B2c3D4e5".repeat(4),
        "F6g7H8i9J0".repeat(4),
        "k1L2m3N4o5P"
    );
    assert_eq!(claude.len(), 13 + 93);
    let mut tokens = vec![npm, letters, hugging, gitlab, claude];
    for prefix in ["npm_", "hf_", "sk-", "pypi-"] {
        tokens.extend([
            format!("{prefix}{}", uuid()),
            format!("{prefix}{}", uuid().to_ascii_uppercase()),
            format!("{prefix}lf-{}", uuid()),
            format!("{prefix}lf_{}-a", uuid()),
        ]);
    }
    // 22 characters of URL-safe base64, and the fewest that count.
    for parts in [
        ["a1B2c3D4e5", "F6g7H8i9J0k"],
        ["a1B2c3D4e5F", "6g7H8i9J0k"],
        ["a1B2c3D", "4e5F6g7H"],
    ] {
        tokens.extend(["-", "_"].map(|mark| format!("sk-{}", parts.join(mark))));
    }
    for token in &tokens {
        for (before, after) in [
            ("", ""),
            ("one-", ""),
            ("one_", ""),
            ("test_login[ann-", "]"),
            ("the key is ", ", and more"),
            ("key=", " and more"),
            ("a\u{1b}[32m", ""),
            ("a\\n", ""),
        ] {
            let words = format!("{before}{token}{after}");
            let held = format!("{before}<secret>{after}");
            assert!(holds(&words, Held::Secret), "{words}");
            assert_eq!(cleaned(&words), held, "{words}");
            assert_eq!(find(&words), Some(Held::Secret), "{words}");
            assert_eq!(find(&clean(&words, &known).words), None, "{words}");
        }
    }
    // Behind another such prefix, whose own words hold no token.
    let words = format!("npm_config_sk-{}", "a1B2c3D4e5-F6g7H8i9J0k");
    assert_eq!(cleaned(&words), "npm_config_<secret>");
}

/// A key with no digit by chance can pass, so the count is not all of them.
#[test]
fn random_keys_of_url_safe_base64() {
    const KEYS: usize = 10_000;
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    // SplitMix64, by a fixed seed.
    let mut state: u64 = 1;
    let mut character = || {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = state;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^= mixed >> 31;
        char::from(ALPHABET[usize::try_from(mixed % 64).unwrap()])
    };
    let held = (0..KEYS)
        .map(|_| (0..22).map(|_| character()).collect::<String>())
        .filter(|key| holds(&format!("sk-{key}"), Held::Secret))
        .count();
    println!("{held} of {KEYS} keys are held for a secret");
    assert!(held * 100 >= KEYS * 95, "{held} of {KEYS}");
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
        "-",
        "_",
        ";",
        "|",
        "&",
        "@",
        "//",
        "@my-repo",
        "/work",
        "\u{7}",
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
        for folders in [&[][..], &HOME[..], WORK] {
            let known = Known { folders, secrets: &[] };
            let cleaned = clean_name(&name, &known);
            prop_assert_eq!(cleaned.changed, cleaned.words != name);
            let found = holds(&name, Held::Secret)
                || name_holds_path(&name)
                || folders.iter().any(|(folder, _)| name_holds_folder(&name, folder));
            // The cleaning takes a longer name than `/work` too.
            prop_assert!(!found || cleaned.changed, "{:?}", name);
            prop_assert!(found || !cleaned.changed || folders == WORK, "{:?}", name);
            let ends = cleaned.words.char_indices().map(|(at, _)| at);
            for end in ends.chain([cleaned.words.len()]) {
                let left = &cleaned.words[..end];
                prop_assert!(!name_holds_path(left), "{:?} of {:?}", left, name);
                prop_assert!(!holds(left, Held::Secret), "{:?} of {:?}", left, name);
                for (folder, _) in folders {
                    prop_assert!(!name_holds_folder(left, folder), "{:?} of {:?}", left, name);
                }
            }
            prop_assert_eq!(clean_name(&cleaned.words, &known).words, cleaned.words);
        }
    }
}
