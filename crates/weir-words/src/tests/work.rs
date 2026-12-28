//! The work of a search grows with the length of the words alone, whatever they
//! hold. It is counted in steps and by no clock.

use super::token;
use crate::secrets::WORK;
use crate::{clean, clean_name, find, first_secret_in_written, name_holds_path, Known};

/// The steps that `search` takes.
fn steps(search: impl FnOnce() -> bool) -> usize {
    let before = WORK.get();
    search();
    WORK.get() - before
}

/// Each piece, many times over, gives a search as much to begin anew as it can.
#[test]
fn twice_the_words_take_twice_the_work() {
    let key = ["PRIVATE ", "KEY-----"].concat();
    let pieces = [
        "-----BEGIN ".to_string(),
        "-----END ".to_string(),
        format!("-----BEGIN {key}"),
        format!("-----BEGIN {key}-----END "),
        format!("-----BEGIN {key}-----END {key}"),
        format!("{key}\n"),
        "bearer ".to_string(),
        "eyJa.".to_string(),
        "ya29.".to_string(),
        "sk-a_".to_string(),
        format!("{}-", token("ghp_")),
        "20261119T101000Z-".to_string(),
        "0;".to_string(),
        "0;0m".to_string(),
        "SHA256:/a ".to_string(),
        "SHA256:q1W2e3R4t5Y6u7I8o9P0a1S2d3F4g5H6j7K8l9Z0x1C ".to_string(),
        "*~/".to_string(),
        "-~/".to_string(),
        "~a".to_string(),
        "/tmp/a ".to_string(),
        "//".to_string(),
        "</a".to_string(),
        "file:/".to_string(),
    ];
    let known = Known::default();
    for piece in &pieces {
        let searches: [(&str, &dyn Fn(&str) -> bool); 5] = [
            ("find", &|words| find(words).is_some()),
            ("clean", &|words| clean(words, &known).changed),
            ("first_secret_in_written", &|words| {
                first_secret_in_written(words).is_some()
            }),
            ("name_holds_path", &|words| name_holds_path(words)),
            ("clean_name", &|words| clean_name(words, &known).changed),
        ];
        for (name, search) in searches {
            let work = |times: usize| steps(|| search(&piece.repeat(times)));
            let (once, twice) = (work(1000), work(2000));
            // The place of a fingerprint is found by halves, which adds a step
            // for each when there are twice as many.
            assert!(
                twice <= once * 9 / 4 + 10,
                "{name} of {piece:?}: {once} steps, then {twice}"
            );
        }
    }
}
