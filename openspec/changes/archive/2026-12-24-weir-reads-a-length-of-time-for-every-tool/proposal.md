# Proposal

## New names

- `weir-duration`: the Rust crate that holds the one reader of a length of time, with no dependency.
- `parse_duration`: the function that reads a text such as `90m` and gives the time, or the refusal.
- `DurationOptions`: what a caller says of its key, its least time, its greatest time and whether a bare number counted seconds.
- `DurationOptions::min` and `DurationOptions::max`: the least and the greatest time that the key takes.
- `DurationOptions::suggest_seconds`: says that the key counted seconds, so that the refusal of a bare `30` gives `30s`.
- `DurationError`: the refusal, one line for a person.
- `DurationError::suggestion`: the text to write in place of the wrong one, where there is exactly one.

The units `s`, `m`, `h`, `d` and `w` are the accepted rule's.

## Why

Ten readers of a length of time stand in eight of our repositories, and they take different units: `1d` works in one file and fails in the next, `1h30m` works in one tool alone, and two readers take a number with no unit. The accepted rule `a-length-of-time-is-a-whole-number-and-one-unit@90e119624628` gives one form and puts its one reader in weir. The form has to settle now, while no outside account holds a file.

## What Changes

- A new crate reads a length of time: a whole number and one of `s`, `m`, `h`, `d` or `w`. It takes a least and a greatest time from its caller, and keeps no state.
- Its refusal says what is wrong and what to write: `90m` for `1h30m`, `30s` for a bare `30` of a key that counted seconds. A time out of range is refused with the least and the greatest that the key takes.
- A kind's `quiet` and a guard's `older` are read by it, so each takes `d` and `w` too.
- A policy's `older` and `soak_time` are read by it, so each takes `s` and `w` too.
- **BREAKING** A number that starts with a needless zero, such as `007s`, is refused, with `7s` to write. A kind and a policy took it before.
- **BREAKING** `weir-policy` gives a length of time as Rust's own `Duration`, and its type `Span` goes.

No other repository changes here. The design names each reader, writer, file and line, and the order.

## Capabilities

### New Capabilities

- `duration`: the one form of a length of time, its limits and its refusals.

### Modified Capabilities

- `kinds`: a stage's `quiet` is a length of time in any of the five units.
- `statechart-kinds`: a guard's `older` is one too.
- `policy`: a rule's `older` and `soak_time` are lengths of time in any of the five units, and a refusal gives the right form.

## Impact

- Code: the new `crates/weir-duration`; `crates/weir-kinds` and `crates/weir-policy`, which lose their own readers; a doc of `crates/weir-engine`; one case of the pack.
- Tools: sluice, timber, flume, headwater, millpond, boom and boomdrive can take the crate at a revision of `main`. Nothing changes for a tool until it moves its pin.
- Data: no record changes its form here. timber's records of a `soak_time` have a published pattern that knows neither `s` nor `w`, so the cloud comes first there (design, "The order").
