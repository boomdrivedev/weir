# Design

## Context

See proposal.md for why. weir-resident gives a tool its store, its
sync, its waits, its children, its tasks and its test kit. It gives no
socket yet: each tool of the family writes its own socket, its own
`hello` and its own version check, and the three checks differ.

- One resident keeps the rule first. Its client compares its version
  with the version of the resident's `hello` as three release numbers,
  and any other text is no version, which is neither older nor newer.
  A newer client asks for a take-over one time. The resident restarts
  in place as the client's executable, with the same process id. The
  resident records the newest version that has run, as JSON in its own
  folder, never lowered, and an older tool starts no resident and says
  why, naming the file to remove.
- One resident's client asks any resident of another version to end.
  On 2026-12-12 that client was the older one.
- One resident's client sends `<client>/<version>` in its `hello`, and
  the resident answers with its own version and keeps no record.

None of them writes why its resident ends. One writes its start and its
end in a log of its own, with no reason.

The claims that this design rests on:

- `an-older-client-never-ends-a-newer-resident@354bd512a4c9`: the rule
  that the version parts hold.
- `a-resident-writes-why-it-ends@7a87b4533fd9`: the rule that the end
  line holds, and the line for a run that wrote none.
- `one-weir-crate-holds-the-residents-skeleton-and-its-child-ownership@2fc68fc854a9`:
  weir-resident holds both rules, so each resident keeps them alike.
- `the-residents-skeleton-is-the-one-weir-crate-that-keeps-state@378624c881e2`:
  the record and the mark are state that weir-resident keeps in the
  tool's state folder.
- `residents-speak-json-lines-over-a-unix-socket@e206fd1f4f9f`: a
  client and a resident say their versions in the `hello`, which each
  tool's socket code still reads.
- `a-newer-command-replaces-an-older-host-process@0bd99319aba5`: the
  first resident's form of the rule, whose comparison of versions and
  whose words of refusal this design takes.
- `the-service-manager-starts-each-resident@9df5246047d7`: a resident
  that the service manager kills writes nothing, so the next start
  says so.
- `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`:
  weir-resident takes the version that the tool gives, and reads none
  of its own (decision 2).
- `every-record-names-its-format-and-major@3f35f0f82cd3` and
  `records-are-recutils-at-rest-and-json-in-flight@6cd01331cb88`: the
  record and the mark are recutils, each with its format first, as a
  child's record is.
- `the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock@aed40c61e3b7`:
  each line's time comes from the run's clock, which a test pauses.
- `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`
  and `weirs-test-code-names-no-tool-either@eefaa714b65f`: the tool
  gives its resident's name, and no code or test names a tool.
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`
- `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`,
  `a-rule-over-every-input-is-one-property-test@e907c4f925b9` and
  `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`:
  how the tests hold the parts (decision 9).

## Goals / Non-Goals

**Goals:**

- One comparison of versions, one record of the newest, one decision
  of a client's reach and one answer to a client's ask, which each
  tool's socket code calls.
- One line for each end of a run, in one form, written by weir.
- A run that wrote no line is found at the next start.

**Non-Goals:**

- The socket, its start lock, the `hello` and its form, a client's
  start or reach of a resident, and the end when idle. They stay each
  tool's until a change of their own puts them in weir-resident.
- A restart in place. The resident that a client takes over from ends
  or restarts in place as its tool chooses; the claim allows both.
- A version of weir-resident's own. The tool gives its version.
- Any tool's move onto these parts, and any read of a tool's own
  record. Each tool moves in a change of its own, and nothing migrates.
- A line for a refused ask. The resident runs on, and its tool can say
  what it refused.

## Decisions

### 1. Two modules: the version and the run

`src/version.rs` holds what a client and a resident both read: the
comparison of versions, the record of the newest, and the client's
reach. `src/run.rs` holds what a resident alone does: its run's start,
its answer to a client's ask, and its end with its line.

```text
client                                   resident
------                                   --------
hello -> resident answers V              Run::start(state, name, own, clock, log)
version::reach(state, own, Some(V))        refuse if own < newest (line to log)
  Use       -> ask as before               line for a last run that left its mark
  TakeOver  -> ask "take over" one time    raise resident/newest to own
no answer:                                 write resident/run
version::reach(state, own, None)         run.answer(&Ask) -> Why | Refused
  Start     -> start a resident          run.end(Why)
  StartNone -> say why, start none         line "ends: ..." to log
                                           remove resident/run
```

- Not taken: one module. The client never starts a run, and a run
  never decides a reach.
- Not taken: put the socket in weir-resident first. The three tools'
  sockets speak three forms, and a change of their own reconciles them.
  The rule cannot wait for that.

### 2. A version is the tool's text of three release numbers

`Version` is three `u64`s, read from text such as `0.39.0` and ordered
number by number. `Version::parse` gives none for any other text: an
empty text, two or four numbers, an empty number, a sign, or a
pre-release. Every part takes the version as text, as a `hello` and an
ask carry it, so no version and an unread version are one case. No
version is neither older nor newer than any version.

The tool gives its version. weir-resident reads none of its own: a
build names its revision and no version
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`),
and where a tool reads its version is the tool's.

- Not taken: compare revisions. A revision has no order without the
  repository's history, which a resident does not hold.
- Not taken: a pre-release as a version. No version that the family
  names has one, and one rule of three numbers is the first resident's.

### 3. The record of the newest is `resident/newest`, recutils, written whole

```text
format: weir-newest/1
version: 0.39.0
program: /opt/tool/0.39.0/bin/tool
```

`program` is the run's executable as `std::env::current_exe` gives it,
and is left out where it gives none. weir makes `resident/` in the
state folder that stands, and never makes the state folder. A write is
a temporary file in `resident/`, persisted over `newest` by a rename,
through `tempfile`, which the crate already takes. A reader thus reads
the old record or the new one, never a part.

The record does not read where its first field is not `format`, where
its format is not `weir-newest/1`, or where it names no version. A
record that does not read refuses a start, since a record of a later
major is a newer tool's (`every-record-names-its-format-and-major`).

- Not taken: JSON, as the first resident keeps it. Records are recutils
  at rest (`records-are-recutils-at-rest-and-json-in-flight`).
- Not taken: a path that the tool names. One path in each state folder
  lets every tool's record read alike.
- Not taken: read a record that does not read as no record. A newer
  tool's record would then let an older tool start.

### 4. A run starts in one call, in a fixed order

`Run::start(state, name, version, clock, log)` runs once the tool holds
its resident's lock, so one run at a time uses the state folder. It:

1. reads `resident/newest`. Where it names a newer version than the
   run's, or does not read, it writes `starts no resident: <words>` to
   the log and gives `StartError::Refused`, and changes no file;
2. reads `resident/run`. Where it is there, it writes the line for the
   last run (decision 7);
3. raises `resident/newest` to the run's version, where the run has
   one and the record names an older one or none;
4. writes `resident/run` whole, as decision 7 gives it.

A failure to make `resident/` or to write a file gives
`StartError::Io`, naming the path. The refusal's words take the first
resident's: `0.37.0 is older than 0.39.0, which has run as this
resident (/opt/tool/0.39.0/bin/tool): run 0.39.0 or newer, or remove
<state>/resident/newest to run 0.37.0 on purpose`. The tool puts its
own name before them.

### 5. A client's reach is one decision

`version::reach(state, own, answered) -> Reach`, where `answered` is
the version that the resident's `hello` gave, or none where no resident
answers:

| A resident answers | client vs resident | client vs record | Reach |
|---|---|---|---|
| yes | newer | not older, or no record | `TakeOver` |
| yes | any other | any | `Use` |
| no | any | not older, or no record | `Start` |
| no | any | older, or the record does not read | `StartNone(words)` |

`TakeOver` tells the client to ask one time. What the client does
after the answer, wait for the resident to go and start its own, or
meet the restarted resident, is its socket code's.

### 6. A resident answers a client's ask against the newer of its version and the record

`Run::answer(&Ask) -> Result<Why, Refused>`, with
`Ask::TakeOver { version }` and `Ask::End { version, pid }`. The bar
is the newer of the run's version and the record's:

- a take-over passes only where the client's version is newer than the
  run's and not older than the record. A client of no version, or of
  the same version, is refused: neither is shown newer;
- an end passes unless the client's version is older than the bar. A
  client of no version is not older, so its end passes, as the first
  resident's does.

A pass gives the `Why` that the tool passes to `Run::end`:
`Why::TakeOver(version)` or `Why::Asked { version, pid }`. The `pid` is
the one that the tool gives, which its socket can read from the
connection's peer.

- Not taken: let a client of the same version take over. It gains
  nothing, and a restart in place would run the same executable.
- Not taken: refuse an end from a client of no version. A test's
  client, or a build of main, could then end no resident at all.

### 7. The mark of a run is `resident/run`

```text
format: weir-run/1
pid: 4242
version: 0.39.0
started: 2026-12-12T05:00:00Z
```

`version` is left out for a run of no version. `started` is the run's
clock at its start. A start that finds the mark writes
`the last run, of 0.39.0, pid 4242, started 2026-12-12T05:00:00Z,
ended with no line`, or, for a mark that does not read, `the last run
ended with no line, and its mark does not read: <why>`.

`Run::end(self, why)` writes the line, then removes the mark. A process
that dies between the two leaves a mark after its line, and the next
start says that the run wrote no line: the log says too much, never too
little. A run that a tool drops with no end leaves its mark too, and
the next start says so. `Drop` writes nothing, since it does not know
why.

A restart in place ends the old run with `Why::TakeOver` before its
exec, which removes the mark, and the new image starts a new run with
the same process id. Where the exec fails, the tool starts a new run
and goes on.

- Not taken: read the end of the log. The log is the tool's: it can be
  its standard error under the service manager, or a file that a
  client moves aside as it starts a resident.
- Not taken: check whether the mark's process still runs. The tool
  holds its lock, so a mark that a start finds is a run that is over.

### 8. Each line is the time, the resident's name and the words

`<UTC time to the second> <name>: <words>\n`, as the family's resident
logs write each line, the time from the run's `tasks::Clock`. A line
break in the words is a space. The log is a `Box<dyn Write + Send>`
that the tool gives, its standard error or a file, and each line is one
`write_all` and a `flush`. The words of each end:

| Why | Words |
|---|---|
| `Idle(limit)` | `ends: idle for <seconds>s` |
| `TakeOver(version)` | `ends: <version> takes over` |
| `Asked { version, pid }` | `ends: asked to end by <version>, pid <pid>`, or `by a client of no version` |
| `Signal(signal)` | `ends: signal <SIGNAME>` |
| `Error(words)` | `ends: error: <words>` |

- Not taken: `tracing`. weir-resident logs through no subscriber, and
  a tool's subscriber can drop or filter a line that must be written.
- Not taken: weir opens the log by its path. Each tool's log is where
  its service manager or its client puts it.

### 9. Unit tests on scratch folders, with properties and tables

`src/tests/version.rs` and `src/tests/run.rs` run with no process
started, each in a scratch state folder from `tempfile`, the run's
clock on a paused current-thread runtime, and the log a shared buffer.
`proptest`, already a workspace dependency, gives the three rules over
every input: the order of versions, the record never lowered, and an
older client never ending a newer resident. One table of cases each
holds the texts that are no version, the records that do not read, and
the marks that do not read, each answer compared as text.

## Risks / Trade-offs

- [A tool whose build names no version gives none] → Its runs and its
  clients are of no version, so none takes over and none is refused,
  and an end that such a client asks passes. The rule then holds only
  between tools that give a version. Where a tool reads the version
  that timber's index gives its bytes is the tool's, outside weir.
- [A record that does not read blocks every start] → The refusal names
  the file and says that removing it lets a resident start, as the
  claim allows a person to.
- [A crash between the line and the mark's removal] → The next start
  says that the last run wrote no line, after a line that it wrote.
  The log says too much, never too little.
- [A log write that fails] → `Run::end` gives the error, and the tool
  ends as it would. The mark stays, so the next start says so.

## Migration Plan

None in weir. Each tool takes weir's next revision and calls these
parts from its own socket code in a change of its own. Its first run
through weir finds no `resident/newest` and writes it.

## Boom

This design's decisions 2 to 8 are proposed to Boom as
`weir-resident-keeps-a-residents-version-and-its-run-in-the-tools-state-folder`,
which rests on
`an-older-client-never-ends-a-newer-resident@354bd512a4c9` and
`a-resident-writes-why-it-ends@7a87b4533fd9`.
