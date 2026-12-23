# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. A test holds the scenario whose name it takes in
snake case. A project's `test-files` task passes what follows `--` to
`cargo test -p <crate>`, so `-- <path>` runs the tests whose path holds it.
Each command runs as written, one at a time, and each task leaves its crate
and that crate's tests building. `cargo fmt` runs by itself. Each doc
comment that rests on a claim names it, by design.md's names. No code, doc
or test names a tool of the family: a test's account is `acct-1` and its
words are `example` and `ExampleHost`
(`weirs-test-code-names-no-tool-either`). No test reads or writes a real
`host.toml` or the user's own credential store: each takes a scratch folder
and a store in memory. The generated folders `crates/weir-attach/src/bodies/`
and `crates/weir-ledger/src/events/` are written by `weir schema gen` alone.

## 1. The published set

- [ ] 1.1 `devenv.yaml` pins `boomdrivedev/schemas` at `f3135766a4453a7ad47ccefc1886a829d7e2704b`, and `devenv.lock` holds it as `devenv update schemas` writes it (design 1). `crates/weir-attach/src/bodies/` holds what `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- sh -c 'cargo run -q -p weir -- schema gen "$WEIR_PUBLISHED_SCHEMAS/calls/host" --calls --rust crates/weir-attach/src/bodies'` writes, `v5.rs` to `v7.rs` among it. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run attach:test-files -- tests::schema::the_committed_rust` passes.
- [ ] 1.2 weir-attach speaks host calls version 7: `bodies.rs` takes `written::v7`, `VERSION` is 7, each module and test that names `v4` or `/host/v4/` names version 7's, and so do the docs, `Cargo.toml`'s `description` among them. `tests/schema.rs` holds "The schema read", "The version written is stable", "A sync token with no registry" and "An answer with no policy records", and the fixtures of a follow's answer hold `policy_records`. Each 200 answer and each refusal is read through `weir_instance::read` over `v7::SCHEMA`, with its failure in the words that a failed check gives, and each request is still held by `check`: `tests/refusals.rs` holds "A property that the pinned version lacks" and "A refusal with a property that the pinned version lacks". No caller is given the two new fields (design, Non-Goals). True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run attach:test-files` passes.
- [ ] 1.3 `crates/weir-ledger/src/events/` holds what `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- sh -c 'cargo run -q -p weir -- schema gen "$WEIR_PUBLISHED_SCHEMAS/stores/ledger" --rust crates/weir-ledger/src/events'` writes. The opening's `schema()` takes `v3.DriveRetirementAsked` and `v3.DriveRetired`, `MAKERS` names `by` for each, and `EVENTS` classes each as `Nothing`, each by its generated type. The tests hold "The team events", "The makers the cloud names" and "The reader's classes of events" with the two. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run ledger:test-files` passes.
- [ ] 1.4 The Rust of weir-ledger is lint-clean. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run ledger:lint` passes.

## 2. The folder

- [ ] 2.1 `crates/weir-attach/src/folder.rs` holds `HostFolder` with `of`, `at`, `path`, `own`, `accounts` and `account`, and its error, which names the two values or the id (design 2). The docs of the crate and of `drives.rs` say that weir forms the folder. `tests/folder.rs` holds the four scenarios of `host-folder`'s first two requirements, the pairs of values as one table. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run attach:test-files -- tests::folder` passes.

## 3. The two sign-in calls

- [ ] 3.1 `Call` gains `SignInCode` and `AttachCode`, `Body` their four bodies, and an ask's authorization is optional, so each of the two sends no `Authorization` (design 6). `sign_in.rs` holds the two calls under the token calls' policy, the check of the confirm page's origin, and the sign-in's secret in memory that is wiped, with no byte of it in a debug form. `tests/sign_in_calls.rs` holds each scenario of the four requirements of the sign-in that `host-calls` adds. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run attach:test-files -- tests::sign_in_calls` passes.
- [ ] 3.2 `tests/schema.rs` holds "An attach code of another form" and `the_bodies_of_the_two_sign_in_calls`, which captures each body through the tests' Worker. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run attach:test-files -- tests::schema` passes.

## 4. The flow

- [ ] 4.1 `attach_code.rs` reads an attach code as the spec `machine-attach` says, gives its account, and refuses in words that hold no part of it. Its debug form holds none either. `tests/attach_code.rs` holds "The account of a code" and "Codes of another form" as they read a code, the second as one table. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run attach:test-files -- tests::attach_code` passes.
- [ ] 4.2 `attach_machine.rs` holds `Machine`, `Login`, `Step`, `Attached`, `AttachRefused` and `attach_machine`, for an attach by a code: the check of the machine with a key made for it and deleted, the folder's lock, shared with `make.rs` and waited for without blocking the runtime, the choice of the key, the attach, the keep, the read back, the put-back and the write, in design 3's order and by design 4. `tests/attach_machine.rs` holds "A machine attached by a code", "Codes of another form" with no request sent, the four scenarios of the check, the four of the key, the three of the keep, the two of the write, and "Two attaches at once". `tests/key.rs` gives its store in memory to them. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run attach:test-files -- tests::attach_machine` passes.
- [ ] 4.3 A refusal of `removed` sends the same code once more with a key made new, and tells `JoinsAgain` once the cloud took it (design 5). `tests/attach_machine.rs` holds "A removed machine attached again" and "A machine refused twice". True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run attach:test-files -- tests::attach_machine` passes.
- [ ] 4.4 The flow signs each own drive's join before it sends the attach and gives them in `Attached.joins`, and deletes each joined drive's id key once the file is written (design 8). The docs say that no published call carries a proof. `tests/attach_machine.rs` holds "A machine with two drives of its own". True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run attach:test-files -- tests::attach_machine::a_machine_with_two_drives_of_its_own` passes.
- [ ] 4.5 With no code, the flow signs the machine in: it tells `Confirm`, asks at the interval, asks again after a failure that passes, and ends at a refusal, the halt or `SIGN_IN_FOR` (design 6). The tests give the interval, the policy and the whole time through an inner form, as `attach_within` does. `tests/sign_in.rs` holds "A machine attached by a sign-in" and the five scenarios of the sign-in. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run attach:test-files -- tests::sign_in::` passes.
- [ ] 4.6 `answer.rs` holds `Answer`, made of the flow's result, its JSON and its exit (design 7). `tests/answer.rs` holds "The answer of an attached machine", "The answer of a refused attach" and "The words of each refusal", which makes each `AttachRefused` and reads its words, its debug form and its answer. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run attach:test-files -- tests::answer` passes.
- [ ] 4.7 `key_for_attach` and its three tests go, with its export (design 4). The docs of `key.rs`, `lib.rs` and `error.rs` name the flow, and `lib.rs` lists the eight calls and the flow. No file of `crates/` holds `key_for_attach`. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run attach:test-files -- tests::key` passes.

## 5. The copy

- [ ] 5.1 `copy.rs` holds `copy_attachments`, from one `HostFolder` to another through the two key stores: each file's keys kept again and read back, then the file's bytes, written whole, each file answered as copied, standing or refused (design 9). `tests/copy.rs` holds the five scenarios of `host-folder`'s last two requirements. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run attach:test-files -- tests::copy` passes.
- [ ] 5.2 The Rust of weir-attach is lint-clean. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run attach:lint` passes.
- [ ] 5.3 `weir attachments copy --from <folder>` in `crates/weir` runs the copy with the host's credential store, its reads through weir-resident's children in a scratch state folder (design 10). `Cargo.toml` takes `weir-attach`, `weir-resident` and what else it needs, each with its reason, and `moon.yml`'s `dependsOn` and inputs name the new crates. An inner form takes the two stores, so `src/tests/attachments.rs` holds the three scenarios of `weir-command` with stores in memory and reaches no credential store. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run weir:test-files -- tests::attachments` passes.
- [ ] 5.4 The Rust of the `weir` command line is lint-clean. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run weir:lint` passes.
- [ ] 5.5 Each `Cargo.toml` that the change touches is lint-clean. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run root:lint-toml` passes.
- [ ] 5.6 Each crate that the change brings into a build has a licence that `deny.toml` takes. True when `devenv shell -- sluice exec bolt/weir-attach-is-every-tools-one-sign-in -- moon run root:lint-licenses` passes.

## Workflow follow-up

- boomdrive-cloud refuses a removed machine's key as `removed` before the code is spent; weir needs no change for it (design 5).
- Archive the change with `openspec archive`.
- Every tool moves to weir's folder in one release of the set, and the person runs `weir attachments copy` from weir's archive once on each attached machine right at that switch (design 9 and 10).
- boomdrive-cloud publishes a way for a host to give its own drives' proofs, and weir then sends them (design 8).
