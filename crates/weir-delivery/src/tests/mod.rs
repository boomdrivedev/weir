//! The crate's tests of its logic, as units: each starts no process, no
//! git and no network (logic-is-tested-as-units-and-few-tests-run-the-binary).

mod confirm;
mod deliver;
mod delivery;
mod json;
mod pending;
mod properties;
mod prune;
mod read_after;
mod rec;
mod record;
mod text;
mod upgrade;
