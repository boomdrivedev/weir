# Verify

Read at `cb6bffadf` on 2026-12-28, by an agent that did not write the change. The work meets the spec as read, and the crate's format, its lint and OpenSpec's validation pass. No test result stands for this head: the tests are owed, below.

## The checks

`sluice exec bolt/weir-29-december` with no command was started once and ended by this stage before it finished (exit 130, "stopped: the run was ended; nothing recorded"), on the person's word that no whole gate and no test runs on this computer. It gave no verdict and was not started again. No check had failed when it ended.

Run after it, as `sluice exec bolt/weir-29-december -- moon run attach:format attach:lint`: both pass, as cached results. The lint is clippy over all targets, so it is the type check of the crate and of its tests' code.

## Runs owed

On the Mac Studio, on the bolt's newest head:

- `attach:test`, whole. The tests `tests::relay_offer::the_examples_offer`, `an_offers_field_of_no_form` and `an_offer_of_a_host_with_no_key_for_the_file`, and `tests::names`, are the checks that tasks 1.1 and 1.2 name. This stage ran none of them.
- The rest of the bolt's gate, of which the ended run finished only a part: the lint of the crates that build on `weir-attach` among it.

## OpenSpec

- `openspec instructions apply --json`: `all_done`, 3 of 3 tasks. The ticks of 1.1 and 1.2 say that the tests are written, as `tasks.md` allows, and not that they ran.
- `openspec validate --strict`: valid.

## The requirement

"Held" means that the code does what the scenario says and that the test asserts it, not that the test was run.

| Scenario | Held by |
|---|---|
| The example's offer | `terminal_relay` in `statement.rs`, `relay_offer`; `the_examples_offer` compares the bytes, the public key and the signature |
| An offer's field of no form | `check_offer`, called before the file or the key is read; `an_offers_field_of_no_form` covers the five texts, each empty and with a NUL byte, and the two keys and the nonce, each one byte short and one byte long |
| An offer of a host with no key for the file | `attached` and `key_of`; `an_offer_of_a_host_with_no_key_for_the_file` checks both errors' kinds and words, and looks in both for parts of either private half |

A script outside the repository joined the example's fields in the order that `terminal_relay` gives them. The result is the example's `offerContext` byte for byte, and OpenSSL verifies the example's signature over it with the example's host key. The copy's SHA-256 is the one that design 3 names. This checks the order against the example, and not the compiled Rust.

## The design and the claims

- The function, its types and its order of reads are design 1's. The bytes go through `context`, as design 2 says, and no function signs bytes that a caller forms (`a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach@47e68fef4e8d`).
- The labels come from the caller (`weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller@e0594a4578d6`).
- The example holds names of the family's tools. `tests::names` leaves out that one file by its path, with its reason, and still fails if the file is gone. The new Rust names no tool (`weirs-code-names-no-tool-of-the-family-and-no-source@3e9d1926a474`, `weirs-test-code-names-no-tool-either@eefaa714b65f`).

No fault was found.
