//! The conformance pack: the cases every host, adapter and profile of the
//! family is held to, the same on every machine, with no source and
//! no network (every-profile-host-and-adapter-passes-the-pack,
//! every-pack-case-is-one-folder-under-its-shape-and-cites-what-it-exercises).
//!
//! The crate holds the pack's files, built in, read the same way as a
//! folder its caller names, one folder per case under each of the pack's
//! eight shapes; the index of the clause numbers of weir's statement that
//! the cases cite; the pack's check, which fails when a case cites a number
//! that names no clause or a counted clause is cited by no case; the
//! adapter checks an adapter's lines must pass and the meeting checks a
//! meeting adapter passes, with the adapter cases that fix their verdicts;
//! the host cases, read, and compared with the report a host prints and the
//! records at its branch's tip (weir-conform-holds-a-host-through-one-seam);
//! and the delivery cases, read, and run through a deliverer's store its
//! caller hands it, over the store's numbered events, a number in a case
//! read as a place in the store's order
//! (weir-delivery-alone-spells-a-deliverys-records,
//! a-reader-keeps-its-own-position).
//!
//! It runs no program and reads no repository: `weir conform` makes the
//! repository a host is run against, runs the host and reads the tip, and
//! hands what it found here to compare. Every function answers from its
//! arguments alone (no-crate-keeps-state-or-outlives-its-call).

pub mod adapter;
pub mod adapter_case;
pub mod check;
pub mod clauses;
pub mod compare;
pub mod delivery;
pub mod host;
pub mod pack;
pub mod tick;

pub use adapter::{check_lines, check_meeting_lines, Breach, Meetings, RawPlace};
pub use adapter_case::{
    read_adapter_case, AdapterCase, BuiltIn, BuiltInCase, ExpectedBreach, LinesCase,
};
pub use check::{check, satisfies, Checked, Fault};
pub use clauses::{read_index, Clause, Index, Section};
pub use compare::{compare_report, compare_tip, verdict, Machine};
pub use delivery::{
    conform_deliveries, read_delivery_case, run_delivery_case, Call, DeliveryCase,
    ExpectedDelivery, ExpectedReader, Outcome,
};
pub use host::{
    read_host_case, Expected, ExpectedRefusal, ExpectedRun, HostCase, Invocation, Offered, Step,
};
pub use pack::{Case, Pack, Shape};
pub use tick::{read_tick_case, run_tick_case, TickCase};

#[cfg(test)]
mod tests;
