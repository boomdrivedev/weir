# Proposal

## Why

A release's work runs in each repository that takes the release, and a
rule names no person
(`a-releases-work-runs-in-each-repository-that-takes-it`). Each
repository's own settings say which packages it takes, and a release's
capture states those repositories in `offered_to`
(`a-releases-capture-names-each-repository-that-takes-it`). weir's
policy still refuses a rule that names a kind and no repository, so a
keeper cannot write one rule for every repository of the drive.

## What Changes

- A rule with `kind` and no `repository` is read as a launch that
  names no repository. For a capture, it runs in each repository that
  the capture's `offered_to` fact names, in the order stated, once
  each. A rule with `kind` and `repository` runs in that repository
  alone, as it does now.
- weir-policy gives, for a rule's outcome and a capture's stated facts,
  the repositories where the launch runs. The take and each host that
  sends a rule's item read them from this one function.
- A rule whose launch runs in no repository for a capture, since it
  names none and the capture states no `offered_to`, makes no move. The
  capture is its own signal, as a capture that a rule matches is, and
  that signal stays unmoved. A rule's wait is made as it is now.
- The inbox takes a rule's own signal, of no nature, with no rule's
  move.
- A rule holds no `to` and no `repositories`, and a match names no
  `project.managers`: weir-policy refuses each one, naming the field.
  weir has none of them now, and the specs now say so.
- **BREAKING** for a caller of `weir-policy`: `Outcome::Launch`'s
  `repository` is optional.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `policy`: a rule with `kind` reads with a `repository` or none; a
  launch runs in its repository or in each repository a release is
  offered to; `to`, `repositories` and `project.managers` are refused.
- `capture-take`: a rule whose launch runs in no repository for its
  capture makes no move, and the capture is still its own signal.
- `inbox-signals`: a rule's own signal of no nature is taken with no
  rule's move.

## Impact

- `crates/weir-policy`: `policy.rs` (the outcome's optional
  repository, its read, the repositories where a launch runs, the
  documentation of a rule's `repository`), and the tests under
  `src/tests/`.
- `crates/weir-capture`: `take.rs` (no move for a launch that runs in no
  repository, the own signal of the capture that such a rule matched)
  and `src/tests/policy.rs`.
- `crates/weir-signals`: `write.rs` (the refusal of a natureless own
  signal with no move goes) and `src/tests/rules.rs`.
- The family, each in its own change: the host that sends a rule's item
  reads the repositories of each of the item's signals from weir-policy;
  the source of a release states no `offered_to` for a release that no
  repository takes, as a fact holds at least one value.
