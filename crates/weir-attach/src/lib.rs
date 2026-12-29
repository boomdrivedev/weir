//! A host's attachment to the cloud. Every tool reads and writes the
//! attachment through this crate, which also keeps the host's key and
//! signs the host's calls (a-host-has-no-runner), and keeps each tool's
//! named secrets beside the key.
//!
//! - `host.toml`, at the path the caller gives, records the host's id, its
//!   account, the cloud's origin and the drives the host serves, with the
//!   stores that the cloud keeps for each, none where a drive's table
//!   gives none. Tools may add their own keys beside these. The file holds
//!   no secret. A store of a drive syncs while the file names the drive and
//!   lists the store, and the ledger's copy, [`LEDGER`] with the account's
//!   id in place of a drive's, while the file names its account
//!   (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
//! - The crate forms the one folder of the host's `host.toml` files, `weir`
//!   in the configuration home, from the values of `XDG_CONFIG_HOME` and
//!   `HOME` that its caller gives, as [`HostFolder`]
//!   (a-hosts-attachment-lies-in-flumes-configuration-folder,
//!   weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller).
//! - The crate reads the host's own `host.toml`, which lists each drive
//!   that no account holds and names the default drive, lists every drive
//!   that the host keeps from the path of that folder, each once,
//!   and takes each tool's drive from that list: the drive it names, else
//!   its variable's, else the drive that keeps its repository, else the
//!   default (weir-attach-lists-the-hosts-drives-and-takes-each-tools-drive,
//!   host-toml-lists-every-drive-the-host-keeps,
//!   a-tool-takes-the-named-drive-else-its-repositorys-else-the-default).
//! - [`attach_machine`] is the one flow that attaches a machine to an
//!   account of the cloud, for every tool
//!   (a-machine-attaches-once-through-weir-attach-for-every-tool). It
//!   checks the machine before it sends anything
//!   (an-enrollment-checks-the-host-before-it-sends-the-token), signs the
//!   machine in by a code that a person confirms on the cloud's page, or
//!   takes an attach code made in advance, chooses the machine's key,
//!   attaches, keeps a new key only once the cloud took it, and writes the
//!   account's `host.toml`. It gives its caller each [`Step`] that a person
//!   must read, and the proof of each of the host's own drives' joins, and
//!   [`Answer`] is the one answer that every front door writes.
//! - [`copy_attachments`] copies another folder's `host.toml` files into the
//!   host's, each with its keys kept again under its new path, for a host
//!   attached before its tools read that folder
//!   (a-hosts-attachment-lies-in-flumes-configuration-folder).
//! - The host's key is an Ed25519 key pair made on the host. Its private
//!   half is kept only in the host's credential store: the macOS keychain,
//!   or on Linux a credential that the user's `systemd-creds` encrypts
//!   (the-hosts-key-is-kept-only-in-the-hosts-credential-store). The key is
//!   read through the child call that the caller gives, [`Runs`], such as a
//!   resident's children: the read is awaited, so it blocks no thread of the
//!   caller's runtime, and each run of it ends at [`KEY_READ_FOR`] or the
//!   caller's halt
//!   (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
//! - Each drive that the host makes has an id key, an Ed25519 key made on
//!   the host, whose public half gives the drive's id, as the crate
//!   `weir_drive_id` derives it (a-drive-keeps-the-id-it-was-made-with-for-life).
//!   The key is kept in the host's credential store beside the host's key,
//!   under the path of the host's own `host.toml` and the drive's id, and
//!   read back before the drive is made
//!   (a-hosts-key-is-kept-under-the-path-of-its-host-toml,
//!   weir-attach-reads-back-each-secret-it-keeps). [`make_drive`] makes a
//!   host's drive with its key and adds its table to the host's own
//!   `host.toml`, keeping the file's text
//!   (host-toml-lists-every-drive-the-host-keeps). [`join_proofs`] signs
//!   each drive's join to an Account at the attach with its key
//!   (the-first-run-offers-to-join-each-drive-the-machine-keeps), and
//!   [`forget_joined_id_keys`] deletes the key of each drive that an
//!   account's `host.toml` lists, since the Account holds the drive.
//! - A tool's named secret, such as a person's sign-in to a service that
//!   the tool reads, of 1 to 2048 bytes, is kept in the same credential
//!   store beside the host's key, under three parts its caller gives: the
//!   absolute path of the tool's folder, the tool's name and the secret's
//!   name. It is given back under those three parts alone
//!   (weir-attach-keeps-a-tools-secret-under-its-folder-its-tool-and-its-name).
//!   In the macOS keychain it is kept and read through [`Runs`] too, within
//!   the same limit, [`KEY_READ_FOR`]: past it the call fails, saying that
//!   the keychain may be locked, and never that no secret is kept.
//!   No file in the clear, error or debug form holds a byte of one
//!   (no-record-of-weirs-holds-a-secret).
//! - The crate makes eight version 7 calls to the cloud's Worker, each
//!   posted to `/host/v7/<call>`, the newest version of the calls and the
//!   one whose bodies alone it sends and reads
//!   (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format):
//!   the ask for a sign-in code, the ask for its attach code, attach, sync
//!   token, forge token, file uploads, file downloads and the follow's read
//!   of releases. The statement keeps its form,
//!   `<word>.v1 <name>`, at every version, and the socket's upgrade keeps
//!   `/host/v1/connect`. The attach, the two token calls and the follow's
//!   read are signed by the host's key; the file uploads and file
//!   downloads calls are each made on a store's sync token, which its
//!   caller holds, with no statement
//!   (a-store-syncs-with-its-object-while-host-toml-names-its-drive); the
//!   two asks of a sign-in carry no credential of a host, which has none
//!   yet. Each is async, on its caller's tokio runtime: the crate starts no runtime
//!   and no thread
//!   (weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy).
//!   Each try runs within the limit in `weir_bounded` and ends at its
//!   caller's halt
//!   (no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit).
//! - A sync token keeps the drive's registry that its answer names, as
//!   [`DriveRegistry`]: the registry's name, the drive's path in it and
//!   whether it is the hosted one. So a tool that holds its store's token
//!   makes no call of its own to learn it
//!   (a-timber-sync-tokens-answer-names-the-drives-registry).
//! - The file uploads call gives the caller a presigned upload for each
//!   file of a store that the cloud does not hold. The crate sends no
//!   file's bytes: the caller puts each file by the URL and the headers
//!   it is given (files-go-to-r2-by-presigned-url-and-logs-stay-on-the-host,
//!   the cloud's).
//! - The file downloads call gives the caller a presigned download for each
//!   file of a store that the cloud holds. The crate fetches no file's
//!   bytes: the caller gets each file by the URL it is given
//!   (files-go-to-r2-by-presigned-url-and-logs-stay-on-the-host, the
//!   cloud's). No error and no debug form holds a download's URL or the
//!   sync token (no-record-of-weirs-holds-a-secret).
//! - The crate gives a host's read of one follow's releases: the releases
//!   of one repository that a drive's follow reads, on the follow's
//!   channel, through the cloud, and nothing else of the publishing drive
//!   (a-follow-reads-releases-and-nothing-else-of-the-drive). The read is
//!   signed by the host's key, its statement over the drive, the follow
//!   and the repository formed by the crate alone
//!   (a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach).
//!   weir gives each move whole and checks none: the caller checks each
//!   signed move before it reports a version. weir keeps nothing of the
//!   answer past the call (no-crate-keeps-state-or-outlives-its-call).
//! - Of a store that the host syncs, the crate changes what the host says
//!   of itself, [`change_host_facts`], in one try that its caller repeats,
//!   and reads the hosts connected now, [`connected_hosts`], under the sync
//!   token call's policy, both at `/sync/hosts` on the store's sync token.
//!   [`HostFacts::header`] forms the header in which a connect carries the
//!   same facts.
//! - The crate makes two more calls at the cloud's other doors, each a `GET`
//!   at the cloud's origin that the host syncs with, under the sync token
//!   call's policy: [`tree_head_keys`], the read of the cloud's tree-head
//!   keys, the current one and each earlier one, at `/.well-known/<word>/tree-head-key`, with no credential, and
//!   [`snapshot`], a store's snapshot ask at `/sync/snapshot`, on the
//!   store's sync token, its answer read as `calls/sync`'s
//!   `SnapshotAnswer`. The domain of each signed head's origin and the
//!   word of the key's address are the caller's, as [`HeadWords`]
//!   (weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller).
//!   weir checks no head here: a caller checks each with the keys read and
//!   the tree's crate, `weir_tree`, whose list holds the rule of where an
//!   earlier key stops counting.
//! - The crate builds the signed upgrade for the host's version 1 socket,
//!   once the host's key is read. The caller opens the socket; weir sends nothing for it.
//! - The crate forms a host's registry statement, [`registry_statement`],
//!   which a program sends to the cloud's registry as the host's refresh
//!   token. It is for the origin that its caller names, which need not be
//!   the file's `cloud_origin`, and it holds no nonce, since the cloud takes
//!   one statement for several asks. The caller sends it; weir sends nothing
//!   for it
//!   (a-host-signs-in-to-the-registry-with-its-key-and-a-job-with-githubs-token,
//!   a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach).
//! - The crate signs a host's offer of a terminal's relay, [`relay_offer`],
//!   by which a page knows the computer that it speaks with. It forms the
//!   signed bytes from the offer's fields, [`RelayOffer`], and gives the
//!   host's public key and the signature. The caller makes the relay's key
//!   and sends the offer; weir sends nothing for it
//!   (a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach).
//! - [`check_statement`] checks a host's signed statement of an attach, a
//!   connect or a sync from its fields, with the first word that its
//!   caller gives, as a ledger's entry carries it. Its context comes from
//!   the same form that the crate signs with, so the forming and the
//!   checking have one owner
//!   (a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach).
//!
//! Here a host is a machine attached to the cloud. The crate keeps no
//! state between calls, reads no environment variable, setting, clock or
//! machine name, and calls the cloud only when its caller asks.
#![deny(missing_docs)]

mod answer;
mod attach_code;
mod attach_machine;
mod attachment;
mod calls;
mod copy;
mod downloads;
mod drives;
mod error;
mod files;
mod folder;
mod follows;
mod head_key;
mod host_facts;
mod id_key;
mod joins;
mod key;
mod keychain;
mod lock;
mod make;
mod origin;
mod policy;
mod registry_statement;
mod relay_offer;
mod resolve;
mod runs;
mod secret;
mod sign_in;
mod snapshot;
mod socket;
mod statement;
mod systemd;
mod tokens;
mod uploads;

pub use answer::{Answer, AnswerDrive};
pub use attach_machine::{
    attach_machine, AttachRefused, Attached, Login, Machine, NotFinished, Step, Unfinished,
    JOINS_AGAIN, SIGN_IN_FOR,
};
pub use attachment::{
    can_write_attachment, read_attachment, write_attachment, Attachment, AttachmentError, Drive,
    Refusal, ATTACH_LINE, FORMAT, LEDGER,
};
pub use calls::{attach, ForgeToken};
pub use copy::{copy_attachments, CopyEnd, CopyRefused, FileCopy, NotCopied};
pub use downloads::{file_downloads, Download, FileDownload, FileDownloads};
pub use drives::{
    is_drive_id, read_host_drives, read_own_drives, DriveAccount, HostDrives, KeptDrive, OwnDrive,
    OwnDrives, Repository, ACCOUNTS, HOST_TOML, OWN_FORMAT,
};
pub use error::{Call, CallError, Failure};
pub use files::{StoreFile, FILES_PER_ASK};
pub use folder::{FolderError, HostFolder};
pub use follows::{follow_releases, ComponentReleases, FollowReleases, Head, Move, Notes, Release};
pub use head_key::{tree_head_keys, HeadWords};
pub use host_facts::{
    change_host_facts, connected_hosts, ConnectedHost, ConnectedHostsAnswer, FactsRefusal,
    HostFacts, HOST_FACTS_BYTES,
};
pub use id_key::{
    id_key_store, id_key_store_for, IdKeyError, IdKeyName, IdKeyStore, ID_KEY_SERVICE,
};
pub use joins::{forget_joined_id_keys, join_proofs, CannotJoin, DriveJoin};
pub use key::{host_id_of, key_of, HostKey, KeyError, KeyName, SERVICE};
pub use keychain::{
    credential_store, credential_store_for, KeyStore, Keychain, KeychainKeys, KeychainSecrets,
};
pub use make::make_drive;
pub use origin::{Origin, OriginError};
pub use registry_statement::{registry_statement, RegistryStatement};
pub use relay_offer::{relay_offer, RelayOffer, SignedRelayOffer};
pub use resolve::{DriveAsk, DriveError, DriveFrom, TakenDrive};
pub use runs::{Runs, StoreEnd, StoreInput, StoreRun, KEY_READ_FOR};
pub use secret::{
    keep_secret_and_read_back, secret_store, secret_store_for, NamePart, Secret, SecretName,
    SecretStore, MOST_SECRET_BYTES,
};
pub use sign_in::Confirm;
pub use snapshot::{snapshot, Snapshot, StoreSnapshot};
pub use socket::{socket_upgrade, SocketUpgrade};
pub use statement::{check_statement, CallLabels, Statement, StatementRefused};
pub use systemd::{SystemdCreds, SystemdKeys};
pub use tokens::{forge_token, sync_token, DriveRegistry, SyncToken, RENEW_BEFORE};
pub use uploads::{file_uploads, FileUpload, FileUploads, Upload};

// The request and answer bodies. weir's generator writes the folder
// `bodies`, including its `mod.rs`, so this module's own file is named
// with `#[path]`.
#[path = "bodies.rs"]
mod bodies;

// The sync calls' answer body. weir's generator writes the folder
// `sync_bodies`, including its `mod.rs`, so this module's own file is
// named with `#[path]`.
#[path = "sync_bodies.rs"]
mod sync_bodies;

#[cfg(test)]
mod tests;
