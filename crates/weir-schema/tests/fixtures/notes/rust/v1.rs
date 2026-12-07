// Written by `weir schema gen` from version 1 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///A note's body: plain text, or a link.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "kind", deny_unknown_fields)]
pub enum Body {
    #[serde(rename = "plain")]
    Plain { text: ::std::string::String },
    #[serde(rename = "link")]
    Link {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        caption: ::std::option::Option<::std::string::String>,
        url: ::std::string::String,
    },
}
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
    ///The note archived.
    pub id: NoteId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub note: ::std::option::Option<::std::string::String>,
    pub reason: NoteArchivedReason,
}
///`NoteArchivedReason`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum NoteArchivedReason {
    #[serde(rename = "done")]
    Done,
    #[serde(rename = "duplicate")]
    Duplicate,
    #[serde(rename = "spam")]
    Spam,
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
///A note was written, or written again.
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
    pub author: NoteWrittenAuthor,
    pub body: Body,
    pub id: NoteId,
    pub labels: ::std::collections::BTreeMap<
        ::std::string::String,
        ::std::string::String,
    >,
    pub pinned: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub summary: ::std::option::Option<::std::string::String>,
    pub tags: ::std::vec::Vec<Tag>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub title: ::std::option::Option<::std::string::String>,
    pub weight: f64,
    pub words: i64,
    pub written_at: ::std::string::String,
}
///`NoteWrittenAuthor`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct NoteWrittenAuthor {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub email: ::std::option::Option<::std::string::String>,
    pub name: ::std::string::String,
}
///A tag a note carries.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum Tag {
    #[serde(rename = "urgent")]
    Urgent,
    #[serde(rename = "later")]
    Later,
    #[serde(rename = "done")]
    Done,
}
impl ::livestore_schema::SchemaType for Body {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("kind", ::livestore_schema::value_schema::literal("plain")),
                (
                    "text",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("kind", ::livestore_schema::value_schema::literal("link")),
                (
                    "caption",
                    <::std::option::Option<
                        ::std::string::String,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "url",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
        ])
    }
}
impl ::livestore_schema::SchemaType for NoteArchivedReason {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["done", "duplicate", "spam"])
    }
}
impl ::livestore_schema::SchemaType for NoteId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for NoteWrittenAuthor {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "email",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("name", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Tag {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["urgent", "later", "done"])
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 1,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"The definitions that version 1's events share.\",\n  \"$defs\": {\n    \"note_id\": {\n      \"description\": \"A note's identity.\",\n      \"type\": \"string\",\n      \"pattern\": \"^note-[0-9a-f]{8}$\"\n    },\n    \"tag\": {\n      \"description\": \"A tag a note carries.\",\n      \"type\": \"string\",\n      \"enum\": [\"urgent\", \"later\", \"done\"]\n    },\n    \"body\": {\n      \"description\": \"A note's body: plain text, or a link.\",\n      \"oneOf\": [\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"kind\", \"text\"],\n          \"properties\": {\n            \"kind\": { \"const\": \"plain\" },\n            \"text\": { \"type\": \"string\", \"minLength\": 1, \"maxLength\": 2000 }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"kind\", \"url\"],\n          \"properties\": {\n            \"kind\": { \"const\": \"link\" },\n            \"url\": { \"type\": \"string\", \"pattern\": \"^https?://\" },\n            \"caption\": { \"type\": \"string\" }\n          }\n        }\n      ]\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "NoteArchived",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A note was archived.\",\n  \"x-permission\": \"note.archive\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"id\", \"reason\"],\n  \"properties\": {\n    \"id\": { \"description\": \"The note archived.\", \"$ref\": \"shared.schema.json#/$defs/note_id\" },\n    \"reason\": { \"type\": \"string\", \"enum\": [\"done\", \"duplicate\", \"spam\"] },\n    \"note\": { \"type\": \"string\", \"maxLength\": 500 }\n  },\n  \"examples\": [\n    { \"id\": \"note-0a1b2c3d\", \"reason\": \"done\" },\n    { \"id\": \"note-12345678\", \"reason\": \"duplicate\", \"note\": \"Kept the older one.\" }\n  ]\n}\n",
        ),
        (
            "NoteWritten",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A note written\",\n  \"description\": \"A note was written, or written again.\",\n  \"x-permission\": \"note.write\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"id\",\n    \"title\",\n    \"body\",\n    \"tags\",\n    \"labels\",\n    \"words\",\n    \"weight\",\n    \"pinned\",\n    \"author\",\n    \"written_at\"\n  ],\n  \"properties\": {\n    \"id\": { \"$ref\": \"shared.schema.json#/$defs/note_id\" },\n    \"title\": { \"type\": [\"string\", \"null\"], \"maxLength\": 200 },\n    \"body\": { \"$ref\": \"shared.schema.json#/$defs/body\" },\n    \"tags\": {\n      \"type\": \"array\",\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/tag\" },\n      \"minItems\": 1,\n      \"maxItems\": 8\n    },\n    \"labels\": {\n      \"type\": \"object\",\n      \"additionalProperties\": { \"type\": \"string\" }\n    },\n    \"words\": { \"type\": \"integer\", \"minimum\": 0, \"maximum\": 1000000 },\n    \"weight\": { \"type\": \"number\", \"exclusiveMinimum\": 0, \"exclusiveMaximum\": 1 },\n    \"pinned\": { \"type\": \"boolean\" },\n    \"author\": {\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"name\"],\n      \"properties\": {\n        \"name\": { \"type\": \"string\", \"minLength\": 1 },\n        \"email\": { \"type\": \"string\", \"pattern\": \"^[^@\\\\s]+@[^@\\\\s]+$\" }\n      }\n    },\n    \"written_at\": { \"type\": \"string\", \"format\": \"date-time\" },\n    \"summary\": { \"type\": \"string\" }\n  },\n  \"examples\": [\n    {\n      \"id\": \"note-0a1b2c3d\",\n      \"title\": \"Groceries\",\n      \"body\": { \"kind\": \"plain\", \"text\": \"Milk, bread and eggs.\" },\n      \"tags\": [\"urgent\", \"later\"],\n      \"labels\": { \"list\": \"home\", \"shop\": \"corner\" },\n      \"words\": 4,\n      \"weight\": 0.25,\n      \"pinned\": true,\n      \"author\": { \"name\": \"Ada\", \"email\": \"ada@example.com\" },\n      \"written_at\": \"2026-11-30T09:15:00Z\",\n      \"summary\": \"What to buy.\"\n    },\n    {\n      \"id\": \"note-ffffffff\",\n      \"title\": null,\n      \"body\": { \"kind\": \"link\", \"url\": \"https://example.com/paper\", \"caption\": \"The paper\" },\n      \"tags\": [\"done\"],\n      \"labels\": {},\n      \"words\": 0,\n      \"weight\": 0.5,\n      \"pinned\": false,\n      \"author\": { \"name\": \"Grace\" },\n      \"written_at\": \"2026-11-29T18:00:00+01:00\"\n    }\n  ]\n}\n",
        ),
    ],
};
