//! The forms of a secret. A run is ASCII letters, digits, `_` and `-`.

use std::ops::Range;

/// What opens an issuer's token, each before 16 or more characters of a run.
const PREFIXES: [&str; 23] = [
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

/// OpenSSH's names of a security key's public key and of its certificate, each
/// before [`OPENSSH`]. They open as an issuer's token does.
const PUBLIC_KEYS: [&str; 4] = [
    "sk-ecdsa-sha2-nistp256",
    "sk-ecdsa-sha2-nistp256-cert-v01",
    "sk-ssh-ed25519",
    "sk-ssh-ed25519-cert-v01",
];

/// What ends each name of [`PUBLIC_KEYS`].
const OPENSSH: &str = "@openssh.com";

/// The fewest characters of a token after its prefix or after `bearer`.
const TOKEN: usize = 16;

/// The fewest characters of a mixed run.
const MIXED: usize = 32;

/// The most characters of a fingerprint after its label: a SHA-256 in base64
/// with its padding.
const FINGERPRINT: usize = 44;

const LABELS: [&str; 2] = ["SHA256:", "sha256:"];

fn in_run(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-'
}

/// How many bytes from `at` on `held` takes.
fn length(words: &str, at: usize, held: impl Fn(u8) -> bool) -> usize {
    words.as_bytes()[at..]
        .iter()
        .take_while(|byte| held(**byte))
        .count()
}

/// Each run of `words`, whole.
fn runs(words: &str) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    let mut at = 0;
    while at < words.len() {
        let long = length(words, at, in_run);
        if long > 0 {
            found.push(at..at + long);
        }
        at += long.max(1);
    }
    found
}

/// Where `words` hold a secret by a form that no identifier has.
pub(crate) fn known_forms(words: &str) -> Vec<Range<usize>> {
    let mut found = private_keys(words);
    found.extend(bearer_tokens(words));
    for run in runs(words) {
        found.extend(issuers_token(words, &run));
        found.extend(web_token(words, &run));
    }
    found
}

/// The token of an issuer that `run` opens. The name of a security key's
/// public key is none.
fn issuers_token(words: &str, run: &Range<usize>) -> Option<Range<usize>> {
    if PUBLIC_KEYS.contains(&&words[run.clone()]) && words[run.end..].starts_with(OPENSSH) {
        return None;
    }
    PREFIXES.iter().find_map(|prefix| {
        words[run.start..].starts_with(prefix).then_some(())?;
        let from = run.start + prefix.len();
        let long = length(words, from, in_run);
        (long >= TOKEN).then_some(run.start..from + long)
    })
}

/// The JSON web token that `run` opens: three runs joined by dots.
fn web_token(words: &str, run: &Range<usize>) -> Option<Range<usize>> {
    words[run.clone()].starts_with("eyJ").then_some(())?;
    let mut end = run.end;
    for _ in 0..2 {
        words[end..].starts_with('.').then_some(())?;
        let long = length(words, end + 1, in_run);
        (long > 0).then_some(())?;
        end += 1 + long;
    }
    Some(run.start..end)
}

/// Each token after `bearer` in any case and white space.
fn bearer_tokens(words: &str) -> Vec<Range<usize>> {
    let lower = words.to_ascii_lowercase();
    let mut found = Vec::new();
    for (at, word) in lower.match_indices("bearer") {
        let after = &words[at + word.len()..];
        let token = after.trim_start();
        if token.len() == after.len() {
            continue;
        }
        let from = words.len() - token.len();
        let long = length(words, from, |byte| {
            byte.is_ascii_alphanumeric() || b"._~+/=-".contains(&byte)
        });
        let digit = words[from..from + long].bytes().any(|b| b.is_ascii_digit());
        if long >= TOKEN && digit {
            found.push(from..from + long);
        }
    }
    found
}

/// Each private key's block, to its end line or to the end of the words.
fn private_keys(words: &str) -> Vec<Range<usize>> {
    const BEGIN: &str = "-----BEGIN ";
    const END: &str = "-----END ";
    const KEY: &str = "PRIVATE KEY-----";
    /// The end of the line of `words` that opens with a dash line at `from`,
    /// where the line names a private key.
    fn named(words: &str, from: usize) -> Option<usize> {
        let line = words[from..].lines().next()?;
        line.find(KEY).map(|at| from + at + KEY.len())
    }
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(begin) = words[at..].find(BEGIN).map(|begin| at + begin) {
        let Some(after) = named(words, begin + BEGIN.len()) else {
            at = begin + BEGIN.len();
            continue;
        };
        let end = words[after..]
            .match_indices(END)
            .find_map(|(end, _)| named(words, after + end + END.len()))
            .unwrap_or(words.len());
        found.push(begin..end);
        at = end;
    }
    found
}

/// Where `words` hold a mixed run that is part of no fingerprint.
pub(crate) fn mixed_runs(words: &str) -> Vec<Range<usize>> {
    let public = fingerprints(words);
    runs(words)
        .into_iter()
        .filter(|run| {
            let run = words[run.clone()].as_bytes();
            run.len() >= MIXED
                && run.iter().any(u8::is_ascii_uppercase)
                && run.iter().any(u8::is_ascii_lowercase)
                && run.iter().any(u8::is_ascii_digit)
        })
        .filter(|run| {
            !public
                .iter()
                .any(|held| held.start <= run.start && run.end <= held.end)
        })
        .collect()
}

/// Each fingerprint of `words`, past its label: at most 44 characters of
/// base64. A longer value after a label is none.
pub(crate) fn fingerprints(words: &str) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    for label in LABELS {
        for (at, _) in words.match_indices(label) {
            let from = at + label.len();
            let long = length(words, from, |byte| in_run(byte) || b"+/=".contains(&byte));
            let value = &words[from..from + long];
            if long <= FINGERPRINT && !value.contains(['_', '-']) {
                found.push(from..from + long);
            }
        }
    }
    found
}
