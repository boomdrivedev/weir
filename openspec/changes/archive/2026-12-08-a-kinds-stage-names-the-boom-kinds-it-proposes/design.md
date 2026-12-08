# Design

## Context

In `weir-kinds`, `read_stage` (`src/kinds.rs`) reads a stage's table into
`Stage`. `STAGE_FIELDS` names the thirteen fields the format gives a
stage, and every other key is returned among `Stage::sections`. So a
stage's `proposes` is read today as a section: returned as written and
never checked.

`makes` is the field nearest to `proposes`. It is a list of names, read
through `fields::strings`, which refuses anything but an array of
strings with "must be an array of strings". `read_stage` then refuses an
empty name with "names a thing by an empty string, and each thing it
makes has a name". A stage that leaves `makes` out makes nothing.
`read_stage` reads `hibernate` last, so a stage's refusals name its
`hibernate` after every other field.

flume's `a-stage-that-proposes-waits-on-the-persons-round-in-boom` says
what a stage that proposes does: it waits on the person's round in Boom
for its place. That is flume's rule. weir reads the field and checks its
shape.

A statechart state's `params` holds a stage template's parameters, and
every key of `params` that `Params` does not name stays the template's
own, left as written in the engine's state.

This design relies on these claims:

- `an-elaboration-is-a-flume-kind-that-proposes-claims-to-boom`: the
  decision this change builds. A kind's stage names the kinds of claims
  it proposes with the key `proposes`.
- `the-kind-format-is-weirs-and-read-through-weir-kinds-alone`: flume
  reads the field through `read-kinds`, never as a section of its own
  reading.
- `a-kind-declaration-is-checked-whole-and-refused-naming-the-field`: a
  `proposes` of the wrong shape is refused naming its field, in the one
  refusal that names every failing field.
- `weir-resolves-no-kind-name-and-checks-no-agent-setting`: what a stage
  that proposes does, and which kinds of claims there are, are the
  reader's.
- `weirs-code-names-no-tool-of-the-family-and-no-source` and
  `weirs-test-code-names-no-tool-either`: the crate's code, docs, tests
  and fixtures name no tool, Boom among them. They say "the kinds of
  claims it proposes", and cite no claim whose name holds a tool's name,
  this change's decision among them. They cite
  `a-kind-declaration-is-checked-whole-and-refused-naming-the-field` and
  `weir-resolves-no-kind-name-and-checks-no-agent-setting` instead.
- `every-pack-case-is-one-folder-under-its-shape-and-cites-what-it-exercises`:
  the new case is one folder under `pack/kinds/` that cites 53 and 58.
- `a-rule-over-every-input-is-one-property-test`: that any list of
  non-empty names reads as written is one property test, with one
  example beside it.
- `a-code-comment-says-its-point-or-names-a-claim`: the docs that name a
  rule name it as a claim.

The design departs from none.

## Goals / Non-Goals

**Goals:**

- A stage's `proposes` read as written, none when left out, and refused
  naming the field when it is of the wrong shape.
- The pack's kinds cases hold the field, so a case says what a stage's
  `proposes` reads as.

**Non-Goals:**

- What a stage that proposes does: when it waits, how the person's round
  ends it, and what a send back or a drop does. Those are flume's
  (`a-stage-that-proposes-waits-on-the-persons-round-in-boom`).
- Which kinds of claims there are. They are the reader's to check.
- `proposes` in a statechart state's `params`. The decision gives it to
  a kind's stage. A state's `params.proposes` stays the template's own
  key, as written in the engine's state, until a change reads it.
- The elaboration section that `read_elaboration` reads. This change
  leaves it as it is.
- `weir check`'s listing. It gives a stage's name and end, and no
  setting of the stage.

## Decisions

### 1. `Stage::proposes` is a `Vec<String>`, none when left out

`Stage` gains `proposes: Vec<String>`: the kinds of claims the stage
proposes, each by its name as written, in the order written. A stage
that leaves `proposes` out, or declares `proposes = []`, reads with it
empty. `STAGE_FIELDS` names `proposes`, so it is never among
`Stage::sections`.

The way not taken is an `Option<Vec<String>>`, keeping `[]` apart from
a field left out, as `hibernate` keeps `false` apart from left out. A
stage proposes the kinds it names, and `[]` names none, as a stage that
leaves `proposes` out names none. `makes`, the list of names nearest to
it, reads the same way, and holding similar fields to one reading keeps
the format's lists alike.

### 2. One reading of a list of names

`src/fields.rs` gains `names(table, name, at, problems, empty) ->
Vec<String>`: `strings`, then the field refused with the reason
`empty` when a name in it is empty. `makes` reads through it with its
reason unchanged. `proposes` reads through it with the reason "names a
kind of claim by an empty string, and each kind of claim it proposes has
a name". Each field is refused at most once: a list that is not of
strings is refused for that alone.

`read_stage` reads `proposes` right after `makes`, so a stage's
refusals name its `proposes` after its `makes` and before its `wait`.
`hibernate` stays last.

The way not taken is a second copy of `makes`' empty-name check in
`read_stage`. Two copies of one check can drift apart, and the words of
a list's refusals are then one reading's.

### 3. Any stage may declare it, and weir holds a name against no list

`proposes` is read on every stage of a simple kind: a conversation or a
stage with a deliverable, one that waits, repeats or hibernates or not.
It is refused only for its shape. A name is any non-empty string, read
as written, its case kept. Two equal names are both kept, as `makes`
keeps them.

The way not taken is a check of each name against the kinds of claims
that Boom keeps today: invariant, decision, assumption, term, context,
narrative and outline. weir's code would then spell a list that is
another tool's, against
`weirs-code-names-no-tool-of-the-family-and-no-source`, and would refuse
a kind that tool adds until weir changes. Which kinds a reader takes,
and what it does with a name it does not know, are its own
(`weir-resolves-no-kind-name-and-checks-no-agent-setting`).

The other way not taken is a refusal of `proposes` on a stage that is
not its kind's last, or not a conversation. The decision lets any flume
kind name the kinds of claims it proposes, and what such a stage does is
its reader's.

### 4. On a kind's table it is a section

`KIND_FIELDS` and `DECLARING_FIELDS` do not name `proposes`. On a kind's
own table it is returned among `Kind::sections`, as any field the format
does not name is, and it is never read as its stages'. The decision
gives the key to a stage.

### 5. The pack's kinds cases say a stage's `proposes`

`ExpectStage` in `src/tests/pack.rs` gains `proposes: Vec<String>`,
empty where the case's stage leaves it out (`#[serde(default)]`). So
every case written before this change, none of which declares
`proposes`, still holds.

`kind_differences` holds what each stage proposes against the case, as
a difference of its own: when the stages read, each as its name with
what it proposes, differ from those the case expects, it says
`<case>: reads <kind> with proposes [("<stage>", [...]), ...], and the
case expects proposes [...]`. The four-part tuple of each stage's name,
end, `repeat` and `hibernate`, and the words of its difference, stay as
they are.

The way not taken is a fifth part in that tuple. It would change the
words of every difference that names a stage, and of the test that
asserts them for a stage's `hibernate`, for a field that has no part in
them.

A new case, `pack/kinds/a-stage-that-proposes`, cites 53 and 58:

```toml
satisfies = [53, 58]
declaration = """
[kinds.study]

[[kinds.study.stages]]
name = "gather"
prompt = "prompts/study-gather.md"
deliverables = ["commits"]

[[kinds.study.stages]]
name = "conclude"
prompt = "prompts/study-conclude.md"
conversation = true
wait = true
proposes = ["narrative", "decision", "invariant"]
"""

[expect.kinds.study]
version = 1
stages = [
  { name = "gather", end = "commits" },
  { name = "conclude", end = "conversation", proposes = ["narrative", "decision", "invariant"] },
]
```

53 holds what a simple kind's stage declares, and 58 leaves what a
field means to the reader. The decision adds the field in Boom, where
new design goes, and the statement's index is not changed for it.

The refusal of a `proposes` of the wrong shape is the crate's test
alone. 57's refusal of a field of the wrong shape has cases of its own
already.

### 6. `weir check` lists nothing new

`weir check` lists each kind with its stages, each with its name and
its deliverable or that it is a conversation. It lists no `makes`,
`hibernate` or `proposes`.

## Risks / Trade-offs

- [`Stage` gains a public field, and a reader that builds a `Stage` by
  its fields fails to build at its next pin move] → A reader of the
  format reads stages and builds none. A test of flume's that builds one
  adds `proposes` when flume moves its pin, as it added `hibernate`.
- [A name that no reader knows, such as a misspelt kind, reads without
  refusal] → This is decision 3. The reader that knows the kinds of
  claims refuses a name it does not know, naming the stage.
