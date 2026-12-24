# Proposal

## New names

- `match`: the key of a rule that holds its condition, a table of facts and the values they must have.
- `Match::read`: the one Rust function that reads a condition for every tool.
- `Reads`: the Rust choice that a caller hands `Match::read`, `Facts` for facts alone or `FactsAgeAndSoaks` for an inbox's rule.
- `Rule::condition`: the Rust field that holds a rule's condition, since `match` is a word of Rust's own.

The words inside a condition, `all`, `any`, `not`, `contains`, `exists`, `older`, `installation` and `soak_time`, stand today and keep their meaning.

## Why

A rule names a fact and its test in many words, `when = { fact = "level", in = ["patch", "minor"] }`, and a gate or a wake of a standing agent would need a second form or the same long one. Boom's `every-condition-is-a-match-in-one-form@ec5a9547e673` gives all of them one short form under `match`. The form has to change now, while no outside account holds a rule in the old one.

## What Changes

- **BREAKING** A rule writes its condition under `match`, the fact as the key and its test as the value: `match = { level = ["patch", "minor"] }`. A list holds where the fact has any of its values, and several keys in one table hold together.
- **BREAKING** `when`, and `fact` with `is`, `in`, `exists` or `contains`, are read no more. Each is refused with the new words to write in its place.
- `Match::read` reads a condition at any path of any settings file. A rule of an inbox is read through it now, and a gate or a wake can be later.
- An age and a soak are read only where the caller says that the condition is an inbox's rule. Anywhere else they are refused.
- `installation` with no `soak_time` is a fact. Beside `soak_time` it is a soak, and other facts may stand in the same table.
- A refusal gives the path of the condition, the word that is wrong and the right one.
- **BREAKING** An offer that states a fact under a word of a condition, such as `any` or `older`, is refused, since no condition could name it.

An inbox's `[[gates]]`, its keys and its reading are another change, and this one builds none of it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `policy`: a rule's condition takes the form under `match`, its refusals name the word to write, and an age and a soak are read in an inbox's rules alone.
- `facts`: an offer states no fact under a word of a condition.
- `capture-take`: one scenario spells its rule in the new form, and the take behaves as before.

## Impact

- Code: `crates/weir-policy` (the reader, its docs and its tests) and the policies in the tests of `crates/weir-capture`. `weir-policy` takes `strsim`, which `Cargo.lock` holds already, as a direct dependency.
- Tools: millpond and headwater read their rules through `weir-policy` at a pinned revision, so nothing changes for either until it moves its pin. It rewrites its own rules in the same commit. The design names each file and line, and the order.
- Data: a drive's recorded settings that hold a rule in the old form are refused by the millpond that takes this weir, until an owner saves them in the new form.
