//! A store's history judged against the ledger's head at its opening: the
//! judge as one property test, the store's head, the opening's judge of a
//! store restored from a backup of its folder, the loss entry of a store
//! with no backend, the proof that holds a synced store's sync, and the
//! store's health while its proof waits or once it refused the restore
//! (restored-histories, store-sync-health,
//! a-restored-history-syncs-only-once-the-ledgers-head-extends-it,
//! a-rule-over-every-input-is-one-property-test).

mod head;
mod health;
mod judge;
mod loss;
mod opening;
mod proof;
