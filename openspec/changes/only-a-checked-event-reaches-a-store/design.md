# Design

## New names

| Name | What it is |
|---|---|
| `weir-words` | The crate of the patterns and the cleaning; it has no dependency. |
| `find` | The call that says what words hold: a path of the computer, a secret, or neither. |
| `Held` | What `find` found: `Path`, `Secret`, or `MixedRun`, the one form of secret that an identifier can look like. |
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
| `Log` | An open store's log and sync state, to read alone. |
| `ReadQuery` | weir's closed trait of the LiveStore queries that a tool can hand it. |
| `cause` | The tool's answer to which request an event is of, by the request's id. |
| `answered` | The tool's read of the events that its tables applied under a request's id. |
| `Event::write` | The generated way in for a writer, from a name and JSON. |
| `Refused::Lacking` | The refusal that names each property that the event's version lacks. |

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

What stands today:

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

`crates/weir-words` holds `find` and `clean`. A tool's deciding crate cleans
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
stand-in, and one slash behind a colon. `clean` also puts `<path>` for a longer
name in such a place, as `@/rootfs`, since a cut of it could leave the folder.

`clean(words, &Known)` replaces the caller's secrets, longest first, then the
known folders, the longest at each place first, then the other secrets, and then
the paths. The caller's secrets come before the folders, since one of them can
hold a folder's path. A longer name beside a known folder, such as `/Users/adam`
beside `/Users/ada`, is another folder, and `<path>` stands for its whole path.
It repeats until `find` finds nothing and the words hold nothing that the caller
named, at most 4 times, and else gives `<secret>` for the whole. Each round
searches the words for fingerprints once, however many paths they hold. It cuts nothing. A tool that cuts does so after the clean. No form can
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

`check.rs` checks in this order, and gives the first failure:

1. the size;
2. the name, one that the cloud speaks for the store;
3. each text and each object key of the arguments, in their order: a secret,
   then a path or a folder that the tool knows;
4. the arguments against the version;
5. the maker;
6. the tool's own check.

The search comes before the arguments, since a refusal of the arguments gives
a place by its keys, and a key can hold a secret. The object's three checks keep
their order.

`Unfit` gains `Secret { field }`, `Path { field }`, `Own { field, why }` and
`OtherStore { store }`. A field is a JSON Pointer. A key that is refused gives
the pointer of its object. A pointer is shown up to the first key in which
`find` finds anything or that holds a folder of `fields`, by
`weir_words::shown_place`. The places that the store's check of the arguments
gives are shown so too. `weir-instance` shows the places of its failures by the
patterns alone, since it knows no folder. Each `Display` names the field and the reason
alone.

### 3. What a tool says at the opening

`Opening` gains one public field, `fields: Fields`. `Opening::new` and
`Opening::ledger` set it empty, so their callers do not change.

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

In a field of `identifiers`, a word of 43 or more characters of base64 is no
path, though it can open with a slash. One that opens with a folder of a
computer's root is a path. A long name with a digit, such as a test's, is a mixed
run, so its field belongs there.

An opening with `paths` that also has `attached` or `given` is refused with a
new `OpenError`, before a folder is made. A store that does not sync today can
sync tomorrow, and it then sends what it holds. So the way to sync decides, not
whether `host.toml` names the drive now.

weir names `/restored/root` and `/ledger/root` of the event in `Opening::lost`
as identifiers itself, since a root in base64 is a mixed run.

- Not taken: `Fields` within `Spoken`. `Spoken` is what the cloud speaks, and
  the cloud knows nothing of these.
- Not taken: no mixed run in the check at all. It is the one form that finds a
  token of an issuer that nobody listed.

### 4. Only a checked event can be written

`CheckedEvents` has private fields and lives in `check.rs`. It holds the inputs
and the id of the store that they passed for. Its one maker takes the open store
and the events. The two calls of `store.rs` that reach LiveStore take
`CheckedEvents` and nothing else, and refuse one of another store.

- `OpenStore::commit(Vec<EventInput>)` keeps its form. It checks and then
  writes. It is the one writer for an event of no thing.
- `commit_at`, the socket's commit, and the loss entry go the same way.
- `store()` and `leader()` become private to the crate.

**The compile-fail case.** The doc of the module `check` holds one short program
that opens a store, commits and reads, and builds. Beside it stand four that are
the same but for one line, each marked `compile_fail`: the store, the leader, the
name `CheckedEvents`, and a `Queryable` of the program's own handed to `watch`.
`compile_fail` passes for any fault, so the first program is what shows that the
one line is the fault. `weir-resident` turns `doctest` on for them. Its two
examples marked `ignore` stay so.

A tool reads through two values:

| Value | Reads |
|---|---|
| `Tables`, as today | rows by SQL and by a LiveStore query |
| `Log`, from `OpenStore::log()` | `events(&EventQuery)`, LiveStore's own query by numbers and names; `rows(sql, binds)` over the log; `sync_state()`, LiveStore's watch of the heads and of what waits |

`Log::rows` prepares the statement and refuses it unless SQLite says that it
only reads. The tools' uses of the two calls, read at their `main`, are these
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

### 5. A decision is checked whole

A turn does this, each step before the next:

1. It looks for a repeat, and holds the rules of decision 6 to the events.
2. It checks the host's events against the host's store and the thing's events
   against the thing's store. Both must pass.
3. It takes the ids of the acts that the decision begins, as `reserve` does today.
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

**The words of `reserve`** become: "the act `X` had begun already, and its end did
not stand when this was decided, so it does not begin again". That is true where
the act has no recorded end, and where its end waits for the order.

The tool says each event's store by `write_on_host` or `write`, as today. Where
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
    /// store's in the order of their write; empty where they applied none.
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
again, since a stop would lose events that only the session holds. Else the
function decides. Then each event of the decision must give the id by `cause`.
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

**The restart cases** give the request an id, use the same one after the stop
before a commit, and make the request a second time in the run with no stop.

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
its own. Else it answers as `check` does.

The generator writes `Event::write(name, args)` over it, beside `read`. `check`
stays as it is, and names no property, since it also judges what a caller on
the network sends.

The name says what it is for, and it is the one that weir's list of open points
gives. `Event::write` takes JSON and gives a typed event; it commits nothing.

The generated files that the tree holds, the fixtures and `weir-ledger`'s
events, are written again. The words of the crates' docs that send a writer to
`check` first name `Event::write`.

## Risks / Trade-offs

- [Flume's `v4.Delivery` stays in a drive's store and holds a message's words byte
  for byte, a path among them, and its writer passes over versions before 10] →
  weir refuses such an event in a store that syncs. The ruling lets only the
  host's store hold a path. So Flume needs a ruling on its earlier versions
  before it takes this weir. The planner has the question. weir's tasks do not
  depend on the answer, which is about what Flume writes.
- [Another store that syncs whose events hold a path in their words, such as a design
  text that names a file of the home folder, is refused] → The tool cleans those
  words. No setting lets a synced store hold a path. A tool whose events must
  keep such words whole needs a ruling before it takes this weir.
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
  tests' tool writes an event with the retry, and takes a read from news.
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
5. cleans words from outside with `weir_words::clean`.

A tool that has no queues yet needs 1, 3, 4 and 5 alone. Events that a store
holds already are read as before, since only a write is checked. A tool goes
back by its pin.

**Flume removes**, read at its commit `c68060c5e0`:

- `machine/writer.rs` whole, with its tests, and the calls to `writer::write`;
- in `machine/words.rs`, the patterns, `without_secrets`, `without_paths` and
  `clean`. It keeps its cut at 8,000 characters, after `weir_words::clean`;
- in `own.rs`, the prefixes and the shapes of a token. It keeps its rule on a
  key's name and on variables, for a person's settings, over `weir_words::find`;
- `.config/ast-grep/rules/one-event-writer.yml`, its test, and its line in
  `check-fence.sh`;
- of its change's tasks, what 2.3 to 2.6 still have to build.

Flume brings the secret of each live start in its `OwnCheck`, the fields of the
type `host_path` of the host's store as `paths`, and its ids as `identifiers`.
It keeps its look at a request's words before the queue, by `weir_words::find`.

**Sluice brings** the bounds of its lists in its `OwnCheck`, and its keys, digests
and signatures as `identifiers`. It gives each request the id of its cause. It
drops the shapes of `scrub.rs` for `weir_words::clean`, and hands the values of
its secret variables to `Known`.

**The next pins.** A tool that makes an event for a write through `Event::read`
moves to `Event::write` with its pin. Rollway does so in six places: answer,
approval, policy, propose, run and draft. Timber and Flume call `read` too.
