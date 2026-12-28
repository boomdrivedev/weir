# Proposal

## New names

- `Fields::written`: a fourth list beside `paths`, `identifiers` and `repository_names`, of the fields that hold words somebody wrote for others. Each entry is an event with a place in it, as in the other three.
- `line` in `Unfit::Secret`: the line on which the secret opens.
- `weir_words::line_of`: the call that gives that line.

## Why

Words that a person or an agent wrote for others are kept word for word, a path in them too (`each-stage-gets-the-brief-whole-as-its-caller-wrote-it@c2313df14a05`). weir refuses any path in an event of a store that syncs, even `/health`. So a plan's brief, the words of a start and a note cannot name one, and a tool that cleans them changes what somebody wrote.

## What Changes

- **One kind of field more.** A tool names, at the opening of a store, the fields that hold words somebody wrote for others. The store may sync.
- **Any path may stand there**: a route, and a folder of a person's own computer too, one that the tool knows among them. weir keeps the words as they came and cleans nothing, since a person may have signed these very bytes.
- **A secret is refused there as everywhere**, the long mixed run too, also where the tool names the field for something else as well.
- **A refusal for a secret names the line** beside the field, in every field, and never the word. Whoever wrote a long text can then find what to take out. **BREAKING** for a program that builds `Unfit::Secret` or matches it with no `..`.
- **The strict check stays** for each field that a tool does not name so, which is for what the tool writes by itself.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `checked-events`: a tool names the fields of words that somebody wrote for others, a path passes there and a secret does not, and a refusal for a secret names its line.
- `clean-words`: weir says on which line of some words a secret opens.

## Impact

- Code: `crates/weir-words`, one call more; `crates/weir-resident`, the check of an event and its docs. No dependency is added.
- Tools: nothing changes for a tool that names no such field, but the longer words of a refusal for a secret. Rollway takes the new kind next. Timber's publish record, Flume's brief and Boom's bodies take it with their next step to weir, each in a change of its own.
- Data: no record, no schema and no wire form changes.
