# Verify

Read at `5982e68f3` on 2026-12-27, by an agent that did not write the change. The checks pass and the work meets the specs, so the change is archived.

## The checks

`sluice exec bolt/weir-reads-an-inboxs-gates`, run once with no command, exits 0: 86 tasks pass. `policy:format`, `policy:lint`, `policy:test` (104 tests, the 8 of `tests::gates` among them) and `root:openspec` are among them. sluice ran `policy:lint` a second time by itself, since the first was a cached pass with no result recorded.

sluice left out the three `weir:dist-*` tasks, which run only in the pool `forge`. They have not run for this head.

## OpenSpec

- `openspec instructions apply --json`: `all_done`, 8 of 8 tasks.
- `openspec validate --strict`: valid.

## The requirements

Read against the code and the tests, which passed in the run above. Each requirement and scenario of `inbox-gates` is met.

| Scenario | Held by |
|---|---|
| Two gates read | `tests::gates::two_gates_read` |
| Settings with no gates | `tests::gates::settings_with_no_gates` |
| Each kind of refusal | `tests::gates::each_refusal`, over `tests/gates-refused.toml` |
| A condition under when | the same |
| An age in a gate | the same |
| A gate that names approvers | the same |
| Gates that are one table | the same |
| Conditions that name their sources | `tests::gates::auto_names_its_sources` |
| Conditions that name none | the same |
| What to write in its place | `tests::gates::each_refusal` |
| A manual gate that names no source | `tests::gates::auto_names_its_sources` |
| No source passes unnamed | `tests::gates::no_source_passes_unnamed` |
| The first gate counts | `tests::gates::signal_takes_the_first_gate` |
| No gate fits | `tests::gates::signal_that_no_gate_fits` |
| A fact joined from the people list | `tests::gates::signal_with_a_joined_fact` |

The requirement that no time and no soak is read is held by the signature of `Gates::for_signal`, which takes no time, and by `Reads::Facts`, with which a gate's `match` refuses `older` and `soak_time`.

## The claims

| Claim | What it asks of this work | Held |
|---|---|---|
| `every-tools-policy-spells-a-gate-with-require-policy-and-approvers@e471d67704b1`, point 6 | `[[gates]]`, each with a match, a `policy` and `approvers`, and `manual` where no gate matches | all but `approvers`, below |
| `every-condition-is-a-match-in-one-form@ec5a9547e673` | the condition under `match`, by the one reader, with no age and no soak in a gate | yes: `Match::read` with `Reads::Facts`, and `when` is refused |
| `weir-policy-alone-reads-the-facts-the-people-list-and-the-policy@e5a0cc977a3d` | the reader in `weir-policy` alone, handed the settings' text | yes: no other crate changes |
| `a-batch-that-passes-its-gates-is-one-event-and-curation-hands-it-over-in-one-file@fcead2aaae5b` (proposed), point 1 | the first gate that fits, `manual` where none does, and an `auto` gate with no source refused | yes; its points 2 to 6 are not weir's |

No mockup binds this work.

## A demand that no task carried

A gate's `approvers`, and a rule's own `policy` and `approvers`, both of point 6 of `every-tools-policy-spells-a-gate-with-require-policy-and-approvers`. The proposal leaves them out by name, as pieces of work of their own. Until then, one gate that holds `approvers` refuses all the gates of its settings, naming the key, so no list of approvers is passed over in silence.

## The read for faults

No fault was found.

- A signal cannot claim another source. `Facts::stated` and `Facts::read` both refuse a fact named `source`, and the people list joins none, so the capture's own source is the only value that a gate sees.
- A rule's refusals keep their words, and `Policy::for_signal` gathers the facts that it gathered before.
- The code, docs, messages, test names and commit subjects name no tool of the family, no person who exists and no private repository. The tests use `palette`, `meeting` and `form` as sources, as the specs' scenarios do, and docs and messages use `meeting` and `release`.
