# Design

## Context

See proposal.md for the motivation. `Search::text` in `crates/weir-resident/src/check.rs` looks at each text and each key of an event. It reads the lists of `Fields` to know the forms of secret and of path that count in the field, and it refuses with `Unfit::Secret { field }` or `Unfit::Path { field }`. `OpenError::PathsSync` refuses an opening whose `paths` is not empty and that has a way to sync. weir changes no word of an event: a tool cleans its words itself, before it commits.

`weir_words::holds` answers yes or no. `known_forms` and `mixed_runs`, private in `crates/weir-words/src/secrets.rs`, already give where each secret stands.

Claims this design relies on:

- `each-stage-gets-the-brief-whole-as-its-caller-wrote-it@c2313df14a05`: a brief is given as its caller wrote it, so nothing cleans it.
- `no-tool-repeats-a-secret-or-a-private-name@05fee066a88b`: a refusal that finds a secret names its field and its line, and never the secret.
- `no-record-of-weirs-holds-a-secret@7e353b9f1b8d`: a secret stays refused in written words too.
- `a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a`: the kind stands in weir's one check, and no tool writes its own.
- `weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store@af7d6c0dd600`: the order of the checks, which stays.

## Goals / Non-Goals

**Goals:**
- One more way to read a field, in the one check, with the other three as they are.

**Non-Goals:**
- A new pattern, or a change to one.
- A mark in a store's schema, or a check in the cloud, of which field holds written words.
- The step of any tool onto the new kind.

## Decisions

### 1. `written` is a list of `Fields`

```rust
pub written: &'static [(&'static str, &'static str)],
```

It has the form of the other three, `*` among it, and a key of an object counts as in the object's own field. `Fields::default()` names none, and `Debug` shows the list. Its doc says what belongs there: words that a person or an agent wrote for others, such as a brief or a note. It also says what does not: what a tool writes by itself, such as an error, a command's output or a title it made. weir cannot tell the two apart, so the tool's list is the only word on it.

Not taken: letting `paths` stand in a store that syncs. Its refusal at the opening keeps the paths of a tool's own records on the computer, and a tool that names a field there by mistake would lose it. Not taken: a narrower form of path for these words, which lets `/health` pass and refuses `/Users/ada/x`. A person may write either, and may have signed the bytes.

### 2. `written` decides alone

In a field of `written`:

- each form of secret counts, `Held::Secret` and `Held::MixedRun`, whatever other list names the field. So the exceptions of an identifier, long base64 among them, and of a name out of a repository do not apply;
- no path counts, neither by a pattern nor by a folder of `Fields::folders`.

So a field that two lists name is read by the strictest rule for a secret. `PathsSync` goes on reading `paths` alone, so a field named in both lists is still refused in a store that can sync.

The rest of the check is as before: the size, the name, the store's check, the maker and the tool's own check, which can still refuse written words for a reason of the tool's.

### 3. A refusal for a secret names the line, in every field

`Unfit::Secret` becomes `{ field: String, line: usize }`, and its words "holds a secret in its field `/text`, on line 3". The claim asks for the line of every refusal, so it is not kept to written words. The line is counted in the text, or in the key where a key holds the secret. It is the first line on which a form that counts in that field opens, so an identifier's mixed run is passed over. The words reach a caller on the socket as they are, in `why`, and no wire form changes.

`Unfit::Path` keeps its form: no claim asks for its line, and its field is a tool's own, mostly short.

Not taken: a line only where the text has more than one. A caller would then read two forms of one refusal.

### 4. `weir_words::line_of`

```rust
pub fn line_of(words: &str, held: Held) -> Option<usize>;
```

It gives the line, from 1, on which the first `held` opens: one more than the line feeds before it. `known_forms` gives its finds by form and not by place, so the call takes the least start. For `Held::Path` it reads where the first path opens, so the call answers for each `Held`. `holds` stays as it is, and the check asks for the line only once it refuses. Where both forms of secret count, the check takes the lesser of the two lines.

Not taken: a call that gives the place in bytes, or the find itself. A caller could then repeat the secret.

## Risks / Trade-offs

- [A path of a person's computer, with their user name in it, reaches the cloud and every host of the drive] → This is what the person or the agent wrote for those readers, and the design accepts it. It holds only for the fields that a tool names.
- [A tool names a field that it fills by itself, and its paths leave the computer] → The field's doc says what belongs there, and each tool's list is one `const` that its reviewer reads.
- [Written words that name a long folder or a branch with capitals and digits are a mixed run, and are refused] → The refusal names the line, so the writer can change it. Nothing is cleaned for them.
- [A program that matches `Unfit::Secret` with no `..` stops building] → The compiler shows it, at the tool's next step to weir.

## Migration Plan

Nothing is needed of a tool that names no written words. A tool that takes the kind names its fields in `Fields::written`, and stops cleaning those words before it commits them. An event that a store holds already stays as it is. A host with an older weir takes such an event from a sync, since what a sync brings is not checked.
