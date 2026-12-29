//! The check of an event against its store as the cloud speaks it, made
//! before LiveStore takes the event: each check that the store's object
//! makes of a push and that a host can make, in the object's order, so
//! that a fault is refused at the commit on the host and never waits on
//! the copy as a refused push
//! (a-refused-push-waits-on-its-copy-and-is-shown). Beside those it looks
//! for a secret and a path of the computer in each text and each key of the
//! event, and asks the tool's own check last
//! (a-pattern-lives-in-code-that-agents-call,
//! no-tool-repeats-a-secret-or-a-private-name).
//!
//! An event passes where its one message of the sync is within the cap,
//! where its name is one of the event names that the cloud speaks, where it
//! holds no secret, and no path but in a field that its tool names for one or
//! for words that somebody wrote for others ([`Fields`]), where the store's
//! check takes its arguments
//! (weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store,
//! every-pushed-event-is-checked-against-its-schema-version), where an
//! event that names its maker names the store's principal
//! (an-event-that-names-its-maker-is-pushed-by-its-maker), and where the
//! tool's own check takes it ([`OwnCheck`]). The check reads nothing but its
//! inputs and fetches nothing. An open store holds the checker of each event
//! kind that it met, built at the kind's first use ([`HeldCheckers`]), so
//! what a commit builds rests on the kinds of its events and never on their
//! number.
//!
//! No event reaches a store by another way. A tool commits through its
//! [`OpenStore`], through its queues or on the resident's socket, and each
//! of them takes the check. A program that opens a store, commits and reads
//! builds:
//!
//! ```no_run
//! use livestore::live_queries::DbQueryDef;
//! use livestore_schema::EventInput;
//! use weir_resident::store::OpenStore;
//!
//! async fn writes(store: &OpenStore, event: EventInput, rows: DbQueryDef<i64>) {
//!     store.commit(vec![event]).await.expect("the event passes");
//!     let _watch = store.watch(rows);
//!     let _tables = store.tables();
//!     let _log = store.log();
//! }
//! ```
//!
//! With LiveStore's own store it does not build, since that commits
//! unchecked:
//!
//! ```compile_fail
//! use livestore::live_queries::DbQueryDef;
//! use livestore_schema::EventInput;
//! use weir_resident::store::OpenStore;
//!
//! async fn writes(store: &OpenStore, event: EventInput, rows: DbQueryDef<i64>) {
//!     store.commit(vec![event]).await.expect("the event passes");
//!     let _watch = store.watch(rows);
//!     let _tables = store.tables();
//!     let _log = store.log();
//!     let _live = store.store();
//! }
//! ```
//!
//! Nor with LiveStore's leader, which takes a push:
//!
//! ```compile_fail
//! use livestore::live_queries::DbQueryDef;
//! use livestore_schema::EventInput;
//! use weir_resident::store::OpenStore;
//!
//! async fn writes(store: &OpenStore, event: EventInput, rows: DbQueryDef<i64>) {
//!     store.commit(vec![event]).await.expect("the event passes");
//!     let _watch = store.watch(rows);
//!     let _tables = store.tables();
//!     let _log = store.log();
//!     let _leader = store.leader();
//! }
//! ```
//!
//! Nor with the name of weir's own checked events:
//!
//! ```compile_fail
//! use livestore::live_queries::DbQueryDef;
//! use livestore_schema::EventInput;
//! use weir_resident::check::CheckedEvents;
//! use weir_resident::store::OpenStore;
//!
//! async fn writes(store: &OpenStore, event: EventInput, rows: DbQueryDef<i64>) {
//!     store.commit(vec![event]).await.expect("the event passes");
//!     let _watch = store.watch(rows);
//!     let _tables = store.tables();
//!     let _log = store.log();
//! }
//! ```
//!
//! Nor with a query of its own, whose call would get LiveStore's store:
//!
//! ```compile_fail
//! use livestore::live_queries::DbQueryDef;
//! use livestore_schema::EventInput;
//! use weir_resident::store::OpenStore;
//!
//! async fn writes<Q: livestore::Queryable + Send + 'static>(store: &OpenStore, event: EventInput, rows: Q) {
//!     store.commit(vec![event]).await.expect("the event passes");
//!     let _watch = store.watch(rows);
//!     let _tables = store.tables();
//!     let _log = store.log();
//! }
//! ```

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};

use livestore_schema::EventInput;
use livestore_sync_cf::transport::{
    GlobalEvent, PageInfo, PullItem, PullResponse, SyncMetadata, WireOption,
};
use livestore_sync_cf::MAX_TRANSPORT_PAYLOAD_BYTES;
use serde_json::Value;
use weir_instance::{Checker, Checkers, Refused};
use weir_words::{Held, SecretForm, INSTEAD_OF_A_MIXED_RUN};

use crate::store::{OpenStore, SESSION};

/// A time in the form in which sync-cf stores when it took an event: 24
/// characters, as JavaScript's `toISOString` writes a time.
const CREATED_AT: &str = "2026-01-01T00:00:00.000Z";

/// A backend id of 21 characters, the length of the nanoid that sync-cf's
/// object makes.
const BACKEND_ID: &str = "000000000000000000000";

/// What the cloud's longer encoding of a pull's answer writes in the
/// metadata's Option, beyond what livestore-sync-cf's wire types write.
const OPTION_ID: &str = r#""_id":"Option","#;

/// A store as the cloud speaks it, which a tool gives beside its store's
/// schema: the names of the events that the cloud speaks, the store's
/// builder of the checker of an event's version, and the field of each event
/// that names its maker. A tool writes it as one `const` beside its generated
/// module
/// (weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store).
#[derive(Clone, Copy, Debug)]
pub struct Spoken {
    /// The name `v<N>.<Name>` of each event that the cloud speaks: the
    /// `NAMES` of the Rust that `weir schema gen` writes, which the
    /// tool's gate holds to the cloud's pin
    /// (each-tool-offers-only-schema-versions-the-cloud-speaks).
    pub names: &'static [&'static str],
    /// The store's builder of the checker of an event by its name: the
    /// `checker` of the Rust that `weir schema gen` writes. The open store
    /// calls it once for each event kind and holds what it gives
    /// ([`OpenStore::checkers`]).
    pub checker: fn(&str) -> Result<Checker, Refused>,
    /// Each event that names its maker, by its full name `v<N>.<Name>`,
    /// with the field that names the maker, as the cloud names them for the
    /// store (an-event-that-names-its-maker-is-pushed-by-its-maker). A field
    /// within a field is both names with a dot between, such as
    /// `writtenBy.host`, and an event that lacks either names no maker.
    pub makers: &'static [(&'static str, &'static str)],
}

/// The checkers that one reader or one open store holds, each built at the
/// first use of its event kind and held for each later one. It holds nothing
/// for a name whose checker is refused, so names that a caller makes up do
/// not make it grow. A clone shares what is held.
///
/// An open store makes its own and gives it with [`OpenStore::checkers`]. A
/// reader of many events that has no open store makes one for its read, and
/// lets it go after, never as a static
/// (no-crate-keeps-state-or-outlives-its-call).
#[derive(Clone)]
pub struct HeldCheckers {
    build: fn(&str) -> Result<Checker, Refused>,
    held: Arc<Mutex<BTreeMap<String, Arc<Checker>>>>,
}

impl HeldCheckers {
    /// Holds no checker yet, and builds each by `build`, the `checker` of the
    /// Rust that `weir schema gen` writes for a store.
    pub fn new(build: fn(&str) -> Result<Checker, Refused>) -> HeldCheckers {
        HeldCheckers {
            build,
            held: Arc::default(),
        }
    }

    /// The names whose checkers it holds.
    fn names(&self) -> Vec<String> {
        let held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        held.keys().cloned().collect()
    }
}

impl fmt::Debug for HeldCheckers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("HeldCheckers").field(&self.names()).finish()
    }
}

impl Checkers for HeldCheckers {
    /// The checker of `name`, built here where none is held. It builds under
    /// the lock, so a kind that many threads meet first is built once.
    fn checker(&self, name: &str) -> Result<Arc<Checker>, Refused> {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(checker) = held.get(name) {
            return Ok(checker.clone());
        }
        let checker = Arc::new((self.build)(name)?);
        held.insert(name.to_string(), checker.clone());
        Ok(checker)
    }
}

/// What a tool says of the fields of its events at a store's opening. Each
/// field is an event by its full name `v<N>.<Name>` with a JSON Pointer
/// into its arguments, in which `*` stands for one item of a list or one
/// value of a map. A key of an object counts as in the object's own field.
/// There are four kinds of field to name: for a path, for an identifier, for a
/// name out of a repository, and for words that somebody wrote for others. The
/// default says nothing: no field may hold a path, each is held to every form
/// of secret, no folder is known, and there is no check but weir's.
#[derive(Clone, Default)]
pub struct Fields {
    /// The fields that may hold a path of the computer, for a store that
    /// never syncs: an opening that names one and gives a way to sync is
    /// refused, also where `written` names the field too.
    pub paths: &'static [(&'static str, &'static str)],
    /// The fields that hold an identifier, such as a key, a digest, a
    /// signature or a long name with a digit, as a test's can be. A mixed run
    /// there is no secret, and a digest or a signature in base64 is no path,
    /// though it can open with a slash. A value that is as a whole such base64,
    /// of 43 characters or more, holds no issuer's token either: by chance
    /// `AKIA`, `ASIA` or `AIza` can stand behind a slash or a plus in it. A real
    /// key that opens so is shorter, and every other issuer's prefix has a
    /// character that standard base64 has not. Every other form of secret and
    /// every path is refused there too.
    pub identifiers: &'static [(&'static str, &'static str)],
    /// The fields that hold a name out of a repository: a check, a task, a
    /// step, a test, a branch or a file in it. A path there is only what
    /// `weir_words::name_holds_path` finds, so `//home/web:test` is none, and
    /// one of `folders` counts as `weir_words::name_holds_folder` says. A mixed run is no secret, as
    /// in an identifier, and every other form of secret is refused. A field that
    /// `identifiers` names too is read as one of these. A tool cleans such a
    /// name with `weir_words::clean_name`.
    pub repository_names: &'static [(&'static str, &'static str)],
    /// The fields that hold words that a person or an agent wrote for others,
    /// such as a brief or a note, in a store that syncs too. Any path may stand
    /// there, one of `folders` too, and weir keeps the words as they came
    /// (each-stage-gets-the-brief-whole-as-its-caller-wrote-it). Every form of
    /// secret is refused there, whatever other list names the field, but a mixed
    /// run whose parts are plain words, numbers and times passes, as
    /// `weir_words::first_secret_in_written` says. What a tool writes by itself
    /// does not belong here, such as an error, a command's output or a title
    /// that it made: weir cannot tell the two apart, and a path in this field
    /// leaves the computer with a sync. A tool that holds secrets of its own
    /// keeps looking for them here in its [`OwnCheck`], since weir's check knows
    /// a secret by its form alone and has no list of them.
    pub written: &'static [(&'static str, &'static str)],
    /// The folders of the computer that the tool knows at the opening, such as
    /// its user's home, by their absolute paths. An event that holds one is
    /// refused wherever it stands in a text or a key, but in a field of
    /// `paths` or of `written`. A folder of a single name, such as `/root`,
    /// counts only as a whole, as `weir_words::holds_folder` says. A tool
    /// names the same folders to `weir_words::clean`, and looks for one that
    /// it learns of later in its own check.
    pub folders: Vec<String>,
    /// The tool's own check, or none.
    pub own: Option<Arc<dyn OwnCheck>>,
}

impl fmt::Debug for Fields {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Fields")
            .field("paths", &self.paths)
            .field("identifiers", &self.identifiers)
            .field("repository_names", &self.repository_names)
            .field("written", &self.written)
            .finish_non_exhaustive()
    }
}

/// The fewest characters of a digest or a signature in base64, its padding
/// left out: those of a SHA-256.
const DIGEST: usize = 43;

/// Whether `text`, of a field that holds an identifier, holds a path beside
/// its base64: a digest's, a key's or a signature's own word, and each line of
/// an armored block, whose last line is short.
fn holds_path_beside_base64(text: &str) -> bool {
    let mut armored = false;
    text.lines().any(|line| {
        if line.starts_with("-----") {
            armored = line.starts_with("-----BEGIN ");
        } else if armored && of_base64(line) {
            return false;
        }
        line.split_whitespace()
            .any(|word| !is_base64(word) && weir_words::holds(word, Held::Path))
    })
}

/// Whether `word` is of base64's characters alone, and opens with no folder of
/// a computer's root.
fn of_base64(word: &str) -> bool {
    !weir_words::opens_at_a_root(word)
        && word
            .trim_end_matches('=')
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"+/".contains(&byte))
}

/// Whether `word` is a digest, a key or a signature in base64: long, of
/// base64's characters alone, with a small letter, a capital and a digit.
fn is_base64(word: &str) -> bool {
    word.trim_end_matches('=').len() >= DIGEST
        && of_base64(word)
        && word.bytes().any(|byte| byte.is_ascii_uppercase())
        && word.bytes().any(|byte| byte.is_ascii_lowercase())
        && word.bytes().any(|byte| byte.is_ascii_digit())
}

/// A tool's own check of an event, which weir asks of each event that passed
/// all of weir's, before a store takes any event of the commit. It can keep
/// state behind its `&self`, such as a live secret that the tool looks for.
pub trait OwnCheck: Send + Sync {
    /// Takes the event `name` with `args`, or says what is wrong with it.
    fn check(&self, name: &str, args: &Value) -> Result<(), Fault>;
}

/// What a tool's own check refuses an event for. Both are words that the
/// program fixes, so no value of an event can get into a refusal
/// (no-record-of-weirs-holds-a-secret).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fault {
    /// The field, as a JSON Pointer into the arguments.
    pub field: &'static str,
    /// What is wrong with it, as words that go on from the field.
    pub why: &'static str,
}

/// The roots of the event that records a restored history's loss, each a
/// digest in base64, which can look like a mixed run
/// (weir-alone-spells-a-restored-historys-loss-entry).
const ROOTS: [&str; 2] = ["/restored/root", "/ledger/root"];

/// Why an event does not fit its store as the cloud speaks it. Its text
/// and its debug form hold names, places, keywords, sizes, and the field,
/// the line and the form of a secret alone, never an argument's value, since a
/// value may hold a token (no-record-of-weirs-holds-a-secret). A field is a JSON
/// Pointer into the arguments, and a key that is refused, or that holds a
/// secret, a path of the computer or a folder that the tool names on the way to
/// the field, gives its object's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unfit {
    /// The one message of the sync that would carry the event alone is past
    /// the cap on a message.
    Oversize {
        /// The message's size in bytes.
        size: usize,
        /// The cap, livestore-sync-cf's `MAX_TRANSPORT_PAYLOAD_BYTES`.
        most: usize,
    },
    /// The event's name is none of the event names that the cloud speaks
    /// for the store.
    Unspoken,
    /// The event's name is none of the event names that the cloud speaks for
    /// the store, and the other store of the tool's queues speaks it.
    OtherStore {
        /// The id of the store that speaks it.
        store: String,
    },
    /// A text or a key in the field holds a secret.
    Secret {
        /// The field.
        field: String,
        /// The line on which the first secret opens, counted from 1 in the
        /// text or the key that holds it.
        line: usize,
        /// The form of the secret on that line.
        form: SecretForm,
        /// Whether somebody wrote the field's words for others, so that the
        /// refusal of a mixed run says what to write in its place.
        written: bool,
    },
    /// A text or a key in the field holds a path of the computer.
    Path {
        /// The field.
        field: String,
    },
    /// The store's check refuses the event's arguments, as it refuses them.
    Schema(Refused),
    /// The field that names the event's maker holds no text equal to the
    /// store's principal.
    Maker {
        /// The field, as [`Spoken::makers`] names it.
        field: String,
    },
    /// The tool's own check refuses the event.
    Own {
        /// The field.
        field: &'static str,
        /// What is wrong with it.
        why: &'static str,
    },
}

impl fmt::Display for Unfit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unfit::Oversize { size, most } => write!(
                f,
                "its one message of the sync would be {size} bytes, past the cap of {most} bytes"
            ),
            Unfit::Unspoken => f.write_str(
                "its name is none of the event names that the cloud speaks for the store",
            ),
            Unfit::OtherStore { store } => write!(
                f,
                "its name is none of the event names that the cloud speaks for this store, and the store `{store}` speaks it"
            ),
            Unfit::Secret {
                field,
                line,
                form,
                written,
            } => {
                write!(
                    f,
                    "holds a secret in its field `{field}`, on line {line}: {form}"
                )?;
                if *written && *form == SecretForm::MixedRun {
                    write!(f, "; {INSTEAD_OF_A_MIXED_RUN}")?;
                }
                Ok(())
            }
            Unfit::Path { field } => {
                write!(f, "holds a path of the computer in its field `{field}`")
            }
            Unfit::Schema(refused) => write!(f, "{refused}"),
            Unfit::Maker { field } => write!(
                f,
                "its field `{field}`, which names its maker, does not name the store's principal"
            ),
            Unfit::Own { field, why } => write!(f, "its field `{field}` {why}"),
        }
    }
}

impl std::error::Error for Unfit {}

/// Checks the event `name` with `args` of the store's client `client_id`
/// against the store as the cloud speaks it, `spoken`, and what its tool says
/// of its fields, `fields`, with `principal`, the principal that the store
/// syncs as, the host that `host.toml` attaches or the principal that its
/// tool gives, or none for a store with no backend. `lost` is the name of the
/// event that records a restored history's loss, where the tool names one:
/// weir spells its two roots, so it knows them for identifiers. It gives the
/// first failure of these, among which those of the store's object keep the
/// object's order:
///
/// 1. the size of the one pull answer of sync-cf that would carry the
///    event alone, within livestore-sync-cf's `MAX_TRANSPORT_PAYLOAD_BYTES`;
/// 2. the name, which must be one of `spoken.names`;
/// 3. each text and each key of the arguments, in their order, which must
///    hold no secret and then no path of the computer, by the patterns of
///    [`weir_words::find`] or of the form that `fields` gives the field, and
///    by the folders of `fields`. In a field of `fields.written` only a secret
///    is looked for, by [`weir_words::first_secret_in_written`]. A refusal for
///    a secret names its line and its form. This comes before the arguments'
///    own check, whose refusal gives a place by its keys;
/// 4. the arguments, which the checker of `spoken.checker` must take;
/// 5. where the store has a principal and `spoken.makers` names the
///    event, the field that names its maker, which must be text equal to
///    the principal. A store with no principal checks no maker: nothing
///    that it holds is pushed while it has no backend;
/// 6. the tool's own check.
///
/// It is the check of one event, and builds the one checker that it needs. An
/// open store checks its commits by the checkers that it holds.
pub fn check(
    spoken: &Spoken,
    fields: &Fields,
    lost: Option<&str>,
    client_id: &str,
    principal: Option<&str>,
    name: &str,
    args: &Value,
) -> Result<(), Unfit> {
    Against {
        spoken,
        checkers: &HeldCheckers::new(spoken.checker),
        fields,
        lost,
        client_id,
        principal,
    }
    .fits(name, args)
}

/// What an event is checked against, each part as [`check`] says of it, with
/// the holder that gives the checker of the event's name.
pub(crate) struct Against<'a> {
    pub(crate) spoken: &'a Spoken,
    pub(crate) checkers: &'a HeldCheckers,
    pub(crate) fields: &'a Fields,
    pub(crate) lost: Option<&'a str>,
    pub(crate) client_id: &'a str,
    pub(crate) principal: Option<&'a str>,
}

impl Against<'_> {
    /// Checks the event `name` with `args`, as [`check`] does.
    pub(crate) fn fits(&self, name: &str, args: &Value) -> Result<(), Unfit> {
        let Against {
            spoken,
            checkers,
            fields,
            lost,
            client_id,
            principal,
        } = *self;
        let size = size(client_id, name, args);
        if size > MAX_TRANSPORT_PAYLOAD_BYTES {
            return Err(Unfit::Oversize {
                size,
                most: MAX_TRANSPORT_PAYLOAD_BYTES,
            });
        }
        if !spoken.names.contains(&name) {
            return Err(Unfit::Unspoken);
        }
        let search = Search {
            name,
            fields,
            roots: if lost == Some(name) { &ROOTS } else { &[] },
        };
        search.value(args, &mut String::new())?;
        checkers
            .checker(name)
            .and_then(|checker| checker.check(args))
            .map_err(|refused| Unfit::Schema(shown(refused, &fields.folders)))?;
        let maker = spoken
            .makers
            .iter()
            .find(|(event, _)| *event == name)
            .map(|(_, field)| *field);
        if let (Some(principal), Some(field)) = (principal, maker) {
            let named = field
                .split('.')
                .try_fold(args, |within, name| within.get(name))
                .and_then(Value::as_str);
            if named != Some(principal) {
                return Err(Unfit::Maker {
                    field: field.to_string(),
                });
            }
        }
        if let Some(own) = &fields.own {
            own.check(name, args)
                .map_err(|Fault { field, why }| Unfit::Own { field, why })?;
        }
        Ok(())
    }
}

/// `refused` with each of its places as a refusal can show it, where the tool
/// knows `folders`.
fn shown(refused: Refused, folders: &[String]) -> Refused {
    let place = |at: &str| weir_words::shown_place(at, folders).to_string();
    match refused {
        Refused::Failed { name, mut failures } => {
            for failure in &mut failures {
                failure.at = place(&failure.at);
            }
            failures.sort();
            failures.dedup();
            Refused::Failed { name, failures }
        }
        Refused::Lacking { name, fields } => {
            let mut fields: Vec<String> = fields.iter().map(|at| place(at)).collect();
            fields.sort();
            fields.dedup();
            Refused::Lacking { name, fields }
        }
        other => other,
    }
}

/// The search of one event for a secret and a path of the computer.
struct Search<'a> {
    /// The event's name.
    name: &'a str,
    fields: &'a Fields,
    /// The fields that weir itself knows for identifiers.
    roots: &'a [&'a str],
}

impl Search<'_> {
    /// Looks at each text and each key of `value`, the field `at`, in their
    /// order. `at` is as it was once this returns with nothing found.
    fn value(&self, value: &Value, at: &mut String) -> Result<(), Unfit> {
        match value {
            Value::String(text) => self.text(text, at),
            Value::Array(items) => {
                for (place, item) in items.iter().enumerate() {
                    self.within(item, at, &place.to_string())?;
                }
                Ok(())
            }
            Value::Object(fields) => {
                for (key, value) in fields {
                    // Before its value, so that no field names a key that is
                    // refused.
                    self.text(key, at)?;
                    self.within(value, at, &key.replace('~', "~0").replace('/', "~1"))?;
                }
                Ok(())
            }
            Value::Null | Value::Bool(_) | Value::Number(_) => Ok(()),
        }
    }

    /// Looks at `value`, the part `part` of the field `at`.
    fn within(&self, value: &Value, at: &mut String, part: &str) -> Result<(), Unfit> {
        let of = at.len();
        at.push('/');
        at.push_str(part);
        self.value(value, at)?;
        at.truncate(of);
        Ok(())
    }

    /// Looks at one text or one key of the field `at`.
    fn text(&self, text: &str, at: &str) -> Result<(), Unfit> {
        // Written words decide alone: no exception of another list counts there.
        let written = self.names(self.fields.written, at);
        let identifier =
            !written && (self.roots.contains(&at) || self.names(self.fields.identifiers, at));
        let repository_name = !written && self.names(self.fields.repository_names, at);
        let long_base64 = identifier && !repository_name && is_base64(text);
        let forms = [
            (SecretForm::PrivateKey, !long_base64),
            (SecretForm::Token, !long_base64),
            (SecretForm::MixedRun, !identifier && !repository_name),
        ];
        let forms: Vec<SecretForm> = forms
            .into_iter()
            .filter_map(|(form, counts)| counts.then_some(form))
            .collect();
        let found = if written {
            weir_words::first_secret_in_written(text)
        } else {
            weir_words::first_secret(text, &forms)
        };
        if let Some((line, form)) = found {
            return Err(Unfit::Secret {
                field: weir_words::shown_place(at, &self.fields.folders).to_string(),
                line,
                form,
                written,
            });
        }
        if written {
            return Ok(());
        }
        let path = if repository_name {
            weir_words::name_holds_path(text)
        } else if identifier {
            holds_path_beside_base64(text)
        } else {
            weir_words::holds(text, Held::Path)
        };
        let holds_folder = if repository_name {
            weir_words::name_holds_folder
        } else {
            weir_words::holds_folder
        };
        let mut folders = self.fields.folders.iter();
        let path = path || folders.any(|folder| holds_folder(text, folder));
        if path && !self.names(self.fields.paths, at) {
            return Err(Unfit::Path {
                field: weir_words::shown_place(at, &self.fields.folders).to_string(),
            });
        }
        Ok(())
    }

    /// Whether `fields` name the event's field `at`.
    fn names(&self, fields: &[(&str, &str)], at: &str) -> bool {
        fields
            .iter()
            .any(|(event, field)| *event == self.name && is_of(field, at))
    }
}

/// Whether the pointer `field`, in which `*` stands for any one part, names
/// the field `at`.
fn is_of(field: &str, at: &str) -> bool {
    let (mut parts, mut held) = (field.split('/'), at.split('/'));
    loop {
        match (parts.next(), held.next()) {
            (None, None) => return true,
            (Some(part), Some(of)) if part == "*" || part == of => {}
            _ => return false,
        }
    }
}

/// The first event of a commit that does not fit the store as the cloud
/// speaks it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Misfit {
    /// The event's place in the commit, counted from 1.
    pub(crate) at: usize,
    /// The event's name.
    pub(crate) event: String,
    /// Why the event does not fit.
    pub(crate) why: Unfit,
}

/// An event as a commit is given it: LiveStore's input, or a caller's name
/// and arguments.
pub(crate) trait Given {
    /// Its full name.
    fn name(&self) -> &str;
    /// Its arguments.
    fn args(&self) -> &Value;
}

impl Given for EventInput {
    fn name(&self) -> &str {
        EventInput::name(self)
    }

    fn args(&self) -> &Value {
        EventInput::args(self)
    }
}

impl Given for (String, Value) {
    fn name(&self) -> &str {
        &self.0
    }

    fn args(&self) -> &Value {
        &self.1
    }
}

/// The events of one commit, each of which passed the check for the store
/// that this holds. Only [`CheckedEvents::of`] makes it, and each write of
/// this crate that reaches LiveStore takes its events from one, so none
/// passes the check by
/// (weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store).
pub(crate) struct CheckedEvents<'a, E> {
    store: &'a OpenStore,
    events: Vec<E>,
}

impl<'a, E: Given> CheckedEvents<'a, E> {
    /// Checks each of `events` in order for `store`, and gives them, or the
    /// first that fails.
    pub(crate) fn of(store: &'a OpenStore, events: Vec<E>) -> Result<CheckedEvents<'a, E>, Misfit> {
        for (at, event) in events.iter().enumerate() {
            store
                .fits(event.name(), event.args())
                .map_err(|why| Misfit {
                    at: at + 1,
                    event: event.name().to_string(),
                    why,
                })?;
        }
        Ok(CheckedEvents { store, events })
    }

    /// The store that they passed for.
    pub(crate) fn store(&self) -> &'a OpenStore {
        self.store
    }

    /// The events, in order.
    pub(crate) fn events(&self) -> &[E] {
        &self.events
    }

    /// The events, in order, for the one write of them.
    pub(crate) fn into_events(self) -> Vec<E> {
        self.events
    }
}

/// The bytes of the one pull answer of sync-cf that would carry the event
/// alone, as livestore-sync-cf's wire types write it, with the bytes of
/// the `_id` that the cloud's longer encoding adds to the metadata's
/// Option. Each part that LiveStore or the cloud fills in later is at its
/// longest: the event's numbers, the time the cloud took it and the
/// backend's id. So the size is never less than either of the cloud's
/// measures of the message.
pub(crate) fn size(client_id: &str, name: &str, args: &Value) -> usize {
    let answer = PullResponse {
        batch: vec![PullItem {
            event_encoded: GlobalEvent {
                name: name.to_string(),
                args: args.clone(),
                seq_num: i64::MAX,
                parent_seq_num: i64::MAX,
                client_id: client_id.to_string(),
                session_id: SESSION.to_string(),
            },
            metadata: WireOption::Some {
                value: SyncMetadata::SyncMetadata {
                    created_at: CREATED_AT.to_string(),
                },
            },
        }],
        page_info: PageInfo::NoMore,
        backend_id: BACKEND_ID.to_string(),
    };
    let written = serde_json::to_vec(&answer).expect("a pull answer writes as JSON");
    written.len() + OPTION_ID.len()
}
