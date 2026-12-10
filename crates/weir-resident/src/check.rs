//! The check of an event against its store as the cloud speaks it, made
//! before LiveStore takes the event: each check that the store's object
//! makes of a push and that a host can make, in the object's order, so
//! that a fault is refused at the commit on the host and never waits on
//! the copy as a refused push
//! (a-refused-push-waits-on-its-copy-and-is-shown).
//!
//! An event passes where its one message of the sync is within the cap,
//! where its name is of a version that the cloud speaks and that version's
//! check takes its arguments
//! (every-pushed-event-is-checked-against-its-schema-version), and where
//! an event that names its maker names the store's principal
//! (an-event-that-names-its-maker-is-pushed-by-its-maker). The check reads
//! nothing but its inputs, keeps nothing and fetches nothing.

use std::fmt;

use livestore_sync_cf::transport::{
    GlobalEvent, PageInfo, PullItem, PullResponse, SyncMetadata, WireOption,
};
use livestore_sync_cf::MAX_TRANSPORT_PAYLOAD_BYTES;
use serde_json::Value;
use weir_instance::Refused;

use crate::store::SESSION;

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
/// schema: the versions that the cloud speaks, the store's check of an
/// event against its version, and the field of each event that names its
/// maker. A tool writes it as one `const` beside its generated module.
#[derive(Clone, Copy, Debug)]
pub struct Spoken {
    /// Each version of the store's schema that the cloud speaks, which the
    /// tool's gate holds to the cloud's pin
    /// (each-tool-offers-only-schema-versions-the-cloud-speaks).
    pub versions: &'static [u32],
    /// The store's check of an event's arguments against its version: the
    /// `check` of the Rust that `weir schema gen` writes.
    pub check: fn(&str, &Value) -> Result<(), Refused>,
    /// Each event that names its maker, by its full name `v<N>.<Name>`,
    /// with the field that names the maker, as the cloud names them for the
    /// store (an-event-that-names-its-maker-is-pushed-by-its-maker).
    pub makers: &'static [(&'static str, &'static str)],
}

/// Why an event does not fit its store as the cloud speaks it. Its text
/// and its debug form hold names, places, keywords, sizes and the field
/// alone, never an argument's value, since a value may hold a token
/// (no-record-of-weirs-holds-a-secret).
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
    /// The event's name names no version that the cloud speaks.
    Unspoken {
        /// The version that the name names, or none where the name is no
        /// `v<N>.<Name>`.
        version: Option<u32>,
    },
    /// The store's check refuses the event's arguments, as it refuses them.
    Schema(Refused),
    /// The field that names the event's maker holds no text equal to the
    /// store's principal.
    Maker {
        /// The field's name.
        field: String,
    },
}

impl fmt::Display for Unfit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unfit::Oversize { size, most } => write!(
                f,
                "its one message of the sync would be {size} bytes, past the cap of {most} bytes"
            ),
            Unfit::Unspoken {
                version: Some(version),
            } => write!(
                f,
                "the cloud does not speak version {version} of the store's schema"
            ),
            Unfit::Unspoken { version: None } => write!(
                f,
                "its name is no `v<N>.<Name>`, so the cloud speaks no version that it names"
            ),
            Unfit::Schema(refused) => write!(f, "{refused}"),
            Unfit::Maker { field } => write!(
                f,
                "its field `{field}`, which names its maker, does not name the store's principal"
            ),
        }
    }
}

impl std::error::Error for Unfit {}

/// Checks the event `name` with `args` of the store's client `client_id`
/// against the store as the cloud speaks it, `spoken`, with `principal`,
/// the principal that the store syncs as, the host that `host.toml`
/// attaches or the principal that its tool gives, or none for a store with
/// no backend. It checks in the order of the store's object and gives the
/// first failure:
///
/// 1. the size of the one pull answer of sync-cf that would carry the
///    event alone, within livestore-sync-cf's `MAX_TRANSPORT_PAYLOAD_BYTES`;
/// 2. the name, `v<N>.<Name>` of a version in `spoken.versions`, and the
///    arguments, which `spoken.check` must take;
/// 3. where the store has a principal and `spoken.makers` names the
///    event, the field that names its maker, which must be text equal to
///    the principal. A store with no principal checks no maker: nothing
///    that it holds is pushed while it has no backend.
pub fn check(
    spoken: &Spoken,
    client_id: &str,
    principal: Option<&str>,
    name: &str,
    args: &Value,
) -> Result<(), Unfit> {
    let size = size(client_id, name, args);
    if size > MAX_TRANSPORT_PAYLOAD_BYTES {
        return Err(Unfit::Oversize {
            size,
            most: MAX_TRANSPORT_PAYLOAD_BYTES,
        });
    }
    let version = version_of(name);
    if !version.is_some_and(|version| spoken.versions.contains(&version)) {
        return Err(Unfit::Unspoken { version });
    }
    (spoken.check)(name, args).map_err(Unfit::Schema)?;
    let field = spoken
        .makers
        .iter()
        .find(|(event, _)| *event == name)
        .map(|(_, field)| *field);
    match (principal, field) {
        (Some(principal), Some(field))
            if args.get(field).and_then(Value::as_str) != Some(principal) =>
        {
            Err(Unfit::Maker {
                field: field.to_string(),
            })
        }
        _ => Ok(()),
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

/// The version `<N>` that `name` names as `v<N>.<Name>`: `<N>` a whole
/// number written with no leading zero, and `<Name>` not empty. None
/// where the name is not of that form.
fn version_of(name: &str) -> Option<u32> {
    let (number, event) = name.strip_prefix('v')?.split_once('.')?;
    let digits = !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit());
    let leading_zero = number.len() > 1 && number.starts_with('0');
    if !digits || leading_zero || event.is_empty() {
        return None;
    }
    number.parse().ok()
}
