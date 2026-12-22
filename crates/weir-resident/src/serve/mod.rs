//! The serving of a resident's open stores.

mod follow;
pub mod wire;

#[cfg(test)]
pub(crate) use follow::{Follower, Look, Unfollowed};
