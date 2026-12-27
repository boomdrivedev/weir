# Design

## Context

`weir_instance::build` parses an event's file and its version's shared definitions, prepares a registry and builds a `jsonschema::Validator`. `check`, `read` and `write` each call it for each value (`crates/weir-instance/src/check.rs`, `read.rs`). The generated `Event::read`, `write`, `check` and `input` call those, and `weir-resident` calls the generated `check` for each event of a commit through `Spoken::check`, a plain `fn`. So an event that a tool makes, commits and reads back builds its validator at least three times.

Two rules bind the answer. No weir crate but weir-resident keeps state, and a static breaks the rule (`no-crate-keeps-state-or-outlives-its-call@0d4a60ac6bb9`). weir-instance holds the one check and keeps nothing between calls (`weir-instance-holds-the-one-check-of-a-value-against-its-version@a811e75b8816`). The proposed version of the second, `@d43724dbaf9b`, adds that the built checker is a value and that an open store holds one for each kind. This design keeps the accepted version too.

The design rests on these claims too:

- `a-capability-is-built-once-in-the-context-responsible-for-it@978c1dd5fda6`: no tool writes a check or a holder of its own.
- `weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store@af7d6c0dd600`: the commit still checks each event, in the same order.
- `a-stores-generated-event-is-checked-and-names-a-later-version-in-its-variant@53fa238b6479`: `Event` reads an event and gives its input only once it passes its check, by either way.
- `a-reader-ignores-properties-its-pinned-set-lacks@642fda32dab3`: the read by a held checker leaves out the same properties.

## Goals / Non-Goals

**Goals:**

- The number of validators built depends on the event kinds that a store uses, never on its events.
- A tool gets the gain with calls that weir gives, and no code of its own that keeps a checker.

**Non-Goals:**

- Any other cost of a commit or a read: the search for secrets, the copy of a value that the writer's check walks, and LiveStore's own work.
- The bodies of calls in weir-attach. Each is one value, so it keeps the plain call, and a schema of calls gets no new generated code.
- The tools' own changes. Each tool makes its own when it moves its pin.

## Decisions

### 1. weir-instance gives `Checker`, and its three calls are made of it

`Built` becomes the public `Checker`, its fields private. It keeps its name `v<N>.<Name>`, the parsed schema, the shared definitions and the validator, and borrows nothing of the files.

- `checker(versions, name) -> Result<Checker, Refused>` builds it.
- `Checker::check(&self, &Value)`, `Checker::read(&self, Value)` and `Checker::write(&self, &Value)` answer as the free functions of those names.
- The free `check`, `read` and `write` keep their signatures, and each is `checker(versions, name)?` and then the method. So there is one body for both ways, and the words cannot differ.

A second path beside the present one was not taken, since the two could drift apart.

### 2. A trait names who holds, and weir-instance holds nothing

weir-instance gives one trait, with no implementation of it:

```rust
pub trait Checkers {
    fn checker(&self, name: &str) -> Result<Arc<Checker>, Refused>;
}
```

The generated Rust needs it, because a store's crate depends on weir-instance and not on weir-resident. The event asks for the checker of its own name, so a caller cannot hand it another kind's.

Handing each call a `&Checker` was not taken, for that reason. A map with a lock in weir-instance was not taken either: a holder is state, and that belongs to weir-resident.

### 3. The generated Rust of a store builds and takes checkers

`mod.rs` of a store's schema gains `pub fn checker(name: &str) -> Result<Checker, Refused>`, over the module's `SCHEMA`. `Event` gains `read_by`, `write_by`, `check_by` and `input_by`, each with the arguments of its plain call and `checkers: &(impl Checkers + ?Sized)`. The plain calls stay, and `Deserialize` stays on the plain read, since it takes no holder. A schema of calls gains nothing, so weir-attach's generated files stay byte for byte.

### 4. weir-resident holds the checkers, and each open store has its own

`weir_resident::check::HeldCheckers` implements `Checkers`. It is made by `HeldCheckers::new(build)`, with `build: fn(&str) -> Result<Checker, Refused>`, and is a map from a name to an `Arc<Checker>` under one lock. It builds under the lock, so a kind that many threads meet first is built once. It keeps only what was built, so names that a caller on the socket makes up cannot grow it. A clone shares the map.

`OpenStore` makes one at its opening and gives it with `OpenStore::checkers()`. Its commits, its queues, the socket's commits and the loss entry all pass through `OpenStore::fits` or `OpenStore::takes`, and both use it. `Queues::open` takes a store that is open already, so a tool's `Records` can hold the store's checkers.

`HeldCheckers::new` is public for a reader of many events that has no open store. It is a value of that reader's, never a static.

### 5. `Spoken` gives the builder in place of the check

`Spoken::check` becomes `Spoken::checker: fn(&str) -> Result<Checker, Refused>`, and a tool writes `checker: events::checker`. `Spoken` stays `Copy` and a `const`. A tool with two schemas in one store gives one `fn` that picks between their builders, as it gives one check today.

A new field beside `check` was not taken. The two could name different schemas, and a tool that left the new one out would stay slow with no word of it. Every struct literal breaks by either way, so the replacement costs a tool no more.

The public function `weir_resident::check::check` keeps its signature and its answers, and builds the one checker that it needs: it is the plain check of one event. It and `OpenStore::fits` share one private body that takes the holder. The tests of this tree whose check is not of a schema give small schemas that refuse the same values, and a test's expected keyword follows its schema.

### 6. weir's own reads of the ledger hold checkers for one read

`Ledger::read` makes a `HeldCheckers` over the generated `events::checker` of weir-ledger, reads every entry by it and lets it go. It does not use the copy's own checkers. weir reads the ledger by weir's definition of it, whatever schema the tool opened the copy with, and the copy's checkers are of the tool's builder. So one read builds at most one checker for each kind that the copy holds. `Teams::fold` gets entries and no store, and does the same for its call.

Each has a private body that takes the holder, so a test can count.

### 7. The proof is a count, and the time is measured once

The count comes from the builder that a test gives: it adds one to a counter of the test's own and calls the generated builder. No product code counts. The three kinds are those of weir-schema's fixture `notes`, `v1.NoteArchived`, `v1.NoteWritten` and `v2.NoteWritten`, whose generated Rust the test includes by its path. weir-resident's tasks already take that crate's files as inputs.

The time is of one commit of 10,000 events of those kinds, by an ignored test that prints it, so no gate runs it. It runs before the change and after it, on one host, three times each. The least of the three stands here, on an Apple M5 Max of 18 cores that other builds shared, with the dev profile, unoptimized.

| One commit of 10,000 events | Before | After |
|---|---|---|
| Milliseconds, the least of three runs | 22,378 | not measured |

## Risks / Trade-offs

- [A tool moves its pin and keeps its plain reads] → Its commits gain at once, and its reads are as they were. The docs of the plain `read`, `write`, `check` and `input` name the call for many events, and the example in the docs of `queues` reads by the store's checkers.
- [A lock on each check] → It is held for a look at a small map, and for a build once for each kind.
- [The checkers stay in memory while the store is open] → There is at most one for each event of the store's schema.
- [10,000 events in one commit could pass the 30 seconds that a commit waits for the leader on a busy host] → The checks run before that wait. The test takes its number of events from a constant, and where the leader does not hold them in time, both figures are taken with `--release`, and the table says so.

## Migration Plan

Each tool moves alone. It takes the new pin, runs `weir schema gen` for its stores, writes `checker` for `check` in each `Spoken`, and gives its reads the store's checkers. A tool goes back by its old pin. No stored data changes.
