//! A float score as hundredths (contract section 6.2): the one place a
//! float enters, so that no other crate sees one.

#![allow(
    clippy::float_arithmetic,
    clippy::disallowed_types,
    reason = "a model's runtime gives its score as a float; it becomes whole hundredths here, the only float in the crate (foundation 3.2)"
)]

use crate::hundredths::Hundredths;

/// A model's score, such as a cosine, as hundredths, rounded down: the
/// largest whole h at most 100 times the score as the float computes it.
/// A score of 1 or more gives 100; below 0, and not a number, give 0.
pub fn hundredths_of_score(score: f32) -> Hundredths {
    // A cast from a float saturates: not a number and anything below 0
    // give 0, anything above 255 gives 255.
    let h = (score * 100.0).floor() as u8;
    Hundredths::new(h).unwrap_or(Hundredths::FULL)
}
