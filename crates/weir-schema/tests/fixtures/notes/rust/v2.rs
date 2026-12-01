// Written by `weir schema gen` from version 2 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///A note was written, or written again: version 2, with a revision and its links.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v2.NoteWritten")]
#[serde(deny_unknown_fields)]
pub struct NoteWritten {
    pub id: ::std::string::String,
    pub links: ::std::collections::BTreeMap<
        ::std::string::String,
        NoteWrittenLinksValue,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub moved_from: ::std::option::Option<i64>,
    pub priority: NoteWrittenPriority,
    pub revision: i64,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub scores: ::std::vec::Vec<f64>,
    pub text: ::std::string::String,
}
///`NoteWrittenLinksValue`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct NoteWrittenLinksValue {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub seen: ::std::option::Option<bool>,
    pub url: ::std::string::String,
}
///`NoteWrittenPriority`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum NoteWrittenPriority {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "high")]
    High,
}
impl ::livestore_schema::SchemaType for NoteWrittenLinksValue {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "seen",
                <::std::option::Option<bool> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("url", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for NoteWrittenPriority {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["low", "high"])
    }
}
