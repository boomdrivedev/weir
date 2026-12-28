# Design

## New names

| Name | What it is |
|---|---|
| `weir-words` | The crate of the patterns and the cleaning; it has no dependency. |
| `find` | The call that says what words hold: a path of the computer, a secret, or neither. |
| `Held` | What `find` found: `Path`, `Secret`, or `MixedRun`, the one form of secret that an identifier can look like. |
| `holds` | The call that says whether words hold one named form of `Held`, whatever else they hold. |
| `opens_at_a_root` | The call that says whether a word opens with a folder of a computer's root, such as `/etc/`. |
| `clean` | The call that puts a stand-in for each path and each secret. |
| `Known` | What a caller tells `clean`: its folders, each with its `Folder`, and secrets of its own. |
| `Folder` | The stand-in of a known folder: `Home`, `Place` or `Repository`. |
| `Cleaned` | The cleaned words, and whether they differ from what was given. |
| `holds_folder` | The call that says whether words hold a folder, wherever it stands in them; one of a single name only as a whole. |
| `shown_place` | The call that cuts a JSON Pointer before the first key in which `find` finds anything or that holds a folder that the caller names. |
| `Fields` | What a tool says of its events at an opening: `paths`, `identifiers`, `folders` and `own`. |
| `OwnCheck` | The trait of a tool's own check of an event. |
| `Fault` | What such a check answers: a field and a reason, both fixed words of the program. |
| `CheckedEvents` | Events that passed the check for one store; only the check makes it. |
| `Spoken` | A store as the cloud speaks it: its event names, its check of the arguments and the field that names each event's maker. |
| `Log` | An open store's log and sync state, to read alone. |
| `ReadQuery` | weir's closed trait of the LiveStore queries that a tool can hand it. |
| `writer` | The LiveStore client that committed an event, as `Numbered` and `Position` of `weir-delivery` name it. |
| `cause` | The tool's answer to which request an event is of, by the request's id. |
| `answered` | The tool's read of the events that its tables applied under a request's id. |
| `Event::write` | The generated way in for a writer, from a name and JSON. |
| `Refused::Lacking` | The refusal that names each property that the event's version lacks. |
| `store_with` | The kit's call that opens a store with a tool's `Fields`. |
| `brought` | The kit's call that writes events as a store's sync writes what the cloud sends, with no check. |

## Context

See proposal.md for why. The design rests on these claims:

- `weir-resident-gives-each-tool-its-queues-and-runs-its-acts@3b29720a7352`
- `a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a`
- `no-tool-repeats-a-secret-or-a-private-name@05fee066a88b`
- `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`
- `the-state-of-each-thing-comes-from-its-events-and-one-function-decides-it@b9d4bdbf4131`
- `a-reader-ignores-properties-its-pinned-set-lacks@642fda32dab3`
- `a-crate-is-split-only-where-a-measured-edit-rebuilds-less@051587feb9c0`
- `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`
- `no-crate-keeps-state-or-outlives-its-call@0d4a60ac6bb9`
- `a-rule-over-every-input-is-one-property-test@e907c4f925b9`
- `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`
- `weirs-test-code-names-no-tool-either@eefaa714b65f`
- `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`

What the change starts from, at its base `a4e18ab84`:

- `check.rs` checks size, name, arguments and maker. `OpenStore::commit` and
  the served `commit_at` call it. Nothing looks for a path or a secret.
- `OpenStore::store()` and `leader()` are public. LiveStore's store commits and
  its leader pushes, so each goes past the check. LiveStore's `Queryable` is an
  open trait whose method gets the store, so a query of a tool's own does too.
- The queue commits the host's events and then the thing's, each checked only
  at its own commit.
- `Message::Request` holds no id, and a repeat is decided as a new request.
- The generated `Event::read` leaves out a property that the version lacks. A
  writer that makes its event through it loses a misspelt field in silence.
- One tool already has a writer with these checks, and a second has patterns of
  its own for secrets. The two lists differ.

## Goals / Non-Goals

**Goals:** one check on every way to a store; a tool that forgets the check
cannot build; one owner of the patterns; a repeat that is safe with no code in
a tool's deciding function.

**Non-Goals:** the move of each tool onto this change, which is that tool's own
work; a writer's way in for the TypeScript, since weir's TypeScript only reads
pages' events through Effect Schema and no Rust writer calls it; a check of
events that the cloud sends, which are held to be read and are not written here;
a gate task that looks for these mistakes, which
`a-pattern-lives-in-code-that-agents-call` rules out.

## Decisions

### 1. The patterns are a crate with no dependency

`crates/weir-words` holds the patterns and the cleaning:

```rust
pub enum Held { Secret, MixedRun, Path }
pub fn find(words: &str) -> Option<Held>;
pub fn holds(words: &str, held: Held) -> bool;
pub fn holds_folder(words: &str, folder: &str) -> bool;
pub fn opens_at_a_root(word: &str) -> bool;
pub fn shown_place<'a, F: AsRef<str>>(at: &'a str, folders: &[F]) -> &'a str;
pub fn clean(words: &str, known: &Known<'_>) -> Cleaned;

pub struct Known<'a> {
    pub folders: &'a [(&'a str, Folder)],
    pub secrets: &'a [&'a str],
}
pub struct Cleaned { pub words: String, pub changed: bool }
```

`find` gives the first form that the words hold, in the order of `Held`. A tool's deciding crate cleans
words before it makes an event, and it can take no runtime. `weir-instance` and
`weir-resident` take the same crate. So the split keeps decision logic apart,
the case that `a-crate-is-split-only-where-a-measured-edit-rebuilds-less`
allows with no measurement.

A **secret** is one of these. A run is letters, digits, `_` and `-`.

| Form | Rule |
|---|---|
| Issuer's token | a prefix that opens a run, then 16 or more characters of a run: `sk-`, `ghp_`, `gho_`, `ghu_`, `ghs_`, `ghr_`, `github_pat_`, `glpat-`, `xoxa-`, `xoxb-`, `xoxp-`, `xoxr-`, `xoxs-`, `xapp-`, `AKIA`, `ASIA`, `AIza`, `ya29.`, `npm_`, `pypi-`, `hf_`, `sk_live_`, `rk_live_` |
| Private key | from `-----BEGIN … PRIVATE KEY-----`, or OpenPGP's `… PRIVATE KEY BLOCK-----`, to its end line, or to the end of the words |
| JSON web token | three runs joined by dots, the first opening `eyJ` |
| Bearer token | `bearer` in any case, white space, then 16 or more of `A-Za-z0-9._~+/=-` with a digit among them |
| Mixed run | a run of 32 or more with upper case, lower case and a digit, but in a fingerprint |

These pass, and a table of cases holds each: a revision in hexadecimal, a UUID,
OpenSSH's name of a security key's public key or its certificate, such as
`sk-ecdsa-sha2-nistp256@openssh.com`, with what a cut leaves of it, and a
fingerprint. That is a label and at most as many characters of base64 as its
hash has: 44 after `SHA256:`, `sha256:` or `sha256-`, 64 after `sha384-` and 88
after `sha512-`. A longer value after a label is no fingerprint.

A **path** opens a word: `/` and a name, `~/`, `~user/`, or `file:/` in any
case. A character before it that is a letter, a digit or one of `_-.~/*%@$`
means that it opens no word. The `//` after a scheme is a web address. A path
right after a stand-in is the rest of a known folder and is none. Three rules
go with this:

- **A mark that ends in a letter** is no part of the word after it: a written
  `\n`, `\r` or `\t`, and a terminal's code, such as `ESC[36m`, with its escape
  character or with one written as `\u001b`, `\x1b`, `\033` or `\e`. A path and a
  run each open right after one. An issuer's token is looked for from the mark's
  letter too, since a backslash alone can stand before `npm_`.
- **After a mark that ordinary words put before a slash**, a path opens only at
  a folder of a computer's root with a slash behind it: `Users`, `home`,
  `private`, `tmp`, `var`, `opt`, `etc`, `Volumes`, `nix` or `root`. The marks are
  `*@_-%`, `)}]…+` and a `/` with no colon before it, so `//Users/bo/x` holds a
  path and `https://home/x` none. After one of `*@_-%`, `~/` and `~user/` open a
  path as at the start of a word. So `**/Users/ada/x**` holds a path, and
  `${HOME}/notes` and `@/homework` hold none. The slash behind the name is what
  holds a cut of `@/homework` to the same answer.
- **After `<`** a path opens only where a slash follows its first name, so a
  closing tag is none, whole or cut.

The patterns can miss a path behind some other mark. So a folder that the caller
knows is looked for as it is, wherever it stands: `clean` replaces it, and the
check refuses an event that holds it. A folder of a single name, such as
`/root`, is a part of ordinary names too, such as `fix/root-cause` and
`https://host/root/repo`. So it counts only where a word can begin before it and
its name ends behind it. A word can begin after any mark but `.`, `~`, a
stand-in, and one slash behind a colon. `holds_folder` holds to this rule: a
folder of two or more names counts wherever it stands, and a `/` at the end of
the folder's path does not matter. `clean` also puts `<path>` for a longer
name in such a place, as `@/rootfs`, since a cut of it could leave the folder.

`clean(words, &Known)` replaces the caller's secrets, longest first, then the
known folders, the longest at each place first, then the other secrets, and then
the paths. The caller's secrets come before the folders, since one of them can
hold a folder's path. A longer name beside a known folder, such as `/Users/adam`
beside `/Users/ada`, is another folder, and `<path>` stands for its whole path.
It repeats until `find` finds nothing and the words hold nothing that the caller
named, at most 4 times, and else gives `<secret>` for the whole. Each round
searches the words for fingerprints the same few times, however many paths they
hold. It cuts nothing. A tool that cuts does so after the clean. No form can
come to be when an end is cut off, and the property test holds that.

The stand-ins are fixed. A free stand-in could itself be a path.

**Libraries looked at**, their source read on 25 December 2026:

| Crate | What it is | Why it is not taken |
|---|---|---|
| `leakguard` 1.0.1 | redaction of words, no dependency, MIT or Apache-2.0; the nearest | It finds no path. It has no form for the tokens of GitLab, npm, PyPI, Hugging Face and others of the table, nor for a bearer token, so weir's own patterns would stand beside it. A new version of it would also change what a store refuses. |
| `secrets_scanner` 0.2.3 | a scanner of files with a set of rules, on `regex` and `aho-corasick` | It brings a command line, a walk of folders and an HTTP client into each deciding crate. |
| `secretscan` 0.2.5, `ripsecrets` 0.1.11 | command lines that scan a repository | They read files and folders, and clean no words. |
| `redact-core` 0.14.0 | redaction of personal data | It brings ciphers and `regex`, and finds no path of a computer. |
| `linkify`, `shellexpand`, `path-clean` | web addresses in words; the expansion of `~`; a tidy form of one path | None finds a path inside words. |
| `regex` 1.13.1, in the tree already | patterns | The forms are plain scans. A tool's deciding crate would get a large dependency for them. |

The list of issuers' prefixes is data, and `leakguard`'s list was read beside
the two of the tools.

- Not taken: a module of `weir-resident`. A deciding crate cannot take it.
- Not taken: a secret by its key's name, such as `token`. An event's field that
  names a secret's name is allowed, and the value is what counts.

### 2. The check of one event

```rust
pub fn check(spoken: &Spoken, fields: &Fields, lost: Option<&str>,
    client_id: &str, principal: Option<&str>, name: &str, args: &Value)
    -> Result<(), Unfit>;

pub struct Spoken {
    pub names: &'static [&'static str],
    pub check: fn(&str, &Value) -> Result<(), Refused>,
    pub makers: &'static [(&'static str, &'static str)],
}
```

`lost` is the name of the event that records a restored history's loss, where
the tool names one. `check.rs` checks in this order, and gives the first
failure:

1. the size;
2. the name, one that the cloud speaks for the store;
3. each text and each object key of the arguments, in their order: a secret,
   then a path or a folder that the tool knows;
4. the arguments against the version;
5. the maker;
6. the tool's own check.

The search comes before the arguments, since a refusal of the arguments gives
a place by its keys, and a key can hold a secret. The checks that the
store's object makes keep the object's order.

`Unfit` gains `Secret { field }`, `Path { field }`, `Own { field, why }` and
`OtherStore { store }`. A field is a JSON Pointer. A key that is refused gives
the pointer of its object. A pointer is shown up to the first key in which
`find` finds anything or that holds a folder of `fields`, by
`weir_words::shown_place(at, folders)`. The places that the store's check of the arguments
gives are shown so too. `weir-instance` shows the places of its failures by the
patterns alone, with no `folders`, since it knows none. Each `Display` names the
field and the reason alone.

### 3. What a tool says at the opening

`Opening` gains one public field, `fields: Fields`. `Opening::new` and
`Opening::ledger` set it empty. `weir_ledger::opening` sets it to
`weir_ledger::fields()`, which names each field of the ledger's events that holds
a key, a credential id, a signature, a root, a checkpoint or a nonce.

```rust
#[derive(Clone, Default)]
pub struct Fields {
    /// Fields that may hold a path, `(event, pointer)`.
    pub paths: &'static [(&'static str, &'static str)],
    /// Fields that hold an identifier, in which a mixed run is no secret.
    pub identifiers: &'static [(&'static str, &'static str)],
    /// Folders of the computer that no text may hold, wherever they stand.
    pub folders: Vec<String>,
    pub own: Option<Arc<dyn OwnCheck>>,
}

pub trait OwnCheck: Send + Sync {
    fn check(&self, name: &str, args: &Value) -> Result<(), Fault>;
}

pub struct Fault { pub field: &'static str, pub why: &'static str }
```

`*` in a pointer stands for one item of a list or one value of a map. `Fault`
holds only words that the program fixes, so no value can get into a refusal. A
tool that knows a live secret, such as one that it gave an agent, looks for it
in its `OwnCheck`, which can keep state behind its `&self`. It looks there too
for a folder that it learns of after the opening. `folders` holds those that it
knows at the opening, such as its user's home, which holds most others.

In a field of `identifiers`, a word of 43 or more characters of base64, with a
small letter, a capital and a digit, is no path, though it can open with a
slash. Nor is a line of base64, however short, in an armored block, between
`-----BEGIN ` and the next line that opens with `-----`. One that opens with a
folder of a computer's root is a path in both. A folder of `folders` is refused
there too. A long name with a digit, such as a test's, is a mixed
run, so its field belongs there.

An opening with `paths` that also has `attached` or `given` is refused with a
new `OpenError::PathsSync { store }`, before a folder is made. A store that does not sync today can
sync tomorrow, and it then sends what it holds. So the way to sync decides, not
whether `host.toml` names the drive now.

weir names `/restored/root` and `/ledger/root` of the event in `Opening::lost`
as identifiers itself, since a root in base64 is a mixed run.

- Not taken: `Fields` within `Spoken`. `Spoken` is what the cloud speaks, and
  the cloud knows nothing of these.
- Not taken: no mixed run in the check at all. It is the one form that finds a
  token of an issuer that nobody listed.

### 4. Only a checked event can be written

`CheckedEvents<'a, E>` is private to the crate and lives in `check.rs`. It holds
the events and a borrow of the open store that they passed for. Its one maker,
`CheckedEvents::of(store, events)`, checks each event in order and gives the
first that fails. A tool's commit is `CheckedEvents::write`, which writes to the
store that it holds, so events never go to a store that they were not checked
for. `commit_at` numbers its batch from a `CheckedEvents` alone.

- `OpenStore::commit(Vec<EventInput>)` keeps its form. It checks and then
  writes. It is the one writer for an event of no thing.
- `commit_at`, the socket's commit, and the loss entry go the same way.
- `store()` and `leader()` are private to the crate.

**The compile-fail case.** The doc of the module `check` holds one short program
that opens a store, commits and reads, and builds. Beside it stand four that are
the same but for one thing, each marked `compile_fail`: the store, the leader, the
name `CheckedEvents`, and a `Queryable` of the program's own handed to `watch`.
`compile_fail` passes for any fault, so the first program is what shows that the
one thing is the fault. `weir-resident` turns `doctest` on for them. Its two
examples marked `ignore` stay so.

A tool reads through two values:

| Value | Reads |
|---|---|
| `Tables`, from `OpenStore::tables()` | rows by SQL and by a LiveStore query |
| `Log`, from `OpenStore::log()` | `events(&EventQuery)`, LiveStore's own query by numbers and names; `rows(sql, binds)` over the log; `sync_state()`, LiveStore's watch of the heads and of what waits |

`Log::rows` prepares the statement and refuses it unless SQLite says that it
only reads and it gives rows by its form. `OpenStore::log()` gives none once the
store's shut has begun. The tools' uses of the two calls, read at their `main`, are these
reads: rows of the tables, events between two numbers, counts over the log, the
heads, and whether an event waits to go.

`Tables::read` and `OpenStore::watch` take a `ReadQuery` in place of LiveStore's
`Queryable`. It is a closed trait, held by `DbQueryDef<T>` alone, the one form
that the tools hand it, so `Watch<DbQueryDef<T>>` stays as it is written.

- Not taken: a public `CheckedEvents`. A tool would hold it past a change of the
  store and needs it for nothing.
- Not taken: `trybuild`. It compares the compiler's words, which change with each
  Rust, and builds the crate a second time. Rust's own doc tests need no
  dependency.
- Not taken: a rule in the gate that looks for callers of a commit. The type
  does its work.
- Not taken: `store()` behind a feature of the kit. Any crate can turn a feature
  on.

**What a sync brings** is not checked, since the cloud took each event from its
writer. A test without the kit's fake cloud stands in for a sync with
`kit::brought(&store, events)`, the one call that writes unchecked. It is in the
kit's module, under the feature `kit`, which a tool turns on for its tests alone.
It writes the events that it is given and hands out neither LiveStore's store nor
its leader. The events have the store's own client, so a test that needs another
writer uses `Cloud::write`.

### 5. A decision is checked whole

A turn does this, each step before the next:

1. It looks for a repeat, and holds the rules of decision 6 to the events.
2. It checks the host's events against the host's store and the thing's events
   against the thing's store. Both must pass.
3. It takes the ids of the acts that the decision begins, by `reserve`.
4. It writes the host's `CheckedEvents`, and then the thing's.
5. It answers and starts the acts, once the events stand.

The check is inside the turn, at the one place where the queue commits. There is
no other way beside it.

**A refusal of the check** goes the way of `reserve`'s refusal. It is
`Unanswered::Failed` with the refusal's words, and it waits for what the state
rests on. The message is decided again where that fell. An act's end is tried
again, and shows in `Queues::waiting`.

**One store refuses.** What happens depends on why:

| Why | The host's store | The thing's store | The caller |
|---|---|---|---|
| an event of either store does not pass the check | nothing | nothing | the refusal |
| the host's store does not take the commit, as where it is busy | nothing | nothing | the store's words |
| the host's store took its events, and the thing's store does not take the commit | holds its events | nothing | the store's words; no act runs, and the decision does not count |

The two stores are two files, so the third row cannot be ruled out. An event for
the host's store says only something about the computer, and must do no harm
alone. A later ask with the same id is decided anew.

**The words of `reserve`** are: "the act `X` had begun already, and its end did
not stand when this was decided, so it does not begin again". That is true where
the act has no recorded end, and where its end waits for the order.

The tool says each event's store by `write_on_host`, `write` or `begin`. Where
the target store does not speak an event's name and the other one does, the
refusal is `OtherStore`, which names the store that speaks it.

- Not taken: weir picks the store by the event's name. Two stores can speak one
  name, and the function would then not say where its event goes.

### 6. A request and its repeat

```rust
Message::Request { id: String, request: D::Request }
Queues::request(thing, id: impl Into<String>, request)

trait Records<D> {
    /// The id of the request that `event` is of, or none.
    fn cause(&self, event: &D::Event) -> Option<String>;
    /// The events that the tables applied under `id`, the host's first, each
    /// store's in the order of their write; empty where the thing's own store
    /// applied none.
    fn answered(&self, tables: &Tables, host: Option<&Tables>,
        thing: &D::Thing, id: &str) -> Result<Vec<D::Event>, String>;
}
```

The id names the cause of the request, such as one press of a button or one
call of a command, and is of one thing. weir makes none: only the caller knows
that two asks are one.

**The turn of a request.** It reads `answered` with the state, in the same whole
read. Where that gives events, the turn ends there: the answer is those events,
the function is not called, and the turn writes and starts nothing. Where the
session still holds an event that the leader has not given back, the turn looks
again, since a stop would lose events that only the session holds. It waits 1
millisecond before the second look and twice as long before each later one, to
at most 100 milliseconds, so a leader whose disk stalls has its state read
seldom. The queues' stop ends the wait. Each look at a thing's state that finds
the tables between two steps waits in the same way. Else the function decides. Then each event of the decision must give the id by `cause`.
A decision with any step must hold a `write` or a `begin`, so that the thing's
own store knows it. Otherwise the turn fails before the check.

A decision with no step at all stays an answer. It wrote and started nothing,
so to decide it again does no harm.

**A repeat while the first is open.** The queue takes one message at a time, so
a repeat takes its turn after the first and finds its events in the tables. On a
thing whose events stand on sync it is a decision with no event, and waits for
the events that it rests on, as `resident-queues` has it. Where they fell, both
messages go back in their order, and the first is decided again before the
repeat.

**What is not kept.** A refusal and a failure write nothing, so a later ask with
that id is decided on the state of that time. weir keeps no copy of a refusal:
it would be state in memory that a restart loses.

**A read whose write is not known to stand.** Where a decision's commit is not
held in time, its turn fails and starts nothing, though its events may stand. An
act has its begin event, and the look for unfinished acts hands it over. A read
has none, and a repeat would start none, so the turn queues news of the thing.

**The restart cases**, `restart_cases(new: impl Fn() -> S)` for a tool's
`RestartScenario`, take the request as its thing, its id and what it asks:

```rust
fn request(&self) -> (Thing, String, Request);
```

They use the same id after the stop before a commit. In the run with no stop,
once the act has ended, they make the request a second time. It must get as many
events, and neither store may hold a new event nor the outside a new effect.

- Not taken: a table of weir's own for the ids. weir writes no event of its own,
  and the tables are built from events alone.
- Not taken: a repeat that joins the first in memory. It needs a second way to
  answer, a refusal that can be copied, and does nothing after a restart.
- Not taken: a repeat known by an equal request. Two people can ask for the same
  thing.
- Not taken: a request that only reads with no event. Its repeat would start the
  read again. A tool sends news where it wants the outside read again.

### 7. A writer's way in

`weir_instance::write(versions, name, &value)` walks the value beside the file's
schema as `read` does. It gathers each property that `read` would leave out.
Where there is one, it answers `Refused::Lacking { name, fields }`. A name of a
property in which `find` finds anything gives its object's pointer in place of
its own, and so does such a key on the way to the property. Else it answers as
`check` does.

The generator writes `Event::write(name, args)` over it, beside `read`. `check`
stays as it is, and names no property, since it also judges what a caller on
the network sends.

The name says what it is for, and it is the one that weir's list of open points
gives. `Event::write` takes JSON and gives a typed event; it commits nothing.

The generated files that the tree holds, the fixtures and `weir-ledger`'s
events, hold it too. The docs of `Event::read`, `Event::check` and
`weir_instance::read` send a writer to `write`.

### 8. One position for each writer

```rust
pub struct Numbered<E = Event> { pub number: Number, pub writer: String, pub event: E }
pub struct Position { pub reader: Reader, pub writer: String, pub number: Number, pub key: Key, pub at: Time }
```

A store settles the events of one writer in the order they were written. An
event of another writer can settle before them, and before a delivery that a
reader confirmed. One position for each reader would take that delivery as
confirmed, though nobody read it. So a position is kept for each pair of reader
and writer, and a delivery is held against its own writer's. The stored forms
and the arguments of the calls stay. Two claims say this in their proposed
versions: `a-reader-keeps-its-own-position@a8917cf2f18c` and
`a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position@b9cee5cb84db`.

A delivery's writer is that of the first event under its key. Where two writers
recorded the key before the confirmation, nobody can say which of the two the
reader read. The confirmation then takes that key alone and moves no position,
else it would take the other writer's earlier deliveries too. `confirm` and
`deliver` give such a confirmation as a `Position`, and `pending` lists none for
it.

Only what lies before the confirmation counts. A store keeps every event that
the confirming client saw before its confirmation, so a second writer's event
after it was not seen, and moves no position back. A rebase can also put a second
writer's record before the confirmation. The key is then one of two writers, so an
earlier delivery that was confirmed through it alone is pending again, and is
handed over a second time. A caller that hands over several confirms each of them,
and then nothing comes back. `PendingDelivery` names the writer of each.

`read_after` keeps one number over all writers, since its caller gives a number
that is settled. A log with one writer answers as it does with one position for
each reader.

- Not taken: the writer in the stored forms. The store's own event names it.
- Not taken: a set of confirmed keys for each reader. A confirmation of the last
  delivery would no longer take the earlier ones of its writer.

## Risks / Trade-offs

- [A store that syncs whose events hold a path in their words, such as a design
  text that names a file of the home folder, or a message kept byte for byte, is
  refused] → The tool cleans those words. No setting lets a synced store hold a
  path. Words that must stay byte for byte, such as a message, are in the host's
  own store, which never syncs and can name their field in `paths`. A delivery
  in a drive's store is an end alone, whose words are cleaned before it is
  recorded.
- [An absolute route such as `/api/notes`, a JSON Pointer or a slash command
  opens a word as a path does] → Cleaning puts `<path>` for it. A store that
  never syncs can name the field.
- [An identifier that is a mixed run is refused] → The tool names its field in
  `identifiers`, and a test that commits one of each event shows which.
- [An act's end whose event is refused is tried again for ever] → It shows in
  `Queues::waiting` with the refusal's words. A tool cleans an outcome's words
  before it decides on them.
- [The host's store took its events and the thing's commit then failed, as where
  the leader is busy] → The decision does not count, as today, and the host's
  events stay. A later ask with the id is decided anew. So the tool's table of
  the host's store keeps, for each id, the events of the last write. The doc of
  `answered` says this.
- [Three existing tests make a request that only retries or reads] → Their
  tests' tool writes an event with the retry and with the read.
- [Each text of each event is scanned] → An event is at most 900,000 bytes, and
  the scan passes over it once for each form.

## Migration Plan

weir's version carries the change, and a tool takes it when it moves its pin.
A tool then:

1. puts `Log` and `Tables` in the place of `leader()` and `store()`;
2. gives each request an id, holds it in each event of the request, and gives
   `cause` and `answered`;
3. names its `Fields`, and drops its own copy of the patterns and its own
   writer;
4. makes its events from JSON by `Event::write`;
5. cleans words from outside with `weir_words::clean`;
6. gives each event that it hands to `weir-delivery` its writer, the `client_id`
   of the store's event.

A tool that has no queues yet needs 1, 3, 4 and 5 alone, and only a tool that
uses `weir-delivery` needs 6. Events that a store
holds already are read as before, since only a write is checked. A tool goes
back by its pin.

A tool that has a check of its own for each event moves its bounds and its look
for a live secret into its `OwnCheck`. It names its keys, digests, signatures
and ids as `identifiers`, and hands the values of its secret variables to
`Known`. A cut of long words comes after `weir_words::clean`. A tool that makes
an event for a write through `Event::read` moves to `Event::write` with its pin.
A tool that opens the ledger's copy with a schema of its own gives the opening
`weir_ledger::fields()`.
