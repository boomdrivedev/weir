# Proposal

## New names

- `[[gates]]`: the tables of an inbox's settings that say, in order, which news passes by itself and which waits for a yes.
- `policy`: the key of a gate that says which, with the value `auto` or `manual`.
- `Gates`, `Gate` and `Gates::read`: the Rust types of an inbox's gates and of one gate, and the function that reads them from the settings.
- `Gates::for_signal` and `Gated`: the Rust function that finds a signal's gate, and its answer.
- `PromotionPolicy`: the Rust type of `auto` and `manual`.

## Why

Curation sorts the news of a drive's inbox, and today nothing in weir can say which of it may pass with no question. The accepted design gives an inbox's settings `[[gates]]` for that, and names weir's crate `weir-policy` as their one reader, so each tool that reads an inbox's gates waits for this reader.

## What Changes

- weir reads an inbox's `[[gates]]` from the text of its settings, in order. Each gate has a `name`, a condition under `match` and a `policy`, `auto` or `manual`.
- For a signal, weir gives the first gate whose condition holds, and with it `auto` or `manual`. Where no gate's condition holds, the answer is `manual`, with no gate.
- An `auto` gate that does not name its sources is refused, with what to write in its place.
- Each other gate out of its form is refused in the same way: the refusal names the field, and says what is wrong with it.
- A gate reads facts alone. It reads no age and no soak, which the reader of a condition refuses there already.

Left out of this change, each a piece of work of its own:

- A gate's `approvers` (`every-tools-policy-spells-a-gate-with-require-policy-and-approvers@e471d67704b1`, point 6). Until weir reads them, a gate that holds `approvers` is refused, so no list of approvers is passed over in silence.
- A rule's own `policy` and `approvers` (the same point).
- What a tool does with the answer: the batch, its event and its cards (`a-batch-that-passes-its-gates-is-one-event-and-curation-hands-it-over-in-one-file@fcead2aaae5b`, points 2 to 6). Those are not weir's.

## Capabilities

### New Capabilities

- `inbox-gates`: an inbox's gates, read and checked whole from its settings, and the gate that a signal passes, `auto` or `manual`.

### Modified Capabilities

None. The form of a condition, and the refusal of an age and a soak outside an inbox's rule, stand in `policy` and do not change.

## Impact

- Code: `crates/weir-policy` alone, with its lines in `README.md` and in the root `Cargo.toml`. No new dependency.
- Tools: nothing changes for a tool until it moves its pin of weir and calls the new functions. `Policy::read` and `People::read` keep passing over the settings' other tables, `[[gates]]` among them.
- Data: no record and no stored format changes.
