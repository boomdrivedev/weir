//! The forms of a secret. A run is ASCII letters, digits, `_` and `-`.

use std::ops::Range;

/// What opens an issuer's token, each before 16 or more characters of a run.
/// Inside a run more is asked ([`has_a_piece`]).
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
/// before `@openssh.com`. They open as an issuer's token does.
const PUBLIC_KEYS: [&str; 4] = [
    "sk-ecdsa-sha2-nistp256",
    "sk-ecdsa-sha2-nistp256-cert-v01",
    "sk-ssh-ed25519",
    "sk-ssh-ed25519-cert-v01",
];

/// The fewest characters of a token after its prefix or after `bearer`.
const TOKEN: usize = 16;

/// The fewest characters of a mixed run.
const MIXED: usize = 32;

/// The label of each fingerprint, with the most characters after it: the hash
/// in base64 with its padding. A colon parts it as OpenSSH writes one, and a
/// hyphen as Nix and npm do.
const LABELS: [(&str, usize); 5] = [
    ("SHA256:", 44),
    ("sha256:", 44),
    ("sha256-", 44),
    ("sha384-", 64),
    ("sha512-", 88),
];

/// How a text writes the character that opens a terminal's code: itself, or
/// as an escape in the text.
const ESCAPES: [&str; 8] = [
    "\u{1b}", "\\u001b", "\\u001B", "\\u{1b}", "\\x1b", "\\x1B", "\\033", "\\e",
];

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

/// Whether `before` ends in a mark whose last character is a letter and that is
/// no part of the word after it: a line's end or a tab as an escape writes it,
/// or a terminal's code, such as one for a colour.
pub(crate) fn ends_a_mark(before: &str) -> bool {
    if ["\\n", "\\r", "\\t"]
        .iter()
        .any(|mark| before.ends_with(mark))
    {
        return true;
    }
    before
        .strip_suffix(|last: char| last.is_ascii_alphabetic())
        .map(|code| code.trim_end_matches(|c: char| c.is_ascii_digit() || ";:?".contains(c)))
        .and_then(|code| code.strip_suffix('['))
        .is_some_and(|code| ESCAPES.iter().any(|escape| code.ends_with(escape)))
}

/// Each run of `words`, whole, less the end of a mark that stands right before
/// it ([`ends_a_mark`]).
fn runs(words: &str) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    let mut at = 0;
    while at < words.len() {
        let long = length(words, at, in_run);
        if long > 0 {
            // Of a mark, a run can hold the last number and the letter.
            let past = at + length(words, at, |byte| byte.is_ascii_digit()) + 1;
            let marked = past <= at + long && ends_a_mark(&words[..past]);
            let from = if marked { past } else { at };
            if from < at + long {
                found.push(from..at + long);
            }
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
        // The letter that ends a mark can be the token's first, as where a
        // backslash alone stands before `npm_`.
        let letter = words[..run.start].ends_with(|last: char| last.is_ascii_alphabetic());
        for start in run.start - usize::from(letter)..=run.start {
            found.extend(issuers_token(words, &(start..run.end)));
        }
        found.extend(web_token(words, &run));
        found.extend(tokens_inside(words, &run));
    }
    found
}

/// The tokens that open inside `run`, behind a `-` or a `_`, as in a test's
/// name that ends in one: an issuer's, where [`has_a_piece`] holds behind its
/// prefix, and a JSON web token.
fn tokens_inside(words: &str, run: &Range<usize>) -> Vec<Range<usize>> {
    let starts = || {
        let marks = words[run.clone()].match_indices(['-', '_']);
        marks.map(|(at, _)| run.start + at + 1)
    };
    let issuers = |start: usize| {
        let mut prefixes = PREFIXES.iter();
        let prefix = prefixes.find(|prefix| words[start..].starts_with(**prefix))?;
        Some(start + prefix.len())
    };
    // Each token reaches to the end of the run, so the first prefix has behind
    // it what any later one has, and the run is read once. Only `ya29.` reaches
    // past the run, and it can stand at the last place alone.
    let first = starts().find(|start| issuers(*start).is_some());
    let mut found: Vec<Range<usize>> = [first, starts().next_back()]
        .into_iter()
        .flatten()
        .filter_map(|start| {
            let from = issuers(start)?;
            let end = from + length(words, from, in_run);
            has_a_piece(&words[from..end]).then_some(start..end)
        })
        .collect();
    let web = starts().find(|start| words[*start..run.end].starts_with("eyJ"));
    found.extend(web.and_then(|start| web_token(words, &(start..run.end))));
    found
}

/// Whether a piece of `run` between its `-` and `_` is as long as a token and
/// has a digit, which the words of a name have not.
fn has_a_piece(run: &str) -> bool {
    run.split(['-', '_'])
        .any(|piece| piece.len() >= TOKEN && piece.bytes().any(|byte| byte.is_ascii_digit()))
}

/// The token of an issuer that `run` opens. The name of a security key's
/// public key is none, nor is any beginning of it, which a cut can leave.
fn issuers_token(words: &str, run: &Range<usize>) -> Option<Range<usize>> {
    let whole = &words[run.clone()];
    if PUBLIC_KEYS.iter().any(|name| name.starts_with(whole)) {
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
    /// What ends such a line, in PEM and in OpenPGP.
    const KEYS: [&str; 2] = ["PRIVATE KEY-----", "PRIVATE KEY BLOCK-----"];
    /// The end of the line of `words` that opens with a dash line at `from`,
    /// where the line names a private key.
    fn named(words: &str, from: usize) -> Option<usize> {
        let line = words[from..].lines().next()?;
        let ends = KEYS.iter();
        ends.filter_map(|key| line.find(key).map(|at| from + at + key.len()))
            .min()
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

/// Each fingerprint of `words`, its label among it. A value after a label that
/// is longer than the label's hash is none.
pub(crate) fn fingerprints(words: &str) -> Vec<Range<usize>> {
    #[cfg(test)]
    SEARCHES.with(|count| count.set(count.get() + 1));
    let mut found = Vec::new();
    for (label, most) in LABELS {
        for (at, _) in words.match_indices(label) {
            let from = at + label.len();
            // One character past the most is enough to know a longer value.
            let long = words.as_bytes()[from..]
                .iter()
                .take(most + 1)
                .take_while(|byte| in_run(**byte) || b"+/=".contains(byte))
                .count();
            let value = &words[from..from + long];
            if long <= most && !value.contains(['_', '-']) {
                found.push(at..from + long);
            }
        }
    }
    found
}

#[cfg(test)]
thread_local! {
    /// How often this thread searched words for fingerprints.
    pub(crate) static SEARCHES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
