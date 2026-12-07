//! The file downloads call: on a store's sync token, the cloud gives a
//! presigned download for each file of the store that its object storage
//! holds (files-go-to-r2-by-presigned-url-and-logs-stay-on-the-host, the
//! cloud's). weir asks for the downloads and reads the answer; it fetches
//! no file's bytes and makes no request to a download's URL. The caller
//! gets each file by the URL that weir gives.
//!
//! The ask carries no statement and reads no key: the store's sync token,
//! which the caller holds from [`crate::sync_token`], is its credential,
//! sent as `Authorization: Bearer <token>`
//! (a-store-syncs-with-its-object-while-host-toml-names-its-drive). It is
//! async on its caller's tokio runtime, each try within the family's limit
//! and its caller's halt, and it tries again under the family's one policy
//! (weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy,
//! no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit,
//! an-in-process-call-to-a-remote-reads-its-halt-before-its-try).
//!
//! The request's schema bounds an ask to
//! [`FILES_PER_ASK`](crate::FILES_PER_ASK) files, so weir refuses an ask of
//! no file or of more before any call; a caller cuts its files into asks of
//! that many. weir reads the answer as the files asked, in the order asked,
//! and fails the call where it answers anything else. What the file
//! downloads call shares with the file uploads call, the store's file, the
//! bound and the check of an answer's files, is [`crate::files`]'s.
//!
//! A download's URL is a credential until it ends: whoever holds it can
//! read the file. No debug form shows it, [`Download::url`] is the one way
//! to read it, and no error holds it or the sync token
//! (no-record-of-weirs-holds-a-secret). weir keeps neither past the call
//! (no-crate-keeps-state-or-outlives-its-call).

use std::fmt;
use std::path::Path;
use std::time::Duration;

use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_bounded::{Halt, TRY_FOR};

use crate::bodies::v1;
use crate::calls::ask_file_downloads;
use crate::error::{Call, CallError};
use crate::files::{answered, at, requested, StoreFile};
use crate::policy::Policy;
use crate::tokens::{attached, SyncToken};

/// The Worker's answer to an ask for downloads: the store, and each file
/// asked, in the order asked. Its debug form shows no URL.
#[derive(Clone, PartialEq, Eq)]
pub struct FileDownloads {
    store: String,
    files: Vec<FileDownload>,
}

impl FileDownloads {
    /// The id of the store the downloads are for.
    pub fn store(&self) -> &str {
        &self.store
    }

    /// Each file asked, in the order asked.
    pub fn files(&self) -> &[FileDownload] {
        &self.files
    }

    /// Each file asked, in the order asked, taken from the answer.
    pub fn into_files(self) -> Vec<FileDownload> {
        self.files
    }
}

/// A file asked: held by the cloud, with the download that gets it, or not
/// held.
#[derive(Clone, PartialEq, Eq)]
pub enum FileDownload {
    /// The cloud holds the file: the caller gets it by this download.
    Download(Download),
    /// The cloud does not hold the file at its size and with its checksum.
    NotHeld(StoreFile),
}

impl FileDownload {
    /// The file asked.
    pub fn file(&self) -> &StoreFile {
        match self {
            FileDownload::Download(download) => &download.file,
            FileDownload::NotHeld(file) => file,
        }
    }
}

/// The download of a file the cloud holds: a presigned GET of the file's
/// bytes from its URL, until its end. Its debug form shows the file and
/// the end, and never the URL.
#[derive(Clone, PartialEq, Eq)]
pub struct Download {
    file: StoreFile,
    url: String,
    ends: OffsetDateTime,
}

impl Download {
    /// The file to get.
    pub fn file(&self) -> &StoreFile {
        &self.file
    }

    /// The presigned URL to get the file's bytes from, which is a secret
    /// until it ends.
    pub fn url(&self) -> &str {
        &self.url
    }

    /// When the URL ends: the end of the sync token it was asked on.
    pub fn ends(&self) -> OffsetDateTime {
        self.ends
    }
}

impl fmt::Debug for FileDownloads {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FileDownloads")
            .field("store", &self.store)
            .field("files", &self.files)
            .finish()
    }
}

impl fmt::Debug for FileDownload {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FileDownload::Download(download) => f.debug_tuple("Download").field(download).finish(),
            FileDownload::NotHeld(file) => f.debug_tuple("NotHeld").field(file).finish(),
        }
    }
}

impl fmt::Debug for Download {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Download")
            .field("fingerprint", &self.file.fingerprint())
            .field("size", &self.file.size())
            .field("ends", &self.ends)
            .finish_non_exhaustive()
    }
}

/// The downloads of `files`, each a file of the store that `token` is for,
/// for the host attached by the `host.toml` at `path`. weir asks the
/// Worker at the file's `cloud_origin` on `token`, the store's sync token
/// that the caller holds, and reads no key. If no `host.toml` is at the
/// path, the host is not attached and nothing is sent. An ask of no file,
/// of more than [`FILES_PER_ASK`](crate::FILES_PER_ASK), or of a
/// fingerprint not of its form is refused before any call. The ask tries
/// again under weir's policy; a caller refused `token` asks
/// [`crate::sync_token`] for a new token and then asks again, and a caller
/// refused `store` asks no more, since its store's events list no files.
/// weir fetches no file's bytes: the caller gets each by its download.
pub async fn file_downloads(
    path: &Path,
    token: &SyncToken,
    files: &[StoreFile],
    halt: &Halt,
) -> Result<FileDownloads, CallError> {
    file_downloads_within(path, token, files, halt, TRY_FOR, &Policy::default()).await
}

/// [`file_downloads`] with each try's timeout set to `limit` and its policy
/// `policy`, so a test can use shorter ones.
pub(crate) async fn file_downloads_within(
    path: &Path,
    token: &SyncToken,
    files: &[StoreFile],
    halt: &Halt,
    limit: Duration,
    policy: &Policy,
) -> Result<FileDownloads, CallError> {
    let attachment = attached(path)?;
    ask_file_downloads(&attachment.cloud_origin, token, files, halt, limit, policy).await
}

/// The request of an ask for the downloads of `files` of the store
/// `store`. A size past what the version's integer holds is refused,
/// naming the file's place in the ask and not its size.
pub(crate) fn request(
    store: &str,
    files: &[StoreFile],
) -> Result<v1::FileDownloadsRequest, CallError> {
    let files = requested(Call::FileDownloads, files)?
        .into_iter()
        .map(|(fingerprint, size)| v1::FileDownloadsRequestFilesItem { fingerprint, size })
        .collect();
    Ok(v1::FileDownloadsRequest {
        store: store.to_string(),
        files,
    })
}

impl FileDownloads {
    /// The downloads in the Worker's answer to an ask for `files` of the
    /// store `store`. Refused where the answer names another store, other
    /// files or another order, a held file that lacks its URL or its end, a
    /// file not held with a URL, or an end not in RFC 3339. The words name
    /// no URL.
    pub(crate) fn of_answer(
        answer: v1::FileDownloadsAnswer,
        store: &str,
        files: &[StoreFile],
    ) -> Result<FileDownloads, String> {
        answered(
            "downloads",
            &answer.store,
            store,
            answer
                .files
                .iter()
                .map(|file| (&file.fingerprint, &file.size)),
            files,
        )?;
        let files = answer
            .files
            .into_iter()
            .zip(files)
            .enumerate()
            .map(|(place, (given, asked))| download_of(place, given, asked))
            .collect::<Result<_, String>>()?;
        Ok(FileDownloads {
            store: answer.store,
            files,
        })
    }
}

/// The answer's file at `place`, given for the file `asked` there, whose
/// fingerprint and size [`answered`] has checked.
fn download_of(
    place: usize,
    given: v1::FileDownloadsAnswerFilesItem,
    asked: &StoreFile,
) -> Result<FileDownload, String> {
    let at = at(place);
    if !given.held {
        if given.url.is_some() {
            return Err(format!("{at} is not held and carries a URL"));
        }
        return Ok(FileDownload::NotHeld(asked.clone()));
    }
    let lacks = |what: &str| format!("{at} is held and has no {what}");
    let url = given.url.ok_or_else(|| lacks("URL"))?;
    let end = given.expires_at.ok_or_else(|| lacks("end"))?;
    let ends = OffsetDateTime::parse(&end, &Rfc3339)
        .map_err(|_| format!("{at}'s end, `{}`, is not in RFC 3339", end.as_str()))?;
    Ok(FileDownload::Download(Download {
        file: asked.clone(),
        url,
        ends,
    }))
}
