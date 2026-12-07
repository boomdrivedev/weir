# Proposal

## Why

Two changes landed apart, and both wrap LiveStore's backend of a
store's sync and keep the cloud's refusal of its token.
`each-store-reports-its-sync-health` keeps the refusal in the store's
sync health, and its requirement says the health names it "until the
store opens again", for each failure that a later ask cannot get past.
`weir-resident-retries-what-can-pass`, now on main, keeps only the
cloud's typed refusal, and keeps it for an hour
(`a-stores-sync-keeps-the-clouds-refusal-of-its-token-for-an-hour@829ea74a901e`).
The merge of main into the health's bolt keeps the refusal in the
health's memory for the hour, and `store-sync-health` still says the
other thing.

## What Changes

- The store's health names the cloud's refusal of its token while the
  sync keeps it: from the refusal to the sync's first ask an hour or
  more after it, which drops it. A refusal of that ask takes its place.
  A token ask that fails in any other way is the health's last error
  alone.
- The watch on LiveStore's backend wraps the backend that the sync's
  retries give, so the health's last error is each failure as the
  leader meets it.

No other behaviour of weir changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `store-sync-health`: the health names the cloud's refusal of the
  store's token for the hour that the sync keeps it.

## Impact

- `crates/weir-resident`: `src/health.rs` keeps the refusal with its
  time, `src/sync.rs` keeps it there only for the cloud's typed
  refusal and wraps the retries' backend in the watch, and the test
  `src/tests/sync.rs`.
- A tool that takes weir-resident gets the change by taking weir's next
  revision; its calls do not change.
