//! The Rust of a store's schema: typify's types from each version's
//! document, LiveStore's `Event` derive on each event, and weir's
//! `SchemaType` impls for each other type. The Rust of a schema of calls
//! is typify's types alone, with no LiveStore item
//! (each-stores-events-have-one-schema-and-one-generator). Each
//! version's module of either form holds the text of its files, and
//! `mod.rs` lists the versions and the events or bodies, and of a store
//! the events marked skippable, and gives the check of a value against its
//! version through weir-instance, so a
//! store's Rust needs serde, serde_json and weir-instance beside LiveStore,
//! and the Rust of calls those three alone
//! (weir-instance-holds-the-one-check-of-a-value-against-its-version).

use std::collections::{BTreeMap, BTreeSet};

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use serde_json::Value;
use syn::punctuated::Punctuated;
use typify::typespace::build::{
    EnumTagType, StructProperty, StructPropertySerde, Type, VariantDetails,
};
use typify::typespace::settings::{ContainerType, Settings};
use typify::typespace::TypespaceTrait;
use typify::{TypeId, TypeSpace, TypeSpacePatch, TypeSpaceSettings};

use crate::check::{variants, Form, Schema, Version};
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
    let event = match schema.form {
        Form::Store => {
            let (checker, skippable, event) = (checker(), skippable(schema), event(schema));
            quote!(#checker #skippable #event)
        }
        Form::Calls => TokenStream::new(),
    };
    let file = layout(quote! {
        #![allow(dead_code, missing_docs, clippy::all, clippy::pedantic, clippy::nursery)]
        #(#modules)*
        #lists
        #event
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

/// A store's `checker`, which builds the checker of one event through
/// weir-instance. The caller holds what it gives, so the generated Rust
/// keeps nothing
/// (weir-instance-holds-the-one-check-of-a-value-against-its-version,
/// no-crate-keeps-state-or-outlives-its-call).
fn checker() -> TokenStream {
    quote! {
        /// Builds the checker of `name`, `v<N>.<Name>`, as weir's one check
        /// builds it: it holds any number of values to the file and builds
        /// nothing more. The caller keeps it. A name of no event is refused.
        pub fn checker(
            name: &str,
        ) -> ::std::result::Result<::weir_instance::Checker, ::weir_instance::Refused> {
            ::weir_instance::checker(SCHEMA, name)
        }
    }
}

/// A store's `SKIPPABLE`: the name of each event that its file marks
/// skippable, in the order of `NAMES`, and an empty list where none is, so a
/// caller names it whether or not the store marks an event
/// (each-event-is-critical-unless-its-schema-marks-it-skippable).
fn skippable(schema: &Schema) -> TokenStream {
    let mut names = Vec::new();
    for version in &schema.versions {
        let mut events: Vec<String> = version
            .events
            .iter()
            .filter(|event| event.skippable)
            .map(|event| event.event_name())
            .collect();
        events.sort();
        names.extend(events);
    }
    quote! {
        /// The name `v<N>.<Name>` of each event marked skippable, by
        /// version and then by name: a reader that does not know one of
        /// these events may pass over it. Every other event is critical,
        /// and a reader that does not know it stops at it.
        pub const SKIPPABLE: &[&str] = &[#(#names),*];
    }
}

/// A store's `Event`: one variant for each event of each version, named as
/// `variants` names it, which reads an event without each property that its
/// version lacks, gives its LiveStore input only once the event passes its
/// check, and writes itself as its name and its arguments. Each call that
/// checks stands beside one that takes its caller's held checkers and asks
/// them for the checker of the event's own name
/// (a-stores-generated-event-is-checked-and-names-a-later-version-in-its-variant,
/// a-reader-ignores-properties-its-pinned-set-lacks,
/// a-refused-push-waits-on-its-copy-and-is-shown).
fn event(schema: &Schema) -> TokenStream {
    let found = variants(&schema.versions);
    let mut declared = Vec::new();
    let mut froms = Vec::new();
    let mut names = Vec::new();
    let mut versions = Vec::new();
    let mut args = Vec::new();
    let mut reads = Vec::new();
    let mut inputs = Vec::new();
    for (event, variant) in &found {
        let variant = format_ident!("{variant}");
        let module = format_ident!("v{}", event.version);
        let ty = format_ident!("{}", event.name);
        let name = event.event_name();
        let number = proc_macro2::Literal::u32_unsuffixed(event.version);
        declared.push(quote!(#variant(#module::#ty)));
        froms.push(quote! {
            impl ::std::convert::From<#module::#ty> for Event {
                fn from(event: #module::#ty) -> Self {
                    Event::#variant(event)
                }
            }
        });
        names.push(quote!(Event::#variant(_) => #name));
        versions.push(quote!(Event::#variant(_) => #number));
        args.push(quote!(Event::#variant(event) => ::serde_json::to_value(event)));
        reads.push(quote! {
            #name => ::serde_json::from_value(args).map(Event::#variant).map_err(|_| unread())
        });
        inputs.push(quote! {
            Event::#variant(event) => ::livestore_schema::EventInput::from(event.clone())
        });
    }
    quote! {
        /// Each event of each version: `<Name>` in the lowest version that
        /// holds `<Name>`, and `V<N><Name>` in each later version `<N>`.
        #[derive(Clone, Debug)]
        pub enum Event {
            #(#declared),*
        }
        #(#froms)*
        impl Event {
            /// The name `v<N>.<Name>` of each event, by version and then by
            /// name.
            pub const NAMES: &'static [&'static str] = self::NAMES;
            /// The event's name, `v<N>.<Name>`.
            pub fn name(&self) -> &'static str {
                match self {
                    #(#names),*
                }
            }
            /// The number of the event's version.
            pub fn version(&self) -> u32 {
                match self {
                    #(#versions),*
                }
            }
            /// The event's arguments, the JSON its type writes: null where
            /// its type could not write it, which its check refuses.
            pub fn args(&self) -> ::serde_json::Value {
                let written = match self {
                    #(#args),*
                };
                written.unwrap_or(::serde_json::Value::Null)
            }
            /// Holds the event's arguments to its version. A writer makes its
            /// event from JSON with `write`, which refuses a property that the
            /// version lacks and names its place. It builds a checker for
            /// this one event: for many events, call `check_by`.
            pub fn check(&self) -> ::std::result::Result<(), ::weir_instance::Refused> {
                self::check(self.name(), &self.args())
            }
            /// `check`, by the checker of the event's name that `checkers`
            /// hold.
            pub fn check_by(
                &self,
                checkers: &(impl ::weir_instance::Checkers + ?Sized),
            ) -> ::std::result::Result<(), ::weir_instance::Refused> {
                checkers.checker(self.name())?.check(&self.args())
            }
            /// Reads the event of `name`, which a store gave, from its
            /// arguments: leaves out each property that the event's version
            /// lacks, at any depth, and holds the rest to the version. A
            /// name of no event is refused, and so are arguments whose rest
            /// the check refuses, as it refuses it. A writer makes its event
            /// with `write`, which refuses a property that this read would
            /// leave out. It builds a checker for this one event: for many
            /// events, call `read_by`.
            pub fn read(
                name: &str,
                args: ::serde_json::Value,
            ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
                let args = ::weir_instance::read(SCHEMA, name, args)?;
                Event::typed(name, args)
            }
            /// `read`, by the checker of `name` that `checkers` hold.
            pub fn read_by(
                name: &str,
                args: ::serde_json::Value,
                checkers: &(impl ::weir_instance::Checkers + ?Sized),
            ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
                let args = checkers.checker(name)?.read(args)?;
                Event::typed(name, args)
            }
            /// Makes the event of `name`, which a tool means to write, from
            /// its arguments. It refuses a property that the event's version
            /// lacks, at any depth, naming the place of each, and then what
            /// the check refuses. It writes nothing. It builds a checker for
            /// this one event: for many events, call `write_by`.
            pub fn write(
                name: &str,
                args: ::serde_json::Value,
            ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
                ::weir_instance::write(SCHEMA, name, &args)?;
                Event::typed(name, args)
            }
            /// `write`, by the checker of `name` that `checkers` hold.
            pub fn write_by(
                name: &str,
                args: ::serde_json::Value,
                checkers: &(impl ::weir_instance::Checkers + ?Sized),
            ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
                checkers.checker(name)?.write(&args)?;
                Event::typed(name, args)
            }
            /// The event of `name` from arguments that its version takes.
            fn typed(
                name: &str,
                args: ::serde_json::Value,
            ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
                let unread = || ::weir_instance::Refused::Unread {
                    name: name.to_string(),
                };
                match name {
                    #(#reads,)*
                    _ => Err(::weir_instance::Refused::Unknown {
                        name: name.to_string(),
                    }),
                }
            }
            /// LiveStore's input of the event, only once it passes its check.
            /// It builds a checker for this one event: for many events, call
            /// `input_by`.
            pub fn input(
                &self,
            ) -> ::std::result::Result<::livestore_schema::EventInput, ::weir_instance::Refused> {
                self.check()?;
                Ok(self.unchecked())
            }
            /// `input`, by the checker of the event's name that `checkers`
            /// hold.
            pub fn input_by(
                &self,
                checkers: &(impl ::weir_instance::Checkers + ?Sized),
            ) -> ::std::result::Result<::livestore_schema::EventInput, ::weir_instance::Refused> {
                self.check_by(checkers)?;
                Ok(self.unchecked())
            }
            /// LiveStore's input of the event, which passed its check.
            fn unchecked(&self) -> ::livestore_schema::EventInput {
                match self {
                    #(#inputs),*
                }
            }
        }
        impl ::std::cmp::PartialEq for Event {
            fn eq(&self, other: &Self) -> bool {
                self.name() == other.name() && self.args() == other.args()
            }
        }
        impl ::std::cmp::Eq for Event {}
        impl ::serde::Serialize for Event {
            fn serialize<S: ::serde::Serializer>(
                &self,
                serializer: S,
            ) -> ::std::result::Result<S::Ok, S::Error> {
                use ::serde::ser::SerializeStruct;
                let mut form = serializer.serialize_struct("Event", 2)?;
                form.serialize_field("name", self.name())?;
                form.serialize_field("args", &self.args())?;
                form.end()
            }
        }
        impl<'de> ::serde::Deserialize<'de> for Event {
            fn deserialize<D: ::serde::Deserializer<'de>>(
                deserializer: D,
            ) -> ::std::result::Result<Self, D::Error> {
                #[derive(::serde::Deserialize)]
                #[serde(deny_unknown_fields)]
                struct Form {
                    name: ::std::string::String,
                    args: ::serde_json::Value,
                }
                let form = Form::deserialize(deserializer)?;
                Event::read(&form.name, form.args).map_err(::serde::de::Error::custom)
            }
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
    crate::names::by_case(&mut definitions)
        .map_err(|error| GenerateError(format!("v{}: {error}", version.number)))?;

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
    if form == Form::Store {
        open_types(&mut file)?;
    }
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

/// Takes `deny_unknown_fields` out of the `serde` attribute of each struct
/// and each enum, and the attribute whole where nothing else is in it. So
/// LiveStore reads a pulled event into its type past a property that the
/// type lacks (a-reader-ignores-properties-its-pinned-set-lacks).
fn open_types(file: &mut syn::File) -> Result<(), GenerateError> {
    for item in &mut file.items {
        let attrs = match item {
            syn::Item::Struct(item) => &mut item.attrs,
            syn::Item::Enum(item) => &mut item.attrs,
            _ => continue,
        };
        let mut kept = Vec::new();
        for attr in attrs.drain(..) {
            if !attr.path().is_ident("serde") {
                kept.push(attr);
                continue;
            }
            let all = attr
                .parse_args_with(Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated)
                .map_err(|error| GenerateError(error.to_string()))?;
            let rest: Vec<&syn::Meta> = all
                .iter()
                .filter(|meta| !meta.path().is_ident("deny_unknown_fields"))
                .collect();
            if !rest.is_empty() {
                kept.push(syn::parse_quote!(#[serde(#(#rest),*)]));
            }
        }
        *attrs = kept;
    }
    Ok(())
}

/// `impl ::livestore_schema::SchemaType` for each type typify writes but
/// the events: a struct as `struct_` of its fields under their wire names,
/// an enum of text as `literals`, a tagged enum as `union` of its
/// variants' structs, and a newtype as its inner type. typify tags a union
/// whose objects hold beside the tag at most one property, the same in each,
/// by the tag and that property, and any other union by the tag alone. The
/// JSON of both is alike.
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
    let fields = |properties: &[StructProperty<TypeId>]| -> Vec<TokenStream> {
        properties
            .iter()
            .map(|property| {
                let wire = wire(property.rust_name(), property.json_name());
                let schema = field(property.type_id());
                quote!((#wire, #schema))
            })
            .collect()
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
                let fields = fields(item.get_properties());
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
                        let fields = match variant.details() {
                            VariantDetails::Unit => Vec::new(),
                            VariantDetails::Struct(properties) => fields(properties),
                            _ => return Err(unexpected(&name)),
                        };
                        members.push(tagged(tag, variant.json_name(), &fields));
                    }
                    quote!(::livestore_schema::value_schema::union([#(#members),*]))
                }
                Some(EnumTagType::Adjacent { tag, content }) => {
                    let mut members = Vec::new();
                    for variant in item.get_variants() {
                        let held = match variant.details() {
                            VariantDetails::Unit => None,
                            VariantDetails::Item(id) => Some(field(id)),
                            VariantDetails::Struct(properties) => {
                                let fields = fields(properties);
                                Some(
                                    quote!(::livestore_schema::value_schema::struct_([#(#fields),*])),
                                )
                            }
                            VariantDetails::Tuple(_) => return Err(unexpected(&name)),
                        };
                        let fields: Vec<TokenStream> = held
                            .map(|held| quote!((#content, #held)))
                            .into_iter()
                            .collect();
                        members.push(tagged(tag, variant.json_name(), &fields));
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

/// The schema of an object of a union: its `tag`, which holds `value`, and
/// its other `fields`.
fn tagged(tag: &str, value: &str, fields: &[TokenStream]) -> TokenStream {
    quote! {
        ::livestore_schema::value_schema::struct_([
            (#tag, ::livestore_schema::value_schema::literal(#value)),
            #(#fields),*
        ])
    }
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
