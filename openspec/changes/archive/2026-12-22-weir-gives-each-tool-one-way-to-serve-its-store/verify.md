# Verify: weir-gives-each-tool-one-way-to-serve-its-store

The work on `change/weir-gives-each-tool-one-way-to-serve-its-store` at
`4dc20c19`, against
`bolt/a-tool-serves-its-store-to-other-programs-on-its-computer`, from
their merge base `431034db`. The work holds, and the change is fit to
archive.

## The checks

`sluice exec bolt/a-tool-serves-its-store-to-other-programs-on-its-computer`,
run once in the place at `4dc20c19`, with no command after it: **passed**,
88 tasks, one of them replayed. It left out `weir:dist-x86_64-linux` and
`weir:dist-aarch64-linux`, which run only in the pool, `forge`. Each test
named below ran in it and passed. Among them: `resident:test` 368 unit and
53 end-to-end tests, `capture:test` 141 unit tests and `drive-id:test` 21.

`a_note_reaches_a_second_host` in `crates/weir-resident/tests/cloud.rs`
and five end-to-end tests of `weir-attach` are ignored there, and were not
run here.

## OpenSpec

- `openspec instructions apply --change <this change> --json`: 16 of 16
  tasks done.
- `openspec validate <this change> --strict`: valid.

## Requirements and scenarios

Each requirement was read against the code, and each scenario against the
test that holds it.

### adapter-contract

The tests are in `crates/weir-capture/src/declaration.rs`, and
`StoreName`'s own in `crates/weir-drive-id/src/tests/form.rs`.

| Scenario | Held by |
|---|---|
| A declaration that names a store | `a_declaration_that_names_a_store` |
| A declaration that names no store | `a_declaration_that_names_no_store` |
| A news out of its form | `a_news_out_of_its_form`, all seven values |
| A run of an adapter with news | `a_run_of_an_adapter_with_news` |

### store-serving

The tests are in `crates/weir-resident/src/tests/`. A file named alone is
under `serve/`; `commit_at` is beside it.

| Requirement | Scenario | Held by |
|---|---|---|
| A resident serves its open stores by their ids | Two stores on one socket | `after::two_stores_on_one_socket` |
| | A store that is not served | `after::a_store_that_is_not_served` |
| | A store shut and opened again | `after::a_store_shut_and_opened_again` |
| An ask that does not read does nothing | Asks out of their form | `wire::asks_out_of_their_form`; an ask that does not read reaches no store in `Serving::answers` |
| | A field misspelled | `wire::asks_out_of_their_form`, and over the wire with the store unchanged in `commit::a_token_in_a_refused_event` |
| | A line that is no object | `connection::a_line_that_is_no_object`, `connection::a_line_longer_than_the_longest` |
| A connection begins with a hello | A hello and its answer | `after::a_hello_and_its_answer` |
| | An ask before the hello | `after::an_ask_before_the_hello` |
| | No hello | `connection::no_hello` |
| Only a process of the resident's own user is answered | A process of the resident's user | `connection::a_process_of_the_residents_user` |
| | A process of another user | `connection::a_process_of_another_user`, which gives the resident another user in place of a caller of one |
| | The socket's mode | `socket::the_sockets_mode` |
| A resident takes its socket only where none answers on it | A socket that an ended resident left | `socket::a_socket_that_an_ended_resident_left` |
| | A resident that still answers | `socket::a_resident_that_still_answers`, and `socket::two_residents_that_start_at_once` |
| | A file in the socket's place | `socket::a_file_in_the_sockets_place` |
| | A listening socket that the tool gives | `after::a_listening_socket_that_the_tool_gives` |
| A tool answers its other asks on the same socket | A tool's own ask | `asks::a_tools_own_ask` |
| | A tool with no asks of its own | `asks::a_tool_with_no_asks_of_its_own` |
| | A tool's own socket | `asks::a_tools_own_socket` |
| A caller reads a store's events after a number | The events after a number | `after::the_events_after_a_number` |
| | A long log | `after::a_long_log` |
| | No event after the number | `after::the_events_after_a_number`, its last ask |
| A number past the store's last event is refused | A position from another history | `after::a_position_from_another_history`, `subscribe::a_subscription_past_the_last_event` |
| Each answer gives the number up to which numbers are final | A store with no backend | `after::the_events_after_a_number`, whose line gives 3 and 3 |
| | An event that waits to go | `after::an_event_that_waits_to_go`, `follow::an_event_that_waits_to_go` |
| A subscriber gets each event as it enters the store | Each way that an event enters | `subscribe::each_way_that_an_event_enters` |
| | A subscription from a number | `subscribe::a_subscription_from_a_number` |
| | A subscription that names no number | `subscribe::a_subscription_from_a_number`, its second caller |
| | Waiting events that the object takes | `subscribe::waiting_events_that_the_object_takes`, `follow::waiting_events_that_the_object_takes` |
| | Two subscribers | `subscribe::two_subscribers`; `follow::any_log_followed` is the property test |
| A subscriber learns which events were numbered again | An event of another host at a waiting event's number | `subscribe::` and `follow::an_event_of_another_host_at_a_waiting_events_number`, `follow::two_renumberings_in_a_row` |
| A caller's commit is checked as the cloud checks a push | The second of two does not fit | `commit::an_event_that_does_not_fit`, its first part |
| | A property that the version lacks | `commit::an_event_that_does_not_fit`, its second part |
| | An event made by another | `commit::an_event_made_by_another` |
| A caller's events are written together or not at all | Events and their numbers | `commit_at::events_and_their_numbers` |
| | Many events while others are written | `commit_at::many_events_while_others_are_written` |
| An event that the store's tables refuse stops nothing | An event that breaks a table | `commit_at::an_event_that_breaks_a_table`, and `commit_at::an_event_whose_materializer_panics` |
| A commit at the last event writes nothing where the store moved | The store has not moved | `commit_at::the_store_has_not_moved` |
| | Another caller came first | `commit_at::another_caller_came_first` |
| | The cloud's event comes as the commit is made | `commit_at::the_clouds_event_comes_as_a_commit_at_the_last_event_is_made` |
| | An empty store | `commit_at::an_empty_store` |
| A commit that names no last event is written after what came | The cloud's event comes as the commit is made | `commit_at::the_clouds_event_comes_as_a_commit_with_no_last_is_made` |
| | Any commits at once | `commit_at::any_commits_at_once`, a property test |
| A caller's commit and the tool's own take turns | The tool commits right after a caller | `commit_at::the_tool_commits_right_after_a_caller` |
| | The tool reads a caller's event | `commit_at::the_tool_reads_a_callers_event` |
| A commit is answered within 30 seconds | A leader that does not write | `commit_at::a_commit_in_time_a_leader_that_does_not_write`, with the bound set to 2 seconds, and `commit::a_leader_that_does_not_write` over the wire |
| | A stopped leader | `commit_at::a_commit_in_time_a_stopped_leader`, `commit::a_stopped_leader` |
| A store that cannot answer says so | A commit to a refused restore | `commit::a_commit_to_a_refused_restore` |
| | A log that does not read | `after::a_log_that_does_not_read` |
| A caller that does not read holds nothing up | A subscriber that stops reading | `subscribe::a_subscriber_that_stops_reading`, on a paused clock |
| A resident's stop ends each connection | A stop with a subscriber | `stop::a_stop_with_a_subscriber` |
| | A stop as a commit is written | `stop::a_stop_as_a_commit_is_written` |
| | A store that shuts under a subscriber | `stop::a_store_that_shuts_under_a_subscriber` |
| A refusal holds no argument's value | A token in a refused event | `commit::a_token_in_a_refused_event` for `untaken` and `moved`, `commit::an_event_that_does_not_fit` for `unfit` |

## Observations

None of these departs from the change's specs.

- A tool's own commit now waits up to 30 seconds for its turn and then up
  to 30 seconds for the leader, as design D4 decides, so it can take 60
  seconds. The standing spec `tool-stores` says that a commit that the
  leader does not hold within 30 seconds fails, and names neither the turn
  nor `CommitError::Busy`. The change has no delta for it.
- A renumbering while an `after` answer is sent is held by the follower's
  tests and by reading the loop that `after` and `subscribe` share. No
  test makes one happen during an `after` over the wire.
- While a subscription holds one line kept as the next ask, the connection
  reads no further, as design D9 decides. Where such a caller goes, its
  task ends only at the store's next line, its shut or the resident's stop.
