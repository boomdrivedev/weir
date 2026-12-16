//! A publish refuses a set or an ask that cannot be published before it
//! reads or calls anything: one table, a case for each refusal
//! (wrong-input-is-one-table-of-cases-for-each-input,
//! weir-checks-and-publishes-each-schema-set).

use std::time::Duration;

use time::OffsetDateTime;
use weir_branch::Remote;

use crate::{publish, PublishAsk, Set, SetBranch, Tree};

/// A set that a publish takes.
fn notes() -> Tree {
    Tree::new().file("stores/notes/v1/NoteWritten.schema.json", "{}\n")
}

#[test]
fn each_refusal_of_a_set_or_an_ask() {
    let clock = || OffsetDateTime::UNIX_EPOCH;
    let cases: Vec<(&str, Tree, &str, &str, &str, &str)> = vec![
        (
            "A set that holds no version",
            Tree::new().file("LICENSE", "a licence\n"),
            "v1.9.0",
            "sha256:ab12",
            "a test",
            "the publish was refused before anything ran: `set`: holds no version",
        ),
        (
            "A file that is not UTF-8",
            notes().file("stores/notes/v1/latin1.txt", b"caf\xe9\n".to_vec()),
            "v1.9.0",
            "sha256:ab12",
            "a test",
            "the publish was refused before anything ran: `set`: \
             the file `stores/notes/v1/latin1.txt` is not UTF-8",
        ),
        (
            "An empty version",
            notes(),
            "",
            "sha256:ab12",
            "a test",
            "the publish was refused before anything ran: `version`: is empty",
        ),
        (
            "A version that holds a space",
            notes(),
            "v1.9.0 rc",
            "sha256:ab12",
            "a test",
            "the publish was refused before anything ran: `version`: \
             \"v1.9.0 rc\" holds a space or a line break",
        ),
        (
            "A version that holds a line break",
            notes(),
            "v1.9.0\nrc",
            "sha256:ab12",
            "a test",
            "the publish was refused before anything ran: `version`: \
             \"v1.9.0\\nrc\" holds a space or a line break",
        ),
        (
            "A version that begins with -",
            notes(),
            "-v1.9.0",
            "sha256:ab12",
            "a test",
            "the publish was refused before anything ran: `version`: \
             \"-v1.9.0\" begins with `-`",
        ),
        (
            "An empty index digest",
            notes(),
            "v1.9.0",
            "",
            "a test",
            "the publish was refused before anything ran: `index`: is empty",
        ),
        (
            "An index digest that holds a space",
            notes(),
            "v1.9.0",
            "sha256: ab12",
            "a test",
            "the publish was refused before anything ran: `index`: \
             \"sha256: ab12\" holds a space or a line break",
        ),
        (
            "An index digest that begins with a dash",
            notes(),
            "v1.9.0",
            "-sha256:ab12",
            "a test",
            "the publish was refused before anything ran: `index`: \
             \"-sha256:ab12\" begins with `-`",
        ),
        (
            "No one asked",
            notes(),
            "v1.9.0",
            "sha256:ab12",
            " ",
            "the publish was refused before anything ran: `who`: is empty",
        ),
        (
            "Who asked holds two lines",
            notes(),
            "v1.9.0",
            "sha256:ab12",
            "a\ntest",
            "the publish was refused before anything ran: `who`: holds more than one line",
        ),
    ];
    for (scenario, tree, version, index, who, words) in cases {
        let folder = tempfile::tempdir().unwrap();
        let copy = folder.path().join("copy");
        let remote = Remote::new(&copy, "file:///nowhere.invalid/schemas.git");
        let ask = PublishAsk {
            version,
            index,
            who,
            stale_after: Duration::from_secs(60),
            clock: &clock,
        };
        for branch in [SetBranch::Beta, SetBranch::Stable] {
            let refused = publish(&remote, branch, &Set::new(tree.clone()), &ask).unwrap_err();
            assert_eq!(refused.to_string(), words, "{scenario}");
            assert!(!copy.exists(), "{scenario}: the copy was made");
        }
    }
}
