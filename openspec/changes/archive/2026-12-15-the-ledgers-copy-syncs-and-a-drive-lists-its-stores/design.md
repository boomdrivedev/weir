# Design

## Context

The bolt `weir-syncs-while-host-toml-names-them` holds main at
`2cefaca7` (#65, `03e797ff`): main's #52
(`weir-resolves-each-tools-drive-and-lists-every-drive-the-host-keeps`)
and #63 (`weir-attach-reads-a-follows-releases`), whose code this change
mends. The change builds on the bolt's head. The follow's read of
releases that #63 adds reads no drive's stores and no `host.toml`, so
this change leaves it as it is.

In `weir-attach`, `Drive::stores` is an `Option<Vec<String>>`, and
`Drive::holds` answers true for every store where it is `None`. The
read gives `None` where a drive's table has no `stores`; the write
leaves `stores` out for `None` and writes `stores = []` for an empty
list; the attach gives each drive `Some` of the stores that the cloud's
answer of version 3 lists. `DriveAccount::stores` carries the same
`Option`, and `KeptDrive::syncs` asks the same `holds`. Each of them
names `a-drive-that-gives-no-stores-holds-every-store`, which the person
rejected.

In `weir-resident`, `sync.rs`'s `backend_of` gives the cloud's object
where `host.toml` names a drive whose id is the opening's drive and
which holds the store's name. The ledger's copy, `ledger_<account>` in
the cloud's `account-ledger` spec, opens as the store `ledger` with the
account's id in place of a drive's; no drive has that id, so it has no
backend. A new store with no backend lies in the tool's data folder.

The tools of the family build `weir_attach::Drive` in their tests and
openings with `id` and `name` alone, timber at its pin of `966eb7f1`
among them, so each adds `stores` when it takes a revision of weir after
#63.

The cloud's attach answer of version 3 names each drive's stores, and
names neither the planning store nor the test store
(boomdrive-cloud's `host-attachment` spec). The cloud gives a host a sync
token for `ledger_<account>` of its own account, and refuses one of
another account 404 `store` (`host-sync-tokens`).

The design rests on these claims:

- `a-store-syncs-with-its-object-while-host-toml-names-its-drive@7903314dfdbc`:
  a store of a drive syncs while an account's `host.toml` names the
  drive and lists the store, the ledger's copy while `host.toml` names
  its account, and neither otherwise.
- `until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@9e84887c6f29`:
  weir keeps no reading of a file that an older attach wrote as one
  whose drives hold every store.
- `a-drive-that-gives-no-stores-holds-every-store@eefb06e8a205`,
  rejected by the person: "a store syncs only where host.toml lists it
  ... an old attach's file gets its stores at its next attach". No code,
  doc or test of weir names it once the change is built.
- `weir-reads-the-hosts-copy-of-the-ledger-for-every-tool@5adddd8af51f`:
  weir syncs the host's copy of the account's ledger.
- `the-ledgers-copy-opens-as-the-store-ledger-of-its-account@5571e78d3612`, proposed
  with this change (decision 3).
- `a-history-that-only-its-host-holds-lives-in-the-data-folder@7c5f580fad49`:
  an account's ledger copy lies in the state folder.
- `a-tool-opens-its-store-for-a-drive-through-weir-resident@fc50793fcba9`
  and `a-store-of-a-drive-is-named-by-its-store-and-its-drive@6595f01b25ab`:
  one opening, and the id `<name>_<drive>`.
- `a-drive-is-the-same-with-or-without-the-cloud@055d3dfccbb2`: no
  drive takes its backend by its id.
- `an-account-on-a-timber-plan-alone-syncs-timbers-store-alone@ffd4c8f45751`:
  the drive's stores decide which tool's store syncs.
- `host-toml-lists-every-drive-the-host-keeps@bef4b853ab25` and
  `each-key-of-host-toml-names-what-it-holds@977678cce137`.
- `a-store-syncs-with-the-sync-its-tool-gives@735a11b42414`: a sync
  that a tool gives takes no `host.toml`, for the ledger's copy too.
- `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`,
  `weirs-test-code-names-no-tool-either@eefaa714b65f`,
  `logic-is-tested-as-units-and-few-tests-run-the-binary@85a7e3da7f26`
  and `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`.
  The ledger is a term (`ledger@bd1e88a8e3d3`), and names no tool.

The design departs from one claim, named at decision 3:
`a-store-of-a-drive-is-named-by-its-store-and-its-drive@6595f01b25ab`.

## Goals / Non-Goals

**Goals:**

- One rule of which store syncs through a `host.toml`, in one place,
  which the store's backend and the list of the host's drives both ask.
- A drive's stores in one form, with no reading of an absent `stores`
  apart from an empty one.

**Non-Goals:**

- The reader of the ledger's copy: its teams, members and keys.
- A way to find the `host.toml` of an account: a tool gives the path,
  as it does for a drive's store (`accounts/<account>/host.toml`, from
  `ACCOUNTS` and `HOST_TOML`).
- A check of the store's name in a sync token's ask: the cloud decides
  which tokens a host takes.

## Decisions

### 1. A drive's stores are a list, read and written whole

`Drive::stores` and `DriveAccount::stores` are a `Vec<String>`. The read
gives an empty list where a drive's table has no `stores`, and refuses
any other value at `drives[<n>].stores` as it does now. The write puts
`stores` in each drive's table after `name`, `stores = []` where the
list is empty. `Drive::holds` answers whether the list names the store.
The attach gives each drive the stores of the cloud's answer, as now.

- Not taken: keep the `Option` and read `None` as no store. Two values
  would mean one thing, and a caller that builds a drive with
  `stores: None` would stop its store's sync with no word from the
  compiler.
- Not taken: refuse a drive's table with no `stores`. A file that an
  older attach wrote would refuse every store's opening on the host, and
  the person chose that such a file reads and gets its stores at its
  next attach.
- Not taken: leave `stores` out of the write where the list is empty.
  The file would say less than it holds.

### 2. weir-attach holds the one answer of which store syncs

`attachment.rs` gives `LEDGER`, the ledger's name, `"ledger"`, and
`Attachment::syncs(name, scope)`: for `LEDGER`, whether the file's
`account_id` is `scope`; for any other name, whether a drive of the file
whose id is `scope` lists the name. One private function of the crate
answers whether a drive's stores make a store sync: the name is not
`LEDGER`, and the stores list it. `Attachment::syncs` and
`KeptDrive::syncs` both call it, so a drive that lists `ledger` syncs no
store of that name. `weir-resident`'s `backend_of` reads the attachment
and asks `Attachment::syncs` with the store's name and the opening's
drive, and keeps its refusals and its answer of the backend as they are.

- Not taken: the ledger's rule in `backend_of` alone. The list of the
  host's drives would answer that a drive syncs a store that the
  backend never syncs, and two crates would hold the rule.

### 3. The ledger's copy opens as the store `ledger` of its account

A tool opens the ledger's copy through `weir-resident`, as the store
`LEDGER` with the account's id in place of a drive's, so its id is
`ledger_<account>`, the cloud's id. `weir-resident`'s `store` re-exports
`LEDGER`, and `Opening::ledger(folders, account, schema, spoken)` gives
that opening, with no `host.toml` and no sync of the tool's own, as
`Opening::new` does. The account's id passes the check of a drive's id.
A new copy with the cloud as its backend lies in the state folder, by
the rule of every store.

This departs from
`a-store-of-a-drive-is-named-by-its-store-and-its-drive@6595f01b25ab`,
which says that a store with no drive takes an id of another form. The
cloud names the ledger's copy `ledger_<account>`, of the same form, so
weir opens it by that id. The decision is proposed to Boom as
`the-ledgers-copy-opens-as-the-store-ledger-of-its-account@5571e78d3612`.

- Not taken: an opening of an account's store apart from a drive's,
  with its own id and folder. It would add a second form for one id
  that the cloud already gives, for one store.
- Not taken: the ledger as a store of each drive. The cloud keeps one
  ledger for each account, and names no ledger among a drive's stores.

### 4. The proof against the cloud lists the test store

`tests/cloud.rs` adds `test` to each drive's stores of the attachment
that the attach answers, before it writes each host's `host.toml`. The
cloud's attach names no test store, and the cloud gives the token of
`test_<drive>` as it did.

- Not taken: open the test store through a sync of the tool's own. The
  proof would no longer go through `host.toml` and the host's key.

## Risks / Trade-offs

- [A host whose `host.toml` an attach of version 1 wrote gives no
  stores.] → Each of its stores of a drive stops its sync and keeps its
  events on the host until the host attaches again, as the person chose.
- [A tool that takes this revision of weir builds `Drive` with an
  `Option`.] → It fails to build, which names the field; the proposal
  marks it **BREAKING**.
- [The cloud lists `ledger` among a drive's stores.] → No store of a
  drive named `ledger` syncs, and the ledger's copy follows its account
  alone.
