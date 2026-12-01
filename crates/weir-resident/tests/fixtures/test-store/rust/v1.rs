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
