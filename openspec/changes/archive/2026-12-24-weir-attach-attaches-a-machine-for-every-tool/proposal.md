# Proposal

## Why

A machine attaches to an account once, for every tool, through one flow
that weir-attach owns
(`a-machine-attaches-once-through-weir-attach-for-every-tool@2d3bc0d0975c`).
Today weir-attach gives the call alone, one tool holds the rest of the
flow, and eight tools each find the attachments' folder by code of their
own, whose copies disagree. The cloud's two sign-in calls are published
and stable, so weir can now hold the whole flow.

## What Changes

- weir-attach forms the folder of the host's `host.toml` files, `weir` in
  the configuration home, from the values of `XDG_CONFIG_HOME` and `HOME`
  that its caller gives, and takes an absolute path alone.
- weir-attach attaches a machine in one flow: the check of the machine,
  the device sign-in or an attach code made in advance, the choice of the
  account's key, the attach, each own drive's join proof, the write of the
  account's `host.toml`, and one form of answer that holds `file`.
- Where the cloud answers that the account removed the machine, it joins
  again as a new machine, with the same code. The cloud does not answer so
  yet (design.md, decision 5).
- weir-attach reads an answer that its version gained a property for, a
  store's snapshot answer among them.
- weir-attach makes two more calls, a sign-in code's and its attach
  code's, and speaks host calls version 7, the newest of the published
  set that weir's shell now pins.
- weir copies the attachments and keys that a host keeps in another
  folder into its own, by one command that a person runs once on each
  machine, right at the release in which every tool moves to weir's
  folder. So no store stops.
- **BREAKING**: `key_for_attach` goes. No tool's own code calls it, and
  one tool's test does.
- weir-ledger takes the two events that the new set adds to the ledger, a
  drive's retirement asked and a drive retired.

## Capabilities

### New Capabilities

- `host-folder`: the folder of the host's `host.toml` files, formed from
  two values, and the copy into it of another folder's attachments.
- `machine-attach`: the one flow that attaches a machine, by a code or by
  a sign-in, and the form of its answer.

### Modified Capabilities

- `host-calls`: each call posts to `/host/v7/<call>`, and two sign-in
  calls join them. An answer that grew is read.
- `host-calls-schema`: the pinned copy holds versions 1 to 7, weir-attach
  writes version 7, and the two sign-in calls' bodies.
- `follow-releases`: the read posts to `/host/v7/follow-releases` and is
  held to version 7's schema.
- `host-key`: the rule of an attach's key leaves it for `machine-attach`.
- `ledger-teams`: the ledger's version 3 holds eleven events, and the
  opening names the maker of each new one.
- `ledger-read`: the two scenarios of the read's stop name an event that no
  published set holds.
- `sync-calls`: a snapshot's answer that grew is read.
- `weir-command`: `weir attachments copy`.

## Impact

- `devenv.yaml` and `devenv.lock`: the pin of the published schemas.
- `crates/weir-attach`: six new modules, the generated bodies, the calls'
  version, the snapshot ask's read and `key.rs`.
- `crates/weir-ledger`: the generated events, the opening and the classes.
- `crates/weir`: the new command, and its dependencies on `weir-attach`
  and `weir-resident`.
- A tool that takes the new weir and changes nothing else keeps the folder
  it forms today, and nothing stops. design.md says what each tool changes
  and what a person does first.
- Not reached: the cloud takes no drive's proof from a host at any
  published version, so weir signs each proof and gives it to its caller,
  and sends none (design.md, decision 8).
