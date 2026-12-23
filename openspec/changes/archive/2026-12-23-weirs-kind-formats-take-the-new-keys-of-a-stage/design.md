# Design

## Context

See proposal.md for why. `weir-kinds` reads a simple kind in `kinds.rs` and a statechart kind in `statechart.rs`. Both use `deliverable.rs` for a deliverable's spelling, `fields.rs` for a flag, and one list of problems that gives each field once. A simple stage holds its end as one deliverable or a conversation. A state's `params` are read whatever the state's `machine` names, and kept as written in the engine's state too.

This design relies on these claims:

- `a-stages-end-takes-the-policy-auto-or-manual@9efa228121b6`: the policy, its default, and what weir refuses.
- `a-kind-declaration-is-checked-whole-and-refused-naming-the-field@e2292b606016` and `a-statechart-kind-is-read-by-read-kinds-and-checked-whole@c6ce0ea81412`: the refusals of each format.
- `a-deliverable-is-one-of-seven-spellings-claims-among-them@0b843fa846ee`: the seven spellings.
- `a-stage-that-plans-designs-or-judges-starts-with-every-rule-of-its-repository@fbd08dd92c51`: `repository_rules`.
- `flume-lands-a-place-under-its-title-and-its-kinds-type@85227f7e8b07`: `lands_as`.
- `flume-defines-no-field-of-the-kind-format@6b922a0063c7` and `the-kind-format-is-weirs-and-read-through-weir-kinds-alone@71994cf7abc8`: the keys are weir's, and a reader of places refuses no elaboration section.
- `weir-resolves-no-kind-name-and-checks-no-agent-setting@87440f32ff7a`: what a policy or the rules make a reader do is the reader's.
- `a-kinds-agents-tables-are-returned-as-written@60ed0b2870d6`: a table that holds `agents` and a field that the format names is a kind.
- `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d` and `every-pack-case-is-one-folder-under-its-shape-and-cites-what-it-exercises@5445f048e0cd`: where the refusals' cases lie.

## Goals / Non-Goals

**Goals:**

- One reading and one set of reasons for the new keys, called by both formats.
- Each failing field named once, with the key to write in its place.

**Non-Goals:**

- A reader of the retired keys. How a tool goes on with a place launched on an older kind is that tool's work.
- What a finish, a hibernation or a round in Boom does, which is flume's.
- A list of Conventional Commits types.
- The key `change_reader`, which another change adds.

## Decisions

### A stage holds a policy and an optional deliverable

`Policy` is `Auto` or `Manual`, in a file of its own, with `Auto` its default and its spelling its display, as `Repeat` is. `Stage` has `policy: Policy` and `deliverable: Option<Deliverable>`, and `End` goes. A talk is `Manual` with `None`. `Params` gains `policy: Policy` and `repository_rules: bool`, and keeps its list of deliverables.

The default is read by weir and not returned left out, because the claims give one: a stage with no policy is `auto`, and a stage that does not ask gets no rules. So both formats give a reader the same value for a key left out.

- Not taken: an end of three forms, with a talk as one. A manual stage with a deliverable is neither of the old two.
- Not taken: `Option<Policy>` in `params`. Each reader would then write the default again.

### One function judges the retired keys, and it runs first

A shared function takes a table and its path, and refuses `conversation`, `proposes`, `wait` and `ending` in that order, by presence, whatever the value. It answers whether it refused any. Where it did, the stage's end is judged no further: a `conversation = true` with no deliverable gets one refusal, and not a second one that names `deliverables`.

| Key | What its reason says to write |
|---|---|
| `conversation` | `policy = "manual"` |
| `proposes` | `deliverables = ["claims"]` with `policy = "manual"` |
| `wait` | `policy = "manual"` on the stage before it |
| `ending` | `policy = "manual"` where a person ends the stage |

On a kind's own table the four stay sections, as `hibernate` does there: the format never read them there.

### An elaboration section's `ending` is refused by the elaboration read

`read-kinds` never looks inside `elaboration`, since a reader of places that refuses it breaks `the-kind-format-is-weirs-and-read-through-weir-kinds-alone`. So `read-kinds` refuses `ending` on a stage and in `params`, and the elaboration read refuses it in the section, with the same reason. `weir check` runs both reads, so it names every `ending`. The `Ending` type goes, and `weir check` prints `  elaboration` for the section.

- Not taken: `read-kinds` looking for `elaboration.ending` alone. It would make the one section that a reader of places must pass over able to fail it.

### When a statechart's state is a stage

weir checks no `machine` against a list, so it cannot ask whether a state runs a stage. A state that runs a command gives `params` with no deliverable, and it must still read. `agents`, `policy` and `repository_rules` are keys that only a stage with an agent has. A state that gives one of them is held to the rule that an `auto` stage has a deliverable, and any other state is not. An empty `params.deliverables` is no deliverable.

The other rules need no such test: claims beside `auto`, several agents or a repeat beside `manual`, and the retired keys are refused in any `params`.

`c6ce0ea81412` does not list the `auto` state with no deliverable, or the `manual` state with several agents. `9efa228121b6` gives both for a kind in either format, so this design follows it.

### Several agents, and a repeat, in `params`

An agents rule gives one agent for each thing that it matches, and weir cannot count them. A `manual` stage has one agent, so a rule beside `manual` is refused as a list of two is. `params` has no `repeat` of the format's. Beside `manual` the key is refused by its presence, and beside `auto` it stays as written.

### `lands_as` is read as `landing_fix` is

One function reads it for both formats, straight after `lands`: a string of ASCII lowercase letters, `None` when left out. A wrong shape is named first, then a kind that does not land. Beside a refused `lands` only its shape is judged. It joins the fields that declare a kind, so a table with `agents` and `lands_as` alone is a kind with no stages, and is refused.

### The refusals' cases are the pack's

The pack holds three new kinds cases: `one-kind-in-both-formats`, `stages-refused-for-their-end` and `states-refused-for-their-end`. The last two are the table of wrong input for the new keys, one entry for each kind of refusal, and the crate's one test of every case reads them. The case format gives a stage's `end` only where it has a deliverable, its `policy` where it is `manual`, and `repository_rules` where it is `true`. `a-stage-that-proposes` goes.

## Risks / Trade-offs

- [A tool moves its pin, and a kind that it holds has a retired key] → The refusal names the stage and the key to write. Each tool moves its kinds with its pin. No revision that a tool pins today changes.
- [A tool keeps a launched kind's text and reads it again through the new `weir-kinds`] → A retired key in it is refused. The tool that kept the text decides how such a place goes on. flume's own statecharts hold none of the four.
- [The change that adds `change_reader` edits some of the same requirements and types] → The two add different keys. Whichever merges second takes both keys into the shared requirement and the list of declaring fields.
