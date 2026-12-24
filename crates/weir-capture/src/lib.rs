//! The capture contract: what an adapter tells a host, and what a host does
//! with it, fixed once so that every host given the same lines writes the
//! same records
//! (two-hosts-given-the-same-lines-write-the-same-records).
//!
//! The crate holds an adapter's lines, offers, cursors and completions,
//! read and written as JSON Lines
//! (an-adapter-line-is-one-offer-cursor-or-completion); the import line,
//! the fourth line, which an import prints and a host's import operation
//! alone reads, never `take`
//! (an-import-is-written-by-the-import-operation-alone); the key rule
//! (one-event-has-one-key-everywhere); an adapter's declaration, its
//! configuration's schema, the store whose news runs it, and how a run is
//! started: its command line, and the number of the event of the news that
//! it is for
//! (a-channels-move-runs-each-source-that-reads-it-within-a-minute); the
//! sha256 content hash the built-in adapters key files by
//! (the-built-in-adapters-speak-the-contract-like-any-adapter); the cut of
//! an own excerpt (the-excerpt-cut-is-one-function); the capture's record,
//! `weir-capture/2`, in recutils
//! (records-are-recutils-at-rest-and-json-in-flight); `take`, the seven
//! steps a host takes lines in, through the inbox and the raw bank the
//! host hands it; and the report of a run, an intake or an import, written
//! and read as `weir-report/2`, the object a host prints last
//! (a-run-is-recorded-whole, weir-conform-holds-a-host-through-one-seam).
//!
//! Every function answers from its arguments alone: the machine's name, the
//! taken-at time, the limit and the raw place are the caller's to hand in,
//! and every write is one the caller's inbox or bank makes
//! (no-crate-keeps-state-or-outlives-its-call).

pub mod capture;
pub mod cut;
pub mod declaration;
pub mod hash;
pub mod import;
pub mod key;
pub mod line;
pub mod rec;
pub mod take;

pub use capture::{CameIn, Capture};
pub use cut::{closing_line, cut, Cut, LeftOut, SMALLEST_LIMIT};
pub use declaration::{
    check_config, read_declarations, ConfigError, ConfigFailure, Declaration, DeclarationError,
    Invocation,
};
pub use hash::{content_hash, content_hash_reader};
pub use import::{
    read_import_line, ImportLine, ImportLineCapture, ImportLineMove, ImportLineSignal,
};
pub use key::{Key, KeyError, SignalId};
pub use line::{
    read_line, Completion, Excerpt, Failure, Line, Malformed, Nature, NotTaken, Offer, Wait,
};
pub use rec::{RecError, Record};
pub use take::{
    read_report, take, Bank, Inbox, OwnSignal, RawFile, Refusal, Refused, Report, ReportError,
    RuleMove, RuleOutcome, RuleWait, Take, TakeError, Taken, Wrote, REPORT_FORMAT,
};
pub use weir_policy::{Facts, Soaks};

#[cfg(test)]
mod tests;
