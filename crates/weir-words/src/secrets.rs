//! The forms of a secret. A run is ASCII letters, digits, `_` and `-`.
//!
//! Each search takes a time that grows with the length of the words alone,
//! whatever they hold: it reads no part of them again for each thing found.

use std::ops::Range;

/// What opens an issuer's token, each before 16 or more characters of a run.
/// Such a token can hold a `-` or a `_` itself.
const PREFIXES: [&str; 19] = [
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
    "sk_live_",
    "rk_live_",
];

/// What opens an issuer's token and ordinary words too, such as the name of a
/// branch or of a security key's public key. Each counts only where
/// [`has_a_piece`] or [`has_a_uuid`] holds behind it, and [`SK`] also where
/// [`is_mixed`] does.
const WORDS_TOO: [&str; 4] = ["npm_", "hf_", SK, "pypi-"];

/// The one of [`WORDS_TOO`] whose keys can be short URL-safe base64, in which
/// a `-` or a `_` stands by chance.
const SK: &str = "sk-";

/// The hexadecimal digits of each part of a UUID.
const UUID: [usize; 5] = [8, 4, 4, 4, 12];

/// The fewest characters of a token after its prefix or after `bearer`.
const TOKEN: usize = 16;

/// The fewest letters of a piece with no digit that is a token. The words of
/// a name are seldom as long.
const LETTERS: usize = 30;

/// The fewest characters of a mixed run.
const MIXED: usize = 32;

/// The form of a time that a name holds, in UTC, where each `0` is any digit.
const TIME: &str = "00000000T000000Z";

/// Where each two digits of [`TIME`] behind its year stand, with the least and
/// the most that they can be: the month, the day, the hour, the minute and the
/// second.
const TIMES: [(usize, &str, &str); 5] = [
    (4, "01", "12"),
    (6, "01", "31"),
    (9, "00", "23"),
    (11, "00", "59"),
    (13, "00", "59"),
];

/// The most words that stand together in one part of a plain name, as in
/// `OpenSpec`.
const JOINED: usize = 3;

/// What to write in place of a mixed run, in words that somebody writes for
/// others. The labels are those of [`LABELS`].
pub(crate) const INSTEAD: &str = "for a link that opens a document, write the document's title; for a digest in base64, write its label before it: `SHA256:`, `sha256:`, `sha256-`, `sha384-` or `sha512-`";

/// The label of each fingerprint, with the most characters after it: the hash
/// in base64 with its padding. A colon parts it as OpenSSH writes one, and a
/// hyphen as Nix and npm do.
pub(crate) const LABELS: [(&str, usize); 5] = [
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
    let bytes = words.as_bytes()[at..].iter();
    let long = bytes.take_while(|byte| held(**byte)).count();
    works(long + 1);
    long
}

/// Counts `steps` of a search's work, for the tests that hold the work to the
/// length of the words. Outside of them it does nothing.
pub(crate) fn works(steps: usize) {
    #[cfg(test)]
    WORK.with(|count| count.set(count.get() + steps));
    #[cfg(not(test))]
    let _ = steps;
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
        .map(|code| {
            let rest = code.trim_end_matches(|c: char| c.is_ascii_digit() || ";:?".contains(c));
            works(code.len() - rest.len() + 1);
            rest
        })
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

/// Where `words` hold a secret by a form other than the mixed run.
pub(crate) fn known_forms(words: &str) -> Vec<Range<usize>> {
    let mut found = private_keys(words);
    found.extend(tokens(words));
    found
}

/// Where `words` hold a token that a known opening tells: an issuer's prefix,
/// that of a JSON web token, or `bearer`.
pub(crate) fn tokens(words: &str) -> Vec<Range<usize>> {
    let mut found = bearer_tokens(words);
    for run in runs(words) {
        found.extend(issuers_tokens(words, &run));
        let mut starts = starts(words, &run);
        let web = starts.find(|start| words[*start..run.end].starts_with("eyJ"));
        found.extend(web.and_then(|start| web_token(words, &(start..run.end))));
    }
    found
}

/// Where a token can open in `run`: at its start, and behind each `-` and `_`
/// in it, as in a test's name that ends in a token.
fn starts<'a>(
    words: &'a str,
    run: &Range<usize>,
) -> impl DoubleEndedIterator<Item = usize> + use<'a> {
    let from = run.start;
    let marks = words[run.clone()].match_indices(['-', '_']);
    std::iter::once(from).chain(marks.map(move |(at, _)| from + at + 1))
}

/// The tokens of an issuer that open in `run`.
fn issuers_tokens(words: &str, run: &Range<usize>) -> Vec<Range<usize>> {
    // The letter that ends a mark can be the token's first, as where a
    // backslash alone stands before `npm_`.
    let letter = words[..run.start].ends_with(|last: char| last.is_ascii_alphabetic());
    let letter = letter.then(|| run.start - 1);
    // Each token reaches to the end of the run, so the first prefix of a list
    // has behind it what any later one has, and the run is read once for each.
    // `sk-` is looked for alone too, since it counts where the others do not.
    // Only `ya29.` reaches past the run, and it can stand at the last place
    // alone.
    let first = |prefixes: &[&str]| {
        starts(words, run).find(|start| after_prefix(words, *start, prefixes).is_some())
    };
    let last = starts(words, run).next_back();
    [
        letter,
        first(&PREFIXES),
        first(&WORDS_TOO),
        first(&[SK]),
        last,
    ]
    .into_iter()
    .flatten()
    .filter_map(|start| issuers_token(words, start))
    .collect()
}

/// Where the first of `prefixes` that stands at `start` ends.
fn after_prefix(words: &str, start: usize, prefixes: &[&str]) -> Option<usize> {
    let mut prefixes = prefixes.iter();
    let prefix = prefixes.find(|prefix| words[start..].starts_with(**prefix))?;
    Some(start + prefix.len())
}

/// The token of an issuer that opens at `start`.
fn issuers_token(words: &str, start: usize) -> Option<Range<usize>> {
    let to_end = |from: usize| from..from + length(words, from, in_run);
    if let Some(from) = after_prefix(words, start, &PREFIXES) {
        let token = to_end(from);
        return (length_but_times(&words[token.clone()]) >= TOKEN).then_some(start..token.end);
    }
    let token = to_end(after_prefix(words, start, &WORDS_TOO)?);
    let rest = &words[token.clone()];
    let short_key = words[start..].starts_with(SK) && rest.len() >= TOKEN && is_mixed(rest);
    (short_key || has_a_piece(rest) || has_a_uuid(rest)).then_some(start..token.end)
}

/// The parts of `run` between its `-` and `_`.
fn parts(run: &str) -> impl Iterator<Item = &str> {
    run.split(['-', '_'])
}

/// Whether `part` is a time as [`TIME`] writes it, or the beginning of one, as
/// a cut leaves it. The name of a piece of work can end in such a time, so the
/// time makes no secret of the name. What stands beside it counts as ever.
fn is_time(part: &str) -> bool {
    let formed = part.len() <= TIME.len()
        && part.bytes().zip(TIME.bytes()).all(|(byte, form)| {
            if form == b'0' {
                byte.is_ascii_digit()
            } else {
                byte == form
            }
        });
    formed
        && TIMES.iter().all(|(at, least, most)| {
            let two = part.get(*at..at + 2);
            two.is_none_or(|two| (*least..=*most).contains(&two))
        })
}

/// How many characters `run` has without its times: those of its other parts,
/// and one mark between each two of these. The mark that joins a time to a name
/// counts no more than the time does.
fn length_but_times(run: &str) -> usize {
    let others = parts(run).filter(|part| !part.is_empty() && !is_time(part));
    let long: usize = others.map(|part| part.len() + 1).sum();
    long.saturating_sub(1)
}

/// Whether `run` holds an upper case letter that is no part of a time, a lower
/// case letter and a digit.
fn is_mixed(run: &str) -> bool {
    let capital = |part: &str| part.bytes().any(|byte| byte.is_ascii_uppercase());
    let capital = parts(run).any(|part| capital(part) && !is_time(part));
    let run = run.as_bytes();
    capital && run.iter().any(u8::is_ascii_lowercase) && run.iter().any(u8::is_ascii_digit)
}

/// Whether a UUID stands anywhere in `run`, whatever stands beside it.
fn has_a_uuid(run: &str) -> bool {
    let pieces: Vec<&str> = run.split('-').collect();
    pieces.windows(UUID.len()).any(|pieces| {
        let last = UUID.len() - 1;
        pieces
            .iter()
            .zip(UUID)
            .enumerate()
            .all(|(at, (piece, long))| {
                let piece = piece.as_bytes();
                // Other characters can stand before the first part and behind the
                // last.
                let part = match at {
                    0 => piece.len().checked_sub(long).map(|from| &piece[from..]),
                    at if at == last => piece.get(..long),
                    _ => (piece.len() == long).then_some(piece),
                };
                part.is_some_and(|part| part.iter().all(u8::is_ascii_hexdigit))
            })
    })
}

/// Whether a piece of `run` between its `-` and `_` is as long as a token: one
/// with a digit, which the words of a name have not, or a longer one without. A
/// time is no such piece.
fn has_a_piece(run: &str) -> bool {
    parts(run).any(|piece| {
        let digit = piece.bytes().any(|byte| byte.is_ascii_digit());
        piece.len() >= if digit { TOKEN } else { LETTERS } && !is_time(piece)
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

/// Each private key's block, to its end line or to the end of the words. One
/// pass finds them all: a line that begins or ends a block opens with dashes
/// and names a private key behind them, so the pass keeps only whether it
/// stands behind such dashes, and in which block.
pub(crate) fn private_keys(words: &str) -> Vec<Range<usize>> {
    const BEGIN: &str = "-----BEGIN ";
    const END: &str = "-----END ";
    /// What ends such a line, in PEM and in OpenPGP.
    const KEYS: [&str; 2] = ["PRIVATE KEY-----", "PRIVATE KEY BLOCK-----"];
    let bytes = words.as_bytes();
    let mut found = Vec::new();
    // Where the block that the pass is in begins.
    let mut block = None;
    // Where the first dashes of the line stand that can begin a block, or end
    // the one that the pass is in.
    let mut dashes = None;
    let mut at = 0;
    while at < bytes.len() {
        works(1);
        let opens = |mark: &str| bytes[at..].starts_with(mark.as_bytes());
        let Some(from) = dashes else {
            if opens(if block.is_some() { END } else { BEGIN }) {
                dashes = Some(at);
            }
            at += 1;
            continue;
        };
        if let Some(key) = KEYS.iter().find(|key| opens(key)) {
            at += key.len();
            dashes = None;
            block = match block {
                Some(begin) => {
                    found.push(begin..at);
                    None
                }
                None => Some(from),
            };
            continue;
        }
        if bytes[at] == b'\n' {
            dashes = None;
        }
        at += 1;
    }
    found.extend(block.map(|begin| begin..words.len()));
    found
}

/// Where `words` hold a mixed run that is part of no fingerprint.
pub(crate) fn mixed_runs(words: &str) -> Vec<Range<usize>> {
    let public = fingerprints(words);
    runs(words)
        .into_iter()
        .filter(|run| {
            let run = &words[run.clone()];
            run.len() >= MIXED && is_mixed(run)
        })
        .filter(|run| !is_within(run, &public))
        .collect()
}

/// Whether `run` is a plain name, such as a branch's or a file's: each of its
/// parts between `-` and `_` is of words, a number or a time.
pub(crate) fn is_plain_name(run: &str) -> bool {
    parts(run).all(is_plain)
}

/// Whether `part` has the shape of words, of a number or of a time: letters
/// that [`are_words`] takes, a whole time ([`is_time`]), or fewer than
/// [`TOKEN`] characters with a digit among them and letters of one case at
/// most, as in `v2`, `27T10` or a short commit. A part with nothing in it, as
/// between two hyphens, is plain.
fn is_plain(part: &str) -> bool {
    let bytes = part.as_bytes();
    if bytes.iter().any(u8::is_ascii_digit) {
        let small = bytes.iter().any(u8::is_ascii_lowercase);
        let capital = bytes.iter().any(u8::is_ascii_uppercase);
        return is_time(part) || bytes.len() < TOKEN && !(small && capital);
    }
    are_words(bytes)
}

/// Whether `letters` are all small, all capitals, or at most [`JOINED`] words,
/// each a capital with small letters behind it, but the first, which can be
/// small. Without this shape hundreds of times as many random keys would pass.
fn are_words(letters: &[u8]) -> bool {
    if !letters.iter().any(u8::is_ascii_lowercase) {
        return true;
    }
    let small = |at: usize| letters.get(at).is_some_and(u8::is_ascii_lowercase);
    let mut words = usize::from(small(0));
    for (at, letter) in letters.iter().enumerate() {
        if letter.is_ascii_uppercase() {
            words += 1;
            if !small(at + 1) {
                return false;
            }
        }
    }
    words <= JOINED
}

/// Whether `span` stands whole in one of `public`, the [`fingerprints`] of the
/// same words. Of two of those the later one ends later too, so only the last
/// that opens at `span` or before it can hold it.
pub(crate) fn is_within(span: &Range<usize>, public: &[Range<usize>]) -> bool {
    let before = public.partition_point(|held| {
        works(1);
        held.start <= span.start
    });
    public[..before]
        .last()
        .is_some_and(|held| span.end <= held.end)
}

/// Each fingerprint of `words`, its label among it, in the order in which they
/// stand. A value after a label that is longer than the label's hash is none.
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
    // They were found one label after another.
    found.sort_unstable_by_key(|held| held.start);
    found
}

#[cfg(test)]
thread_local! {
    /// How often this thread searched words for fingerprints.
    pub(crate) static SEARCHES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// The steps of this thread's searches, as [`works`] counts them.
    pub(crate) static WORK: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
