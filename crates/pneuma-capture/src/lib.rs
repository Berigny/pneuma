//! Client-neutral capture, thin (foundation 3.3, `pneuma-capture`, step
//! F4.4): hook events to one write batch per closed turn. The contract is
//! `docs/contracts/capture.md`; the Python reference `tools/ref/capture.py`
//! is the first implementation of its layout, its screen counts, its keys
//! and its batches, and this crate the second.
//!
//! - [`HookEvent`] models what a client's hooks deliver (section 1).
//! - [`encode_body`] and [`decode_body`] are the stored parts a capture's
//!   blob holds, redacted (section 2), and [`screen_streams`] runs the
//!   secret screen on each stream before it is stored (section 3).
//! - [`Capturer::on_event`] keeps each session's open turn, closes it by
//!   the next prompt or the session's end, and writes it through the
//!   vault's idempotency lookup, returning the vault's `Written`
//!   (section 4).
//! - [`build_batch`] is the pure batch of a [`ClosedTurn`]: the prompt if
//!   new, the turn, its display witness, its stored default place, a
//!   differing display copy, and the closing prompt with the turn's
//!   next-prompt event (section 5).
//!
//! Siblings, late deliveries, pastes, capture cards, acts, taint sources,
//! verified use and unused counts are full capture's (F8).

// Every crate but the test-data crate denies float arithmetic
// (foundation 1.2 and 3.2).
#![deny(clippy::float_arithmetic)]

mod batch;
mod body;
mod capturer;
mod error;
mod event;
mod streams;

pub use batch::{
    build_batch, CapturePath, Captured, ClosedTurn, Display, Head, NewPrompt, PromptRef, Reply,
};
pub use body::{decode_body, encode_body, StoredPart, PART_HEADER};
pub use capturer::{same_text, Capturer, KEY_BYTES};
pub use error::CaptureError;
pub use event::{
    Act, Card, Client, HookEvent, Label, Origin, Paste, SessionRef, ToolPart, ToolUse, Turn,
};
pub use streams::{screen_streams, ScreenCounts, Stream};
