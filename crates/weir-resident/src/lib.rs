//! The resident's skeleton, the one weir crate that keeps state and owns
//! tasks and processes past a call
//! (the-residents-skeleton-is-the-one-weir-crate-that-keeps-state,
//! one-weir-crate-holds-the-residents-skeleton-and-its-child-ownership).
//! Its parts, each bound by its claim:
//!
//! - **The store** ([`store`], [`sync`], [`health`]): the one way that a
//!   tool opens its store for a drive on its host, led by one process, and
//!   its sync with the store's object in the cloud, while `host.toml` names
//!   its drive and lists the store among the drive's stores, or through a
//!   sync that the tool gives of its own, the cloud's origin, its
//!   principal and its source of sync tokens, for every drive alike; and
//!   the account's ledger copy, the store `ledger` with the account's id in
//!   place of a drive's, which syncs while `host.toml` names its account
//!   (a-tool-opens-its-store-for-a-drive-through-weir-resident,
//!   a-store-syncs-with-its-object-while-host-toml-names-its-drive,
//!   the-ledgers-copy-opens-as-the-store-ledger-of-its-account,
//!   a-drive-is-the-same-with-or-without-the-cloud,
//!   a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity).
//!   The store's events and its client id lie in its folder, in the tool's
//!   data folder for a history that only its host holds and in its state
//!   folder for a copy that the cloud gives back, and a store opens where
//!   it lies (a-history-that-only-its-host-holds-lives-in-the-data-folder,
//!   a-drive-joins-the-cloud-by-turning-on-its-sync). No secret lies in a
//!   file, a line or a log. An open store answers its sync's
//!   health when its tool asks: whether it is connected, how many of its
//!   events wait to go, whether its copy has caught up with its object,
//!   with the object's head and the copy's, its sync's last error, its
//!   token refusal, and the cloud's refusal of its push, which names the
//!   refused event and the cloud's reason while the events wait
//!   (a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend,
//!   a-refused-push-waits-on-its-copy-and-is-shown). A tool whose read
//!   needs the store's source waits for its copy to catch up, within the
//!   bound that it names, and the opening waits for no pull
//!   (a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up).
//!   A tool waits too until its store's events have their place in its
//!   object's order, whatever number each has by then.
//!   A tool reads the
//!   events of its store's log by name, in the log's order, whatever
//!   tables its schema keeps. Each store holds the table `build`, with no
//!   row and the name of its tool's build as its one column's default, so
//!   LiveStore keeps one tables file for each build, and builds a new
//!   build's tables from the store's own log
//!   (every-copy-of-a-stores-tables-names-the-build-that-filled-them,
//!   a-copy-names-its-build-by-the-default-of-an-empty-build-table).
//! - **The queues** ([`queues`]): one queue for each thing that a tool
//!   decides on, which takes one message at a time, hands the tool's one
//!   deciding function the thing's state from the store, writes the events
//!   that it answers before anything follows, and runs its acts beside the
//!   queue, each to its timeout. Every event of a decision, for the host's
//!   own store and for the thing's, passes the check before either store
//!   takes one. A request has the id of its cause, which each event of its
//!   decision holds. One asked again by its id gets the events that the
//!   store holds under it, also after a restart, and nothing is decided,
//!   written or run twice; one that wrote nothing, or to the host's own
//!   store alone, is decided anew. An end is tried until it is recorded. An
//!   act with no recorded end is handed to the function again at the
//!   opening, and where the function retries it, weir first looks whether it
//!   happened, and runs it only where it did not. News wakes a queue
//!   and decides nothing. The function's types are `weir-decide`'s
//!   (weir-resident-gives-each-tool-its-queues-and-runs-its-acts,
//!   the-state-of-each-thing-comes-from-its-events-and-one-function-decides-it,
//!   a-call-that-can-wait-never-holds-a-queue,
//!   an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated,
//!   news-from-outside-wakes-a-tool-and-decides-nothing,
//!   decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database).
//! - **The ledger's head** ([`ledger_head`]): an account's ledger copy
//!   takes its ledger's signed head, which the snapshot ask cuts, only
//!   where the head's signature checks under the cloud's key, its origin
//!   and size are the copy's, and the copy's own synced events give it and
//!   the last head it took, which it keeps in its folder through its shut
//!   and a new opening; a head that the events do not give is refused and
//!   named in the copy's health until a take takes a head. A take's calls
//!   and its wait for the copy run as one group, to one limit and the
//!   store's shut
//!   (no-wait-on-another-tool-holds-a-resident-past-its-bounds). A tool reads
//!   the last head that its copy took, and the copy's synced events under
//!   it, held again to the head's root, so that each answer about the
//!   ledger counts only the events that the head proves
//!   (a-key-event-counts-only-with-its-domains-proof). The tree that
//!   checks it is `weir_tree`'s
//!   (a-host-takes-a-ledger-head-only-when-it-extends-the-last-it-took,
//!   a-hosts-snapshot-ask-cuts-its-account-ledger,
//!   weir-reads-the-hosts-copy-of-the-ledger-for-every-tool,
//!   a-capability-is-built-once-in-the-context-responsible-for-it).
//! - **The drive's registry** ([`registry`]): an open store gives its tool
//!   the registry that the cloud names for its drive, from the sync token
//!   that its sync holds or its next, so the tool makes no call of its own
//!   to the cloud for it. The ask follows the rules of each other ask for
//!   the store's token, to the bound that the tool names and the store's
//!   shut
//!   (a-timber-sync-tokens-answer-names-the-drives-registry,
//!   a-stores-sync-keeps-the-clouds-refusal-of-its-token-for-an-hour,
//!   no-wait-on-another-tool-holds-a-resident-past-its-bounds). The socket
//!   on which a tool gives the registry to its own clients stays the
//!   tool's.
//! - **What a host says of itself** ([`hosts`]): a tool may give its host's
//!   facts at a store's opening and change them later. Each connect of the
//!   store carries them, and a call gives the cloud each change between two
//!   connects. The open store says which connection stands, and asks the
//!   cloud who is connected when its tool asks.
//! - **The restored history** ([`restored`]): an open store gives its
//!   head, the size and the root of the tree over its history, which its
//!   tool writes into the ledger after each write; at each opening the
//!   tool gives the newest head that the host's copy of the ledger holds
//!   for the store, and the event of its store that records a loss; and
//!   weir judges the store's history against that head before the store
//!   syncs or takes a commit. A history whose events give another root at
//!   the head's size is refused, and a store with no backend that is
//!   behind the head records one entry, the tool's event with weir's
//!   fields, that names its restored head and the ledger's, since only its
//!   host held the events after it. The judge and the store's head are
//!   built on `weir_tree`
//!   (a-restored-history-syncs-only-once-the-ledgers-head-extends-it,
//!   each-store-writes-its-signed-head-into-the-ledger,
//!   weir-alone-spells-a-restored-historys-loss-entry,
//!   a-capability-is-built-once-in-the-context-responsible-for-it).
//! - **The check** ([`check`]): each event of a commit checked before
//!   LiveStore takes any of them, so that a fault is refused on the host
//!   and never waits on the copy as a refused push. It asks, in this order,
//!   for the event's size; for its name, one that the cloud speaks for the
//!   store; for a secret, and then a path of the computer or a folder that
//!   the tool knows, in each text and each key of its arguments; for its
//!   arguments against its version; for its maker; and last for the tool's
//!   own check. A tool says at the opening which fields may hold a path,
//!   which hold an identifier, which a name out of a repository, and which
//!   words that somebody wrote for others, where any path passes and no
//!   secret does. A refusal names the event, the field and the reason, and
//!   for a secret its line and its form, and never a value. An open store holds the
//!   checker of each event kind, built at the kind's first use, and gives its
//!   checkers to its tool, whose reads use the same ones. No write goes past
//!   the check
//!   (a-pattern-lives-in-code-that-agents-call,
//!   no-tool-repeats-a-secret-or-a-private-name,
//!   weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store,
//!   a-refused-push-waits-on-its-copy-and-is-shown).
//! - **The wait** ([`wait`]): a wait on a fact about one thing in the
//!   store, woken by a commit that changes the thing's rows and once a
//!   minute, never by a read
//!   (a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute).
//! - **The children** ([`children`]): the one call through which a tool
//!   starts each process, in a group of its own, recorded before its work,
//!   ended with its owner, held to the tool's limit, and swept when a
//!   resident starts
//!   (each-process-a-tool-starts-goes-through-weir-residents-child-call).
//!   Each call has a limit, which its wait for a place counts inside, and a
//!   call run to its end takes its caller's halt
//!   (no-wait-on-another-tool-holds-a-resident-past-its-bounds). The
//!   children are also the child call through which `weir-attach` reads the
//!   host's key, whose output comes through a pipe into memory that is wiped
//!   (the-hosts-key-is-kept-only-in-the-hosts-credential-store).
//! - **The tasks** ([`tasks`]): a resident's tasks on one tracker under one
//!   tree of stop tokens, its core's calls on the bounded blocking pool,
//!   the one runtime that its `main` builds, and its edge's clock
//!   (a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate).
//!   A stop halts each core call, waits at most the bound that the tool
//!   gives and says what still runs, and the runtime's drop waits for no
//!   blocked call
//!   (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
//! - **The kit** (`kit`, the feature `kit`): what a unit test of a tool
//!   takes from the skeleton, on a paused clock, ending all that the test
//!   started, and a fake cloud of a store on 127.0.0.1, which writes
//!   events of its own, signs its heads with a test seed and gives the
//!   attachment that syncs an opening with it
//!   (weir-residents-kit-makes-a-unit-test-the-easy-test,
//!   no-credential-in-the-repository).
//! - **The version** ([`version`]): the comparison of a tool's versions,
//!   which order by SemVer precedence, a prerelease below its release and
//!   no version below every version; the record of the newest version
//!   that has run as its resident, never lowered; and what a client does
//!   with the resident that answers it: take over, use it as it is, start
//!   one or start none
//!   (a-tool-reads-its-version-from-the-package-that-installed-it,
//!   an-older-client-never-ends-a-newer-resident,
//!   a-build-names-its-revision-and-takes-nothing-from-outside-its-tree,
//!   every-record-names-its-format-and-major).
//! - **The run** ([`run`]): a resident's run, its start refused where the
//!   tool is older than the newest version that has run, its answer to a
//!   client's ask to take over or to end, and its end with the one line of
//!   why it ends in its log, which a run killed with no line has its next
//!   start write. A resident's stop writes that line before it stops any
//!   task, and a tool says that its resident ends before the socket shuts (an-older-client-never-ends-a-newer-resident,
//!   a-resident-writes-why-it-ends,
//!   the-service-manager-starts-each-resident).
//! - **The wake** ([`wake`]): the one call by which a command starts its
//!   tool's resident where none answers. A resident of the whole computer
//!   belongs to the computer, whoever woke it: the user's service
//!   manager starts it, so that it descends from no command, with the
//!   variables that any resident needs and those that the tool names, and no
//!   other. A service manager that refuses has no resident start
//!   (the-service-manager-starts-each-resident).
//! - **The end of a hang** (`hang`): a thread outside the runtime ends the
//!   process, with one line that names what stood still, where the runtime
//!   or one turn of a queue stands still for 60 seconds. No tool calls or
//!   sets it: the runtime that the skeleton builds is watched, and that of
//!   a resident that builds its own from its first store
//!   (a-resident-writes-why-it-ends,
//!   the-service-manager-starts-each-resident).
//! - **An event that its type does not read** ([`passing`]): a tool
//!   registers each event of its store's schema by [`materialize!`], so that
//!   one with a missing or mistyped field writes no row and shuts no store,
//!   and the open store names each event of its log that its version does not
//!   take (no-event-stops-a-stores-tables).
//! - **A store that closed by itself** ([`closed`]): where LiveStore shuts a
//!   store, as where a materializer fails, weir shuts it too, writes one line
//!   with the cause, and ends that store's turns and requests with it. The
//!   resident goes on for its other stores
//!   (a-resident-writes-why-it-ends).
//!
//! - **The serving** ([`serve`]): a resident serves its open stores to the
//!   other programs of its user on its host, on its own Unix socket, one
//!   JSON object a line: a store's events after a number, a subscription to
//!   each event as it enters the store, and the commit of events, each
//!   checked as a tool's own, written together or not at all, and, where
//!   the caller names the last event that it read, only where that is still
//!   the last. A caller keeps the settled number as its position, since the
//!   number of an event past it can change. A tool answers its other asks
//!   on the same socket, or has weir answer on a socket of its own, and
//!   each wait on a caller or a commit has its bound
//!   (each-resident-serves-its-stores-to-a-caller-on-the-host,
//!   residents-speak-json-lines-over-a-unix-socket,
//!   a-reader-keeps-its-own-position,
//!   no-record-of-weirs-holds-a-secret,
//!   no-wait-on-another-tool-holds-a-resident-past-its-bounds).
//!
//! - **The client** ([`client`]): a command's asks of its resident over that
//!   socket. Where the resident ends in the middle, the client waits for the
//!   next one, asks a read once more, and looks for a commit's events by their
//!   ids before it sends them again
//!   (a-residents-core-stays-synchronous-behind-a-tokio-edge,
//!   the-service-manager-starts-each-resident).
//!
//! - **The registry statement** ([`registry_statement`]): the statement
//!   with which a program signs its host in to the cloud's registry, which
//!   `weir-attach` forms with the host's key, for each ask that a tool's
//!   socket takes. Each is for the `host.toml` that the tool names and the
//!   origin that the ask names, and is signed at the system clock's time of
//!   its ask. The crate keeps no statement and no key between two asks
//!   (a-host-signs-in-to-the-registry-with-its-key-and-a-job-with-githubs-token,
//!   a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach,
//!   no-record-of-weirs-holds-a-secret).
//!
//! A restart in place, the folder of the socket and a client's choice to wake
//! its resident stay each tool's: they call the version, the run and the
//! wake. A tool's
//! socket code calls the registry statement too: it reads the ask and
//! writes the answer in a form of the tool's
//! (residents-speak-json-lines-over-a-unix-socket).
//!
//! # How a tool wakes its resident
//!
//! A command of a tool that changes something, and that no resident answers,
//! wakes the resident with one call and then asks its socket again. A
//! resident that serves the whole computer holds nothing of that command; a
//! test, or a run with a sealed home, says [`wake::Serves::Run`], and its
//! resident ends with it. A tool whose resident starts what goes on past it,
//! as terminals, says [`wake::Children::OutliveIt`]:
//!
//! ```no_run
//! # fn main() -> std::io::Result<()> {
//! use std::path::Path;
//! use weir_resident::wake::{wake, Children, Held, Serves, Unwoken, Wake};
//!
//! match wake(&Wake {
//!     name: "tool host",
//!     program: &std::env::current_exe()?,
//!     args: &["host".as_ref()],
//!     state: Path::new("/home/someone/.local/state/tool"),
//!     log: Path::new("host.log"),
//!     needs: &["TOOL_CONFIG"],
//!     serves: Serves::Computer,
//!     children: Children::EndWithIt,
//! }) {
//!     // Its socket answers soon. With no service manager, as in a container,
//!     // it can end with this command's run, and the next command wakes it.
//!     Ok(woken) => {
//!         if let Held::NoManager(_) = woken.held() {
//!             eprintln!("the resident started {}", woken.held());
//!         }
//!     }
//!     // As in a sandbox: no resident started. Do what the tool does where
//!     // none answers, or say how to start one.
//!     Err(Unwoken::Refused(why)) => {
//!         eprintln!("No tool host runs. Start it outside of a check: tool host ({why})");
//!     }
//!     Err(Unwoken::Failed(error)) => return Err(error),
//! }
//! # Ok(())
//! # }
//! ```
//!
//! # How a tool's resident ends
//!
//! A resident that shuts its socket and then finishes its work still runs, and
//! a command that finds no answer in that time wakes the next one. So the
//! tool says that its resident ends before the socket shuts, by
//! [`Run::begin_end`](run::Run::begin_end), and the wake waits for the process
//! to go. A tool that says it only with [`Run::end`](run::Run::end), after it
//! has drained, has such a wake answer with the resident that ends:
//!
//! ```no_run
//! # fn main() -> Result<(), weir_resident::run::EndError> {
//! # use weir_resident::run::{Run, Why};
//! # fn shut_the_socket() {}
//! # fn finish_the_work() {}
//! # fn ends(run: Run, why: Why) -> Result<(), weir_resident::run::EndError> {
//! let begun = run.begin_end();
//! shut_the_socket();
//! finish_the_work();
//! run.end(why)?;
//! begun
//! # }
//! # Ok(())
//! # }
//! ```
//!
//! The crate names no tool: the tool gives its store's name, its data
//! folder and its state folder, its schema and the store as the cloud
//! speaks it, its build, its queries, its commands, its limits, the path
//! of `host.toml` or a sync of its own, the words of the cloud's heads, and
//! its resident's name, its version and its log, and, at an opening, the
//! ledger's head for the store and its event of a loss.
#![deny(missing_docs)]

pub mod check;
pub mod children;
pub mod client;
pub mod closed;
mod hang;
pub mod health;
pub mod hosts;
#[cfg(feature = "kit")]
pub mod kit;
pub mod ledger_head;
pub mod log;
pub mod passing;
pub mod queues;
pub mod registry;
pub mod registry_statement;
pub mod restored;
pub mod run;
pub mod serve;
mod settled;
pub mod store;
pub mod sync;
pub mod tasks;
pub mod version;
pub mod wait;
pub mod wake;

#[cfg(test)]
mod tests;
