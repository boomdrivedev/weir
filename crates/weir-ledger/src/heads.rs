//! Each store's signed heads in the account's ledger, as the ledger holds
//! them under the copy's last head taken
//! (each-store-writes-its-signed-head-into-the-ledger,
//! each-account-has-one-ledger-of-its-keys-and-its-stores-heads).

use crate::events::v1;

/// A head event of the ledger, as its version's check read it.
#[derive(Debug, Clone)]
pub(crate) enum HeadEvent {
    /// A `v1.HeadWritten`: a store's head as the host that keeps it wrote
    /// it.
    Written(v1::HeadWritten),
    /// A `v1.HourlyHeadWritten`: a store's head as its object in the cloud
    /// wrote it.
    Hourly(v1::HourlyHeadWritten),
}
