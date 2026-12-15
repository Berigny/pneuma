//! Client-neutral capture (foundation 3.3, `pneuma-capture`): thin at
//! step F4.4, with turn close in full at F8.1a. Hook events to one write
//! batch per closed turn or late delivery. The contract is
//! `docs/contracts/capture.md`; the Python reference `tools/ref/capture.py`
//! is the first implementation of its layout, its screen counts, its keys
//! and its batches, and this crate the second.
//!
//! - [`HookEvent`] models what a client's hooks deliver (section 1).
//! - [`encode_body`] and [`decode_body`] are the stored parts a capture's
//!   blob holds, redacted (section 2), and [`screen_streams`] runs the
//!   secret screen on each stream before it is stored (section 3).
//! - [`Capturer::on_event`] keeps each session's open turn, closes it by
//!   the next prompt, the session's end or the idle timeout (each a
//!   [`CloseCause`]), and writes it through the vault's idempotency
//!   lookup, returning the vault's `Written`; a delivery for a turn
//!   already closed is written at once, as its own capture (section 4).
//! - [`build_batch`] is the pure batch of a [`ClosedTurn`]: the prompt if
//!   new, each version of the reply with its witnesses and stored default
//!   place, each differing display copy, and the closing prompt with the
//!   carried version's next-prompt event (section 5).
//! - [`copy_groups`] lists a batch's copy groups from the log, cut as the
//!   reference cuts them (section 7).
//!
//! Pastes, capture cards, acts, taint sources, verified use and unused
//! counts are later steps of full capture (F8.1b to F8.2).

// Every crate but the test-data crate denies float arithmetic
// (foundation 1.2 and 3.2).
#![deny(clippy::float_arithmetic)]

mod batch;
mod body;
mod capturer;
mod error;
mod event;
mod groups;
mod streams;

pub use batch::{
    build_batch, CapturePath, Captured, ClosedTurn, Head, NewPrompt, PromptRef, Ref, Reply,
};
pub use body::{decode_body, encode_body, StoredPart, PART_HEADER};
pub use capturer::{same_text, Capturer, CloseCause, Settings, KEY_BYTES};
pub use error::CaptureError;
pub use event::{
    Act, Card, Client, HookEvent, Label, Origin, Paste, SessionRef, ToolPart, ToolUse, Turn,
};
pub use groups::{copy_groups, cut};
pub use streams::{screen_streams, ScreenCounts, Stream};
