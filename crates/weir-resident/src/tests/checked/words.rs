//! An event that holds a secret or a path of the computer is refused, at any
//! depth and as a key (checked-events).

use super::*;

#[test]
fn a_secret_in_a_field() {
    with(Fields::default(), |store| async move {
        let refused = refuses(&store, vec![text("milk"), text(&token())]).await;
        assert_eq!(refused, (2, secret("/text")));
        assert!(refused.1.to_string().contains("holds a secret"));
    });
}

#[test]
fn a_secret_inside_a_list() {
    with(Fields::default(), |store| async move {
        let kept = Kept {
            lines: vec!["milk".to_string(), token()],
            ..Kept::default()
        };
        assert_eq!(refuses(&store, vec![kept]).await.1, secret("/lines/1"));
    });
}

#[test]
fn a_secret_as_a_key() {
    with(Fields::default(), |store| async move {
        let kept = Kept {
            labels: BTreeMap::from([(token(), "milk".to_string())]),
            ..Kept::default()
        };
        let why = refuses(&store, vec![kept]).await.1;
        assert_eq!(why, secret("/labels"));
        assert!(!format!("{why} {why:?}").contains(&token()), "{why:?}");
    });
}

#[test]
fn a_secret_on_a_later_line() {
    with(Fields::default(), |store| async move {
        let words = format!("milk\n\nkey={}", token());
        let why = refuses(&store, vec![text(&words)]).await.1;
        assert_eq!(why, secret_on("/text", 3));
        assert_eq!(
            why.to_string(),
            "holds a secret in its field `/text`, on line 3: a token with a known opening"
        );
        assert!(!format!("{why:?}").contains(&token()), "{why:?}");
    });
}

/// The words around a secret and the secret itself, each with the end of its
/// refusal. No part of them is in the refusal.
fn says_the_form(before: &'static str, secret: String, says: &'static str) {
    with(Fields::default(), move |store| async move {
        let words = format!("{before}{secret}");
        let why = refuses(&store, vec![text(&words)]).await.1;
        assert_eq!(
            why.to_string(),
            format!("holds a secret in its field `/text`, on line 1: {says}")
        );
        let shown = format!("{why} {why:?}");
        for part in words.split(['-', ' ', '\n']).filter(|part| part.len() > 7) {
            assert!(!shown.contains(part), "{shown}");
        }
    });
}

#[test]
fn the_form_of_a_token() {
    says_the_form("groceries-", token(), "a token with a known opening");
}

#[test]
fn the_form_of_a_private_key() {
    let line = |of: &str| format!("-----{of} RSA PRIVATE {}-----", "KEY");
    let key = format!("{}\nMIIBOgIBAAJB\n{}", line("BEGIN"), line("END"));
    says_the_form("groceries ", key, "a private key");
}

/// As the name of a file can be.
#[test]
fn the_form_of_a_mixed_run() {
    let name = "Quarterly_Groceries-2026-Final_Version3".to_string();
    says_the_form("reports: ", name, "a long run of mixed characters");
}

#[test]
fn a_path_in_a_field() {
    with(Fields::default(), |store| async move {
        let why = refuses(&store, vec![text(&format!("see {PATH}"))]).await.1;
        assert_eq!(why, path("/text"));
        assert!(why.to_string().contains("a path of the computer"), "{why}");
    });
}

#[test]
fn cleaned_words() {
    with(Fields::default(), |store| async move {
        let words = format!("{PATH} holds {}", token());
        let cleaned = clean(&words, &Known::default());
        assert!(cleaned.changed);
        takes(&store, vec![text(&cleaned.words)]).await;
        let rows = store.tables().unwrap();
        let rows = rows.rows(r#"select "text" from "kept""#, &[]).unwrap();
        assert_eq!(rows[0]["text"], cleaned.words);
    });
}
