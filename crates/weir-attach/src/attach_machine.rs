//! The one flow that attaches a machine to an account of the cloud, for
//! every tool: the check of the machine, the sign-in or the attach code
//! made in advance, the choice of the machine's key, the attach, the proof
//! of each of its own drives' joins, and the write of the account's
//! `host.toml`
//! (a-machine-attaches-once-through-weir-attach-for-every-tool). A front
//! door gives its words, the machine's name and its stores, and writes each
//! [`Step`] and the answer; it holds no rule of the attach.
//!
//! The machine is checked before a sign-in starts or a code is sent, so a
//! refusal of the machine spends neither
//! (an-enrollment-checks-the-host-before-it-sends-the-token).
//!
//! The key kept for the account is sent wherever its file names the cloud.
//! A key made new takes its place only on the person's ask, or where the
//! cloud answers the attach that the machine was removed, and is kept only
//! once the cloud took it
//! (a-machine-attaches-once-through-weir-attach-for-every-tool). weir acts
//! on the cloud's word `removed` alone: a cloud that takes a removed
//! machine's key gives the machine back as the host that it was, and
//! nothing in that answer shows it.
//!
//! The attach writes the account's `host.toml` and no other file
//! (a-machine-attaches-once-through-weir-attach-for-every-tool). It holds the folder's lock
//! from the choice of the key until the file is written, and none while a
//! person confirms a sign-in.
//!
//! The crate prints nothing. No refusal, step or debug form holds a byte of
//! a key, a sign-in's secret or an attach code
//! (no-record-of-weirs-holds-a-secret).

use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use weir_bounded::{span, Halt, TRY_FOR};

use crate::attach_code::{AttachCode, NoAttachCode};
use crate::attachment::{
    can_write_attachment, read_attachment, write_attachment, Attachment, AttachmentError,
};
use crate::calls::attach_within;
use crate::drives::{account_files, read_host_drives};
use crate::error::{Call, CallError, Failure};
use crate::folder::{FolderError, HostFolder};
use crate::id_key::{IdKeyError, IdKeyName, IdKeyStore};
use crate::joins::{forget_joined_id_keys, join_proofs, DriveJoin};
use crate::key::{HostKey, KeyError, KeyName};
use crate::keychain::KeyStore;
use crate::lock::lock_awaited;
use crate::make::make_key;
use crate::origin::{Origin, OriginError};
use crate::policy::Policy;
use crate::sign_in::{ask_attach_code, ask_sign_in_code, Confirm};
use crate::statement::CallLabels;

/// The most that a sign-in waits for a person, from its sign-in code: past
/// the code's own life of ten minutes, which the cloud alone ends, so this
/// ends a sign-in only where the cloud never answers.
pub const SIGN_IN_FOR: Duration = Duration::from_secs(15 * 60);

/// What a caller writes for [`Step::JoinsAgain`], so that every front door
/// says one thing
/// (a-machine-attaches-once-through-weir-attach-for-every-tool).
pub const JOINS_AGAIN: &str =
    "This machine was removed from the account. It joins again as a new machine.";

/// The most characters of a machine's name.
const MOST_NAME: usize = 255;

/// The refusal of a machine that a member of the account removed.
const REMOVED: &str = "removed";

/// The machine to attach, as its caller gives it
/// (weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller).
pub struct Machine<'a> {
    /// The words of the calls.
    pub labels: &'a CallLabels,
    /// The folder of the host's `host.toml` files.
    pub folder: &'a HostFolder,
    /// The machine's name, 1 to 255 characters.
    pub name: &'a str,
    /// The store of the host's keys.
    pub keys: &'a dyn KeyStore,
    /// The store of the drives' id keys: the same credential store.
    pub id_keys: &'a dyn IdKeyStore,
    /// The caller's halt, which ends the flow.
    pub halt: &'a Halt,
}

/// What the person asked for. Its debug form holds no part of the code.
#[derive(Clone, Copy)]
pub struct Login<'a> {
    /// The cloud's address.
    pub address: &'a str,
    /// The attach code made in advance, or none to sign the machine in.
    pub code: Option<&'a str>,
    /// Whether a key made new takes the place of the account's key.
    pub new_key: bool,
}

impl fmt::Debug for Login<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Login")
            .field("address", &self.address)
            .field("with_a_code", &self.code.is_some())
            .field("new_key", &self.new_key)
            .finish()
    }
}

/// A step of the flow that a person must read. Its caller writes it, in
/// words of its own, apart from the answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// The person confirms the sign-in on the cloud's page.
    Confirm(Confirm),
    /// The account had removed the machine, and the cloud took it as a new
    /// one. [`JOINS_AGAIN`] is its text.
    JoinsAgain,
}

/// A machine attached.
#[derive(Debug, Clone, PartialEq)]
pub struct Attached {
    /// The attachment, as the file holds it.
    pub attachment: Attachment,
    /// The account's `host.toml`, which the attach wrote.
    pub file: PathBuf,
    /// Each drive of the host's own that no account held before the attach,
    /// with the proof of its join to the account, or why it cannot join
    /// (the-first-run-offers-to-join-each-drive-the-machine-keeps). No
    /// published call of the cloud's carries a proof from a host, so weir
    /// sends none: a person joins each drive on the cloud's page. A proof is
    /// no secret, since it lets this account alone take the drive.
    pub joins: Vec<DriveJoin>,
}

/// Why weir did not attach a machine. Its words name no product and no
/// command, and hold no part of a code, a secret or a key.
#[derive(Debug)]
pub enum AttachRefused {
    /// The address is no origin of the cloud.
    Address(OriginError),
    /// The attach code is not of the cloud's form, so it was not sent.
    Code,
    /// The machine's name holds this many characters, and not 1 to 255.
    MachineName(usize),
    /// A file of the folder does not read, or is one that weir may not
    /// write, or the folder is. Each is named.
    Files(Vec<AttachmentError>),
    /// The account's id names no folder.
    Folder(FolderError),
    /// The credential store refused a drive's id key, the check's among
    /// them.
    IdKey(IdKeyError),
    /// The credential store did not give back a key made for the check.
    StoreGivesAnother,
    /// The host's key could not be made or read.
    Key(KeyError),
    /// A call of the sign-in, or the attach, failed.
    Call(CallError),
    /// The sign-in's whole time passed with no attach code.
    NotConfirmed {
        /// The cloud's origin.
        origin: String,
        /// The sign-in's whole time.
        within: Duration,
    },
    /// The caller's halt ended the flow between two calls.
    Halted,
    /// The cloud answered the attach with another account than the code's.
    AnotherAccount {
        /// The account that the code names.
        asked: String,
        /// The account that the cloud answered.
        named: String,
    },
    /// The cloud took the attach, and its key could not be kept or its file
    /// written.
    NotFinished(Box<NotFinished>),
}

/// An attach that the cloud took and the machine did not finish.
#[derive(Debug)]
pub struct NotFinished {
    /// The host that the cloud took.
    pub host: String,
    /// Its account.
    pub account: String,
    /// The account's `host.toml`, left as it was.
    pub file: PathBuf,
    /// What failed.
    pub why: Unfinished,
    /// Why the key kept before the attach could not be put back, where that
    /// failed too.
    pub not_put_back: Option<KeyError>,
}

/// What failed once the cloud took an attach.
#[derive(Debug)]
pub enum Unfinished {
    /// The key was not kept, or did not read back.
    Key(KeyError),
    /// The account's `host.toml` was not written.
    File(AttachmentError),
}

/// The bounds of the flow's calls. The family's are [`Bounds::default`]; a
/// test gives shorter ones.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Bounds {
    /// Each try's timeout.
    pub(crate) limit: Duration,
    /// The policy of the sign-in's two calls.
    pub(crate) policy: Policy,
    /// The wait before each ask for the attach code, in place of the one
    /// that the cloud gives.
    pub(crate) interval: Option<Duration>,
    /// The sign-in's whole time, from its sign-in code.
    pub(crate) sign_in_for: Duration,
}

impl Default for Bounds {
    fn default() -> Bounds {
        Bounds {
            limit: TRY_FOR,
            policy: Policy::default(),
            interval: None,
            sign_in_for: SIGN_IN_FOR,
        }
    }
}

/// Attaches `machine` as `login` asks, giving `tell` each step that a
/// person must read, and answers the machine attached.
///
/// 1. It checks the machine: the address, the machine's name, each
///    `host.toml` of the folder, that the folder can be written, and that
///    the credential store gives back a key made for the check, which it
///    deletes. With a code, it reads the code's account first.
/// 2. With no code, it signs the machine in, and takes the code that the
///    person's confirm gives.
/// 3. It takes the folder's lock, and reads the account's file again.
/// 4. It takes the key kept for the file where the file stands and names
///    the key's host, and no new key was asked for, else a key made new. It
///    signs the join of each of the host's own drives.
/// 5. It attaches, and where the cloud answers `removed`, once more with the
///    same code and a key made new.
/// 6. It keeps a key made new and reads it back, writes the file, and
///    deletes the id key of each drive that an account's file lists.
///
/// A refusal before the cloud took the attach leaves each file and each key
/// as they were. One after it puts back the key kept before.
pub async fn attach_machine(
    machine: &Machine<'_>,
    login: &Login<'_>,
    tell: impl FnMut(Step),
) -> Result<Attached, AttachRefused> {
    attach_machine_within(machine, login, tell, &Bounds::default()).await
}

/// [`attach_machine`] with the bounds `bounds`, so a test can use shorter
/// ones.
pub(crate) async fn attach_machine_within(
    machine: &Machine<'_>,
    login: &Login<'_>,
    mut tell: impl FnMut(Step),
    bounds: &Bounds,
) -> Result<Attached, AttachRefused> {
    let folder = machine.folder;
    let origin = Origin::of_address(login.address)?;
    let given = login.code.map(AttachCode::read).transpose()?;
    check(machine, given.as_ref())?;
    let code = match given {
        Some(code) => code,
        None => signed_in(machine, &origin, &mut tell, bounds).await?,
    };

    let Some(_lock) = lock_awaited(folder.path(), machine.halt).await? else {
        return Err(AttachRefused::Halted);
    };
    let file = folder.account(code.account())?;
    can_write_attachment(&file)?;
    can_write_in(parent(&file))?;
    let standing = read_attachment(&file)?;
    let name = KeyName::of(&file)?;
    let kept = machine.keys.read(&name, machine.halt).await?;
    let mut key = match (&standing, &kept) {
        (Some(standing), Some(kept)) if !login.new_key && kept.id() == standing.host_id => {
            kept.clone()
        }
        _ => HostKey::make()?,
    };
    let joins = join_proofs(folder.path(), code.account(), machine.id_keys)?;

    let mut answered = attached(machine, login, &code, &key, bounds).await;
    let was_removed = matches!(&answered, Err(error) if is_removed(error));
    if was_removed {
        key = HostKey::make()?;
        answered = attached(machine, login, &code, &key, bounds).await;
    }
    let mut attachment = answered?;
    if attachment.account_id != code.account() {
        return Err(AttachRefused::AnotherAccount {
            asked: code.account().to_string(),
            named: attachment.account_id,
        });
    }
    if was_removed {
        tell(Step::JoinsAgain);
    }

    let replaces = kept.as_ref() != Some(&key);
    let finished = async {
        if replaces {
            keep_and_read_back(machine.keys, &name, &key)
                .await
                .map_err(Unfinished::Key)?;
        }
        write(&file, &mut attachment).map_err(Unfinished::File)
    }
    .await;
    if let Err(why) = finished {
        let put_back = kept.filter(|_| replaces);
        return Err(AttachRefused::NotFinished(Box::new(NotFinished {
            host: attachment.host_id,
            account: attachment.account_id,
            file,
            why,
            not_put_back: put_back.and_then(|kept| machine.keys.keep(&name, &kept).err()),
        })));
    }
    // The machine is attached. An id key that stays makes a proof that the
    // account needs no more, and the next attach deletes it.
    let _ = forget_joined_id_keys(folder.path(), machine.id_keys);
    Ok(Attached {
        attachment,
        file,
        joins,
    })
}

/// Checks the machine before a sign-in starts or `code` is sent
/// (an-enrollment-checks-the-host-before-it-sends-the-token). It leaves no
/// file and no key behind.
fn check(machine: &Machine<'_>, code: Option<&AttachCode>) -> Result<(), AttachRefused> {
    let characters = machine.name.chars().count();
    if !(1..=MOST_NAME).contains(&characters) {
        return Err(AttachRefused::MachineName(characters));
    }
    let folder = machine.folder;
    let unread = read_host_drives(folder.path())?.unread;
    if !unread.is_empty() {
        return Err(AttachRefused::Files(unread));
    }
    // Before a sign-in the account is not known, so every account's file is
    // one that an attach may write.
    let not_the_attachs: Vec<AttachmentError> = account_files(folder.path())?
        .iter()
        .filter_map(|file| can_write_attachment(file).err())
        .collect();
    if !not_the_attachs.is_empty() {
        return Err(AttachRefused::Files(not_the_attachs));
    }
    can_write_in(folder.path())?;
    match code {
        Some(code) => can_write_in(parent(&folder.account(code.account())?))?,
        None => can_write_in(&folder.accounts())?,
    }
    check_store(folder, machine.id_keys)
}

/// Checks that the credential store gives back a key that it keeps, by a
/// drive's id key made for the check, kept under its own id and deleted. A
/// key under the account's name would take the place of the account's own.
fn check_store(folder: &HostFolder, store: &dyn IdKeyStore) -> Result<(), AttachRefused> {
    let key = make_key()?;
    let name = IdKeyName::of(&folder.own(), &key.id())?;
    let read = store
        .keep_id_key(&name, &key)
        .and_then(|()| store.read_id_key(&name));
    let deleted = store.delete_id_key(&name);
    if read.map_err(IdKeyError::Store)?.as_ref() != Some(&key) {
        return Err(AttachRefused::StoreGivesAnother);
    }
    deleted.map_err(IdKeyError::Store)?;
    Ok(())
}

/// Checks that a file can be made in `folder`, or, where it is not there,
/// in the nearest folder above it that is. It leaves no file and makes no
/// folder.
fn can_write_in(folder: &Path) -> Result<(), AttachmentError> {
    let there = folder
        .ancestors()
        .find(|above| above.try_exists().unwrap_or(true))
        .unwrap_or(folder);
    tempfile::tempfile_in(there)
        .map(|_| ())
        .map_err(|error| AttachmentError::Io {
            path: there.to_path_buf(),
            error,
        })
}

/// The folder that holds `file`.
fn parent(file: &Path) -> &Path {
    file.parent().unwrap_or(file)
}

/// Signs `machine` in at `origin`: gives `tell` what the person confirms,
/// then asks for the attach code at each interval until the cloud gives it.
/// An ask that fails in a way that passes is asked again at the next
/// interval, so a short outage does not lose the person's confirm.
async fn signed_in(
    machine: &Machine<'_>,
    origin: &Origin,
    tell: &mut impl FnMut(Step),
    bounds: &Bounds,
) -> Result<AttachCode, AttachRefused> {
    let (halt, limit, policy) = (machine.halt, bounds.limit, &bounds.policy);
    let sign_in = ask_sign_in_code(origin, machine.name, halt, limit, policy).await?;
    let interval = bounds.interval.unwrap_or(sign_in.interval());
    tell(Step::Confirm(sign_in.confirm().clone()));
    let asks = async {
        loop {
            tokio::select! {
                biased;
                () = halt.wait() => return Err(AttachRefused::Halted),
                () = tokio::time::sleep(interval) => {}
            }
            match ask_attach_code(origin, &sign_in, halt, limit, policy).await {
                Ok(Some(code)) => return Ok(AttachCode::read(&code)?),
                Ok(None) => {}
                Err(error) if passes(&error) => {}
                Err(error) => return Err(error.into()),
            }
        }
    };
    tokio::time::timeout(bounds.sign_in_for, asks)
        .await
        .unwrap_or_else(|_| {
            Err(AttachRefused::NotConfirmed {
                origin: origin.as_str().to_string(),
                within: bounds.sign_in_for,
            })
        })
}

/// Whether an ask for the attach code failed in a way that passes, and not
/// by the caller's halt.
fn passes(error: &CallError) -> bool {
    error.is_tried_again() && error.failure() != Some(&Failure::Halted)
}

/// Whether the cloud refused the attach since the account removed the
/// machine.
fn is_removed(error: &CallError) -> bool {
    matches!(error.failure(), Some(Failure::Refused { refused, .. }) if refused == REMOVED)
}

/// Sends one attach of `machine` with `code` and `key`.
async fn attached(
    machine: &Machine<'_>,
    login: &Login<'_>,
    code: &AttachCode,
    key: &HostKey,
    bounds: &Bounds,
) -> Result<Attachment, CallError> {
    attach_within(
        machine.labels,
        login.address,
        code.text(),
        key,
        machine.name,
        machine.halt,
        bounds.limit,
    )
    .await
}

/// Keeps `key` under `name` and reads it back. The cloud holds the key by
/// now, so the read ends at its own limit and at no caller's halt.
async fn keep_and_read_back(
    keys: &dyn KeyStore,
    name: &KeyName,
    key: &HostKey,
) -> Result<(), KeyError> {
    keys.keep(name, key)?;
    match keys.read(name, &Halt::default()).await? {
        Some(read) if read == *key => Ok(()),
        _ => Err(KeyError::NotGivenBack(name.path().to_path_buf())),
    }
}

/// Writes `attachment` to the account's `file`, with the tools' own keys of
/// the file that it replaces, in the account's folder, made where none is.
fn write(file: &Path, attachment: &mut Attachment) -> Result<(), AttachmentError> {
    if let Some(replaced) = read_attachment(file)? {
        attachment.tools = replaced.tools;
    }
    std::fs::create_dir_all(parent(file)).map_err(|error| AttachmentError::Io {
        path: file.to_path_buf(),
        error,
    })?;
    write_attachment(file, attachment)
}

impl fmt::Display for AttachRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AttachRefused::Address(error) => error.fmt(f),
            AttachRefused::Code => NoAttachCode.fmt(f),
            AttachRefused::MachineName(characters) => write!(
                f,
                "a machine's name is 1 to {MOST_NAME} characters, and the one given is {characters}, so nothing was sent"
            ),
            AttachRefused::Files(errors) => {
                let lines: Vec<String> = errors.iter().map(ToString::to_string).collect();
                f.write_str(&lines.join("\n"))
            }
            AttachRefused::Folder(error) => error.fmt(f),
            AttachRefused::IdKey(error) => error.fmt(f),
            AttachRefused::StoreGivesAnother => f.write_str(
                "the credential store kept a key made to check it and did not give the same key back, so nothing was sent",
            ),
            AttachRefused::Key(error) => error.fmt(f),
            AttachRefused::Call(error) => error.fmt(f),
            AttachRefused::NotConfirmed { origin, within } => write!(
                f,
                "the sign-in ended after {}: {} with {origin} gave no attach code. Sign in again",
                span(*within),
                Call::AttachCode.words()
            ),
            AttachRefused::Halted => f.write_str("the attach was stopped as its caller asked"),
            AttachRefused::AnotherAccount { asked, named } => write!(
                f,
                "the attach code is of the account {asked}, and the cloud answered with the account {named}, so no key was kept and no file was written: take a new code"
            ),
            AttachRefused::NotFinished(unfinished) => unfinished.fmt(f),
        }
    }
}

impl fmt::Display for NotFinished {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the cloud took this machine as the host {} of the account {}, and {} was not written: {}. Attach again with a new code",
            self.host,
            self.account,
            self.file.display(),
            self.why
        )?;
        match &self.not_put_back {
            Some(error) => write!(
                f,
                "; the key kept for the file before could not be put back: {error}"
            ),
            None => Ok(()),
        }
    }
}

impl std::error::Error for AttachRefused {}

impl fmt::Display for Unfinished {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unfinished::Key(error) => error.fmt(f),
            Unfinished::File(error) => error.fmt(f),
        }
    }
}

impl From<OriginError> for AttachRefused {
    fn from(error: OriginError) -> AttachRefused {
        AttachRefused::Address(error)
    }
}

impl From<NoAttachCode> for AttachRefused {
    fn from(_: NoAttachCode) -> AttachRefused {
        AttachRefused::Code
    }
}

impl From<AttachmentError> for AttachRefused {
    fn from(error: AttachmentError) -> AttachRefused {
        AttachRefused::Files(vec![error])
    }
}

impl From<FolderError> for AttachRefused {
    fn from(error: FolderError) -> AttachRefused {
        AttachRefused::Folder(error)
    }
}

impl From<IdKeyError> for AttachRefused {
    fn from(error: IdKeyError) -> AttachRefused {
        AttachRefused::IdKey(error)
    }
}

impl From<KeyError> for AttachRefused {
    fn from(error: KeyError) -> AttachRefused {
        AttachRefused::Key(error)
    }
}

impl From<CallError> for AttachRefused {
    fn from(error: CallError) -> AttachRefused {
        AttachRefused::Call(error)
    }
}
