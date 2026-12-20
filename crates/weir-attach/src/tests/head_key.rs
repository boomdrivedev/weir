//! The words of the cloud's heads, which the caller gives
//! (weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller,
//! weirs-test-code-names-no-tool-either), and the read of the cloud's
//! tree-head key at its origin.

use crate::{CallError, HeadWords};

/// The words of the tests' heads.
pub(crate) fn words() -> HeadWords {
    HeadWords::new("example.dev", "example").unwrap()
}

#[test]
fn the_words_of_the_tests() {
    let words = words();
    assert_eq!(words.domain(), "example.dev");
    assert_eq!(words.word(), "example");
    assert_eq!(
        words.origin("Ledger", "ledger_acct-1"),
        "example.dev/Ledger/ledger_acct-1"
    );
    assert_eq!(words.key_path(), "/.well-known/example/tree-head-key");
}

#[test]
fn a_word_of_no_form() {
    for (domain, word, named) in [
        ("example.dev/x", "example", "`example.dev/x` is no domain"),
        ("example+dev", "example", "`example+dev` is no domain"),
        ("example dev", "example", "`example dev` is no domain"),
        ("example\ndev", "example", "`example\\ndev` is no domain"),
        ("", "example", "`` is no domain"),
        ("example.dev", "Example", "`Example` is no word"),
        ("example.dev", "1example", "`1example` is no word"),
        ("example.dev", "ex_ample", "`ex_ample` is no word"),
        ("example.dev", "", "`` is no word"),
    ] {
        let error = HeadWords::new(domain, word).unwrap_err();
        assert!(matches!(error, CallError::Given(_)), "{error:?}");
        let words = error.to_string();
        assert!(words.starts_with(named), "{domain} {word}: {words}");
    }
    assert!(HeadWords::new("example.dev", "ex-ample-2").is_ok());
}
