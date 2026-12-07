# Verify

The change `a-refused-push-is-shown-with-the-stores-sync-health`, verified
on the branch `change/a-refused-push-is-shown-with-the-stores-sync-health`
at `074a6add`. The work holds, and the change is ready to archive.

## The whole checks

Each ran once, through the shell, as CLAUDE.md names them.

| command | outcome |
|---|---|
| `devenv shell -- moon run :#check-static` | passed: 55 tasks completed (47 cached) |
| `devenv shell -- check-fast` | passed: 77 tasks completed (47 cached) |

Under `check-fast`, `resident:test` ran each test of this change, and
each passed: `the_reading_of_a_pushs_failure`,
`a_push_that_the_cloud_refuses_for_a_permission`,
`a_push_refused_again_for_the_same_reason`,
`a_push_refused_for_a_new_reason`, `a_refusal_whose_cause_is_fixed`,
`a_failure_after_a_refusal`, `an_object_that_cannot_check_the_push_now`,
`words_that_name_an_event_of_no_push`,
`a_refused_note_with_a_text_of_its_own`,
`a_store_shut_while_its_push_is_refused` and
`two_notes_refused_until_the_cause_is_fixed`, with the tests that were
there before (`a_store_whose_backend_takes_each_event`,
`a_store_of_the_drive_local`, `a_store_shut_with_an_event_that_waits`).
`root:specs` passed 47 of 47 specs, `root:changes` found the one open
change valid under `openspec validate --strict` and archiving to specs
that are valid, and `root:changes-cases` held each case. The only
warnings are pnpm's, about `${NODE_AUTH_TOKEN}` in `.npmrc`, which no
task fails on.

## OpenSpec

- `openspec instructions apply --change a-refused-push-is-shown-with-the-stores-sync-health --json`:
  state `all_done`, each of the 13 tasks done.
- `openspec validate a-refused-push-is-shown-with-the-stores-sync-health --strict`:
  `Change 'a-refused-push-is-shown-with-the-stores-sync-health' is valid`.

## Requirements and scenarios

### store-sync-health

| requirement | scenario | met by |
|---|---|---|
| An open store answers its sync health | A store whose backend takes each event | `a_store_whose_backend_takes_each_event` asserts `push_refusal: None` along with the other parts. `Memory::cloud` gives the fifth part from memory, with no call to the network. |
| A store with no backend answers that it has none | A store of the drive local | `a_store_of_the_drive_local`. `SyncHealth::NoBackend` has no parts, so it has no push refusal. |
| A shut store answers that it is not connected | A store shut with an event that waits | `a_store_shut_with_an_event_that_waits` |
| | A store shut while its push is refused | `a_store_shut_while_its_push_is_refused`: not connected, 1 event waiting, the refusal's event and words, the same as before the shut. `refused` and `pushed` do nothing once the halt is set. |
| A store's health names the cloud's refusal of its push | A push that the cloud refuses for a permission | `a_push_that_the_cloud_refuses_for_a_permission`: event `v1.NoteWritten`, the cloud's words as the reason, `since` no earlier than the opening, 1 event waiting, and the push's failure as the last error. The watch keeps the refusal and then the failure. |
| A push refusal keeps the time of its first refusal | A push refused again for the same reason | `a_push_refused_again_for_the_same_reason` keeps the first `since` through a third refusal |
| | A push refused for a new reason | `a_push_refused_for_a_new_reason`: the second words take the refusal's place at a later `since` |
| A push that goes through drops the push refusal | A refusal whose cause is fixed | `a_refusal_whose_cause_is_fixed`: no refusal and no events waiting, and the refused push's failure is still the last error. Only `Ok` on a push of one event or more calls `pushed`. |
| | A failure after a refusal | `a_failure_after_a_refusal`: the refusal stays and the second push's error is the last error |
| Only the cloud's refusal is a push refusal | An object that cannot check the push now | `an_object_that_cannot_check_the_push_now`, and the table `the_reading_of_a_pushs_failure` |
| | Words that name an event of no push | `words_that_name_an_event_of_no_push`, and the table |
| No argument of an event is in a push refusal | A refused note with a text of its own | `a_refused_note_with_a_text_of_its_own` checks the event, the reason and the health's debug form |

### store-sync

| requirement | scenario | met by |
|---|---|---|
| A refused push waits on the store | Two notes refused until the cause is fixed | `two_notes_refused_until_the_cause_is_fixed`: while the backend refuses, the store's tables hold both notes and the backend holds none. Once it takes pushes, the backend holds `note-1` and then `note-2`. The watch passes each batch on unchanged and drops no event. |

## Design and claims

- Decision 1: `PushRefusal { event, reason, since }` derives `Debug`,
  `Clone`, `PartialEq` and `Eq`. `CloudSync::push_refusal` is the new
  field, and the memory keeps the refusal under the same lock as the
  other parts.
- Decision 2: `refusal_of` reads only `PushError::Unknown` with no note,
  reads each `String("…")` text back from Rust's escapes, and takes the
  first text that begins with the name of a pushed event followed by a
  space. The table covers each wording of the cloud named in task 2.1,
  each failure that is no refusal, and the further edge cases: the
  second event of a batch, a name that runs on past a pushed event's
  name, and a name with no words after it.
- Decision 3: only a push of one event or more that goes through drops
  the refusal. A `ServerAhead` answer and an empty push drop nothing.
- Decision 4: the tests make the cloud's answer through
  `livestore_sync_cf::map_rpc_client_error`.
- The docs name `a-refused-push-waits-on-its-copy-and-is-shown` and
  `a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend`.
  No added line of code, doc or test names a tool of the family
  (`weirs-code-names-no-tool-of-the-family-and-no-source`,
  `weirs-test-code-names-no-tool-either`). No `CloudSync` literal outside
  `weir-resident` needs the new field.
