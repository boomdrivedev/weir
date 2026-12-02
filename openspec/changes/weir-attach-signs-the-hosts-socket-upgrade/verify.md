# Verify: weir-attach-signs-the-hosts-socket-upgrade

Verified on `change/weir-attach-signs-the-hosts-socket-upgrade` at
`a54e69b`, cut from `main`, on 2026-12-01.

**Verdict: the work holds.** The whole checks pass, OpenSpec reads every
task done and the change valid, the socket opens at the cloud's local
stage on weir's upgrade, and the work meets every requirement and
scenario of the change's spec.

## The whole checks

`devenv shell -- check-fast` (`moon run :#check-fast`), run once. Every
task of the repository is tagged `check-fast`, so this is the whole
checks.

- Exit 0. `Tasks: 77 completed (6 cached)`, in 1m 47s.
- Every project ran its checks: `root` (format, lint-shell, lint-nix,
  lint-yaml, lint-toml, lint-json, hooks, toolchain, specs, changes,
  changes-cases), `schema-effect`, and each crate's format, lint,
  typecheck and test, `attach` and `resident` among them.
- `attach:test`: 82 passed, and 5 ignored. The 5 ignored tests are
  `tests/cloud.rs`, which need the cloud's Worker in its local stage and
  run only by `attach:cloud` (see "The proof against the cloud's local
  stage" below).
- `resident:test` passed, `the_address_of_a_stores_sync` among it.
- The checks print one warning, `Failed to replace env in config:
  ${NODE_AUTH_TOKEN} in .npmrc`, from `root:install`,
  `schema-effect:typecheck` and `schema-effect:bundle`. It fails no task.

## OpenSpec

- `openspec instructions apply --change weir-attach-signs-the-hosts-socket-upgrade --json`:
  `state: all_done`, 14 of 14 tasks complete, 0 remaining.
- `openspec validate weir-attach-signs-the-hosts-socket-upgrade --strict`:
  `Change 'weir-attach-signs-the-hosts-socket-upgrade' is valid`, exit 0.
- `root:changes` and `root:changes-cases` passed in the whole checks, so
  the change archives into a `host-calls` spec that passes
  `openspec validate --strict`.

## The proof against the cloud's local stage

The requirement "A socket opens at the cloud's local stage on weir's
upgrade" is held by `tests/cloud.rs`, which no gate runs. It was run once
for this report as task 4.3 gives it: `WEIR_ATTACH_CLOUD_TREE` a scratch
worktree of boomdrive-cloud's `main` (`a7496329`), made from the host's
clone and removed afterwards, `WEIR_ATTACH_WORD=boomdrive` and
`WEIR_ATTACH_SCHEME=BoomdriveHost`, as the cloud's `host-socket` spec
names them, `WEIR_ATTACH_SERVE` the checkout's `control-plane:preview`
with `SLUICE_TMP` and `SLUICE_PORT_CONTROL_PLANE` set to the script's
scratch folder and port, and `WEIR_ATTACH_STOP` the stop script that the
preview writes, then `devenv shell -- moon run attach:cloud`.

- Exit 0. `control-plane:preview` served the stage `dev_950e79f9`, and
  `cargo test -p weir-attach --test cloud -- --ignored` gave 5 passed:
  `a_socket_opened_on_the_upgrade`, `attached_given_and_renewed`,
  `an_attach_resent`, `a_store_of_no_drive_of_the_account` and
  `a_forge_tokens_statement_taken`.
- `a_socket_opened_on_the_upgrade` opened the socket, answered 101 with
  no `Sec-WebSocket-Protocol`, and a second open with the first header
  was answered 401 with `refused` `statement`.
- The script's stop ran on exit: nothing listened on the stage's port
  afterwards, and its scratch folder was gone.

## Requirements and scenarios

Each scenario has a test of its name, and each of those passed in the
runs above. The code was also read against each requirement's text and
the design's decisions.

### host-calls

| Requirement | Scenarios, and the tests that hold them | Holds |
|---|---|---|
| The socket's upgrade is a statement over the connect's context | The connect's statement (`tests::statement::a_connects_statement`: the header's prefix exact, the signature verified strictly over `example.v1 connect` and the four fields, and not over that context with a NUL after it or over the sync context of an empty store); The upgrade of an attached host (`tests::socket::the_upgrade_of_an_attached_host`: the kept key, the time `1796000000`, the signature verified over the header's own nonce); Two upgrades (`tests::socket::two_upgrades`) | yes |
| The socket's address is the connect route at the cloud's origin | The cloud's origin over TLS (`the_upgrade_of_an_attached_host`, `wss://cloud.example/host/v1/connect`); A cloud served on this machine (`the_upgrade_of_a_cloud_on_this_machine`, `ws://localhost:8787/host/v1/connect`); `tests::origin::the_address_of_a_socket` beside them, with a port and `[::1]` | yes |
| weir opens no socket and keeps no upgrade | An upgrade given (`an_upgrade_given_sends_nothing`, the tests' server counting no connection); A host that is not attached (`an_upgrade_of_a_host_not_attached`, `CallError::NotAttached`, "the host is not attached") | yes |
| No word of an upgrade holds its credential | An upgrade's debug form (`an_upgrades_debug_form`: the address, and neither the header, the scheme, nor any of its four parts); A refused upgrade's error (`a_refused_upgrades_error`: `CallError::Key`, and neither key's private half in hex, nor the scheme, in its text or debug form) | yes |
| A socket opens at the cloud's local stage on weir's upgrade | A socket opened; A statement sent again (`tests/cloud.rs`, `a_socket_opened_on_the_upgrade`, run by `attach:cloud` above) | yes |

The code was read against the design:

- `socket_upgrade(words, path, store, now)` reads the attachment through
  `attached`, the key through `key_of`, and forms the header by
  `statement::connect` under a fresh nonce at `now.unix_timestamp()`. It
  makes no connection and keeps nothing (decisions 1, 3).
- `statement::header` takes the context's name and the fields after the
  nonce: an ask's one field, none for the connect under the constant
  `CONNECT`. The asks' existing tests pass in the new form (decision 2).
- `SocketUpgrade`'s debug form is `finish_non_exhaustive` with the
  address alone (decision 4).
- `Origin::socket_address(route)` gives `wss` or `ws`, the origin's host
  and port, and the route, and `weir-resident`'s `url_of` takes
  `socket_address("/sync")` with its signature and its refusal kept
  (decision 5). `Origin` holds only `https` or `http`, so the mapping
  always forms.
- `tungstenite` is a workspace dependency at `0.30` with no default
  features and `handshake`, and a dev-dependency of `weir-attach` alone
  (decision 6).
- The crate's names test now reads every file of the crate but itself,
  `src/socket.rs`, `src/tests/socket.rs` and `tests/cloud.rs` among them,
  and finds no tool named.

## Claims

The design builds to two claims that Boom holds as proposed, with no
version accepted yet. Neither is a gap of the work; each waits on the
person in Boom.

- `a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach@47e68fef4e8d`,
  proposed from flume's change `flume-host-holds-the-hosts-socket-to-the-cloud`.
- `weir-attach-forms-the-address-of-each-socket-at-the-clouds-origin@c289cfc1c20a`,
  proposed from this change's design, decision 5.
