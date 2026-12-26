//! The check of what a writer means to write, over the small schema that the
//! read's tests hold.

use std::collections::BTreeSet;

use proptest::prelude::*;
use serde_json::json;

use super::read::{closed, failed, held, taken, unnamed, with, written, NOTES};
use crate::{check, read, write, Refused};

/// The refusal of `v1.NoteWritten` for the properties at `fields`.
fn lacking<'a>(fields: impl IntoIterator<Item = &'a str>) -> Refused {
    Refused::Lacking {
        name: "v1.NoteWritten".to_string(),
        fields: fields.into_iter().map(str::to_string).collect(),
    }
}

/// A token that no scanner reads as a real one, since it is joined here.
fn token() -> String {
    format!("{}{}", "ghp_", "a1b2c3d4e5f6g7h8i9j0")
}

#[test]
fn properties_at_two_depths() {
    let given = with(written(), "", "colour", json!("red"));
    let given = with(
        given,
        "",
        "links",
        json!([{ "to": "shop" }, { "to": "bank", "size": 3 }]),
    );
    let refused = write(NOTES, "v1.NoteWritten", &given).unwrap_err();
    assert_eq!(refused, lacking(["/colour", "/links/1/size"]));
    assert_eq!(
        refused.to_string(),
        "`v1.NoteWritten` has no such property: /colour, /links/1/size"
    );
}

#[test]
fn a_name_that_is_a_secret() {
    for (at, field) in [("", ""), ("/links/0", "/links/0")] {
        let given = with(written(), at, &token(), json!("red"));
        let refused = write(NOTES, "v1.NoteWritten", &given).unwrap_err();
        assert_eq!(refused, lacking([field]));
        assert!(!format!("{refused} {refused:?}").contains(&token()));
    }
    // A key of a map on the way to the property is not repeated either.
    let given = with(
        written(),
        "/labels",
        &token(),
        json!({ "shade": "dark", "size": 3 }),
    );
    let refused = write(NOTES, "v1.NoteWritten", &given).unwrap_err();
    assert_eq!(refused, lacking(["/labels"]));
}

/// A key that holds a secret or a path of the computer is in no refusal,
/// though what is wrong is the value beside it.
#[test]
fn a_value_beside_a_key_that_is_a_secret() {
    for key in [token(), "/srv/notes/today".to_string()] {
        for held in [json!(5), json!({ "shade": 5 })] {
            let given = with(written(), "/labels", &key, held);
            for refused in [
                write(NOTES, "v1.NoteWritten", &given).unwrap_err(),
                check(NOTES, "v1.NoteWritten", &given).unwrap_err(),
                read(NOTES, "v1.NoteWritten", given.clone()).unwrap_err(),
            ] {
                assert_eq!(refused, failed("/labels", "type"));
            }
        }
    }
}

#[test]
fn a_value_past_a_limit() {
    let given = with(written(), "", "title", json!("a title too long to take"));
    let refused = write(NOTES, "v1.NoteWritten", &given);
    assert_eq!(refused, Err(failed("/title", "maxLength")));
    assert_eq!(refused, check(NOTES, "v1.NoteWritten", &given));
    assert_eq!(write(NOTES, "v1.NoteWritten", &written()), Ok(()));
}

proptest! {
    // Any properties that the schema lacks, in any of the closed objects of
    // any value that the file takes
    // (a-rule-over-every-input-is-one-property-test).
    #[test]
    fn any_properties_put_in(
        value in taken(),
        put in prop::collection::vec((any::<prop::sample::Index>(), unnamed(), held()), 0..8),
    ) {
        let places: Vec<String> = closed(&value)
            .into_iter()
            .filter(|place| {
                let name = place.rsplit('/').next().unwrap_or_default();
                let name = name.replace("~1", "/").replace("~0", "~");
                weir_words::find(&name).is_none()
            })
            .collect();
        let mut fields = BTreeSet::new();
        let given = put.into_iter().fold(value.clone(), |given, (place, name, held)| {
            let place = place.get(&places);
            let own = if weir_words::find(&name).is_some() {
                String::new()
            } else {
                format!("/{}", name.replace('~', "~0").replace('/', "~1"))
            };
            fields.insert(format!("{place}{own}"));
            with(given, place, &name, held)
        });
        let expected = if fields.is_empty() {
            Ok(())
        } else {
            Err(lacking(fields.iter().map(String::as_str)))
        };
        prop_assert_eq!(write(NOTES, "v1.NoteWritten", &given), expected);
        prop_assert_eq!(read(NOTES, "v1.NoteWritten", given), Ok(value));
    }
}
