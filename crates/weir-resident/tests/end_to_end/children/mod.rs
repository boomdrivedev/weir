//! The children's contract: each runs in a group of its own, is recorded
//! before its work, ends with its owner, is held to the tool's limit and
//! its call's, ends at its caller's halt, is counted while it lives, and
//! ends with its kit (resident-children, resident-test-kit); and the host's
//! key is read, and on macOS a tool's secret kept and read, through one
//! (host-key, tool-secret).

mod count;
mod direct;
mod end;
mod halt;
mod key;
mod kit;
mod limit;
mod past_limit;
mod run;
mod secret;
mod start;
mod sweep;
mod teardown;
