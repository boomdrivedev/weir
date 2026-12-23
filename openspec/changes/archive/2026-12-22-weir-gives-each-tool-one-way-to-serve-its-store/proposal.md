# Proposal

## Why

One process leads a tool's store on a computer: the tool's resident. Any
other program there that needs the store must ask the resident, since it
holds the store's files locked. Today each tool writes that ask itself,
each in its own form. None gives a caller each new event as it comes, and
one that commits at the event its caller read last reads the store's
head first and commits after, so another event can come in between.

Boom decides that each resident serves its stores to a caller on its host
in one way (`each-resident-serves-its-stores-to-a-caller-on-the-host@826b5d406c94`),
and that news in millpond's store runs a source at once
(`a-channels-move-runs-each-source-that-reads-it-within-a-minute@16b7fa233b3d`).
millpond's resident needs the first to serve its commands, and an adapter
needs a way to say whose news runs it. The local console comes next.

## What Changes

- `weir-resident` serves each open store that a tool gives it, on the
  resident's own Unix socket, in JSON lines after a hello:
  - the events of a store after a number;
  - a subscription to each event that enters the store on this host,
    whether a caller, the resident or the cloud brings it;
  - a commit of one event or several, checked as the cloud checks a
    pushed event, written together or refused with the reason.
- A commit can name the last event that its caller read. The store then
  writes nothing where another event came in between, also where the
  cloud's event comes while the commit is made.
- Each answer says up to which number the store's events keep their
  numbers for good, and a subscription says when waiting events were
  numbered again, so a caller can keep its own position.
- Only a process of the resident's own user is answered.
- A tool answers its other asks on the same socket. A tool that has a
  socket of its own can answer the three asks on it through the same
  code.
- `weir-capture` reads the optional field `news` of an adapter's
  declaration: the name of the store whose news runs the adapter.

## Capabilities

### New Capabilities

- `store-serving`: how a tool's resident serves its open stores to the
  other programs of its user on its host: the socket, who reaches it, the
  hello, the three asks, their answers and their bounds.

### Modified Capabilities

- `adapter-contract`: an adapter's declaration can name the store whose
  news runs the adapter.

## Impact

- `crates/weir-resident`: a new module `serve`, a commit in `store.rs`
  that takes its numbers from the leader, and turns between it and a
  tool's own commit. `tokio` takes `net` and `io-util`, `tokio-util` takes
  `codec` and `nix` takes `user`. No new crate enters the build.
- `crates/weir-drive-id`: the form of a store's name moves here from
  `weir-resident`, beside the form of a drive's id, so that one check
  serves a store's opening and an adapter's `news`.
- `crates/weir-capture`: `Declaration` gains the public field `news`, so
  code that builds one by its fields names it, and the crate takes
  `weir-drive-id`. The moon projects that build it list that crate and
  `weir-sign` among their inputs.
- Each tool takes this through its pin of weir. No tool's socket changes
  until the tool calls it. LiveStore's fork stays at weir's pin.
