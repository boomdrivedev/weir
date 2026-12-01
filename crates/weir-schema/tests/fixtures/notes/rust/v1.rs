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
