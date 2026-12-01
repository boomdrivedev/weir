// Written by `weir schema gen` from version 1 of the schema of calls. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///The greeting given.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct GreetAnswer {
    pub greeting: ::std::string::String,
    pub name: PersonName,
}
///An ask for a greeting.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct GreetRequest {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub language: ::std::option::Option<GreetRequestLanguage>,
    pub name: PersonName,
}
///`GreetRequestLanguage`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum GreetRequestLanguage {
    #[serde(rename = "en")]
    En,
    #[serde(rename = "fr")]
    Fr,
    #[serde(rename = "de")]
    De,
}
///The name of the one greeted: a capital letter, then lowercase letters.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct PersonName(pub ::std::string::String);
impl ::std::ops::Deref for PersonName {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<PersonName> for ::std::string::String {
    fn from(value: PersonName) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for PersonName {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
