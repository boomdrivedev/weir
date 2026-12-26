//! The check of a value against the file of its version, built at each
//! call from the files it is given (no-crate-keeps-state-or-outlives-its-call).

use std::fmt;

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
/// shared definitions. It fetches nothing, builds its validator at each
/// call and keeps nothing.
pub fn check(versions: &[Version<'_>], name: &str, value: &Value) -> Result<(), Refused> {
    build(versions, name)?.hold(name, value)
}

/// The file of one name, built: its schema, its version's shared
/// definitions where it has them, and the validator of the two.
pub(crate) struct Built {
    pub(crate) schema: Value,
    pub(crate) shared: Option<Value>,
    validator: jsonschema::Validator,
}

impl Built {
    /// Holds `value` to the file, which `name` names in a refusal.
    pub(crate) fn hold(&self, name: &str, value: &Value) -> Result<(), Refused> {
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
            name: name.to_string(),
            failures,
        })
    }
}

/// Finds the file that `name` names among `versions` and builds it.
pub(crate) fn build(versions: &[Version<'_>], name: &str) -> Result<Built, Refused> {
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
    Ok(Built {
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
