//! The Rust of a store's schema: typify's types from each version's
//! document, LiveStore's `Event` derive on each event, and weir's
//! `SchemaType` impls for each other type. The Rust of a schema of calls
//! is typify's types alone, with no LiveStore item
//! (a-hosts-calls-have-one-schema-in-weir-that-the-cloud-pins). Each
//! version's module of either form holds the text of its files, and
//! `mod.rs` lists the versions and the events or bodies and gives the
//! check of a value against its version through weir-instance, so a
//! store's Rust needs serde, serde_json and weir-instance beside LiveStore,
//! and the Rust of calls those three alone
//! (weir-instance-holds-the-one-check-of-a-value-against-its-version).

use std::collections::{BTreeMap, BTreeSet};

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use serde_json::Value;
use typify::typespace::build::{EnumTagType, StructPropertySerde, Type, VariantDetails};
use typify::typespace::settings::{ContainerType, Settings};
use typify::typespace::TypespaceTrait;
use typify::{TypeId, TypeSpace, TypeSpacePatch, TypeSpaceSettings};

use crate::check::{Form, Schema, Version};
use crate::document::{document, roots_key};
use crate::{Files, GenerateError};

/// The limits taken out before typify reads a document: each end's check of
/// an event against its version holds them, and a type that carried one is
/// no type LiveStore's `SchemaType` covers.
const LIMITS: [&str; 10] = [
    "pattern",
    "format",
    "minLength",
    "maxLength",
    "minimum",
    "maximum",
    "exclusiveMinimum",
    "exclusiveMaximum",
    "minItems",
    "maxItems",
];

/// The Rust of `schema`: `v<N>.rs` for each version, and `mod.rs`, which
/// declares them, each by its file name.
pub fn rust(schema: &Schema) -> Result<Files, GenerateError> {
    let mut files = Files::new();
    let mut modules = Vec::new();
    for version in &schema.versions {
        files.insert(
            format!("v{}.rs", version.number),
            module(schema.form, version)?,
        );
        let name = format_ident!("v{}", version.number);
        modules.push(quote!(pub mod #name;));
    }
    let numbers: Vec<u32> = schema.versions.iter().map(|v| v.number).collect();
    let lists = lists(schema);
    let file = layout(quote! {
        #![allow(dead_code, missing_docs, clippy::all, clippy::pedantic, clippy::nursery)]
        #(#modules)*
        #lists
    })?;
    files.insert(
        "mod.rs".into(),
        format!("{}{file}", comment(schema.form, &versions_words(&numbers))),
    );
    Ok(files)
}

/// What `mod.rs` holds after its modules, for both forms: the versions in
/// order, each name `v<N>.<Name>` by version and then by name, each
/// version's `SCHEMA`, and `check`, which holds a value to its version
/// through weir-instance
/// (weir-instance-holds-the-one-check-of-a-value-against-its-version).
fn lists(schema: &Schema) -> TokenStream {
    let numbers = schema
        .versions
        .iter()
        .map(|version| proc_macro2::Literal::u32_unsuffixed(version.number));
    let mut names = Vec::new();
    for version in &schema.versions {
        let mut events: Vec<String> = version.events.iter().map(|e| e.event_name()).collect();
        events.sort();
        names.extend(events);
    }
    let modules = schema
        .versions
        .iter()
        .map(|version| format_ident!("v{}", version.number));
    quote! {
        /// The number of each version of the schema, in order.
        pub const VERSIONS: &[u32] = &[#(#numbers),*];
        /// The name `v<N>.<Name>` of each event or body, by version and
        /// then by name.
        pub const NAMES: &[&str] = &[#(#names),*];
        /// The text of each version's files.
        const SCHEMA: &[::weir_instance::Version<'static>] = &[#(#modules::SCHEMA),*];
        /// Holds `args` to the file of `name`, `v<N>.<Name>`, as weir's one
        /// check does: every limit and format of the file, with the
        /// version's own shared definitions, fetching nothing.
        pub fn check(
            name: &str,
            args: &::serde_json::Value,
        ) -> ::std::result::Result<(), ::weir_instance::Refused> {
            ::weir_instance::check(SCHEMA, name, args)
        }
    }
}

/// The comment at the top of each file the generator writes from a schema
/// of `form`.
pub(crate) fn comment(form: Form, versions: &str) -> String {
    let schema = match form {
        Form::Store => "the store's schema",
        Form::Calls => "the schema of calls",
    };
    format!(
        "// Written by `weir schema gen` from {versions} of {schema}. Do not edit it by hand.\n"
    )
}

/// The versions a file is written from, in words: `version 1`, `versions
/// 1 and 2`, `versions 1, 2 and 3`.
pub(crate) fn versions_words(numbers: &[u32]) -> String {
    match numbers {
        [one] => format!("version {one}"),
        [rest @ .., last] => {
            let rest: Vec<String> = rest.iter().map(u32::to_string).collect();
            format!("versions {} and {last}", rest.join(", "))
        }
        [] => "no version".into(),
    }
}

/// `v<N>.rs`: typify's types of the version, then, for a store's schema,
/// weir's impls.
fn module(form: Form, version: &Version) -> Result<String, GenerateError> {
    let failed = |error: typify::Error| GenerateError(format!("v{}: {error}", version.number));
    let document = document(form, version);
    let mut definitions: Vec<(String, Value)> = Vec::new();
    for key in [roots_key(form), "$defs"] {
        if let Some(Value::Object(members)) = document.get(key) {
            for (name, schema) in members {
                let mut schema = schema.clone();
                plain(&mut schema);
                definitions.push((name.clone(), schema));
            }
        }
    }
    definitions.sort_by(|a, b| a.0.cmp(&b.0));

    let mut settings = TypeSpaceSettings::default();
    settings.map_typespace_settings(|_| {
        Settings::minimal()
            .with_required_trait(TypespaceTrait::Serialize)
            .with_required_trait(TypespaceTrait::Deserialize)
            .with_required_trait(TypespaceTrait::Clone)
            .with_required_trait(TypespaceTrait::Debug)
            .with_map_type(ContainerType::btree_map())
            .with_typify_compat(true)
    });
    let events: BTreeSet<&str> = match form {
        Form::Store => version.events.iter().map(|e| e.name.as_str()).collect(),
        Form::Calls => BTreeSet::new(),
    };
    for event in version.events.iter().filter(|_| form == Form::Store) {
        let mut patch = TypeSpacePatch::default();
        patch
            .with_derive("::livestore_schema::Event")
            .with_attr(format!("#[event(name = \"{}\")]", event.event_name()));
        settings.with_patch(&event.name, &patch);
    }
    let mut space = TypeSpace::new(&settings);
    let mut models = Vec::new();
    for (name, schema) in &definitions {
        let model: schemars::schema::Schema = serde_json::from_value(schema.clone())
            .map_err(|error| GenerateError(format!("v{}: {name}: {error}", version.number)))?;
        models.push((name.clone(), model));
    }
    space.add_ref_types(models).map_err(failed)?;
    let mut roots = Vec::new();
    for (name, _) in &definitions {
        let reference: schemars::schema::Schema =
            serde_json::from_value(serde_json::json!({ "$ref": format!("#/$defs/{name}") }))
                .map_err(|error| GenerateError(error.to_string()))?;
        roots.push(space.add_type(&reference).map_err(failed)?);
    }
    let types = space.to_stream().map_err(failed)?;
    let impls = match form {
        Form::Store => schema_types(&space, &roots, &events)?,
        Form::Calls => TokenStream::new(),
    };
    let texts = version_schema(version);
    let mut file: syn::File = syn::parse2(quote! {
        #![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
        #types
        #impls
        #texts
    })
    .map_err(|error| GenerateError(format!("v{}: {error}", version.number)))?;
    derive_first(&mut file);
    Ok(format!(
        "{}{}",
        comment(form, &versions_words(&[version.number])),
        prettyplease::unparse(&file)
    ))
}

/// The version's `SCHEMA`, which ends its `v<N>.rs`: its number, the text
/// of its `shared.schema.json` and the text of each event's or body's file
/// by its `<Name>`, ordered by name, each as the folder holds it, which
/// the generated `check` holds a value to through weir-instance
/// (weir-instance-holds-the-one-check-of-a-value-against-its-version). A
/// change to any file of the version, a limit's alone among them, changes
/// the module.
fn version_schema(version: &Version) -> TokenStream {
    let number = proc_macro2::Literal::u32_unsuffixed(version.number);
    let shared = match &version.shared_text {
        Some(text) => quote!(::std::option::Option::Some(#text)),
        None => quote!(::std::option::Option::None),
    };
    let mut events: Vec<(&str, &str)> = version
        .events
        .iter()
        .map(|event| (event.name.as_str(), event.text.as_str()))
        .collect();
    events.sort();
    let files = events.iter().map(|(name, text)| quote!((#name, #text)));
    quote! {
        /// The text of each file of the version, as the schema's folder
        /// holds it.
        pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
            number: #number,
            shared: #shared,
            files: &[#(#files),*],
        };
    }
}

/// Takes each limit, each example and each comment out of a schema and the
/// schemas beneath it, leaving the shapes typify writes as plain types.
fn plain(value: &mut Value) {
    let Value::Object(members) = value else {
        return;
    };
    for keyword in LIMITS.iter().chain(&["examples", "$comment"]) {
        members.remove(*keyword);
    }
    for (keyword, member) in members.iter_mut() {
        match (keyword.as_str(), member) {
            ("properties" | "$defs", Value::Object(children)) => {
                children.values_mut().for_each(plain);
            }
            ("additionalProperties" | "items", child @ Value::Object(_)) => plain(child),
            ("oneOf", Value::Array(children)) => children.iter_mut().for_each(plain),
            _ => {}
        }
    }
}

/// Puts each `#[event]` attribute after the `#[derive]` that brings its
/// macro, as a derive's helper attribute stands.
fn derive_first(file: &mut syn::File) {
    for item in &mut file.items {
        if let syn::Item::Struct(item) = item {
            let (events, rest): (Vec<syn::Attribute>, Vec<syn::Attribute>) = item
                .attrs
                .drain(..)
                .partition(|attr| attr.path().is_ident("event"));
            item.attrs = rest;
            let at = item
                .attrs
                .iter()
                .rposition(|attr| attr.path().is_ident("derive"))
                .map_or(item.attrs.len(), |at| at + 1);
            item.attrs.splice(at..at, events);
        }
    }
}

/// `impl ::livestore_schema::SchemaType` for each type typify writes but
/// the events: a struct as `struct_` of its fields under their wire names,
/// an enum of text as `literals`, a tagged enum as `union` of its
/// variants' structs, and a newtype as its inner type.
fn schema_types(
    space: &TypeSpace,
    roots: &[TypeId],
    events: &BTreeSet<&str>,
) -> Result<TokenStream, GenerateError> {
    let typespace = space
        .to_typespace()
        .map_err(|error| GenerateError(error.to_string()))?;
    let ident = |id: &TypeId| typespace.get_type(id).ident();
    let field = |id: &TypeId| {
        let ty = ident(id);
        quote!(<#ty as ::livestore_schema::SchemaType>::schema())
    };
    let wire = |rust_name: &str, serde: &StructPropertySerde| match serde {
        StructPropertySerde::Rename(name) => name.clone(),
        _ => rust_name.to_string(),
    };
    let mut seen = BTreeSet::new();
    let mut next: Vec<TypeId> = roots.to_vec();
    let mut impls = BTreeMap::new();
    while let Some(id) = next.pop() {
        if !seen.insert(id.clone()) {
            continue;
        }
        let Some(ty) = space.inserted_type(&id) else {
            continue;
        };
        next.extend(ty.children());
        let name = typespace.get_type(&id).name().into_owned();
        let body = match ty {
            Type::Struct(item) => {
                if events.contains(name.as_str()) {
                    continue;
                }
                let fields = item.get_properties().iter().map(|property| {
                    let wire = wire(property.rust_name(), property.json_name());
                    let schema = field(property.type_id());
                    quote!((#wire, #schema))
                });
                quote!(::livestore_schema::value_schema::struct_([#(#fields),*]))
            }
            Type::Enum(item) => match item.get_tag_type() {
                Some(EnumTagType::External) | None
                    if item
                        .get_variants()
                        .iter()
                        .all(|variant| matches!(variant.details(), VariantDetails::Unit)) =>
                {
                    let values = item
                        .get_variants()
                        .iter()
                        .map(|variant| variant.json_name());
                    quote!(::livestore_schema::value_schema::literals([#(#values),*]))
                }
                Some(EnumTagType::Internal { tag }) => {
                    let mut members = Vec::new();
                    for variant in item.get_variants() {
                        let VariantDetails::Struct(properties) = variant.details() else {
                            return Err(unexpected(&name));
                        };
                        let value = variant.json_name();
                        let fields = properties.iter().map(|property| {
                            let wire = wire(property.rust_name(), property.json_name());
                            let schema = field(property.type_id());
                            quote!((#wire, #schema))
                        });
                        members.push(quote! {
                            ::livestore_schema::value_schema::struct_([
                                (#tag, ::livestore_schema::value_schema::literal(#value)),
                                #(#fields),*
                            ])
                        });
                    }
                    quote!(::livestore_schema::value_schema::union([#(#members),*]))
                }
                _ => return Err(unexpected(&name)),
            },
            Type::NewtypeStruct(_) => match ty.children().first() {
                Some(inner) => field(inner),
                None => return Err(unexpected(&name)),
            },
            _ => continue,
        };
        let ty = ident(&id);
        impls.insert(
            name,
            quote! {
                impl ::livestore_schema::SchemaType for #ty {
                    fn schema() -> ::livestore_schema::ValueSchema {
                        #body
                    }
                }
            },
        );
    }
    let impls = impls.into_values();
    Ok(quote!(#(#impls)*))
}

fn unexpected(name: &str) -> GenerateError {
    GenerateError(format!(
        "typify wrote `{name}` in a shape weir writes no SchemaType for"
    ))
}

/// Lays out tokens as a file of Rust source.
fn layout(tokens: TokenStream) -> Result<String, GenerateError> {
    let file: syn::File = syn::parse2(tokens).map_err(|error| GenerateError(error.to_string()))?;
    Ok(prettyplease::unparse(&file))
}
