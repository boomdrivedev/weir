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
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 2,
    shared: ::std::option::Option::None,
    files: &[
        (
            "NoteWritten",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A note was written, or written again: version 2, with a revision and its links.\",\n  \"x-permission\": \"note.write\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"id\", \"revision\", \"text\", \"links\", \"priority\"],\n  \"properties\": {\n    \"id\": { \"type\": \"string\", \"pattern\": \"^note-[0-9a-f]{8}$\" },\n    \"revision\": { \"type\": \"integer\", \"minimum\": 1, \"maximum\": 9007199254740991 },\n    \"text\": { \"type\": \"string\", \"maxLength\": 2000 },\n    \"links\": {\n      \"type\": \"object\",\n      \"additionalProperties\": {\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"url\"],\n        \"properties\": {\n          \"url\": { \"type\": \"string\" },\n          \"seen\": { \"type\": \"boolean\" }\n        }\n      }\n    },\n    \"priority\": { \"type\": \"string\", \"enum\": [\"low\", \"high\"] },\n    \"scores\": {\n      \"type\": \"array\",\n      \"items\": { \"type\": \"number\", \"minimum\": 0, \"maximum\": 10 },\n      \"maxItems\": 3\n    },\n    \"moved_from\": { \"type\": [\"integer\", \"null\"], \"maximum\": 9007199254740991 }\n  },\n  \"examples\": [\n    {\n      \"id\": \"note-0a1b2c3d\",\n      \"revision\": 2,\n      \"text\": \"Milk, bread, eggs and tea.\",\n      \"links\": { \"shop\": { \"url\": \"https://example.com/shop\", \"seen\": true } },\n      \"priority\": \"high\",\n      \"scores\": [1.5, 9.75],\n      \"moved_from\": 1\n    },\n    {\n      \"id\": \"note-12345678\",\n      \"revision\": 1,\n      \"text\": \"\",\n      \"links\": {},\n      \"priority\": \"low\"\n    }\n  ]\n}\n",
        ),
    ],
};
