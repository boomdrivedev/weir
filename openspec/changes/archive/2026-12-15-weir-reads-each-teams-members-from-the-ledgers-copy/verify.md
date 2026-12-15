# Verify: weir-reads-each-teams-members-from-the-ledgers-copy

The work on `change/weir-reads-each-teams-members-from-the-ledgers-copy`
at `6eb73b7d`, against `bolt/weir-reads-the-ledgers-copy-for-every-tool`.
The work holds, and the change is fit to archive.

## The checks

`sluice exec bolt/weir-reads-the-ledgers-copy-for-every-tool`, run once
in the place at `6eb73b7d`, with no command after it: **passed**, 65
tasks, their results recorded under their keys for `6eb73b7`. The bolt
requires `#check-static` alone (`.config/sluice.toml`): each affected
project's format, lint and typecheck, `ledger` and `resident` among them,
and no test. This stage ran no other suite or layer, so no test of the
change ran here; the scenarios below are held by reading the code and its
tests against the specs.

## OpenSpec

- `openspec instructions apply --change weir-reads-each-teams-members-from-the-ledgers-copy --json`:
  state `all_done`, each of the 9 tasks (1.1, 1.2, 2.1 to 2.3, 3.1,
  4.1 to 4.3) done.
- `openspec validate weir-reads-each-teams-members-from-the-ledgers-copy --strict`:
  `Change 'weir-reads-each-teams-members-from-the-ledgers-copy' is valid`.

## Requirements and scenarios

### tool-stores

| Requirement | Scenario | Held by |
|---|---|---|
| A tool reads the events of its store's log by name | Events read by name | `OpenStore::events` (`crates/weir-resident/src/store.rs`) reads LiveStore's leader log through `EventQuery`, filtered by name in SQL, client-only events left out; `tests::events::events_read_by_name` |
| | A long log | Pages of 100 from the last `seq_num` read until a page comes back short; LiveStore's query takes `seqNumGlobal > since`, so no event repeats or is skipped; `tests::events::a_long_log` (250) |
| | A name that no event holds | `tests::events::a_name_that_no_event_holds` |
| | A store that is shut | `ReadError::Shut` naming the store; `tests::events::a_store_that_is_shut` |

### ledger-teams

| Requirement | Scenario | Held by |
|---|---|---|
| The ledger's events are the published schema's | The committed Rust | `src/events/` generated at the pin `2b5a07ba` (`devenv.yaml`, `devenv.lock`), left out of treefmt; `tests::events::the_committed_rust` |
| | The team events | `tests::events::the_team_events`: versions 1, 2, 3 and the five team events of version 3 |
| weir gives the opening of an account's ledger copy | The copy of an account | `opening()` through `Opening::ledger`, `schema()` of each event with materializers that write nothing and no table; `tests::opening::the_copy_of_an_account` (`ledger_acct-1`, `Backend::None`) |
| | The versions the cloud speaks | `SPOKEN = [1, 2]`, no maker; `tests::opening::the_versions_the_cloud_speaks` reads the marks through `weir-schema` |
| | A host writes no team event | `tests::opening::a_host_writes_no_team_event`: version 3 marked beta, `Unfit::Unspoken { version: Some(3) }`, an empty log |
| weir reads the teams from the copy's log | A copy opened through weir's opening | `Teams::read` asks the log for the five `v3.Team*` events; `tests::read::a_copy_opened_through_weirs_opening` |
| | A copy opened with a schema of the tool's own | `tests::read::a_copy_opened_with_a_schema_of_the_tools_own`, whose own table is written and read |
| | A copy with no team event | `tests::read::a_copy_with_no_team_event` |
| The teams that stand at a moment | A member added after the moment | `Teams::at` folds up to the first event after the moment, an equal time counting; `tests::teams::a_member_added_after_the_moment` |
| | A member removed after the moment | `tests::teams::a_member_removed_after_the_moment` |
| | A team made after the moment | `tests::teams::a_team_made_after_the_moment` |
| A member is on a team while their last change on it adds them | Any sequence of team events | `tests::teams::any_sequence_of_team_events`, one property test against a fold of the rule apart from the reader, at moments among and around the events and with no moment |
| A team is found by its name at the moment | A renamed team | `Standing::named`; `tests::teams::a_renamed_team` |
| | A removed team and a new team of its name | `tests::teams::a_removed_team_and_a_new_team_of_its_name` |
| A team's members tell an empty team from no team | A team with members | `Standing::members` answers `Members`; `tests::teams::a_team_with_members` |
| | A team that holds no member | `Members::NoMember` naming the team; `tests::teams::a_team_that_holds_no_member` |
| | A name that no team holds | `Members::NoTeam` naming the name; `tests::teams::a_name_that_no_team_holds` |
| A copy whose team events do not fold is refused whole | An event that fails its check | `Fault::Refused` from the generated `Event::read`; `tests::teams::an_event_that_fails_its_check` |
| | An event of a team never made | `Fault::NeverMade`; `tests::teams::an_event_of_a_team_never_made` |
| | A team made twice | `Fault::MadeAlready`; `tests::teams::a_team_made_twice` |
| | A name that another team holds | `Fault::NameHeld`, for a make and a rename; `tests::teams::a_name_that_another_team_holds` |
| | An event of a removed team | `Fault::Removed`; `tests::teams::an_event_of_a_removed_team` |
| | A member added twice | `Fault::OnTeam`; `tests::teams::a_member_added_twice` |
| | A member removed who is not on the team | `Fault::NotOnTeam`; `tests::teams::a_member_removed_who_is_not_on_the_team` |

Each refusal is `Unread::Entry`, naming the entry's number, its event and
why, and its text names them; `Teams::read` refuses a shut copy with
`Unread::Log` (`tests::read::a_copy_that_is_shut`).

## Beside the tasks

- `crates/weir-resident/src/children/mod.rs` puts `Children::kill_all`
  and its imports under the feature `kit`, which alone calls it, so that
  `weir-ledger`, which takes `weir-resident` without the kit, lints with
  no code that nothing calls. It changes no behaviour.
- `weir-ledger` exports `Fault`, the reason that `Unread::Entry` names,
  with `Unread`.
- The claims the code names that this change's design proposed,
  `weir-ledger-reads-each-teams-members-from-the-copys-log` and
  `a-ledger-copy-whose-team-events-do-not-fold-answers-no-team`, stand
  proposed in Boom, as does
  `the-ledgers-copy-opens-as-the-store-ledger-of-its-account`; their
  acceptance is the person's.
- The proposal's note stands: the bolt lands on main only once a stable
  set holds ledger version 3 and the pin names that set
  (`each-tool-offers-only-schema-versions-the-cloud-speaks@b23fcb837246`).
