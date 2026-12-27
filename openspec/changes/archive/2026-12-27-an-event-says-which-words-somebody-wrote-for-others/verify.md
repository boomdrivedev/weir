# Verify

The work at `bc7b8303` holds the change. The checks pass, every task is
done, the change is valid, and each requirement and scenario of its two
delta specs is met.

## The checks

`sluice exec bolt/weir-next`, run once with no command after it against the
bolt at `5bd82d6`, exits 0: 33 tasks passed, and sluice recorded 33 results
for `bc7b830`. It ran `resident:lint` a second time by itself, since Moon
replayed a result that sluice had not recorded, and that passed too.

- `words:test`: 35 passed. `resident:test`: 613, 55, 5 and 1 passed.
- `root:openspec`: 82 specs and 2 open changes, each valid under `--strict`,
  the changes archiving to specs that pass it.

Not run here:

- `weir:dist-x86_64-linux`, `weir:dist-aarch64-linux` and
  `weir:dist-aarch64-darwin`, which sluice left out since they run only in
  the pool `forge`.
- The tests that Cargo marks ignored, 13 of them of weir-resident: most need
  the cloud in its local stage.

## OpenSpec

- `openspec instructions apply --change an-event-says-which-words-somebody-wrote-for-others --json`:
  7 of 7 tasks complete.
- `openspec validate an-event-says-which-words-somebody-wrote-for-others --strict`:
  the change is valid.

## The specs against the work

The code and the tests were read against each requirement. Each test named
here ran and passed in the run above.

### checked-events

| Requirement | Where the work meets it |
|---|---|
| An event that holds a secret is refused | `Search::text` in `check.rs` gives `Unfit::Secret` the least line of the forms that count in the field. `a_secret_in_a_field`, `a_secret_inside_a_list`, `a_secret_as_a_key`, `a_secret_on_a_later_line`, and `a_token_below_a_mixed_run_in_a_named_field` for a form that does not count |
| An event that holds a path of the computer is refused | `a_path_in_a_field`, `cleaned_words` |
| A tool names the folders that it knows | `a_known_folder_of_one_name`, `a_known_folder_behind_a_mark`. `words_that_name_paths` holds a known folder in written words |
| Only a store that never syncs may name a field for a path | Renamed, its behaviour as before: `a_store_that_can_sync` |
| No refusal holds a value | `a_secret_beside_a_key_that_is_a_path`, `a_refusal_beside_a_key_that_holds_a_known_folder`, and the property test `any_refused_event` |
| A tool names the fields of words that somebody wrote for others | `Fields::written`, with no look for a path or a folder there. `words_that_name_paths` reads the text back from the table, `written_words_in_a_store_that_syncs` reads the path back from the kit's fake cloud, then `a_path_in_what_the_tool_writes_by_itself` and `each_item_of_a_list` |
| A secret in written words is refused | `written` turns off the exceptions of the other lists. `a_token_in_written_words`, `a_mixed_run_in_written_words`, `a_field_named_twice` |

### clean-words

| Requirement | Where the work meets it |
|---|---|
| weir says on which line a secret opens | `weir_words::line_of`, which counts the line feeds before the least start. `line_of_a_secret`, `line_of_a_private_keys_block`, `line_of_no_secret`, and `line_of_a_path_and_of_a_mixed_run` for the other two of `Held` |

The work follows the design's four decisions, and the docs that task 3.1
lists say what the code does. No added line of the crates names a tool of
the family.
