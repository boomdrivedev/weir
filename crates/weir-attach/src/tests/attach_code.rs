//! An attach code names its account, and one of another form is refused in
//! words that hold no part of it
//! (a-machine-attaches-once-through-weir-attach-for-every-tool,
//! no-record-of-weirs-holds-a-secret).

use super::sign_in_calls::{attach_code, ATTACH_SECRET};
use crate::attach_code::AttachCode;

/// Each code of another form, by what is wrong with it.
pub(crate) fn of_another_form() -> Vec<(&'static str, String)> {
    let secret = ATTACH_SECRET;
    vec![
        ("empty", String::new()),
        ("three parts", format!("bda1.acct-1.{secret}")),
        ("five parts", format!("bda1.acct-1.code-1.{secret}.more")),
        (
            "another form's name",
            format!("bda2.acct-1.code-1.{secret}"),
        ),
        ("an empty account", format!("bda1..code-1.{secret}")),
        (
            "an account that names no folder",
            format!("bda1.../a.code-1.{secret}"),
        ),
        (
            "an account that holds a slash",
            format!("bda1.x/a.code-1.{secret}"),
        ),
        (
            "an id that holds a space",
            format!("bda1.acct-1.code 1.{secret}"),
        ),
        (
            "a secret of 42 characters",
            format!("bda1.acct-1.code-1.{}", &secret[..42]),
        ),
    ]
}

/// Holds that `words` hold no part of `code`.
pub(crate) fn holds_no_part(words: &str, code: &str) {
    for part in code.split('.').filter(|part| part.len() > 1) {
        assert!(!words.contains(part), "{words} holds {part}");
    }
}

#[test]
fn the_account_of_a_code() {
    let text = attach_code("acct-1");
    let code = AttachCode::read(&text).unwrap();
    assert_eq!(code.account(), "acct-1");
    assert_eq!(code.text(), text);
    holds_no_part(&format!("{code:?}"), &text);
}

#[test]
fn codes_of_another_form() {
    for (what, text) in of_another_form() {
        let Err(refused) = AttachCode::read(&text) else {
            panic!("a code with {what} was read");
        };
        holds_no_part(&format!("{refused} {refused:?}"), &text);
    }
}
