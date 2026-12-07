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
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 1,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"The definitions that version 1's bodies share.\",\n  \"$defs\": {\n    \"person_name\": {\n      \"description\": \"The name of the one greeted: a capital letter, then lowercase letters.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[A-Z][a-z]+$\",\n      \"maxLength\": 40\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "GreetAnswer",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The greeting given.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"greeting\", \"name\"],\n  \"properties\": {\n    \"greeting\": { \"type\": \"string\", \"minLength\": 1, \"maxLength\": 200 },\n    \"name\": { \"$ref\": \"shared.schema.json#/$defs/person_name\" }\n  },\n  \"examples\": [\n    { \"greeting\": \"Hello, Ada.\", \"name\": \"Ada\" },\n    { \"greeting\": \"Bonjour, Grace.\", \"name\": \"Grace\" }\n  ]\n}\n",
        ),
        (
            "GreetRequest",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"An ask for a greeting.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"name\"],\n  \"properties\": {\n    \"name\": { \"$ref\": \"shared.schema.json#/$defs/person_name\" },\n    \"language\": { \"type\": \"string\", \"enum\": [\"en\", \"fr\", \"de\"] }\n  },\n  \"examples\": [{ \"name\": \"Ada\" }, { \"name\": \"Grace\", \"language\": \"fr\" }]\n}\n",
        ),
    ],
};
