# Design

## Context

See proposal.md for why. `weir-attach` reads and writes one account's
`host.toml` at the path its caller gives (`read_attachment`,
`write_attachment`). A drive's table holds `id` and `name` alone, and
any other key refuses the file. Every other top-level key is a tool's
own and is kept as written, `registered_repositories` among them.
`weir-resident` checks a drive's id in `DriveId::new`, keeps `LOCAL`,
and its `backend_of` gives the drive `local` no backend before it reads
any `host.toml` or a tool's sync. boom's `Accounts::naming` and sluice's
`Stores::attaching` each scan `accounts/` for the first `host.toml`
that names a drive; boom passes over a file that does not read, and
sluice refuses. sluice's `holding` reads `registered_repositories` in
both forms that the host link writes.

The claims this design rests on, as `boom query --path` gives them for
the files it touches, and as the brief cites them:

- `host-toml-lists-every-drive-the-host-keeps@bef4b853ab25`: the host's
  own file and each account's file list every drive (decisions 2, 3).
- `a-tool-takes-the-named-drive-else-its-repositorys-else-the-default@cd4a7477c082`:
  the order of a tool's drive, a drive named by its id or its name
  (decision 4).
- `a-host-with-no-account-keeps-each-of-its-drives-on-the-host@dbd8356c7faa`
  and `a-drive-is-the-same-with-or-without-the-cloud@055d3dfccbb2`: no
  drive is special, and a drive that no account holds has no backend
  (decision 6).
- `a-store-syncs-with-its-object-while-host-toml-names-its-drive@7903314dfdbc`:
  a store syncs only where an account's file names its drive and lists
  the store (decision 5).
- `a-drive-keeps-the-id-it-was-made-with-for-life@42dc606434ad`: a
  drive's id is the same in the host's own file and in an account's, so
  a drive that has joined is one entry (decision 3).
- `a-hosts-attachment-lies-in-flumes-configuration-folder@202176447b49`:
  each account's file at `accounts/<account id>/host.toml` (decision 2).
- `a-drives-store-syncs-through-the-first-accounts-host-toml-that-names-it@378d63b8627e`:
  the first account's file, in the order of the accounts' ids, that
  reads and names the drive, and a file that does not read refuses only
  a drive that no file that reads names (decisions 3, 4).
- `flume-host-keeps-each-drives-registered-repositories-in-host-toml@592db89b3a7b`
  and `the-host-link-carries-each-repositorys-id-and-earlier-names@0bff3b11f342`:
  an account's drive keeps the repositories of `registered_repositories`
  under its id, as an array, or as a table with each one's earlier
  names (decision 3).
- `a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@d49745a67d91`:
  a CI job names its drive by its id and has no `host.toml`, so an id
  that no file lists is taken as given (decision 4).
- `an-account-on-a-timber-plan-alone-syncs-timbers-store-alone@ffd4c8f45751`
  and `a-drive-joins-the-cloud-by-turning-on-its-sync@e3592aad87e1`: a
  drive's stores, and every store that the cloud keeps syncs
  (decision 5).
- `every-record-names-its-format-and-major@3f35f0f82cd3`: the host's
  own file names `weir-host-drives/1` (decision 2).
- `each-key-of-host-toml-names-what-it-holds@977678cce137`: the keys
  `default_drive`, `drives`, `repositories` and `stores`.
- `no-crate-keeps-state-or-outlives-its-call@8a23b0c8daa1`,
  `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`
  and `weirs-test-code-names-no-tool-either@eefaa714b65f`: the list and
  the resolution keep no state, read no environment, and name no tool
  (decisions 1, 2).
- `logic-is-tested-as-units-and-few-tests-run-the-binary@85a7e3da7f26`
  and `a-rule-over-every-input-is-one-property-test@e907c4f925b9`: the
  tests read scratch folders, and the order of a tool's drive is one
  property test (decision 7).
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`: each
  doc names the claims above by name.

This design proposes two decisions of its own:
`weir-attach-lists-the-hosts-drives-and-takes-each-tools-drive@3da1c791402b`
(decisions 1 to 4) and
`a-drive-that-gives-no-stores-holds-every-store@228e70d7760d`
(decision 5).

It departs from two claims:

- `a-drives-store-syncs-through-the-first-accounts-host-toml-that-names-it@378d63b8627e`
  says that the drive `local` reads no file. No drive is special
  (`a-drive-is-the-same-with-or-without-the-cloud`, which supersedes
  the drive `local`), so a store of `local` reads the files as any
  drive's does. The rest of the claim is what decisions 3 and 4 build.
- `weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller@e531de022714`
  says, in its consequences, that weir names no path of `host.toml`.
  The caller gives the folder, and weir reads `host.toml` and
  `accounts/<account>/host.toml` under it, as
  `a-hosts-attachment-lies-in-flumes-configuration-folder` and
  `host-toml-lists-every-drive-the-host-keeps` lay them out. weir names
  no folder of a host's (decision 2).

## Goals / Non-Goals

**Goals:**

- One reading of the host's drives, and one rule for a tool's drive,
  that every tool calls.
- Every store of every drive opens and syncs by the same rule, `local`
  among them.

**Non-Goals:**

- Writing the host's own `host.toml`: making a drive with a new id,
  naming the default, or moving an entry at a drive's join. These are
  their makers' (`a-drive-keeps-the-id-it-was-made-with-for-life`,
  `a-drive-joins-the-cloud-by-turning-on-its-sync`), and weir gives the
  form they write.
- Finding the repository that a tool runs in. The tool gives its
  `<owner>/<name>`, as each tool reads it today.
- Each tool's own change: its call of the list and the resolution, its
  claims `<tool>-takes-the-named-drive-else-its-repositorys-else-the-default`,
  and each `Drive` that it writes. Each tool takes them at its next
  take of weir.
- The cloud's attach answer giving each drive's stores, and flume
  writing them. Until then, every file gives no `stores`.
- The ledger's copy, which syncs while `host.toml` names its account.
- Where a store lies, in the data folder or the state folder, which
  the bolt `a-hosts-only-history-is-kept-in-its-data-folder` builds.

## Decisions

### 1. weir-attach is the one owner of the host's drives

Two new modules of `weir-attach`: `drives.rs`, the host's own file and
the list of every drive, and `resolve.rs`, which drive a tool takes.
`lib.rs` exports each public item. Both are functions over files and
values: no state, no environment, no clock, no network.

The path not taken: `weir-resident`. A tool that lists the drives, as a
console does, opens no store, and `weir-resident` keeps state and takes
LiveStore. The path not taken: a new crate. It adds a moon project for
code that reads the files `weir-attach` already reads, and
`weir-resident` already takes `weir-attach`.

### 2. The host's own host.toml and the folder

`drives.rs` gives:

- `pub const HOST_TOML: &str = "host.toml"`,
  `pub const ACCOUNTS: &str = "accounts"` and
  `pub const OWN_FORMAT: &str = "weir-host-drives/1"`.
- `pub fn is_drive_id(text: &str) -> bool`: not empty, and each
  character an ASCII letter, a digit, `-` or `_`. `weir-resident`'s
  `DriveId::new` calls it, so the host's files and a store's opening
  take one form of id.
- `pub struct OwnDrives { pub default_drive: Option<String>, pub drives: Vec<OwnDrive>, pub tools: toml::Table }`
  and `pub struct OwnDrive { pub id: String, pub name: Option<String>, pub repositories: Vec<String> }`.
- `pub fn read_own_drives(path: &Path) -> Result<Option<OwnDrives>, AttachmentError>`:
  `Ok(None)` where no file is at the path. A file that does not read is
  `AttachmentError::Refused` with every refusal, each by its key, in the
  order `format`, `default_drive`, `drives`.

```toml
format        = "weir-host-drives/1"
default_drive = "0193…c2"

[[drives]]
id           = "0193…c2"
name         = "work"
repositories = ["example/notes", "example/site"]
```

`format` is required. `default_drive` and `drives` are optional: a host
whose every drive has joined lists none, and names its default in an
account's file. A drive's keys are `id`, `name` and `repositories`
alone. A repository is `<owner>/<name>`, each part one or more of
`A-Za-z0-9._-`, the pattern of the host calls' shared `repository`. A
second drive with an id that an earlier drive of the file holds is
refused at `drives[<n>].id`. Each other top-level key is a tool's own,
in `tools`, as `host-attachment` keeps an account's.

`AttachmentError`'s variants stay as they are: `Io` and `Refused` name
the file, and `NotTheAttachs` never comes from this reader.

The path not taken: `format` optional, as the claim's example leaves it
out. Every record of weir names its format, so a later major reads the
file. A person who leaves it out gets one refusal that names it and
its value. The path not taken: a writer of the file. No caller of this
change writes it, and the maker of a drive is not weir.

### 3. The list of every drive the host keeps

`drives.rs` gives:

```rust
pub struct HostDrives {
    pub own: PathBuf,                  // <folder>/host.toml, read or not
    pub default_drive: Option<String>, // as the host's own file names it
    pub drives: Vec<KeptDrive>,
    pub unread: Vec<AttachmentError>,  // each file that does not read
}
pub struct KeptDrive {
    pub id: String,
    pub name: Option<String>,
    pub repositories: Vec<Repository>,
    pub account: Option<DriveAccount>,
}
pub struct Repository { pub address: String, pub was: Vec<String> }
pub struct DriveAccount {
    pub host_toml: PathBuf,
    pub account_id: String,
    pub stores: Option<Vec<String>>,
}
pub fn read_host_drives(folder: &Path) -> Result<HostDrives, AttachmentError>
```

`read_host_drives` lists `<folder>/accounts/`: each entry that is a
folder, sorted by its name, and its `host.toml` read with
`read_attachment`. A folder with no `host.toml` gives nothing. Then it
reads `<folder>/host.toml` with `read_own_drives`. Each file that does
not read goes into `unread`, in that order. An `accounts` that is not
there gives no account. One that is there and cannot be listed, as a
file named `accounts`, is `AttachmentError::Io`, naming it.

`drives` holds each account's drives, the accounts in that order and
each file's drives in its order, then the host's own. A drive's id is
listed once, at its first: two accounts never hold one drive, and a
drive that has joined an account keeps its id
(`a-drive-keeps-the-id-it-was-made-with-for-life`), so its entry in the
host's own file is one that its join left behind. An account's drive
carries `DriveAccount`, with the drive's `stores` as the file gives
them.

An account's drive keeps the repositories of the file's
`registered_repositories` table under its id: an array of text, each
an address with no earlier name, or a table of each address to a table
whose `was` is an array of text. Any other value gives the drive no
repository, as sluice reads it. The host's own drive keeps its
`repositories`, each with no earlier name.

`KeptDrive::keeps(&self, repository: &str) -> bool` answers whether an
address or an earlier name of one of its repositories is `repository`,
in any case, as GitHub names a repository. `KeptDrive::syncs(&self,
store: &str) -> bool` answers whether an account's file names the
drive and the drive holds the store (decision 5), for a list that says
which stores of each drive sync.

The path not taken: refusing the list where one file does not read. A
host with one broken file would lose every drive. The path not taken:
passing over a file that does not read, as boom does today. A drive in
it would then take another backend, or the default, with no word.

### 4. Which drive a tool takes

`resolve.rs` gives:

```rust
pub struct DriveAsk<'a> {
    pub named: Option<&'a str>,      // --drive
    pub variable: Option<&'a str>,   // the tool's variable
    pub repository: Option<&'a str>, // <owner>/<name> it runs in
}
pub enum DriveFrom { Named, Variable, Repository, Default }
pub struct TakenDrive { pub id: String, pub from: DriveFrom, pub kept: Option<KeptDrive> }
pub enum DriveError { … }
impl HostDrives {
    pub fn take_drive(&self, ask: &DriveAsk<'_>) -> Result<TakenDrive, DriveError>;
}
```

An empty value is one not given. The rule, in order:

1. `named`, else `variable`: the listed drive whose id it is, else the
   one listed drive whose name it is. Two listed drives of that name
   are `DriveError::OneNameTwoDrives`, naming the name and both ids. No
   listed drive of that id or name, with a file in `unread`, is
   `DriveError::Unread`. Otherwise, text of a drive id's form is taken
   as given with `kept: None`, and other text is
   `DriveError::NotADrive`, naming it.
2. `repository`: the listed drives that keep it. One is taken. Two or
   more are `DriveError::TwoDrivesKeep`, naming the repository and each
   id. None, with a file in `unread`, is `DriveError::Unread`. None
   otherwise goes on to the default.
3. The default: the listed drive whose id is `default_drive`. A file in
   `unread` with no such listed drive is `DriveError::Unread`. No
   `default_drive` is `DriveError::NoDefault`, and one that no file
   lists is `DriveError::DefaultNotKept`, each naming `own`.

`DriveError`'s variants are those five, each holding what its words
name, and `DriveFrom` where a named drive or a variable's is refused.
Its `Display` says what was asked and why no drive was taken, naming
each file of `Unread` with its refusals, and names no flag and no
variable: each tool says its own. Where `NoDefault` meets a host's own
file that is not there, the words say that the host keeps no default
drive and name the file to write.

An id that no file lists is taken so that a CI job, which names its
drive by its id with no `host.toml`, keeps its drive, and so that each
host's `local` opens as it does now until an agent moves it. `kept:
None` says that the host lists no such drive, so a tool can say so.
The path not taken: refusing every drive that no file lists, which
stops every CI job and every host that has not moved `local`. The path
not taken: taking the first drive that keeps a repository, as sluice's
`holding` takes the first account. A command in a repository of two
drives would write to one of them with no word.

### 5. A drive's stores in an account's host.toml

`Drive` gains `pub stores: Option<Vec<String>>`: the names of the
stores that the cloud keeps for the drive, where the file gives them.
`read_attachment` reads `stores` as an array of text, and refuses any
other value at `drives[<n>].stores`. A drive's keys are `id`, `name`
and `stores`. `write_attachment` writes `stores` after `name` where it
is `Some`. `attach` gives each drive `stores: None`, since the cloud's
answer gives no stores. `Drive::holds(&self, store: &str) -> bool` is
true where `stores` is `None` or names the store
(`a-drive-that-gives-no-stores-holds-every-store`).

The format stays `weir-attachment/1`: a file with no `stores` reads as
it did, and no writer gives `stores` until the cloud's answer does.
The path not taken: no `stores` as no store, which stops every store of
every attached host from syncing until the cloud's answer gives stores
and each host attaches again. The path not taken: `weir-attachment/2`,
which a reader at an earlier pin refuses as it refuses a file with
`stores`.

### 6. No drive is special in weir-resident

`store.rs` drops `LOCAL` and `DriveId::is_local`. `DriveId::new` calls
`weir_attach::is_drive_id`. `sync.rs`'s `backend_of` takes the store's
name beside its drive, and drops the branch that gave `local` no
backend:

- both `attached` and `given`: refused, as now;
- `given`: the cloud's object at its origin, as its principal, for any
  drive;
- `attached`: read the file; a file that does not read refuses the
  opening, for any drive; the cloud's object where the file names the
  drive and `Drive::holds` the store; no backend otherwise;
- neither: no backend.

`open_with` passes the store's name. The test kit keeps the drive
`local` for its store as a constant of its own, `kit::DRIVE` beside
`kit::STORE`, since the
kit's store opens with no `host.toml` and no sync and so never syncs
(`resident-test-kit`). The docs of `store.rs`, `sync.rs`, `lib.rs` and
the kit drop each word that `local` never syncs, and name
`a-drive-is-the-same-with-or-without-the-cloud` and
`a-drive-that-gives-no-stores-holds-every-store`.

### 7. Tests

`weir-attach`'s tests are units in `src/tests/`, one module each for
the new source modules, `drives.rs` and `resolve.rs`, declared in
`src/tests/mod.rs`. Each writes its files in a scratch folder from
`tempfile`. Each is named for its scenario in snake case, with a prefix
shared by the tests of one task, so one filter runs them. The order of
a tool's drive is one property test over every ask of the four, each
given, empty or missing, with `proptest`, which the crate's tests take
already. The tests name no tool: their repositories are under
`example` and `other`, and their accounts `acct-1` and `acct-2`.
`weir-resident`'s tests in `src/tests/backend.rs` follow the modified
scenarios of `store-sync`.

## Risks / Trade-offs

- [A tool at an earlier pin refuses an account's file that gives
  `stores`] → No writer gives `stores` until the cloud's answer does,
  and the attach of this change gives none.
- [A typo in a named drive's id takes a drive that the host does not
  list, and its first commit makes a new store] → `kept: None` says
  that the host lists no such drive, and each tool's change says so
  where it takes one.
- [A host with no host's own file refuses a command that names no
  drive, outside every drive's repository] → The refusal names the file
  to write. Each tool takes the resolver in its own change, beside the
  move of each host's `local`.
- [Every tool's `Drive` literal and use of `LOCAL` break at its next
  take of weir] → Each is one line, `stores: None`, or the tool's own
  constant, in the tool's change.
- [The bolt `a-hosts-only-history-is-kept-in-its-data-folder` changes
  `store.rs`, `sync.rs`'s neighbours, the kit and `backend.rs` too] →
  The two changes touch different requirements, and the later landing
  merges the text.
- [The resolution reads every `host.toml` of the host for each command]
  → The files are small, and a command reads them once, before it opens
  a store.
