# Design

## Context

See proposal.md for why. `crates/weir-kinds/src/kinds.rs` reads a simple
kind and `statechart.rs` a statechart kind. Each has a list of the fields
that the format names, `KIND_FIELDS`, and returns every other key among
the kind's `sections`. The two share the readers of the fields they have
in common, such as `read_landing_fix`, which `statechart.rs` takes from
`kinds.rs`. `name.rs` holds the one check of a name, `fault`, and what a
name is, `NAME`.

plugin-openspec's `main` gives the first change reader, in
`flume/change-reader.toml`. The file holds no name of its own: the plugin
is `openspec`, from the repository plugin-openspec, and a kind writes
`change_reader = "openspec"`
(`a-kind-names-its-change-reader-by-the-plugin-that-gives-it@dfdd017f10f8`).

The claims that bind the files this change touches, beside those that
each decision names:
`the-kind-format-is-weirs-and-read-through-weir-kinds-alone@71994cf7abc8`,
`a-statechart-kind-is-read-by-read-kinds-and-checked-whole@36444a17cf0d`,
`every-pack-case-is-one-folder-under-its-shape-and-cites-what-it-exercises@5445f048e0cd`,
`logic-is-tested-as-units-and-few-tests-run-the-binary@85a7e3da7f26`,
`a-code-comment-says-its-point-or-names-a-claim@78105795d12c`,
`weirs-code-names-no-tool-of-the-family-and-no-source@3e9d1926a474` and
`weirs-test-code-names-no-tool-either@eefaa714b65f`. `openspec` and
`speckit` are names of plugins and of no tool of the family, so tests and
cases may hold them.

## Goals / Non-Goals

**Goals:**

- One reading of `change_reader`, which both formats call, so that they
  never differ in what they take or in how they refuse it.
- A place for the next new key of the statechart format beside this one.

**Non-Goals:**

- Finding the plugin, reading its `flume/change-reader.toml`, or saying
  whether a stage needs a fact that it does not give. Each is flume's
  (`weir-resolves-no-kind-name-and-checks-no-agent-setting@87440f32ff7a`).
- `starts_unready` in the statechart format. It stays an unread section
  of a statechart kind here, and no requirement or test of this change
  says anything of it.
- A line of `weir check` for the change reader. Its listing shows some of
  the fields that a kind reads and not each, and no source asks for this
  one. A refused `change_reader` prints as every refused field does.

## Decisions

### D1. The name is an `Option<String>`, checked by the crate's one check

`Kind` and `StatechartKind` each gain
`pub change_reader: Option<String>`, `None` when left out. One function
in `kinds.rs`, `pub(crate) fn read_change_reader(kind, at, problems)`,
reads it for both:

| value | answer |
|---|---|
| left out | `None` |
| a string that `name::fault` passes | the string as written |
| any other string | refused: `<fault>, and a plugin's name is <NAME>` |
| not a string | refused: `must be a plugin's name written as a string, such as "openspec"` |

The claim gives a plugin's name no grammar of its own. A plugin's name
stands where a source's does, in `<plugin>/<name>@<version>`, and a
plugin may give kinds under its name as their source. So it takes the
rule of a source's name
(`a-kinds-name-is-letters-digits-underscore-and-hyphen-and-a-package-holds-no-symbolic-link@a2149efa0da0`),
which each of the family's plugins meets. The same rule refuses a path,
which is what
`a-package-holds-one-kind-whole-and-refers-to-nothing-outside-itself@376db3fc4bbd`
asks of a kind that names a file outside its package, and it refuses a
version, which is the host's to choose.

Not taken: a public type for a plugin's name. The crate gives a source
and a kind's name as text, and a reader does one thing with this one,
which is to look it up. Not taken: any string that is not empty, which
lets a path through.

### D2. Any kind may name it

`change_reader` is judged against no other field: not `lands`, not the
stages. `landing_fix` is, since only a landing uses it. Which kinds read
a change is what their prompts and deliverables say, and that is their
reader's.

### D3. It is read last, and it declares a kind

Both walks read it after `max_landing_fixes`, so no refusal of today
moves. It joins `KIND_FIELDS` in both files and `DECLARING_FIELDS` in
`kinds.rs`, since a table that holds `agents` and another field that the
format names is a kind
(`a-kinds-agents-tables-are-returned-as-written@60ed0b2870d6`). A table
that holds `regions` is a statechart kind before that question is asked.

### D4. The statechart's list of fields has no length

`KIND_FIELDS` in `statechart.rs` becomes `&[&str]` in place of
`[&str; 8]`, one field to a line. The next key then adds one line to the
list, one to the struct and one to the reader, and no count that two
changes both edit.

### D5. The package and the lock need no code

`read-package` reads its kind through `read-kinds`, so it gives and
refuses the field already, and checks only `prompt` and `standing` as
paths. A lock holds an identity and a hash. The name is bytes of
`kind.toml`, so the hash holds it
(`a-packages-content-hash-is-one-function@ef3ebe219784`,
`a-lock-of-kinds-records-each-identity-once-with-its-hash@62bf9f202db6`).
Their specs say so and a test holds each to it. The docs of `package.rs`
and `lock.rs` say it in a sentence.

### D6. The tests

The reads and refusals of both formats go in one new module,
`src/tests/change_reader.rs`, with its declarations written in the tests.
That any text reads or is refused by the one rule is one property test
over both formats (`a-rule-over-every-input-is-one-property-test@e907c4f925b9`).
The package's and the lock's tests stand with their neighbours in
`package_dir.rs` and `lock.rs`, and the cases' in `pack.rs`. In the pack,
the two cases that hold every field of a kind gain the key, and two cases
are new.

No claim is proposed. The two claims of the brief hold the decision, and
what is built here is this change's own.

## Risks / Trade-offs

- [`Kind` and `StatechartKind` gain a public field, so code that builds
  one by its fields no longer compiles] → Only `weir-kinds` builds them;
  every reader takes them from `read-kinds`.
- [A plugin named outside the rule, with a dot for one, could not be
  named by a kind] → None of the family's is. The refusal says the rule,
  and a wider one would take every name that reads today.
- [A kind that names a plugin the host lacks reads in weir with no word]
  → That is flume's refusal, at its lock and at each launch.
