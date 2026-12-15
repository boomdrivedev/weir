//! What the two file calls share: the file uploads call and the file
//! downloads call each name a store's files by fingerprint and size, bound
//! an ask to [`FILES_PER_ASK`] files, and read an answer as the files asked,
//! in the order asked
//! (files-go-to-r2-by-presigned-url-and-logs-stay-on-the-host, the
//! cloud's). Each call's request and answer bodies are its own in the
//! version 3 schema, the version of the crate's calls, and their files
//! share the generated `v3::Fingerprint` and `v3::Size`
//! (each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published).
//!
//! The words of a refusal here name the call and a file's place in the ask,
//! and never an upload's or a download's URL
//! (no-record-of-weirs-holds-a-secret).

use crate::bodies::{v3, VERSION};
use crate::error::{Call, CallError};

/// The most files one ask names, for uploads and for downloads alike: the
/// bound that the Worker checks for each call and each request's schema
/// holds (each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published). A
/// caller cuts its files into asks of this many.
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

/// `files` as `call`'s request names them, each by its fingerprint and its
/// size, in the order given. A size past what the version's integer holds
/// is refused, naming the call and the file's place in the ask and not its
/// size.
pub(crate) fn requested(
    call: Call,
    files: &[StoreFile],
) -> Result<Vec<(v3::Fingerprint, v3::Size)>, CallError> {
    files
        .iter()
        .enumerate()
        .map(|(place, file)| {
            let size = i64::try_from(file.size).map_err(|_| {
                CallError::Given(format!(
                    "{}'s body is refused before it is sent: /files/{place}/size is past the largest size of version {VERSION}",
                    call.words()
                ))
            })?;
            Ok((file.fingerprint.clone().into(), size.into()))
        })
        .collect()
}

/// Checks that an answer of `answers`, `uploads` or `downloads`, gives the
/// store `asked_store` asked, and at each place the file asked there, by
/// its fingerprint and its size: `given_store` and `given` are the
/// answer's store and its files' fingerprints and sizes, in its order. The
/// words name the place that does not answer, and no URL.
pub(crate) fn answered<'a>(
    answers: &str,
    given_store: &str,
    asked_store: &str,
    given: impl ExactSizeIterator<Item = (&'a v3::Fingerprint, &'a v3::Size)>,
    asked: &[StoreFile],
) -> Result<(), String> {
    if given_store != asked_store {
        return Err(format!(
            "it gives {answers} for the store {given_store}, and the ask was for {asked_store}"
        ));
    }
    if given.len() != asked.len() {
        return Err(format!(
            "it answers {}, and the ask was for {}",
            count(given.len()),
            count(asked.len())
        ));
    }
    for (place, ((fingerprint, size), file)) in given.zip(asked).enumerate() {
        let size_given = u64::try_from(**size).ok();
        if **fingerprint != file.fingerprint || size_given != Some(file.size) {
            return Err(format!(
                "{} is {} of {} bytes, and the ask's file there is {} of {} bytes",
                at(place),
                fingerprint.as_str(),
                **size,
                file.fingerprint,
                file.size
            ));
        }
    }
    Ok(())
}

/// The answer's file at `place`, in words.
pub(crate) fn at(place: usize) -> String {
    format!("its file at /files/{place}")
}

/// `files` files, in words.
fn count(files: usize) -> String {
    match files {
        1 => "1 file".to_string(),
        files => format!("{files} files"),
    }
}
