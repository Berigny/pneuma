//! Walks: the derived walk of a record, and the movement rules that decide
//! which walks are lawful. See `docs/spikes/codes-and-walks.md`, sections
//! 2.1 and 3, and design sections 3 and 4.
//!
//! - [`derive_walk`] is the one walk the app derives for a record from its
//!   place, its count of verified citations and whether it has a constraint item
//!   and an adaptation item. Without both items the walk stops in the first centre
//!   pass: code 5 or 10.
//! - [`check_walk`], [`check_prime_walk`] and [`check_steps`] run R1 to R11
//!   over a walk and give a [`Verdict`]: lawful, lawful and stopped before
//!   an unearned half, or refused at the first step that breaks a rule, with
//!   that rule and a fixed reason.
//!
//! Movement rules are plain code, not rules of the rule engine.

// A pure crate (foundation 1.2): integers only, and none of the file
// system, network, process, thread, clock, environment, standard-stream or
// hash-ordered items that this crate's clippy.toml lists; nothing written to
// standard error.
#![deny(
    clippy::float_arithmetic,
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::print_stderr
)]

mod check;

pub use check::{
    check_prime_walk, check_steps, check_walk, check_walk_without, Check, Half, Open, Reason, Rule,
    Verdict,
};

use pneuma_lattice::{Category, Place, Position, Step};

/// A walk holds at most this many citation loops; a record with more
/// verified citations has the same code as one with 16 (spec section 7,
/// item 6).
pub const MAX_CITATIONS: u32 = 16;

/// The derived walk of a record (spec section 2.1; design section 3, "What
/// a record carries"):
///
/// 1. Core: node 0 (5), constraint (2), adaptation (3); then, once per verified
///    citation up to 16, node 1 (7), node 2 (11), constraint, adaptation; then node 3
///    (13).
/// 2. One hop from node 3 to the place's top block: a mode, a pair or a
///    trio.
/// 3. Each ancestor of the place the short way: node 0, constraint, adaptation, node 3,
///    then a hop to the next kind's node 0.
/// 4. At the place: node 0, constraint, adaptation.
///
/// With no constraint item the walk is node 0 alone (code 5); with a constraint item
/// and no adaptation item it is node 0 and constraint (code 10). A cited record counts
/// once however often one record cites it, so `citations` is the number of
/// distinct verified citations.
pub fn derive_walk(place: Place, citations: u32, constraint: bool, adaptation: bool) -> Vec<Step> {
    let core = Category::CORE;
    let mut out = vec![core.step(Position::node(0))];
    if !constraint {
        return out;
    }
    out.push(core.step(Position::CONSTRAINT));
    if !adaptation {
        return out;
    }
    out.push(core.step(Position::ADAPTATION));
    for _ in 0..citations.min(MAX_CITATIONS) {
        out.extend(
            [
                Position::node(1),
                Position::node(2),
                Position::CONSTRAINT,
                Position::ADAPTATION,
            ]
            .map(|p| core.step(p)),
        );
    }
    out.push(core.step(Position::node(3)));
    let place = place.category();
    for category in place.lineage() {
        out.extend(
            [
                Position::node(0),
                Position::CONSTRAINT,
                Position::ADAPTATION,
            ]
            .map(|p| category.step(p)),
        );
        if category != place {
            out.push(category.step(Position::node(3)));
        }
    }
    out
}
