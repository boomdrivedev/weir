//! The children's contract: each runs in a group of its own, is recorded
//! before its work, ends with its owner, is held to the tool's limit, is
//! counted while it lives, and ends with its kit (resident-children,
//! resident-test-kit).

mod count;
mod direct;
mod end;
mod kit;
mod limit;
mod past_limit;
mod run;
mod start;
mod sweep;
mod teardown;
