//! What a fetch refuses before git runs: a name, a prefix or an address git
//! cannot be handed, each refusal naming what it refuses and never a
//! password (wrong-input-is-one-table-of-cases-for-each-input,
//! no-record-of-weirs-holds-a-secret).

use crate::keeper::{Remote, Step};

#[test]
fn names_and_prefixes_git_cannot_be_handed() {
    let plain = "/srv/state.git";
    let cases: [(&str, &[&str], &[&str], &str); 6] = [
        (plain, &["-x"], &[], "the branch `-x` begins with `-`"),
        (
            plain,
            &["a..b"],
            &[],
            "the branch `a..b` holds `..` or `@{`, or is `@`",
        ),
        (
            plain,
            &[],
            &["l/runner"],
            "the prefix `l/runner` does not end with `/`",
        ),
        (
            plain,
            &[],
            &["/"],
            "the prefix `/` is no branch's name followed by `/`: the branch is named by nothing",
        ),
        (
            plain,
            &[],
            &["l//"],
            "the prefix `l//` is no branch's name followed by `/`: the branch `l/` has an empty \
             segment, one beginning with `.` or one ending `.lock`",
        ),
        (
            "https://bot:s3cret@example.org/state.git",
            &["inbox"],
            &[],
            "the remote's address `https://bot@example.org/state.git` holds a password: a remote \
             is reached through git's credential helpers",
        ),
    ];
    let folder = tempfile::tempdir().expect("a temporary folder");
    for (n, (url, names, prefixes, words)) in cases.into_iter().enumerate() {
        let copy = folder.path().join(format!("copy-{n}"));
        let refused = Remote::new(&copy, url)
            .fetch(names, prefixes)
            .expect_err(words);
        assert_eq!(refused.step, Step::Fetch, "{refused}");
        assert_eq!(refused.to_string(), format!("the fetch failed: {words}"));
        assert!(!refused.said.contains("s3cret"), "{refused}");
        assert!(!copy.exists(), "case {n} made its copy");
    }
}
