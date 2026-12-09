//! A release is a tag named for its version, `v<major>.<minor>.<patch>`,
//! and the releases are ordered by their numbers
//! (weir-schema-holds-each-released-version-to-its-first-release-tag-through-git).

use crate::released::releases;

#[test]
fn the_tags_read_as_releases() {
    let cases: [(&str, &[&str], &[&str]); 8] = [
        (
            "Releases ordered by their numbers",
            &["v0.9.0", "v0.40.0", "v0.10.0"],
            &["v0.9.0", "v0.10.0", "v0.40.0"],
        ),
        (
            "Tags that are no release",
            &["v1.0.0-rc.1", "v01.2.0", "v1.2", "release-1"],
            &[],
        ),
        ("zero is a number", &["v0.0.0"], &["v0.0.0"]),
        (
            "major before minor",
            &["v2.0.0", "v1.9.9"],
            &["v1.9.9", "v2.0.0"],
        ),
        ("no v", &["1.2.3"], &[]),
        ("four numbers", &["v1.2.3.4"], &[]),
        (
            "a leading zero after the first",
            &["v1.02.3", "v1.2.03"],
            &[],
        ),
        ("an empty number", &["v1..3", "v1.2.", "v"], &[]),
    ];
    for (case, tags, expected) in cases {
        let read: Vec<String> = releases(tags.iter().copied())
            .into_iter()
            .map(|tag| tag.name)
            .collect();
        assert_eq!(read, expected, "{case}");
    }
}
