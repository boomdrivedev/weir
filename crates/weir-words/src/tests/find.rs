//! What the patterns find.

use super::{mixed, private_key, token, web_token};
use crate::secrets::known_forms;
use crate::{find, holds, Held};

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
        web_token(),
        format!("Authorization: Bearer {}", token("x")),
        format!("bearer\t{}", token("")),
    ]);
    for secret in cases {
        for words in [secret.clone(), format!("key={secret} and more")] {
            assert_eq!(find(&words), Some(Held::Secret), "{words}");
        }
    }
    assert_eq!(find(&mixed()), Some(Held::MixedRun));
    assert_eq!(find(&format!("key={}.", mixed())), Some(Held::MixedRun));
}

#[test]
fn words_that_hold_no_secret() {
    let fingerprint = "Ab1Cd2Ef3Gh4Ij5Kl6Mn7Op8Qr9St0Uv1Wx2Yz3Ab4C";
    assert_eq!(fingerprint.len(), 43);
    for words in [
        "3f786850e387550fdab836ed7e6dc881de23001b".to_string(),
        "9B2F6C1E-3D4A-4F5B-8C6D-7E8F9A0B1C2D".to_string(),
        "9b2f6c1e-3d4a-4f5b-8c6d-7e8f9a0b1c2d".to_string(),
        format!("SHA256:{fingerprint}"),
        format!("sha256:{fingerprint}="),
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
    // The name of a public key's form opens a token anywhere else.
    for token in [
        "sk-ecdsa-sha2-nistp256",
        "sk-ecdsa-sha2-nistp256x@openssh.com",
    ] {
        assert_eq!(find(token), Some(Held::Secret), "{token}");
    }
    // A longer value after the label is no fingerprint.
    let longer = format!("SHA256:{fingerprint}{fingerprint}");
    assert_eq!(find(&longer), Some(Held::MixedRun));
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
