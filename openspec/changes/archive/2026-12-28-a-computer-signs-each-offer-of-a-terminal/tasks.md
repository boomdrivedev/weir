# Tasks

One agent works these in order, after reading the proposal, the design and
the spec. A test takes its scenario's name in snake case. No code or test
names a tool of the family, and no file names a person, a private
repository, a drive or a computer.

Tests are written here and run on another computer: a task whose check is a
test is ticked once the test is written and the crate's lint, task 1.3,
builds it, and the last words say that its run is owed.

## 1. The signed offer in weir-attach

- [x] 1.1 `crates/weir-attach/src/statement.rs` checks an offer's fields and forms its bytes through `context` (design 2), `src/relay_offer.rs` holds `RelayOffer`, `SignedRelayOffer` and `relay_offer` (design 1), and `src/lib.rs` exports the three and lists the offer in the crate's doc. `src/tests/relay_offer.rs`, listed in `src/tests/mod.rs`, holds "An offer's field of no form" and "An offer of a host with no key for the file". True when `devenv shell -- sluice exec main -- moon run attach:test-files -- tests::relay_offer::an_offer` passes.
- [x] 1.2 `crates/weir-attach/tests/relay-vector.json` is the example, whose SHA-256 is design 3's. `src/tests/relay_offer.rs` holds "The example's offer" as `the_examples_offer`: the bytes, the public key and the signature are the example's, and the call's own answer is too, for a `host.toml` and a store in memory that hold the example's host key. `src/tests/names.rs` leaves out that one file by its path, with its reason, in both tests that walk the crate, and lists `src/relay_offer.rs` and `src/tests/relay_offer.rs` among the files that it must have read. True when `devenv shell -- sluice exec main -- moon run attach:test-files -- tests::relay_offer::the_examples_offer` passes, and the same with `-- tests::names`.
- [x] 1.3 `cargo fmt -p weir-attach` has run, and the crate and its tests are lint-clean with their types. True when `devenv shell -- sluice exec main -- moon run attach:lint` passes.
