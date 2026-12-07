// Written by `weir schema gen` from version 1 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///A note was archived.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.NoteArchived")]
#[serde(deny_unknown_fields)]
pub struct NoteArchived {
    pub id: NoteId,
}
///A note's identity.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct NoteId(pub ::std::string::String);
impl ::std::ops::Deref for NoteId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<NoteId> for ::std::string::String {
    fn from(value: NoteId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for NoteId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A note was written.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.NoteWritten")]
#[serde(deny_unknown_fields)]
pub struct NoteWritten {
    pub id: NoteId,
    pub text: ::std::string::String,
}
impl ::livestore_schema::SchemaType for NoteId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 1,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"The definitions that version 1's events share.\",\n  \"$defs\": {\n    \"note_id\": {\n      \"description\": \"A note's identity.\",\n      \"type\": \"string\",\n      \"pattern\": \"^note-[0-9a-z]{8,32}$\"\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "NoteArchived",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A note was archived.\",\n  \"x-permission\": \"fw.map.edit\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"id\"],\n  \"properties\": {\n    \"id\": { \"$ref\": \"shared.schema.json#/$defs/note_id\" }\n  },\n  \"examples\": [{ \"id\": \"note-0a1b2c3d\" }]\n}\n",
        ),
        (
            "NoteWritten",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A note was written.\",\n  \"x-permission\": \"fw.read\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"id\", \"text\"],\n  \"properties\": {\n    \"id\": { \"$ref\": \"shared.schema.json#/$defs/note_id\" },\n    \"text\": { \"type\": \"string\", \"minLength\": 1, \"maxLength\": 2000 }\n  },\n  \"examples\": [\n    { \"id\": \"note-0a1b2c3d\", \"text\": \"Milk and bread.\" },\n    { \"id\": \"note-groceries2026\", \"text\": \"Eggs.\" }\n  ]\n}\n",
        ),
    ],
};
