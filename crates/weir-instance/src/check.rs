//! The checker of one file, built from the files that it is given and held
//! by its caller, and the check of one value, which builds a checker at each
//! call (no-crate-keeps-state-or-outlives-its-call).

use std::fmt;
use std::sync::Arc;

use serde_json::Value;

/// One version of a schema, as the generated Rust holds it: its number,
/// the text of its `shared.schema.json` where it has one, and the text of
/// each event's or body's file by its `<Name>`, each as the schema's
/// folder holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Version<'a> {
    /// The version's number, the `<N>` of its folder `v<N>`.
    pub number: u32,
    /// The text of the version's `shared.schema.json`, or none where the
    /// version has no shared definitions.
    pub shared: Option<&'a str>,
    /// Each event's or body's `<Name>` and the text of its file
    /// `<Name>.schema.json`.
    pub files: &'a [(&'a str, &'a str)],
}

/// One place where a value fails its file: the JSON Pointer of the place
/// in the value, empty for the value itself, and the keyword that failed
/// there.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Failure {
    /// The JSON Pointer of the place in the value. Where a key on the way
    /// holds a secret or a path of the computer, as `weir_words::find` finds
    /// one, it is the pointer of the object that has the key. The check knows
    /// no folder of the computer by name, so a key that holds one which no
    /// pattern finds, such as `-I/srv/ada/inc`, stands in the pointer. A caller
    /// that knows its folders cuts it with `weir_words::shown_place`.
    pub at: String,
    /// The keyword of the file that the value fails there.
    pub keyword: String,
}

/// Why a value is not of its version. Its text and its debug form hold
/// names, places and keywords alone, and no part of the value, since a
/// value may hold a token (no-record-of-weirs-holds-a-secret).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// The schema holds no event or body of the name `v<N>.<Name>`.
    Unknown {
        /// The name the value was held to.
        name: String,
    },
    /// The file of the name refuses the value.
    Failed {
        /// The name `v<N>.<Name>` of the file.
        name: String,
        /// Each place and keyword that fails, ordered by place and then
        /// keyword, each once.
        failures: Vec<Failure>,
    },
    /// A writer's value holds properties that the file of the name lacks.
    Lacking {
        /// The name `v<N>.<Name>` of the file.
        name: String,
        /// The JSON Pointer of each such property, ordered, each once. Where
        /// the property's own name holds a secret or a path of the computer,
        /// it is the pointer of its object.
        fields: Vec<String>,
    },
    /// The file of the name, or its version's shared definitions, is not
    /// JSON or does not build as JSON Schema.
    Unbuilt {
        /// The name `v<N>.<Name>` of the file.
        name: String,
        /// jsonschema's or serde_json's words on the file, never on the
        /// value.
        why: String,
    },
    /// The value passes its check, but its type does not read it: a fault
    /// of weir's generator, which gives no words of serde's, since they
    /// quote the value.
    Unread {
        /// The name `v<N>.<Name>` of the type.
        name: String,
    },
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refused::Unknown { name } => write!(f, "the schema holds no `{name}`"),
            Refused::Failed { name, failures } => {
                write!(f, "`{name}` is not of its schema: ")?;
                for (at, failure) in failures.iter().enumerate() {
                    if at > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{} fails `{}`", place(&failure.at), failure.keyword)?;
                }
                Ok(())
            }
            Refused::Lacking { name, fields } => {
                write!(f, "`{name}` has no such property: ")?;
                for (at, field) in fields.iter().enumerate() {
                    if at > 0 {
                        f.write_str(", ")?;
                    }
                    f.write_str(place(field))?;
                }
                Ok(())
            }
            Refused::Unbuilt { name, why } => {
                write!(f, "the schema of `{name}` does not build: {why}")
            }
            Refused::Unread { name } => write!(
                f,
                "`{name}` passes its check but its type does not read it, \
                 a fault of weir's generator"
            ),
        }
    }
}

impl std::error::Error for Refused {}

/// How a refusal names the JSON Pointer `at`.
fn place(at: &str) -> &str {
    if at.is_empty() {
        "its root"
    } else {
        at
    }
}

/// Holds `value` to the file that `name`, `v<N>.<Name>`, names among
/// `versions`: JSON Schema of draft 2020-12 with each format checked, and
/// each reference to `shared.schema.json` read from the version's own
/// shared definitions. It fetches nothing and keeps nothing: it builds a
/// checker for this one value. A caller with many values of a name holds
/// its [`Checker`], which [`checker`] gives.
pub fn check(versions: &[Version<'_>], name: &str, value: &Value) -> Result<(), Refused> {
    checker(versions, name)?.check(value)
}

/// The file of one name `v<N>.<Name>`, built once, which holds any number
/// of values to it and builds nothing more. [`checker`] gives it, and its
/// caller keeps it: it borrows nothing of the files that it was built from.
/// Each of its three calls answers as the function of that name does for one
/// value, a refusal's words among it.
pub struct Checker {
    /// The name `v<N>.<Name>`, which a refusal gives.
    pub(crate) name: String,
    /// The file.
    pub(crate) schema: Value,
    /// The version's shared definitions, where it has them.
    pub(crate) shared: Option<Value>,
    /// The two, built.
    validator: jsonschema::Validator,
}

impl fmt::Debug for Checker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Checker")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

impl Checker {
    /// Holds `value` to the file, as [`check`](crate::check) does.
    pub fn check(&self, value: &Value) -> Result<(), Refused> {
        let mut failures: Vec<Failure> = self
            .validator
            .iter_errors(value)
            .map(|error| Failure {
                at: weir_words::shown_place::<&str>(error.instance_path().as_str(), &[])
                    .to_string(),
                keyword: error.kind().keyword().to_string(),
            })
            .collect();
        if failures.is_empty() {
            return Ok(());
        }
        failures.sort();
        failures.dedup();
        Err(Refused::Failed {
            name: self.name.clone(),
            failures,
        })
    }
}

/// Who holds the checkers of a store's events, by their names. An event asks
/// for the checker of its own name, so that no caller hands it another
/// event's. weir-instance gives no holder, since a holder is state
/// (no-crate-keeps-state-or-outlives-its-call).
pub trait Checkers {
    /// The checker of `name`, `v<N>.<Name>`, or why there is none, as
    /// [`checker`] refuses it.
    fn checker(&self, name: &str) -> Result<Arc<Checker>, Refused>;
}

/// Builds the checker of the file that `name`, `v<N>.<Name>`, names among
/// `versions`. It refuses a name of no file, and a file that does not build,
/// as [`check`] refuses them. It fetches nothing and keeps nothing: the
/// checker is its caller's.
pub fn checker(versions: &[Version<'_>], name: &str) -> Result<Checker, Refused> {
    let unknown = || Refused::Unknown {
        name: name.to_string(),
    };
    let (number, event) = split(name).ok_or_else(unknown)?;
    let version = versions
        .iter()
        .find(|version| version.number == number)
        .ok_or_else(unknown)?;
    let text = version
        .files
        .iter()
        .find(|(file, _)| *file == event)
        .map(|(_, text)| *text)
        .ok_or_else(unknown)?;
    let unbuilt = |why: String| Refused::Unbuilt {
        name: name.to_string(),
        why,
    };
    let schema: Value =
        serde_json::from_str(text).map_err(|error| unbuilt(format!("its file: {error}")))?;
    let shared: Option<Value> = version
        .shared
        .map(serde_json::from_str)
        .transpose()
        .map_err(|error| unbuilt(format!("shared.schema.json: {error}")))?;
    let mut registry = jsonschema::Registry::new();
    if let Some(shared) = &shared {
        registry = registry
            .add(
                format!("json-schema:///v{number}/shared.schema.json"),
                shared.clone(),
            )
            .map_err(|error| unbuilt(format!("shared.schema.json: {error}")))?;
    }
    let registry = registry
        .prepare()
        .map_err(|error| unbuilt(error.to_string()))?;
    let validator = jsonschema::options()
        .with_draft(jsonschema::Draft::Draft202012)
        .should_validate_formats(true)
        .with_registry(&registry)
        .with_base_uri(format!("json-schema:///v{number}/{event}.schema.json"))
        .build(&schema)
        .map_err(|error| unbuilt(error.to_string()))?;
    Ok(Checker {
        name: name.to_string(),
        schema,
        shared,
        validator,
    })
}

/// The version's number and the `<Name>` of a name `v<N>.<Name>`, or none
/// where the name is not of that form.
fn split(name: &str) -> Option<(u32, &str)> {
    let (version, event) = name.strip_prefix('v')?.split_once('.')?;
    if version.is_empty() || !version.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    Some((version.parse().ok()?, event))
}
