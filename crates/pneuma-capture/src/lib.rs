//! Client-neutral capture (foundation 3.3, `pneuma-capture`): thin at
//! step F4.4, with turn close in full at F8.1a, the adaptation events at
//! F8.1b and the taint sources at F8.1c. Hook events to one write batch per closed turn or late
//! delivery. The contract is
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
//! - The adaptation events (section 8): an automated prompt's origin, the
//!   person's pastes, kept out of recall until a capture by another path
//!   matches one, capture cards numbered under their chat's session id,
//!   the person's acts, and the lineage events that follow them, each
//!   part a [`CaptureRule`].
//!
//! - The taint sources (section 9): a tool of a taint source writes its
//!   session's `taint` event at once, a model's flag of a turn of its own
//!   session does too, naming the turn, and the person's clearing is an
//!   act; [`ToolKind::of_hook`] maps each client's hook tool names to the
//!   six kinds.
//!
//! - Session lineage (section 10): a session's first hook capture writes
//!   its record, the parent its client reported in a [`Start`], or
//!   `not-given`.
//!
//! - Capture settings and recorded gaps (section 11): the person's
//!   [`Switch`] of capture on or off is a `setting`, a hook event of a turn
//!   while the project's capture is off writes nothing, and a turn whose
//!   [`Prior`] names a turn the capturer never met writes a [`Gap`], a
//!   `not-captured` record with its likely [`GapCause`], which counts
//!   nothing.
//!
//! The immediate text bridge can supply its returned records at close.
//! Unused counts remain a later step of full capture (F8.2).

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
mod verified;

pub use batch::{
    build_batch, CapturePath, Captured, ClosedTurn, Gap, GapCause, Head, Lineage, NewPrompt,
    NotGiven, PromptRef, Ref, Reply,
};
pub use body::{decode_body, encode_body, StoredPart, PART_HEADER};
pub use capturer::{
    same_text, Acted, CaptureRule, Capturer, CloseCause, Memory, Settings, KEY_BYTES,
};
pub use error::CaptureError;
pub use event::{
    Act, ActKind, Applies, Card, Client, Flag, HookEvent, How, Label, Origin, Parent, Paste, Prior,
    SessionRef, Shown, Start, Switch, ToolKind, ToolPart, ToolUse, Turn, HOOK_TOOLS, MCP_PREFIX,
    OWN_SERVER,
};
pub use groups::{copy_groups, cut};
pub use streams::{screen_streams, ScreenCounts, Stream};
