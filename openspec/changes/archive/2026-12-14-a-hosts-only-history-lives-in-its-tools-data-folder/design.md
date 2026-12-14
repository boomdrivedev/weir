# Design

## Context

See proposal.md for why. A tool opens its store with an `Opening`: its
state folder, the store's name, its drive, its schema, the store as the
cloud speaks it, and the path of `host.toml` or a sync of its own.
`open_with` checks the name and the drive, works out the store's
backend with `backend_of`, and makes the leader's sync. Each refusal of
those makes no folder. Only then does it make
`<state>/stores/<store id>/`, take `leader.lock`, wait for LiveStore's
lock, read the client id and boot LiveStore's leader.

`backend_of` is weir's one reading of `host.toml` for a store
(store-sync). It gives no backend for the drive `local`, for a drive
that `host.toml` does not name, for a path where no `host.toml` is, and
for an opening that gives neither a path nor a sync. It gives the
cloud's object for a drive that `host.toml` names, and for a store
whose tool gives a sync of its own.

The brief cites `a-history-that-only-its-host-holds-lives-in-the-data-folder@00487f55f8ff`.
Its accepted version is `7c5f580fad49`, which amends it: the drives
whose stores lie in the data folder are a drive that no account holds,
a drive whose account does not hold the tool's store, and the tool's
store of the host, in place of `local` and a drive that `host.toml` does
not hold for the tool. Boom wins, so this design builds `7c5f580fad49`.
Through `backend_of` as it stands, both versions give each store the
same folder (decision 3).

The claims this design rests on, as `boom query --path` gives them for
`crates/weir-resident/src/store.rs`, `kit/mod.rs`, `lib.rs` and the
tests:

- `a-history-that-only-its-host-holds-lives-in-the-data-folder@7c5f580fad49`:
  the decision this change builds, its point 1 (each tool gives weir
  both its folders, and weir opens a history under the data folder or
  the state folder) and its point 4 (no tool deletes a history in its
  data folder to build it again).
- `a-drive-joins-the-cloud-by-turning-on-its-sync@e3592aad87e1`: a drive
  joins with nothing renamed, moved or converted, so a store stays in
  the folder where it lies (decision 2).
- `a-drive-is-the-same-with-or-without-the-cloud@055d3dfccbb2`,
  `a-host-with-no-account-keeps-each-of-its-drives-on-the-host@dbd8356c7faa`
  and `a-hosts-own-bookkeeping-stays-apart-from-every-drive@b134ed8b4a89`:
  the stores that only the host holds have no backend (decision 3).
- `a-store-syncs-with-its-object-while-host-toml-names-its-drive@7903314dfdbc`
  and `a-store-syncs-with-the-sync-its-tool-gives@735a11b42414`: the
  backends that a copy the cloud gives back has.
- `a-tool-opens-its-store-for-a-drive-through-weir-resident@fc50793fcba9`:
  this design departs from it. It says that weir-resident keeps a store
  in `stores/<store id>/` of the tool's state, and
  `7c5f580fad49` puts a history that only its host holds in the data
  folder. Its new version, `816b9eb228c1`, proposed with this change
  and caused by `7c5f580fad49`, says the data folder or the state
  folder, and where weir makes and opens each store.
- `each-tool-keeps-its-own-store-for-each-drive@3d26d6705874`,
  `a-store-of-a-drive-is-named-by-its-store-and-its-drive@6595f01b25ab`
  and `a-stores-open-looks-at-livestores-lock-as-its-end-does@4b3f15bc80fc`:
  the name, the one leader and the opening's waits, which stay as they
  are in whichever folder the store lies.
- `a-hosts-residents-restart-once-it-attaches-to-another-cloud@af32dae90af0`:
  no tool carries code that moves an open store, and weir moves no
  store's folder either (decision 2).
- `the-residents-skeleton-is-the-one-weir-crate-that-keeps-state@378624c881e2`,
  `no-crate-keeps-state-or-outlives-its-call@8a23b0c8daa1` and
  `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`:
  weir takes both folders from its tool and names no path of a host's
  (decision 1).
- `weir-residents-kit-makes-a-unit-test-the-easy-test@370ebe06a494`:
  the kit gives a scratch data folder and opens its store through the
  opening that a tool takes (decision 5).
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c` and
  `weirs-test-code-names-no-tool-either@eefaa714b65f`: each doc that
  rests on a claim names it, and no doc or test names a tool.

## Goals / Non-Goals

**Goals:**

- Each new store lies in the folder that its drive gives it: the data
  folder for a history that only its host holds, the state folder for a
  copy that the cloud gives back.
- No store goes out of view: a store that lies in either folder opens
  there, whatever its backend at this opening.

**Non-Goals:**

- Moving a store that an earlier weir made in the state folder. The
  decision's consequences give the one move of each store of a drive
  that no account holds to an agent. weir moves, copies and removes no
  store's folder.
- The events of an attached history that the cloud has not taken,
  which the decision's point 3 keeps in the data folder until the cloud
  acknowledges each one.
- timber's ledgers, which the decision's point 2 places under timber's
  own folders.
- Which stores the cloud holds for a drive. The store lists of
  `a-store-syncs-with-its-object-while-host-toml-names-its-drive@7903314dfdbc`
  and the tool's store of the host reach `backend_of` in their own
  changes. A store that they give no backend is then made in the data
  folder through this change's rule, with no change here.
- Where a tool's data folder and state folder are. Each tool gives them.

## Decisions

### 1. A tool gives both its folders as one `Folders`

`store.rs` gains `pub struct Folders { pub data: PathBuf, pub state: PathBuf }`,
each field documented: the tool's data folder, which keeps what only
its host holds, and its state folder, which keeps what the cloud gives
back. `Opening`'s field `state` becomes `folders: Folders`, and
`Opening::new` takes `folders: &Folders` in place of `state: &Path`,
before the store's name, as `state` was. The docs of the module, of
`STORES`, of `Opening`, of `OpenStore::folder` and of the crate in
`lib.rs` say the data folder or the state folder where they said the
state.

Named fields keep a call from swapping the two paths, as two `&Path`
arguments in a row would let it. The path not taken: a `data` field
beside `state`, which an opening that forgets the data folder still
builds, where the decision says that each tool gives both. The path not
taken: weir works out the data folder from the state folder, as
`~/.local/share/<tool>` beside `~/.local/state/<tool>`, which names a
host's path in weir and breaks for a tool whose XDG folders lie apart.

### 2. A store opens where it lies, and a new one is made by its backend

In `open_with`, after `backend_of` and `leader_sync`, weir looks for
`stores/<store id>` in the data folder, then in the state folder. It
looks with `Path::try_exists`, so a folder, a file or a link there
counts as there. The first folder found is the store's folder. Where
neither is there, the store's folder is the data folder's for
`Backend::None`, and the state folder's for `Backend::Cloud` and
`Backend::Given`. Then the opening goes on as it does now: it makes the
folder, takes `leader.lock`, waits for LiveStore's lock, reads the
client id and boots the leader. `OpenStore::folder` answers the folder.

Where it lies comes first because a drive joins the cloud with nothing
moved (`a-drive-joins-the-cloud-by-turning-on-its-sync`). A store of a
drive that joins stays in the data folder once the cloud holds it, as
the narrative `drives-on-a-host-and-in-the-cloud` draws
`~/.local/share/boom/stores/boom_0193…a7/` for a drive that syncs. So
the decision's point 1, read with the join, says where weir makes a
store, and the join keeps it there. The data folder comes before the
state folder because the data folder keeps what the host holds for
good. A copy in the state folder beside it is one that the cloud gives
back again, or one that a move left behind.

The paths not taken:

- The folder by the backend at each opening. A drive that joins would
  open a new, empty store in the state folder, and its history would
  stay out of view in the data folder.
- A refusal of a store with no backend that lies in the state folder.
  Each store of a drive that `host.toml` stops naming would refuse,
  and a host whose `_local` folders no agent has moved yet could open
  no store.
- A move of the folder at the opening. The decision gives the move to
  an agent, once. A rename fails across two file systems, and a copy
  then a remove can stop part way, with the history in neither folder
  whole.

### 3. The store's backend says whether only its host holds it

`backend_of` already reads whether the cloud holds a store, so the
folder follows the backend, with no second reading of `host.toml`. No
backend is a history that only its host holds: the drive `local`, a
drive that `host.toml` does not name, a host with no `host.toml`, and
an opening that gives neither. In the accepted version's words, each is
a drive that no account holds. The cloud's object, through `host.toml`
or through a tool's sync, is a copy that the cloud gives back.

So `00487f55f8ff` and `7c5f580fad49` place each store alike while
`backend_of` reads `host.toml`'s drives alone. Where
`7903314dfdbc`'s store lists reach `backend_of`, a store whose account
does not hold it gets no backend, and so the data folder. The tool's
store of the host is a store of a drive that no `host.toml` names, and
gets the data folder too.

### 4. A look that fails refuses the opening

`try_exists` gives an error where weir cannot look for the folder: a
part of its path that is a file, or a folder that weir cannot read.
weir refuses the opening with `OpenError::Folder`, holding the path it
looked for, with the words "weir could not tell whether the store is
there: <error>". It refuses before it makes a folder or takes a lock.

A look that failed, read as not there, would make a second store in
the other folder, and a later opening that can look would find two
histories. The path not taken: `Path::exists`, which reads each error as
not there.

### 5. The kit's data folder lies in its scratch state folder

`Kit::data` gives `<kit state>/data`, which the kit makes at its start.
`Kit::store` opens the kit's store with `Folders { data: kit.data(),
state: kit.state() }`, so the store, of the drive `local`, lies in
`<kit state>/data/stores/kit_local/`. The data folder goes wherever the
kit's state folder goes: at the kit's end, after a panic, and where the
watch ends the test's process, which moves the state folder aside and
removes it (resident-test-kit). No file that the kit or the resident
keeps in its state folder is named `data`. The docs of the kit's module
and of `Kit::store` say so.

The path not taken: a second scratch folder, which each of those three
ends would remove too, beside the state folder whose end the kit
already holds.

### 6. The tests

`src/tests/mod.rs` gains `folders(root: &Path) -> Folders`, giving
`<root>/data` and `<root>/state`, and each test that opens a store opens
it with the folders of its scratch folder: `backend.rs`, `commit.rs`,
`end.rs`, `folder.rs`, `health.rs`, `ids.rs` and `sync.rs`, and
`tests/cloud.rs` with folders of its host's scratch folder. A test that
looks at a store's folder looks where the specs now put it: a store of
`local`, or of a drive with no backend, in the data folder. The
module's doc says the tests open their stores in scratch folders.

The tests of where a store is made and where it opens go in
`src/tests/folder.rs`, each named for its scenario in tool-stores. The
tests that need a `host.toml` or a tool's sync take `backend.rs`'s
`host_toml`, `given` and `Refusing`, made `pub(crate)`. A store that
lies in the state folder before its opening is one that an earlier
opening made with that folder as its data folder, so no test copies a
store's files. The tests of the kit's folders go in
`src/tests/kit.rs`, beside `the_state_folder_goes_with_the_kit`.

## Risks / Trade-offs

- [A store that an earlier weir made in the state folder stays there
  until an agent moves it.] → It opens where it lies, so the tool loses
  none of it, and the decision gives the move to an agent once.
- [A store that lies in both folders opens the data folder's, and the
  state folder's stays on the disk unread.] → weir removes neither. Two
  folders come only from a move that copied and did not remove, and the
  data folder's is the one the host keeps.
- [Two openings of one new store, at the same moment, with `host.toml`
  changed between them, can make it in both folders.] → One leader
  holds each folder, and the next opening of either opens the data
  folder's.
- [Each tool's call to `Opening::new` breaks.] → Each tool gives its
  data folder at its next take of weir, as the change's **BREAKING**
  line says.
