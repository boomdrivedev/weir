# Proposal

## New names

- `weir-terminal`: the Rust crate with which a tool prints for a person. It holds the look and none of a tool's words.
- `Look`: the width of what is printed, and whether it has color or is plain.
- `State`: one of `Done`, `AtWork`, `Waits`, `Failed` and `Next`, each with its mark, its color and its word.
- `Weight`: one of `Bold`, `Plain`, `Dim` and `Command`.
- `Page`: the parts to print, in their order: `Heading`, `Item`, `Line`, `Command` and `Words`, with an empty line where the tool wants one.
- `Screen`: the terminal of one run of a tool, which prints a page and keeps the live line.
- `LiveLine`: the words of the live line, before and after its time, and its note.

## Why

Each tool prints a plan, a run and a list in its own way, so a person learns each tool's marks and colors anew. One look, in one crate, lets a person read every tool's output once they have read one.

## What Changes

- A new crate, `weir-terminal`, prints for a person. It gives five states, each a mark and a color, and four weights of words, in the sixteen colors of the terminal alone.
- It lays out a heading, an item, a line with a time, a command and words for the width of the terminal, at most 96 columns. Words wrap under themselves, a name with hyphens stays whole, and a long command breaks so that a copy of it still runs.
- It keeps one live line at the end of the output, which shows the time so far, on the standard error, and clears it at the end.
- Where the output is no terminal, or `NO_COLOR` or `TERM=dumb` asks for it, it prints plain: no color, no live line, and each state as its word.
- It takes the terminal's codes, the control characters and the marks of text direction out of all words it is given.
- weir's workspace takes the libraries `anstream`, `anstyle`, `textwrap` and `indicatif`.

No tool changes here, and neither does the `weir` command line.

## Capabilities

### New Capabilities

- `terminal-look`: the states, the weights, the parts and their layout, the plain form, and the cleaning of words before they are printed.
- `terminal-live-line`: the one live line at the end of the output, its time, where it shows and how it ends.

### Modified Capabilities

None.

## Impact

- Code: the new `crates/weir-terminal`, its moon project `terminal`, and its line in `Cargo.toml` and `README.md`. No other crate depends on it, so an edit of it runs its own checks alone.
- Dependencies: `anstream` 1.0.0 and `anstyle` 1.0.14 are in `Cargo.lock` already, through clap, and stay at those versions. `textwrap` and `indicatif` are new, with the four crates that they bring. The license of each is on `deny.toml`'s list.
- Tools: each can take the crate at a revision of `main`, in a change of its own.
- Data: none.
