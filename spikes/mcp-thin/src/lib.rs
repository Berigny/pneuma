//! A thin MCP server over stdio, a spike outside the workspace
//! (`docs/spikes/mcp-thin.md`; tickets E24-T05 to E24-T07). It serves seven tools over
//! a folder vault as the vault stands today, so a person can try pneuma
//! from a desktop client before Epic 24's server:
//!
//! - `capture_answer` writes a model's answer as a session's next turn
//!   through `pneuma-capture`, at the grade the capturer gives it;
//! - `recall` is thin recall's exact half, with its filters, abstention
//!   and the use fact it writes;
//! - `get` reads one record's redacted text from its blob, with its grade,
//!   codes and the reasons recall would skip it;
//! - `why` and `reconcile` explain eligibility at one head;
//! - `handover` pins or rechecks a text-free local reference;
//! - `verify` is the thin verifier's report over the vault.
//!
//! The Code tab's hooks write each prompt, stop and session end into a
//! spool beside the vault, and the server captures them, so those turns
//! come back from `recall`.
//!
//! Every code, count and seq in a result is a decimal string, and every
//! refusal is a tool result with its `why_not` codes. The server writes the
//! vault itself and holds the writer lease from open to shutdown, so
//! a second server on the same folder is refused.
//!
//! - [`args`] reads the command line and refuses a vault or key folder
//!   inside the repository.
//! - [`log`] writes the library's and the server's log events to standard
//!   error at the level asked for, never to standard output.
//! - [`held`] opens or makes the vault and runs each tool over it.
//! - [`server`] serves the tools over stdio, with the vault on a thread of
//!   its own.
//! - [`hook`] is `pneuma-mcp-thin hook`: one Claude Code hook call written
//!   as one entry in the spool beside the vault, which [`spool`] reads and
//!   maps to the capturer's hook events, and the server drains before each
//!   tool call.
//! - [`share`] seals entries into a git repository the person chooses and
//!   takes other devices' entries from it, never opening the vault.
//! - [`roster`] says who may write that memory: its devices, their keys
//!   and signatures, and the ids of the person and of each client.

// pneuma denies float arithmetic in every crate but the test-data crate
// (foundation 1.2 and 3.2); the spike keeps the rule.
#![deny(clippy::float_arithmetic)]

pub mod args;
pub mod held;
pub mod hook;
pub mod log;
pub mod roster;
pub mod server;
pub mod share;
pub mod spool;
