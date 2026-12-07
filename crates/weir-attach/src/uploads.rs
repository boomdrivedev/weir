//! The file uploads call: on a store's sync token, the cloud gives a
//! presigned upload for each file of the store that its object storage
//! does not hold
//! (files-go-to-r2-by-presigned-url-and-logs-stay-on-the-host, the
//! cloud's). weir asks for the uploads and reads the answer; it sends no
//! file's bytes and makes no request to an upload's URL. The caller puts
//! each file by the URL and the headers that weir gives.
//!
//! The ask carries no statement and reads no key: the store's sync token,
//! which the caller holds from [`crate::sync_token`], is its credential,
//! sent as `Authorization: Bearer <token>`
//! (a-store-syncs-with-its-object-while-host-toml-names-its-drive). It is
//! async on its caller's tokio runtime, each try within the family's limit
//! and its caller's halt, and it tries again under the family's one policy
//! (weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy).
//!
//! The request's schema bounds an ask to [`FILES_PER_ASK`] files, so weir
//! refuses an ask of no file or of more before any call; a caller cuts its
//! files into asks of that many. weir reads the answer as the files asked,
//! in the order asked, and fails the call where it answers anything else.
//!
//! An upload's URL is a credential until it ends: whoever holds it can put
//! the file. No debug form shows it, [`Upload::url`] is the one way to read
//! it, and no error holds it or the sync token
//! (no-record-of-weirs-holds-a-secret). weir keeps neither past the call
//! (no-crate-keeps-state-or-outlives-its-call).

use std::fmt;
use std::path::Path;
use std::time::Duration;

use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_bounded::{Halt, TRY_FOR};

use crate::bodies::v1;
use crate::calls::ask_file_uploads;
use crate::error::{Call, CallError};
use crate::policy::Policy;
use crate::tokens::{attached, SyncToken};

/// The most files one ask for uploads names: the bound that the Worker
/// checks and the request's schema holds.
pub const FILES_PER_ASK: usize = 64;

/// A file of a store, by its fingerprint, the SHA-256 of its bytes in 64
/// lowercase hexadecimal characters, and its size in bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreFile {
    fingerprint: String,
    size: u64,
}

impl StoreFile {
    /// The file whose fingerprint is `fingerprint` and whose size is
    /// `size` bytes. weir checks the fingerprint's form when the file is
    /// asked for, before any call.
    pub fn new(fingerprint: &str, size: u64) -> StoreFile {
        StoreFile {
            fingerprint: fingerprint.to_string(),
            size,
        }
    }

    /// The SHA-256 of the file's bytes, in lowercase hexadecimal.
    pub fn fingerprint(&self) -> &str {
        &self.fingerprint
    }

    /// The file's size in bytes.
    pub fn size(&self) -> u64 {
        self.size
    }
}

/// The Worker's answer to an ask for uploads: the store, and each file
/// asked, in the order asked. Its debug form shows no URL.
#[derive(Clone, PartialEq, Eq)]
pub struct FileUploads {
    store: String,
    files: Vec<FileUpload>,
}

impl FileUploads {
    /// The id of the store the uploads are for.
    pub fn store(&self) -> &str {
        &self.store
    }

    /// Each file asked, in the order asked.
    pub fn files(&self) -> &[FileUpload] {
        &self.files
    }

    /// Each file asked, in the order asked, taken from the answer.
    pub fn into_files(self) -> Vec<FileUpload> {
        self.files
    }
}

/// A file asked: held by the cloud already, or not held, with the upload
/// that puts it there.
#[derive(Clone, PartialEq, Eq)]
pub enum FileUpload {
    /// The cloud holds the file at its size and with its checksum.
    Held(StoreFile),
    /// The cloud does not hold the file: the caller puts it by this upload.
    Upload(Upload),
}

impl FileUpload {
    /// The file asked.
    pub fn file(&self) -> &StoreFile {
        match self {
            FileUpload::Held(file) => file,
            FileUpload::Upload(upload) => &upload.file,
        }
    }
}

/// The upload of a file the cloud does not hold: a presigned PUT of the
/// file's bytes to its URL, with its two headers, until its end. Its debug
/// form shows the file and the end, and never the URL.
#[derive(Clone, PartialEq, Eq)]
pub struct Upload {
    file: StoreFile,
    url: String,
    content_length: String,
    checksum: String,
    ends: OffsetDateTime,
}

impl Upload {
    /// The file to put.
    pub fn file(&self) -> &StoreFile {
        &self.file
    }

    /// The presigned URL to put the file's bytes to, which is a secret
    /// until it ends.
    pub fn url(&self) -> &str {
        &self.url
    }

    /// The headers the upload sends, each signed into its URL, as
    /// `(name, value)` pairs in the order the cloud gives them.
    pub fn headers(&self) -> [(&str, &str); 2] {
        [
            ("content-length", &self.content_length),
            ("x-amz-checksum-sha256", &self.checksum),
        ]
    }

    /// When the URL ends: the end of the sync token it was asked on.
    pub fn ends(&self) -> OffsetDateTime {
        self.ends
    }
}

impl fmt::Debug for FileUploads {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FileUploads")
            .field("store", &self.store)
            .field("files", &self.files)
            .finish()
    }
}

impl fmt::Debug for FileUpload {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FileUpload::Held(file) => f.debug_tuple("Held").field(file).finish(),
            FileUpload::Upload(upload) => f.debug_tuple("Upload").field(upload).finish(),
        }
    }
}

impl fmt::Debug for Upload {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Upload")
            .field("fingerprint", &self.file.fingerprint)
            .field("size", &self.file.size)
            .field("ends", &self.ends)
            .finish_non_exhaustive()
    }
}

/// The uploads of `files`, each a file of the store that `token` is for,
/// for the host attached by the `host.toml` at `path`. weir asks the
/// Worker at the file's `cloud_origin` on `token`, the store's sync token
/// that the caller holds, and reads no key. If no `host.toml` is at the
/// path, the host is not attached and nothing is sent. An ask of no file,
/// of more than [`FILES_PER_ASK`], or of a fingerprint not of its form is
/// refused before any call. The ask tries again under weir's policy; a
/// caller refused `token` asks [`crate::sync_token`] for a new token and
/// then asks again.
pub async fn file_uploads(
    path: &Path,
    token: &SyncToken,
    files: &[StoreFile],
    halt: &Halt,
) -> Result<FileUploads, CallError> {
    file_uploads_within(path, token, files, halt, TRY_FOR, &Policy::default()).await
}

/// [`file_uploads`] with each try's timeout set to `limit` and its policy
/// `policy`, so a test can use shorter ones.
pub(crate) async fn file_uploads_within(
    path: &Path,
    token: &SyncToken,
    files: &[StoreFile],
    halt: &Halt,
    limit: Duration,
    policy: &Policy,
) -> Result<FileUploads, CallError> {
    let attachment = attached(path)?;
    ask_file_uploads(&attachment.cloud_origin, token, files, halt, limit, policy).await
}

/// The request of an ask for the uploads of `files` of the store `store`.
/// A size past what the version's integer holds is refused, naming the
/// file's place in the ask and not its size.
pub(crate) fn request(
    store: &str,
    files: &[StoreFile],
) -> Result<v1::FileUploadsRequest, CallError> {
    let files = files
        .iter()
        .enumerate()
        .map(|(place, file)| {
            let size = i64::try_from(file.size).map_err(|_| {
                CallError::Given(format!(
                    "{}'s body is refused before it is sent: /files/{place}/size is past the largest size of version 1",
                    Call::FileUploads.words()
                ))
            })?;
            Ok(v1::FileUploadsRequestFilesItem {
                fingerprint: file.fingerprint.clone().into(),
                size: size.into(),
            })
        })
        .collect::<Result<_, CallError>>()?;
    Ok(v1::FileUploadsRequest {
        store: store.to_string(),
        files,
    })
}

impl FileUploads {
    /// The uploads in the Worker's answer to an ask for `files` of the
    /// store `store`. Refused where the answer names another store, other
    /// files or another order, a file not held that lacks its URL, its
    /// headers or its end, a file held with a URL, or an end not in
    /// RFC 3339. The words name no URL.
    pub(crate) fn of_answer(
        answer: v1::FileUploadsAnswer,
        store: &str,
        files: &[StoreFile],
    ) -> Result<FileUploads, String> {
        if answer.store != store {
            return Err(format!(
                "it gives uploads for the store {}, and the ask was for {store}",
                answer.store
            ));
        }
        if answer.files.len() != files.len() {
            return Err(format!(
                "it answers {}, and the ask was for {}",
                count(answer.files.len()),
                count(files.len())
            ));
        }
        let files = answer
            .files
            .into_iter()
            .zip(files)
            .enumerate()
            .map(|(place, (given, asked))| upload_of(place, given, asked))
            .collect::<Result<_, String>>()?;
        Ok(FileUploads {
            store: answer.store,
            files,
        })
    }
}

/// `files` files, in words.
fn count(files: usize) -> String {
    match files {
        1 => "1 file".to_string(),
        files => format!("{files} files"),
    }
}

/// The answer's file at `place`, given for the file `asked` there.
fn upload_of(
    place: usize,
    given: v1::FileUploadsAnswerFilesItem,
    asked: &StoreFile,
) -> Result<FileUpload, String> {
    let at = format!("its file at /files/{place}");
    let size = u64::try_from(*given.size).ok();
    if *given.fingerprint != asked.fingerprint || size != Some(asked.size) {
        return Err(format!(
            "{at} is {} of {} bytes, and the ask's file there is {} of {} bytes",
            given.fingerprint.as_str(),
            *given.size,
            asked.fingerprint,
            asked.size
        ));
    }
    if given.held {
        if given.url.is_some() {
            return Err(format!("{at} is held and carries a URL"));
        }
        return Ok(FileUpload::Held(asked.clone()));
    }
    let lacks = |what: &str| format!("{at} is not held and has no {what}");
    let url = given.url.ok_or_else(|| lacks("URL"))?;
    let headers = given.headers.ok_or_else(|| lacks("headers"))?;
    let end = given.expires_at.ok_or_else(|| lacks("end"))?;
    let ends = OffsetDateTime::parse(&end, &Rfc3339)
        .map_err(|_| format!("{at}'s end, `{}`, is not in RFC 3339", end.as_str()))?;
    Ok(FileUpload::Upload(Upload {
        file: asked.clone(),
        url,
        content_length: headers.content_length,
        checksum: headers.x_amz_checksum_sha256,
        ends,
    }))
}
