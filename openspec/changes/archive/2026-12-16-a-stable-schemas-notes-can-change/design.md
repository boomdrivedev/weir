# Design

## Context

See proposal.md for why. The design rests on these claims in Boom:

- `a-released-schema-version-only-grows@7420e75352dd`: among the changes
  that do not break the rule, "a change to an example, a comment or a
  description that leaves the schema the same".
- `weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names@9d3c770ef906`,
  outcome point 3: a file that is the same passes, and a file that
  differs passes only where it grows. Read under the rule above, a file
  is the same where it holds the same schema, its notes aside.
- `weir-checks-and-publishes-each-schema-set@56adb9f3c08e`: `weir schema
  compare` holds each version of a stable set as the stable check holds
  a carried version.
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`.
- For the tests:
  `a-rule-over-every-input-is-one-property-test@e907c4f925b9`,
  `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`,
  `logic-is-tested-as-units-and-few-tests-run-the-binary@85a7e3da7f26`.

`boom query --path` names no claim of its own for `stable.rs` or
`check.rs`.

Where weir stands: `stable.rs`'s `held` compares an event's file and a
version's `shared.schema.json` through `object`, which reads the file's
JSON object, and `grown_by`, which compares each member but `properties`
or `$defs`, then each property or definition, by value. A description
held anywhere in either file is part of those values. `check.rs`'s
`subschemas` walks the schemas beneath a schema through `properties`,
`$defs`, `additionalProperties`, `items` and `oneOf`, the only keywords
of the set both sides write whose values are schemas.

## Decisions

1. **The notes are `description`, `examples` and `$comment`.** These
   are the three the rule names. `title` is compared as now: the rule
   does not name it, and the stable check's line stays with the rule;
   adding it later is one entry of a list. `default`, `const` and every
   other keyword are compared as now.
2. **The notes are taken out where a schema holds them.** `object` takes
   each note out of the file's root schema, then out of each schema
   beneath it: each member of `properties` and `$defs`, the value of
   `additionalProperties` and of `items`, and each variant of `oneOf`.
   It never takes a member out of `properties` or `$defs` by its name,
   so a property named `description` stays a property, and it reads no
   other keyword's value, so a note's word inside a `const`, an `enum`
   or an example is data. Taking out every member named as a note, at
   any depth, would hide the removal of such a property.
3. **One list of the keywords whose values are schemas.** `check.rs`
   names them once, `NAMED_SCHEMAS`, `ONE_SCHEMA` and `VARIANTS`, and
   both its `subschemas` and the stable check's walk read them, so the
   schema's check and the stable check agree on where a schema lies. A
   keyword outside the set, which the schema's check refuses, is
   compared whole, notes and all.
4. **Raw files stay byte for byte.** A file that is no event's and no
   shared definitions is compared byte for byte as now; a file that is
   no JSON object is changed as now.
5. **The property test generates notes.** `grown.rs` gives each event,
   shared definitions, property and definition one of three notings,
   none, a description, or a description, a comment and examples; a
   property may be named `description` and a definition `examples`; and
   an edit changes the notes of an event, of shared definitions, or of
   one property or definition. The oracle compares the models without
   their notes. Both `any_two_folders` and `any_two_sets` read it, so
   both hold that a change of a note passes while any other change of a
   stable version is refused.

## Risks

- A schema whose notes moved into a keyword that the walk does not
  enter, such as `allOf`, is refused on a change of a note there. The
  schema's check refuses such a keyword, so no published version holds
  one.
