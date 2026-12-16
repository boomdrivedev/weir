//! A tool's versions, the record of the newest that has run as its
//! resident, and a client's reach of the resident, as units in a scratch
//! state folder with no process started (resident-versions,
//! an-older-client-never-ends-a-newer-resident,
//! a-rule-over-every-input-is-one-property-test,
//! wrong-input-is-one-table-of-cases-for-each-input).

use std::cmp::Ordering;
use std::path::{Path, PathBuf};

use proptest::prelude::*;

use crate::version::{newer, older, reach, Newest, Reach, Version};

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

/// One identifier of a drawn prerelease: a small number or a word of a
/// small alphabet.
#[derive(Clone, Debug)]
pub(super) enum Identifier {
    /// A number, written in decimal.
    Number(u64),
    /// A word of letters.
    Word(String),
}

/// A drawn version: three release numbers and a prerelease of zero to
/// three identifiers, none where it is a release.
#[derive(Clone, Debug)]
pub(super) struct Drawn {
    numbers: [u64; 3],
    prerelease: Vec<Identifier>,
}

impl Drawn {
    /// The version's text, as SemVer writes it.
    fn text(&self) -> String {
        let [major, minor, patch] = self.numbers;
        let mut text = format!("{major}.{minor}.{patch}");
        for (at, identifier) in self.prerelease.iter().enumerate() {
            text.push(if at == 0 { '-' } else { '.' });
            match identifier {
                Identifier::Number(number) => text.push_str(&number.to_string()),
                Identifier::Word(word) => text.push_str(word),
            }
        }
        text
    }

    /// The version that the text reads as.
    pub(super) fn version(&self) -> Version {
        v(&self.text())
    }

    /// SemVer's precedence of this version and `other`, as SemVer 2.0.0
    /// gives it: the release numbers in order; then a release above each
    /// of its prereleases; then each pair of identifiers in order, a
    /// number below a word, numbers by value and words byte by byte; then
    /// the shorter list of identifiers first.
    fn precedence(&self, other: &Drawn) -> Ordering {
        let by_identifier = |this: &Identifier, that: &Identifier| match (this, that) {
            (Identifier::Number(this), Identifier::Number(that)) => this.cmp(that),
            (Identifier::Number(_), Identifier::Word(_)) => Ordering::Less,
            (Identifier::Word(_), Identifier::Number(_)) => Ordering::Greater,
            (Identifier::Word(this), Identifier::Word(that)) => {
                this.as_bytes().cmp(that.as_bytes())
            }
        };
        self.numbers.cmp(&other.numbers).then_with(|| {
            match (self.prerelease.is_empty(), other.prerelease.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => self
                    .prerelease
                    .iter()
                    .zip(&other.prerelease)
                    .map(|(this, that)| by_identifier(this, that))
                    .find(|order| order.is_ne())
                    .unwrap_or_else(|| self.prerelease.len().cmp(&other.prerelease.len())),
            }
        })
    }
}

/// The one strategy of the property tests' versions: three small numbers
/// and a prerelease of zero to three identifiers, each a small number or
/// a word of a small alphabet, so that draws often meet.
pub(super) fn drawn() -> impl Strategy<Value = Drawn> {
    let identifier = prop_oneof![
        (0..3u64).prop_map(Identifier::Number),
        "[ab]{1,2}".prop_map(Identifier::Word),
    ];
    (
        (0..3u64, 0..3u64, 0..3u64),
        prop::collection::vec(identifier, 0..=3),
    )
        .prop_map(|((major, minor, patch), prerelease)| Drawn {
            numbers: [major, minor, patch],
            prerelease,
        })
}

/// The versions of [`drawn`].
pub(super) fn versions() -> impl Strategy<Value = Version> {
    drawn().prop_map(|drawn| drawn.version())
}

#[test]
fn order_numbers_compared_in_order() {
    assert!(v("0.9.0") < v("0.10.0"));
    assert!(v("0.10.0") > v("0.9.0"));
    assert!(v("1.0.0") > v("0.99.99"));
    assert_eq!(v("0.39.0"), v("0.39.0"));
}

#[test]
fn order_a_bolts_prerelease() {
    let bolt = v("0.31.0-bolt.reads-its-store.2");
    assert!(bolt > v("0.30.2"), "newer than main's last release");
    assert!(
        bolt > v("0.31.0-bolt.reads-its-store.1"),
        "newer than the bolt's last count"
    );
    assert!(bolt < v("0.31.0"), "older than the coming release");
    assert_eq!(bolt.to_string(), "0.31.0-bolt.reads-its-store.2");
}

proptest! {
    #[test]
    fn order_every_pair_of_versions(first in drawn(), second in drawn()) {
        prop_assert_eq!(
            first.version().cmp(&second.version()),
            first.precedence(&second),
            "{} against {}", first.text(), second.text()
        );
        prop_assert_eq!(first.version().to_string(), first.text());
        prop_assert_eq!(Version::parse(&first.text()), Some(first.version()));
    }

    #[test]
    fn order_no_version_against_every_version(version in versions()) {
        prop_assert!(older(None, Some(&version)), "no version is older than {}", version);
        prop_assert!(!newer(None, Some(&version)), "no version is newer than {}", version);
        prop_assert!(newer(Some(&version), None), "{} is newer than no version", version);
        prop_assert!(!older(Some(&version), None), "{} is older than no version", version);
        prop_assert!(!older(None, None), "no version is older than no version");
        prop_assert!(!newer(None, None), "no version is newer than no version");
    }
}

#[test]
fn order_texts_that_are_no_version() {
    let against = v("0.52.0");
    let answer = |text: &str| {
        let version = Version::parse(text);
        let read = version
            .as_ref()
            .map_or("no version".to_string(), Version::to_string);
        let older = older(version.as_ref(), Some(&against));
        let newer = newer(version.as_ref(), Some(&against));
        format!("{read}, older {older}, newer {newer}")
    };
    let cases = [
        ("dev", "no version, older true, newer false"),
        ("", "no version, older true, newer false"),
        ("0.52", "no version, older true, newer false"),
        ("0.52.0.1", "no version, older true, newer false"),
        ("0..52", "no version, older true, newer false"),
        ("+0.52.0", "no version, older true, newer false"),
        ("v0.52.0", "no version, older true, newer false"),
        ("00.52.0", "no version, older true, newer false"),
        ("0.52.0-", "no version, older true, newer false"),
        ("0.52.0-01", "no version, older true, newer false"),
        ("0.52.0+build.1", "no version, older true, newer false"),
        (
            "18446744073709551616.0.0",
            "no version, older true, newer false",
        ),
        ("0.52.0-rc.1", "0.52.0-rc.1, older true, newer false"),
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

/// What a client of `client` does where a resident of `resident`
/// answers it, the record naming `recorded` or not there.
fn reached(client: &str, resident: &str, recorded: Option<&str>) -> Reach {
    let state = state();
    if let Some(recorded) = recorded {
        newest(state.path(), recorded);
    }
    reach(state.path(), client, Some(resident))
}

#[test]
fn reach_other_clients_that_take_over() {
    let cases = [
        ("0.31.0-bolt.reads-its-store.2", "0.30.2", Some("0.30.2")),
        (
            "0.31.0",
            "0.31.0-bolt.reads-its-store.2",
            Some("0.31.0-bolt.reads-its-store.2"),
        ),
        ("0.40.0", "dev", None),
    ];
    for (client, resident, recorded) in cases {
        assert_eq!(
            reached(client, resident, recorded),
            Reach::TakeOver,
            "{client} meets {resident}, the record naming {recorded:?}"
        );
    }
}

#[test]
fn reach_clients_that_use_the_resident_as_it_is() {
    let cases = [
        ("0.37.0", "0.39.0", Some("0.39.0")),
        ("0.39.0", "0.39.0", Some("0.39.0")),
        ("dev", "0.39.0", Some("0.39.0")),
        ("dev", "dev", None),
        ("0.31.0-bolt.reads-its-store.2", "0.31.0", Some("0.31.0")),
        ("0.39.0", "0.38.0", Some("0.40.0")),
    ];
    for (client, resident, recorded) in cases {
        assert_eq!(
            reached(client, resident, recorded),
            Reach::Use,
            "{client} meets {resident}, the record naming {recorded:?}"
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

#[test]
fn reach_no_resident_answers_a_client_of_no_version() {
    let bare = state();
    assert_eq!(reach(bare.path(), "dev", None), Reach::Start, "no record");
    let state = state();
    let file = newest(state.path(), "0.39.0");
    let answer = match reach(state.path(), "dev", None) {
        Reach::StartNone(refused) => refused.to_string(),
        other => format!("{other:?}"),
    };
    assert_eq!(
        answer,
        format!(
            "this tool gives no version, so it is older than 0.39.0, which has \
             run as this resident (/opt/tool/0.39.0/bin/tool): run 0.39.0 or \
             newer, or remove {} to run it on purpose",
            file.display()
        )
    );
}
