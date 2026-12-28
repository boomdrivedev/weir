//! What the patterns find.

use super::{mixed, pgp_key, private_key, token, web_token};
use crate::secrets::{known_forms, private_keys};
use crate::{
    find, first_secret, first_secret_in_written, holds, holds_folder, line_of, shown_place, Held,
    SecretForm,
};

/// What opens each issuer's token.
const ISSUERS: [&str; 23] = [
    "sk-",
    "ghp_",
    "gho_",
    "ghu_",
    "ghs_",
    "ghr_",
    "github_pat_",
    "glpat-",
    "xoxa-",
    "xoxb-",
    "xoxp-",
    "xoxr-",
    "xoxs-",
    "xapp-",
    "AKIA",
    "ASIA",
    "AIza",
    "ya29.",
    "npm_",
    "pypi-",
    "hf_",
    "sk_live_",
    "rk_live_",
];

#[test]
fn words_that_hold_a_path() {
    for words in [
        "/etc/hosts",
        "/tmp",
        "see /Users/ada/notes.txt.",
        "(/var/log)",
        "at:/opt/tool",
        "\"/home/ada\"",
        "cd /.config",
        "~/notes",
        "in ~/.ssh/config now",
        "~ada/notes",
        "file:/etc/hosts",
        "file:///etc/hosts",
        "FILE:///Users/ada",
        "a line\n/private/tmp/x",
        "/été/notes",
        // Behind a mark that is no part of the word.
        "\u{1b}[36m/srv/x",
        "\\u001b[1;36m/srv/x",
        "\\x1b[K/srv/x",
        "a\\n/srv/x",
        "a\\r/srv/x",
        "a\\t/srv/x",
        // Behind a mark that ordinary words hold too, by a root's name.
        "**/Users/ada/x**",
        "@/Users/ada/n.md",
        "_/home/ada/x_",
        "-/private/tmp",
        "%/var/log",
        "unix:///Users/ada/s.sock",
        "(a)/tmp/x",
        "{a}/etc/hosts",
        "[a]/opt/tool",
        "\u{2026}/Volumes/disk",
        "a+/nix/store",
        "@/root/x",
        "cat </etc/hosts",
        "cat </srv/notes",
        "2>/Users/ada/log",
        "SHA256:/home/ada/notes",
        // A home behind such a mark.
        "@~/Code/x",
        "**~/notes/x**",
        "**~bo/notes/x**",
        "_~/x_",
        "-~/x",
        "%~bo/x",
        // A second slash with no colon before the two.
        "//Users/bo/x",
        "a//tmp/x",
    ] {
        assert_eq!(find(words), Some(Held::Path), "{words}");
    }
}

#[test]
fn words_that_hold_no_path() {
    for words in [
        "https://example.com/a/b",
        "ssh://git@example.com/a",
        "src/lib.rs",
        "./src/lib.rs",
        "../a/b",
        "and/or",
        "1 / 2",
        "// a comment",
        "/* a comment */",
        "a glob **/x",
        "$HOME/notes",
        "%h/notes",
        "a@/b",
        "about ~5/day",
        "~",
        "/",
        "<home>/notes",
        "<place>/src/lib.rs",
        "<repository>/a",
        "profile: x",
        "SHA256:/bcDEFghiJKLmnoPQRstuVWXyz0123456789abcdefg",
        "sha256-a+/bcDEFghiJKLmnoPQRstuVWXyz0123456789abcde=",
        "<details><summary>a</summary></details>",
        "a tag that a cut left: </summary",
        "<br/>",
        "${HOME}/notes",
        "$(pwd)/target",
        "[a]/b",
        "\u{2026}/src/lib.rs",
        "(a+b)/2",
        "+/-3 ms",
        "[3m/5m]",
        // A longer name than a root's, and what a cut leaves of one.
        "@/homework/notes",
        "@/home",
        "https://home/x",
        "a//b/x",
        "HEAD@~1/x",
        "a~/x",
        "**~~a~~**",
    ] {
        assert_eq!(find(words), None, "{words}");
    }
}

#[test]
fn words_that_hold_a_secret() {
    let mut cases: Vec<String> = ISSUERS.iter().map(|prefix| token(prefix)).collect();
    cases.extend([
        private_key("", true),
        private_key("OPENSSH ", true),
        private_key("RSA ", false),
        pgp_key(),
        web_token(),
        format!("Authorization: Bearer {}", token("x")),
        format!("bearer\t{}", token("")),
    ]);
    for secret in cases {
        for words in [secret.clone(), format!("key={secret} and more")] {
            assert_eq!(find(&words), Some(Held::Secret), "{words}");
        }
    }
    for mark in ["\u{1b}[32m", "\\u001b[1;32m", "\\n", "\\r", "\\t"] {
        for prefix in ISSUERS {
            let words = format!("a{mark}{}", token(prefix));
            assert_eq!(find(&words), Some(Held::Secret), "{words}");
        }
    }
    // A backslash alone, whose letter behind it is the token's own.
    for prefix in ISSUERS {
        let words = format!("a\\{}", token(prefix));
        assert_eq!(find(&words), Some(Held::Secret), "{words}");
    }
    assert_eq!(find(&mixed()), Some(Held::MixedRun));
    assert_eq!(find(&format!("key={}.", mixed())), Some(Held::MixedRun));
}

#[test]
fn words_that_hold_no_secret() {
    let fingerprint = "Ab1Cd2Ef3Gh4Ij5Kl6Mn7Op8Qr9St0Uv1Wx2Yz3Ab4C";
    assert_eq!(fingerprint.len(), 43);
    let long = fingerprint.repeat(2);
    for words in [
        "3f786850e387550fdab836ed7e6dc881de23001b".to_string(),
        "9B2F6C1E-3D4A-4F5B-8C6D-7E8F9A0B1C2D".to_string(),
        "9b2f6c1e-3d4a-4f5b-8c6d-7e8f9a0b1c2d".to_string(),
        format!("SHA256:{fingerprint}"),
        format!("sha256:{fingerprint}="),
        format!("specified: sha256-{fingerprint}="),
        format!("sha384-{}", &long[..64]),
        format!("integrity=sha512-{long}=="),
        "a bearer of news".to_string(),
        "a bearer of-extraordinarily-long-news".to_string(),
        "sk- and ghp_ open a token".to_string(),
        "task-management-software-notes".to_string(),
        "eyJhbGciOiJIUzI1NiJ9".to_string(),
        "-----BEGIN CERTIFICATE-----".to_string(),
        "a-branch-with-a-name-of-more-than-32-characters".to_string(),
        "sk-ecdsa-sha2-nistp256@openssh.com".to_string(),
        "the key is sk-ssh-ed25519-cert-v01@openssh.com".to_string(),
    ] {
        assert_eq!(find(&words), None, "{words}");
    }
    // Nor is what a cut leaves of the name of a public key's form.
    let name = "sk-ecdsa-sha2-nistp256-cert-v01@openssh.com";
    for end in 0..name.len() {
        assert_eq!(find(&name[..end]), None, "{}", &name[..end]);
    }
    // A longer value after the label is no fingerprint.
    for label in ["SHA256:", "sha256-"] {
        assert_eq!(find(&format!("{label}{long}")), Some(Held::MixedRun));
    }
}

#[test]
fn a_folder_wherever_it_stands() {
    for words in ["/srv/ada", "-I/srv/ada/inc", "x/srv/adam", "a//srv/ada."] {
        assert!(holds_folder(words, "/srv/ada/"), "{words}");
    }
    assert!(!holds_folder("/srv/ad", "/srv/ada"));
    assert!(!holds_folder("/srv/ada", "/"));
    assert!(!holds_folder("/srv/ada", ""));
}

/// A folder right under the root counts as a whole, since a part of an ordinary
/// name can look like it.
#[test]
fn a_folder_of_one_name() {
    for words in [
        "/work",
        "/work/",
        "in /work.",
        "at:/work/x",
        "\u{1b}[36m/work/x",
        "a\\n/work/x",
        "**/work**",
        "@/work/x",
        "_/work_",
        "-/work",
        "%/work",
        "-I=/work/inc",
        "(a)/work/x",
        "unix:///work/s.sock",
        "//work/x",
    ] {
        assert!(holds_folder(words, "/work/"), "{words}");
    }
    for words in [
        "fix/work-cause",
        "net/works",
        "https://host/work/repo",
        "https://work/repo",
        "./work/x",
        "../work",
        "<home>/work/x",
        "@/works",
        "@/work-cause",
        "@/work.old",
    ] {
        assert!(!holds_folder(words, "/work"), "{words}");
    }
}

#[test]
fn a_place_as_a_refusal_shows_it() {
    let secret = token("ghp_");
    for (at, shown) in [
        (String::new(), ""),
        ("/labels/list/0".to_string(), "/labels/list/0"),
        ("/labels/a~1b~0c/x".to_string(), "/labels/a~1b~0c/x"),
        (format!("/labels/{secret}/shade"), "/labels"),
        ("/labels/~1etc~1hosts/shade".to_string(), "/labels"),
        (format!("/{secret}"), ""),
    ] {
        assert_eq!(shown_place::<&str>(&at, &[]), shown, "{at}");
    }
    // A known folder in a key, where no pattern finds a path.
    let at = "/labels/-I~1srv~1ada~1inc/x";
    assert_eq!(shown_place::<&str>(at, &[]), at);
    assert_eq!(shown_place(at, &["/work", "/srv/ada/"]), "/labels");
}

#[test]
fn a_mixed_run_alone() {
    assert!(known_forms(&mixed()).is_empty());
    assert!(!holds(&mixed(), Held::Secret));
    assert!(holds(&token("ghp_"), Held::Secret));
    // Each is found beside the others.
    let all = format!("{} {} /etc/hosts", mixed(), token("ghp_"));
    for held in [Held::Secret, Held::MixedRun, Held::Path] {
        assert!(holds(&all, held), "{held:?}");
    }
    assert_eq!(find(&all), Some(Held::Secret));
}

#[test]
fn line_of_a_secret() {
    let token = token("ghp_");
    for (words, line) in [
        (format!("key={token}\nmilk"), 1),
        (format!("milk\n\nkey={token}"), 3),
        (format!("milk\r\n\r\nkey={token}\r\n"), 3),
        (format!("milk\n{token}\nmilk\n{token}"), 2),
        // The forms are not found in the order in which they stand.
        (format!("{token}\n{}", private_key("", true)), 1),
    ] {
        assert_eq!(line_of(&words, Held::Secret), Some(line), "{words:?}");
    }
}

#[test]
fn line_of_a_private_keys_block() {
    let words = format!("milk\n{}", private_key("", true));
    assert_eq!(line_of(&words, Held::Secret), Some(2));
}

#[test]
fn line_of_no_secret() {
    assert_eq!(line_of("milk\n/etc/hosts", Held::Secret), None);
}

#[test]
fn line_of_a_path_and_of_a_mixed_run() {
    let words = format!("{}\n{}\n/etc/hosts", token("ghp_"), mixed());
    assert_eq!(line_of(&words, Held::MixedRun), Some(2));
    assert_eq!(line_of(&words, Held::Path), Some(3));
}

#[test]
fn form_of_the_first_secret() {
    use SecretForm::{MixedRun, PrivateKey, Token};
    let all = [MixedRun, Token, PrivateKey];
    let (token, key) = (token("ghp_"), private_key("", true));
    for (words, found) in [
        (format!("milk\nkey={token}"), (2, Token)),
        (format!("see {}", web_token()), (1, Token)),
        (format!("{key}\n{token}"), (1, PrivateKey)),
        (format!("milk\n{}\n{token}", mixed()), (2, MixedRun)),
        // The run opens before the token that it holds.
        (format!("{}-{token}", mixed()), (1, Token)),
    ] {
        assert_eq!(first_secret(&words, &all), Some(found), "{words:?}");
    }
    let words = format!("{}\n{token}", mixed());
    assert_eq!(first_secret(&words, &[PrivateKey, Token]), Some((2, Token)));
    assert_eq!(first_secret(&words, &[PrivateKey]), None);
    assert_eq!(first_secret("milk\n/etc/hosts", &all), None);
}

/// `<` stands for the dashes that begin a block, `>` for those that end one,
/// and `#` for the name of a private key.
#[test]
fn blocks_of_private_keys() {
    let spell = |form: &str| {
        form.replace('<', "-----BEGIN ")
            .replace('>', "-----END ")
            .replace('#', &["PRIVATE ", "KEY-----"].concat())
    };
    for (form, blocks) in [
        ("a <#\nx\n># b", vec!["<#\nx\n>#"]),
        ("<#x >#<#y >#z", vec!["<#x >#", "<#y >#"]),
        ("<#<# >#", vec!["<#<# >#"]),
        ("< x < y# >#", vec!["< x < y# >#"]),
        ("<# > x\n# >#", vec!["<# > x\n# >#"]),
        ("<# x\n> y", vec!["<# x\n> y"]),
        ("< x\n# >#", vec![]),
        ("># #", vec![]),
    ] {
        let words = spell(form);
        let found = private_keys(&words);
        let found: Vec<&str> = found.iter().map(|block| &words[block.clone()]).collect();
        let blocks: Vec<String> = blocks.into_iter().map(spell).collect();
        assert_eq!(found, blocks, "{form}");
    }
}

/// Each part stands in a run that is mixed and otherwise plain.
#[test]
fn parts_of_a_name_in_written_words() {
    let found = |part: &str| {
        let words = format!("milk\nAcme-the-notes-of-a-long-day-2026-{part}");
        assert!(holds(&words, Held::MixedRun), "{part}");
        first_secret_in_written(&words)
    };
    for part in [
        "",
        "internationalization",
        "README",
        "OpenSpec",
        "myOpenSpec",
        "OneTwoThree",
        "123456789012345",
        "v2",
        "27T10",
        "00Z",
        "0f3c9a7",
        "0f3c9a7be1d24c5",
        "20261119T101000Z",
    ] {
        assert_eq!(found(part), None, "{part}");
    }
    for part in [
        "OneTwoThreeFour",
        "oneTwoThreeFour",
        "aBC",
        "NotesA",
        "1234567890123456",
        "0f3c9a7be1d24c5a",
        "20261319T101000Z",
        "20261119T101000X",
        "Web2",
    ] {
        assert_eq!(found(part), Some((2, SecretForm::MixedRun)), "{part}");
    }
    // A known form is found though each of its parts is plain.
    let token = format!("ghp_{}", "abcdefghijklmnopqrst");
    assert_eq!(found(&token), Some((2, SecretForm::Token)));
}

/// Each label that the words name makes a digest pass.
#[test]
fn a_digest_with_a_label_that_the_advice_names() {
    let labels: Vec<&str> = crate::INSTEAD_OF_A_MIXED_RUN
        .split('`')
        .skip(1)
        .step_by(2)
        .collect();
    assert_eq!(labels.len(), crate::secrets::LABELS.len());
    for label in labels {
        let digest = format!("{label}{}", mixed());
        assert_eq!(first_secret_in_written(&digest), None, "{label}");
    }
}

/// A name that ends in a time, whole or cut, holds what it holds without it.
#[test]
fn a_time_makes_no_secret_of_a_name() {
    for name in [
        "acme-patches",
        "the-patches-of-every-service-that-acme-runs",
        "sk-learn-upgrades",
        "pypi-releases",
        "npm_releases",
        "glpat-rotation",
        "glpat-rotate-them-all",
        "xapp-review-2026",
    ] {
        let words = format!("{name}-20261119T101000Z");
        for end in 0..=words.len() {
            let left = &words[..end];
            assert_eq!(find(left), None, "{left}");
            assert_eq!(first_secret_in_written(left), None, "{left}");
        }
    }
    let words = "the-patches-of-acme-20261119T101000Z-again";
    assert_eq!(find(words), None);
}

#[test]
fn a_secret_that_holds_a_time() {
    let time = "20261119T101000Z";
    for prefix in ISSUERS {
        let secret = token(prefix);
        for words in [
            format!("{secret}-{time}"),
            format!("{time}-{secret}"),
            format!("{prefix}{time}-{}", token("")),
        ] {
            assert_eq!(find(&words), Some(Held::Secret), "{words}");
        }
    }
    // Capitals beside the time make a run mixed, and the time counts for its
    // length.
    for words in [
        format!("{}-{time}", mixed()),
        format!("{time}_{}", mixed()),
        format!("aB3xK9qZLm2NpR7t-{time}"),
        format!("aBcxKdqZLmeNpRft-{time}"),
        // No part is a time where a letter or a digit stands right beside one,
        // or where no clock shows it.
        format!("the-patches-of-acme-x{time}"),
        format!("the-patches-of-acme-{time}0"),
        "the-patches-of-acme-20261119T251000Z".to_string(),
    ] {
        assert_eq!(find(&words), Some(Held::MixedRun), "{words}");
        let written = first_secret_in_written(&words);
        assert_eq!(written, Some((1, SecretForm::MixedRun)), "{words}");
    }
}
