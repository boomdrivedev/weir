# Verify

The work at `6adf6a48` holds the change. The checks pass, every task is
done, the change is valid, and each requirement and scenario of its ten
delta specs is met.

## The checks

`sluice exec bolt/weir-attach-is-every-tools-one-sign-in`, run once with no
command after it against the bolt at `5ce3fef`, exits 0: 104 tasks passed,
103 of them replayed from a result recorded for the same inputs.

- `attach:test`: 353 passed. `weir:test`: 73 and 18 passed. `resident:test`:
  292, 53 and 1 passed.
- `root:openspec`: 2 open changes, each valid under `--strict` and archiving
  to specs that pass it.

Not run here:

- `weir:dist-x86_64-linux` and `weir:dist-aarch64-linux`, which sluice left
  out since they run only in the pool `forge`. So the build of the two Linux
  archives, which now hold weir-attach and weir-resident, is first proven at
  the merge.
- The tests that Cargo marks ignored, 5 of weir-attach and 8 of
  weir-resident among them.

## OpenSpec

- `openspec instructions apply --change weir-attach-attaches-a-machine-for-every-tool --json`:
  `all_done`, 21 of 21 tasks.
- `openspec validate weir-attach-attaches-a-machine-for-every-tool --strict`:
  the change is valid.

## The specs against the work

The code and the tests were read against each requirement. The delta specs
hold 93 scenarios. A test carries the name of each but two, both of
`follow-releases`: "A follow in upper case" and "A drive and a repository of
another form", which `the_reads_refused_before_any_call` in
`crates/weir-attach/src/tests/follows.rs` holds as one table.

| Spec | Where the work meets it |
|---|---|
| `machine-attach` | `attach_machine.rs`, `attach_code.rs`, `answer.rs` and `lock.rs` of weir-attach. The check comes before the sign-in and the attach, the lock is taken after the sign-in, a new key is kept only once the cloud took it, and `removed` alone sends the code a second time |
| `host-folder` | `folder.rs` and `copy.rs` of weir-attach. Each key is kept and read back before its file is written |
| `host-calls` | `calls.rs`, `sign_in.rs` and `bodies.rs`. The two sign-in calls send no `Authorization`, each answer and refusal is read past what the pin lacks, and each request is held closed |
| `host-calls-schema` | The pin in `devenv.yaml` and `devenv.lock`, the generated `bodies/`, and `tests/schema.rs` |
| `follow-releases` | `follows.rs` over version 7's bodies |
| `host-key` | `key_for_attach` is in no file of `crates/` |
| `ledger-teams` | `opening.rs`, `teams.rs` and the generated `events/` of weir-ledger, with the two retirement events |
| `ledger-read` | `tests/stop.rs` of weir-ledger, with `v9.NoteWritten` |
| `sync-calls` | `snapshot.rs` and `sync_bodies.rs` |
| `weir-command` | `attachments.rs` of the `weir` command line |

No added line of the code or the tests names a tool of the family, but in
the names of claims and the address of the published schemas.
