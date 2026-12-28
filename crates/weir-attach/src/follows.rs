//! A host's read of one follow's releases: the following drive's host
//! reads, through the cloud, the releases of one repository that the
//! drive's follow names, on the follow's channel, and nothing else of the
//! publishing drive (a-follow-reads-releases-and-nothing-else-of-the-drive).
//!
//! The read is signed by the host's key, the key kept for the `host.toml`
//! at its caller's path: weir-attach forms its statement over the
//! following drive, the follow and the repository, and no caller signs one
//! (a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach).
//! It is async on its caller's tokio runtime, each try within the family's
//! limit and its caller's halt, and it tries again under the token calls'
//! policy, each try under a statement of its own
//! (weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy).
//!
//! weir gives the answer whole, in its order: for each component, the
//! channel's head, each signed move as the answer's text and each version
//! with its notes. weir checks no move's signature, no chain of moves and
//! no head against the moves: the caller checks each signed move, against
//! the signers it trusts, before it reports a version. weir checks only
//! what the read asked: the repository the answer names, in any case, and
//! that each publish time reads as RFC 3339. It keeps nothing of the
//! answer past the call (no-crate-keeps-state-or-outlives-its-call).

use std::path::Path;
use std::time::Duration;

use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_bounded::{Halt, TRY_FOR};

use crate::bodies::v7;
use crate::calls::ask_follow_releases;
use crate::error::{Call, CallError};
use crate::keychain::KeyStore;
use crate::policy::Policy;
use crate::statement::CallLabels;
use crate::tokens::{attached, key_for_call};

/// A followed repository's releases on the follow's channel, as the cloud
/// answered the read. It holds no credential.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FollowReleases {
    repository: String,
    channel: String,
    components: Vec<ComponentReleases>,
}

impl FollowReleases {
    /// The repository, `owner/name`, as the answer spelled it.
    pub fn repository(&self) -> &str {
        &self.repository
    }

    /// The channel that the follow names.
    pub fn channel(&self) -> &str {
        &self.channel
    }

    /// Each component whose channel a promotion moved, in the answer's
    /// order; none where no promotion moved the channel.
    pub fn components(&self) -> &[ComponentReleases] {
        &self.components
    }
}

/// One component's releases on the channel: its head, each move of its
/// chain and each version those moves name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentReleases {
    component: String,
    head: Head,
    moves: Vec<Move>,
    releases: Vec<Release>,
}

impl ComponentReleases {
    /// The component, as its repository declares it.
    pub fn component(&self) -> &str {
        &self.component
    }

    /// The channel's head.
    pub fn head(&self) -> &Head {
        &self.head
    }

    /// Each move of the channel's chain, from the first the cloud holds to
    /// the head, in the answer's order.
    pub fn moves(&self) -> &[Move] {
        &self.moves
    }

    /// Each version a move names, once, in the answer's order.
    pub fn releases(&self) -> &[Release] {
        &self.releases
    }
}

/// The channel's head: the index it is at and its move's digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Head {
    index: String,
    digest: String,
}

impl Head {
    /// The digest of the index the channel is at, `sha256:` and 64
    /// lowercase hexadecimal digits.
    pub fn index(&self) -> &str {
        &self.index
    }

    /// The digest of the head's move.
    pub fn digest(&self) -> &str {
        &self.digest
    }
}

/// A move of the channel, its signed claim whole. weir checks neither its
/// signature nor its place in the chain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Move {
    index: String,
    digest: String,
    predecessor: Option<String>,
    envelope: String,
}

impl Move {
    /// The digest of the index the channel moved to.
    pub fn index(&self) -> &str {
        &self.index
    }

    /// The digest of the move's envelope.
    pub fn digest(&self) -> &str {
        &self.digest
    }

    /// The digest of the move it follows, or none for the chain's first.
    pub fn predecessor(&self) -> Option<&str> {
        self.predecessor.as_deref()
    }

    /// The move's envelope, as the answer's text, byte for byte: the base64
    /// of its canonical JSON, whose signature the caller checks.
    pub fn envelope(&self) -> &str {
        &self.envelope
    }
}

/// A version of a component's release, as its first publish gave it: a
/// version of what the repository releases, apart from a version of the
/// host's calls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    version: String,
    tag: String,
    revision: String,
    index: String,
    published_at: OffsetDateTime,
    notes: Option<Notes>,
}

impl Release {
    /// The version, as the publish gave it.
    pub fn version(&self) -> &str {
        &self.version
    }

    /// The tag the version was claimed under in the history.
    pub fn tag(&self) -> &str {
        &self.tag
    }

    /// The landed revision the version was published from.
    pub fn revision(&self) -> &str {
        &self.revision
    }

    /// The digest of the version's index.
    pub fn index(&self) -> &str {
        &self.index
    }

    /// When the version was published.
    pub fn published_at(&self) -> OffsetDateTime {
        self.published_at
    }

    /// What the version's notes were rendered from, or none where its
    /// publish gave none.
    pub fn notes(&self) -> Option<&Notes> {
        self.notes.as_ref()
    }
}

/// What a version's notes were rendered from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notes {
    last: Option<String>,
    commits: Vec<String>,
}

impl Notes {
    /// The last release tag, as the history spells it, or none where there
    /// is none.
    pub fn last(&self) -> Option<&str> {
        self.last.as_deref()
    }

    /// Each commit the notes were rendered from, in the history's order.
    pub fn commits(&self) -> &[String] {
        &self.commits
    }
}

/// The releases of `repository`, an `owner/name`, that the follow `follow`
/// of the drive `drive` reads, for the host attached by the `host.toml` at
/// `path`. weir asks the Worker at the file's `cloud_origin`, signing a
/// statement at `now` with the key that `store` keeps for the file, and
/// gives the answer whole. If no `host.toml` is at the path, the host is
/// not attached and nothing is sent. A drive, a follow or a repository not
/// of its form is refused before any call, naming it. The read tries again
/// under weir's policy; a refusal of the cloud's comes back in its own
/// words, and is not tried again.
pub async fn follow_releases(
    labels: &CallLabels,
    path: &Path,
    store: &dyn KeyStore,
    drive: &str,
    follow: &str,
    repository: &str,
    now: OffsetDateTime,
    halt: &Halt,
) -> Result<FollowReleases, CallError> {
    follow_releases_within(
        labels,
        path,
        store,
        drive,
        follow,
        repository,
        now,
        halt,
        TRY_FOR,
        &Policy::default(),
    )
    .await
}

/// [`follow_releases`] with each try's timeout set to `limit` and its
/// policy `policy`, so a test can use shorter ones.
pub(crate) async fn follow_releases_within(
    labels: &CallLabels,
    path: &Path,
    store: &dyn KeyStore,
    drive: &str,
    follow: &str,
    repository: &str,
    now: OffsetDateTime,
    halt: &Halt,
    limit: Duration,
    policy: &Policy,
) -> Result<FollowReleases, CallError> {
    let attachment = attached(path)?;
    let key = key_for_call(Call::FollowReleases, path, &attachment, store, halt).await?;
    ask_follow_releases(
        labels,
        &attachment.cloud_origin,
        &key,
        drive,
        follow,
        repository,
        now.unix_timestamp(),
        halt,
        limit,
        policy,
    )
    .await
}

impl FollowReleases {
    /// The releases in the Worker's answer to a read of `repository`.
    /// Refused where the answer names another repository, in any case, or
    /// where a version's publish time does not read as RFC 3339.
    pub(crate) fn of_answer(
        answer: v7::FollowReleasesAnswer,
        repository: &str,
    ) -> Result<FollowReleases, String> {
        if !answer.repository.eq_ignore_ascii_case(repository) {
            return Err(format!(
                "it names the repository {}, and the read was for {repository}",
                answer.repository.as_str()
            ));
        }
        let components = answer
            .components
            .into_iter()
            .map(component_of)
            .collect::<Result<_, String>>()?;
        Ok(FollowReleases {
            repository: answer.repository.0,
            channel: answer.channel.0,
            components,
        })
    }
}

/// One component of the answer, in weir's own types.
fn component_of(
    component: v7::FollowReleasesAnswerComponentsItem,
) -> Result<ComponentReleases, String> {
    let releases = component
        .versions
        .into_iter()
        .map(|version| release_of(&component.component, version))
        .collect::<Result<_, String>>()?;
    Ok(ComponentReleases {
        head: Head {
            index: component.head.index.0,
            digest: component.head.digest.0,
        },
        moves: component
            .moves
            .into_iter()
            .map(|moved| Move {
                index: moved.index.0,
                digest: moved.digest.0,
                predecessor: moved.predecessor,
                envelope: moved.envelope.0,
            })
            .collect(),
        releases,
        component: component.component,
    })
}

/// One version of the component `component`, its publish time read as
/// RFC 3339.
fn release_of(
    component: &str,
    version: v7::FollowReleasesAnswerComponentsItemVersionsItem,
) -> Result<Release, String> {
    let published_at = OffsetDateTime::parse(&version.published_at, &Rfc3339).map_err(|_| {
        format!(
            "the version {} of {component} was published at `{}`, which is not in RFC 3339",
            version.version, version.published_at
        )
    })?;
    Ok(Release {
        version: version.version,
        tag: version.tag,
        revision: version.revision.0,
        index: version.index.0,
        published_at,
        notes: version.notes.map(|notes| Notes {
            last: notes.last,
            commits: notes.commits.into_iter().map(|commit| commit.0).collect(),
        }),
    })
}
