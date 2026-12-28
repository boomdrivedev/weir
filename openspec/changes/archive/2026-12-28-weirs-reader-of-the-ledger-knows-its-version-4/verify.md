# Verify

Read at `4def0f83f` on 2026-12-28, by an agent that did not write the change. The work meets the specs as read, and format, lint and OpenSpec pass. No test result stands for this head: the tests are owed, below. One scenario, "Each version is stable", does not hold at this pin, as design 1 intends.

## The checks

`sluice exec bolt/weirs-reader-knows-each-key-of-an-account` with no command was started once and ended before it finished (exit 143), since tests of a bolt run on the Mac Studio and not on this computer. It gave no verdict and was not started again.

Run once each, and passing, as `sluice exec <bolt> -- moon run`: `ledger:format`, `ledger:lint`, `attach:format`, `attach:lint`, `root:format`, `root:lint-yaml` and `root:openspec`. Each crate's lint is its type check, its tests' code among it. `ledger:lint` and `attach:lint` were cached passes in moon's last summary.

## Runs owed

On the Mac Studio, on the bolt's newest head:

- `ledger:test` and `attach:test`, each whole. Tasks 1.2 to 3.5 name runs of them as their checks. This stage ran none of them, and the ticks are the apply stage's.
- `tests::events::the_committed_rust` and `tests::schema::the_committed_sync_rust`, among them, alone show that the committed Rust is the generator's. Reading cannot show it.
- `tests::events::each_version_is_stable` is expected to fail, on version 4 alone, until the pin names a set that marks it stable. Any other failure is a fault.
- The rest of the bolt's gate and of `check-fast`.

## OpenSpec

- `openspec instructions apply --json`: `all_done`, 12 of 12 tasks.
- `openspec validate --strict`: valid.
- `root:openspec`: 85 specs and 2 open changes valid, each change archiving to specs that pass.

## The requirements

Each scenario was read against the code and the test that holds it. "Held" means that the code does what the scenario says and that the test asserts it, not that the test was run.

| Spec | Scenarios | Held by |
|---|---|---|
| `ledger-keys` | the signed first key's three, and a signed first key of a member with a key | `tests::first_key`; `KeyEvent::FirstSigned` in `keys.rs` |
| `ledger-keys` | a chain over two versions, one message for both versions | `tests::member_keys` |
| `ledger-keys` | the setting's answers, its chain, its signature and its message | `tests::plain_keys`; `Keys::plain_keys`, `Fault::Setting` |
| `ledger-keys` | a plain key registered while allowed, with no setting and after an entry that forbids it; a machine's plain key | `tests::plain_keys`; `Fault::PlainForbidden` |
| `ledger-keys` | a plain key signs a later key, or the setting; a plain key's possession that fails | `tests::plain_keys`; `touched` |
| `ledger-keys` | a plain key under each setting; any sequence of keys and settings | `tests::plain_keys`; the property in `tests::keys` |
| `ledger-keys` | the schema's examples | `tests::examples`, 10 signed examples |
| `ledger-keys` | a wrong previous, a second first key, an unsigned removal, a possession that fails | tests that the change leaves in `tests::keys` |
| `ledger-store-heads` | plain keys forbidden before and after the head, a machine's plain key, no head yet and a plain key | `tests::heads`; `Ledger::counts` |
| `ledger-store-heads` | the scenarios of keys revoked, never held and standing | tests that the change leaves in `tests::heads` |
| `ledger-teams` | the committed Rust | `tests::events::the_committed_rust`, owed |
| `ledger-teams` | the team events, version 4's events | `tests::events`; the pinned set's folder `v4` lists the same eight |
| `ledger-teams` | each version is stable | **not at this pin**: `marks.json` marks versions 1 to 3 stable and version 4 beta |
| `ledger-teams` | the versions the cloud speaks, the makers, a published example of each event | `tests::opening` |
| `ledger-teams` | the copy of an account, a host writes no team event, the copy names the tool's build | tests that the change leaves in `tests::opening` |
| `ledger-teams` | the reader's classes of events | `tests::teams::the_readers_classes_of_events` |
| `sync-calls` | the examples of the forms | `tests::host_facts`, which the change leaves as it was |

## The pin and `main`

`each_version_is_stable` names each version not marked stable. A bolt's gate runs no test, so the bolt takes this pin; `main`'s gate runs `check-fast`, so the test keeps the bolt off `main` until the pin moves to a set that production speaks (`each-tool-offers-only-schema-versions-the-cloud-speaks@1d0eeebff959`).

## The read for faults

No fault was found.

- The setting and the key are read before the same entry in `Ledger::counts`, and a forbidden key never falls through to an answer that counts.
- `KeyFold::signed_by` serves every event that a member signs, so the need of a touch covers the machine's events and a host's removal too.
- The pinned schema's own words for `v4.PlainKeyPolicyChanged` give the same lines of the message, the same default and the same place of reading as the code.
- No other crate of weir builds or matches `Counted`, `StandingKey` or `weir-ledger`'s `Held`.
