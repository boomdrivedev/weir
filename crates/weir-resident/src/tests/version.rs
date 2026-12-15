//! A tool's versions, the record of the newest that has run as its
//! resident, and a client's reach of the resident, as units in a scratch
//! state folder with no process started (resident-versions,
//! an-older-client-never-ends-a-newer-resident,
//! a-rule-over-every-input-is-one-property-test,
//! wrong-input-is-one-table-of-cases-for-each-input).

use std::path::{Path, PathBuf};

use proptest::prelude::*;

use crate::version::{reach, Newest, Reach, Version};

/// The version that `text` writes, which a test knows is one.
fn v(text: &str) -> Version {
    Version::parse(text).expect("a version")
}

/// A scratch state folder.
fn state() -> tempfile::TempDir {
    tempfile::tempdir().expect("a scratch state folder")
}

/// Writes `text` as the record of the newest version in `state`.
fn record(state: &Path, text: &str) -> PathBuf {
    let folder = state.join("resident");
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join("newest");
    std::fs::write(&file, text).unwrap();
    file
}

/// Writes the record of `version`, run as `/opt/tool/<version>/bin/tool`.
fn newest(state: &Path, version: &str) -> PathBuf {
    record(
        state,
        &format!(
            "format: weir-newest/1\nversion: {version}\nprogram: /opt/tool/{version}/bin/tool\n"
        ),
    )
}

#[test]
fn order_numbers_compared_in_order() {
    assert!(v("0.9.0") < v("0.10.0"));
    assert!(v("0.10.0") > v("0.9.0"));
    assert!(v("1.0.0") > v("0.99.99"));
    assert_eq!(v("0.39.0"), v("0.39.0"));
}

proptest! {
    #[test]
    fn order_every_pair_of_versions(
        a in any::<[u64; 3]>(),
        b in any::<[u64; 3]>(),
    ) {
        let (first, second) = (Version::new(a[0], a[1], a[2]), Version::new(b[0], b[1], b[2]));
        prop_assert_eq!(first.cmp(&second), a.cmp(&b));
        prop_assert_eq!(Version::parse(&first.to_string()), Some(first));
        prop_assert_eq!(first.to_string(), format!("{}.{}.{}", a[0], a[1], a[2]));
    }
}

#[test]
fn order_texts_that_are_no_version() {
    let against = Some(v("0.52.0"));
    let answer = |text: &str| {
        let version = Version::parse(text);
        let read = version.map_or("no version".to_string(), |version| version.to_string());
        let older = crate::version::older(version, against);
        let newer = crate::version::newer(version, against);
        format!("{read}, older {older}, newer {newer}")
    };
    let cases = [
        ("dev", "no version, older false, newer false"),
        ("", "no version, older false, newer false"),
        ("0.52", "no version, older false, newer false"),
        ("0.52.0.1", "no version, older false, newer false"),
        ("0..52", "no version, older false, newer false"),
        ("+0.52.0", "no version, older false, newer false"),
        ("0.52.0-rc.1", "no version, older false, newer false"),
        ("0.51.9", "0.51.9, older true, newer false"),
        ("0.53.0", "0.53.0, older false, newer true"),
    ];
    for (text, expected) in cases {
        assert_eq!(answer(text), expected, "the text `{text}`");
    }
}

#[test]
fn record_records_that_do_not_read() {
    let cases = [
        ("", "it holds no field"),
        (
            "version: 0.39.0\n",
            "its first field is `version`, not `format`",
        ),
        (
            "format: weir-newest/2\nversion: 0.39.0\n",
            "its format is `weir-newest/2`, not `weir-newest/1`",
        ),
        (
            "format: weir-newest/1\nprogram: /opt/tool\n",
            "it names no version",
        ),
        (
            "format: weir-newest/1\nversion: dev\n",
            "its version `dev` is no version",
        ),
    ];
    for (text, why) in cases {
        let state = state();
        let file = record(state.path(), text);
        let answer = match Newest::read(state.path()) {
            Ok(read) => format!("reads {read:?}"),
            Err(unread) => unread.to_string(),
        };
        assert_eq!(
            answer,
            format!("the record {} does not read: {why}", file.display()),
            "the record {text:?}"
        );
    }
}

#[test]
fn record_a_record_written_and_read_again() {
    let state = state();
    assert_eq!(Newest::read(state.path()), Ok(None), "no record yet");
    for written in [
        Newest {
            version: v("0.39.0"),
            program: Some(PathBuf::from("/opt/tool/0.39.0/bin/tool")),
        },
        Newest {
            version: v("0.40.0"),
            program: None,
        },
    ] {
        assert!(
            written.raise(state.path()).unwrap(),
            "raised to {written:?}"
        );
        assert_eq!(Newest::read(state.path()), Ok(Some(written)));
    }
    for lower in ["0.40.0", "0.39.0"] {
        let lower = Newest {
            version: v(lower),
            program: Some(PathBuf::from("/opt/tool/lower/bin/tool")),
        };
        assert!(!lower.raise(state.path()).unwrap(), "lowered to {lower:?}");
    }
    assert_eq!(
        std::fs::read_to_string(Newest::file(state.path())).unwrap(),
        "format: weir-newest/1\nversion: 0.40.0\n"
    );
    let left: Vec<String> = std::fs::read_dir(state.path().join("resident"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(left, ["newest"], "no temporary file is left");
}

#[test]
fn reach_a_newer_client() {
    let state = state();
    newest(state.path(), "0.39.0");
    assert_eq!(
        reach(state.path(), "0.40.0", Some("0.39.0")),
        Reach::TakeOver
    );
}

#[test]
fn reach_clients_that_use_the_resident_as_it_is() {
    let cases = [
        ("0.37.0", "0.39.0", "0.39.0"),
        ("0.39.0", "0.39.0", "0.39.0"),
        ("dev", "0.39.0", "0.39.0"),
        ("0.40.0", "dev", "0.39.0"),
        ("0.39.0", "0.38.0", "0.40.0"),
    ];
    for (client, resident, recorded) in cases {
        let state = state();
        newest(state.path(), recorded);
        assert_eq!(
            reach(state.path(), client, Some(resident)),
            Reach::Use,
            "{client} meets {resident}, the record naming {recorded}"
        );
    }
}

#[test]
fn reach_no_resident_answers_a_client_of_the_newest_version() {
    let state = state();
    newest(state.path(), "0.39.0");
    assert_eq!(reach(state.path(), "0.39.0", None), Reach::Start);
    let bare = self::state();
    assert_eq!(
        reach(bare.path(), "0.37.0", None),
        Reach::Start,
        "no record"
    );
}

#[test]
fn reach_no_resident_answers_an_older_client() {
    let state = state();
    let file = newest(state.path(), "0.39.0");
    let answer = match reach(state.path(), "0.37.0", None) {
        Reach::StartNone(refused) => refused.to_string(),
        other => format!("{other:?}"),
    };
    assert_eq!(
        answer,
        format!(
            "0.37.0 is older than 0.39.0, which has run as this resident \
             (/opt/tool/0.39.0/bin/tool): run 0.39.0 or newer, or remove {} \
             to run 0.37.0 on purpose",
            file.display()
        )
    );
}
