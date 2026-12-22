# Proposal

## Why

A read of each resident's waits against
`no-wait-on-another-tool-holds-a-resident-past-its-bounds@0e646af9467f`
found waits in weir's own code that no limit and no halt ends. The read of
the host's key blocks a thread of the resident's runtime. The skeleton's
stop waits for each core call with no bound. A child call may name no
limit. The take of a ledger's head makes three calls in a row, each with
its own 30 seconds. Each tool that builds its resident on weir-resident
takes these waits from it, so they are fixed here first.

## What Changes

- **The key read (W1).** The host's key is read through weir-resident's
  child call, off the runtime's threads, with a limit of 10 seconds and the
  caller's halt. The key comes back through a pipe into memory that is
  wiped, and lies in no file. **BREAKING**: a credential store of host keys
  is made with the caller's child call, and its read, `key_of`,
  `key_for_attach` and `socket_upgrade` are async and take a halt.
- **The stop (W3, W4).** Each core call is given a halt that its
  resident's stop sets. A stop waits at most the bound that the tool
  gives, then says what still runs, and the runtime's drop no longer waits
  for a blocked call. A resident's stop writes why the run ends before it
  waits for anything. **BREAKING**: `Tasks::core` and `Tasks::core_caught`
  give their call the halt, and `Tasks::stop` takes its bound.
- **A child's limit (W5 to W7).** Each child call is made with a limit, and
  none can be written without one. The wait for a place under the tool's
  limit counts inside it. A call run to its end takes its caller's halt, in
  a resident and in a process with no runtime. **BREAKING**: `Call::new`
  takes the limit, `Run::output` takes the halt, and a wait on a child of a
  process with no runtime takes the halt and says what stopped the child.
- **The ledger head's take (W13).** The take's calls and its wait for the
  copy run as one group, to one limit of 30 seconds and the store's shut.
  weir-bounded holds how a group of calls in the caller's process ends.

W2 holds as built. W8 to W12 and W14 to W16 need no change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `resident-tasks`: a stop waits at most its bound, a core call is given
  the stop's halt, and the runtime's drop waits for no blocked call.
- `resident-ends`: a resident's stop writes why it ends as it begins.
- `resident-children`: each child call has a limit, which its wait for a
  place counts inside; a call ends at its caller's halt; a run can keep its
  output out of every file.
- `resident-test-kit`: a kit's real child runs to the shorter of its
  call's limit and the kit's.
- `remote-limit`: a group of calls in the caller's process ends at one
  limit or its caller's halt.
- `ledger-heads`: a take of a head runs as one group.
- `host-key`: the key's read runs through its caller's child call, to a
  limit and its caller's halt.

## Impact

- `crates/weir-bounded`: the group of calls. No new dependency or feature.
- `crates/weir-resident`: `children`, `tasks`, `run`, `ledger_head`, the
  kit and the crate's tests. It takes `zeroize`, already in the workspace.
- `crates/weir-attach`: `keychain`, `systemd`, `key`, `tokens`, `follows`,
  `socket`, `error`, and their tests.
- Each tool that takes weir changes its calls when its weir pin moves past
  this change. Those changes are each tool's own.
