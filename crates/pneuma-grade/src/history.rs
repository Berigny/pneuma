//! A record's grade history and its fade ticks (contract section 6;
//! design 5, "Change over time").

use crate::error::GradeError;
use crate::grade::Grade;
use crate::window::{WindowRule, Windows};

/// A record's final grade as each period starts (reading 2: from every
/// event received before the period's first instant), written as spans
/// (reading 12): (age, grade) pairs with ages strictly ascending from 0,
/// each grade holding from the start of period `write + age` until the next
/// span. The first span's grade is the one the record was written at; the
/// last holds for every later period. pneuma-state builds it from the log.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct History {
    write: i64,
    spans: Vec<(u64, Grade)>,
}

impl History {
    /// A history written in period `write`. Refuses with
    /// [`GradeError::BadHistory`] spans that are empty, do not start at age
    /// 0, or repeat or reverse an age.
    pub fn new(write: i64, spans: Vec<(u64, Grade)>) -> Result<History, GradeError> {
        let ascending = spans.windows(2).all(|pair| pair[0].0 < pair[1].0);
        match spans.first() {
            Some(&(0, _)) if ascending => Ok(History { write, spans }),
            _ => Err(GradeError::BadHistory),
        }
    }

    /// The period the record was written in.
    pub fn write(&self) -> i64 {
        self.write
    }

    /// The spans, as given.
    pub fn spans(&self) -> &[(u64, Grade)] {
        &self.spans
    }

    /// The grade as period `write + age` starts.
    pub fn at_start(&self, age: u64) -> Grade {
        let mut grade = self.spans[0].1;
        for &(start, g) in &self.spans {
            if start > age {
                break;
            }
            grade = g;
        }
        grade
    }
}

/// A record's fade ticks as of period `now`: one at each age up to now's
/// that is a positive multiple of `fade_every`, if the record is
/// Established as that period starts (design 5; reading 2). It is a pure
/// function of the history, whatever ran when, so a period in which no
/// pass ran still yields its tick. Ticks only grow; every multiple counts,
/// before and after the record is faded (readings 3 and 16). `fade_every`
/// 0 gives no tick (reading 15).
///
/// Refuses a `now` before the write with [`GradeError::NegativeAge`],
/// since 0 ticks would be the clamp foundation 2.4 forbids (reading 13).
pub fn ticks(h: &History, now: i64, w: &Windows) -> Result<u64, GradeError> {
    ticks_with(h, now, w, None)
}

/// [`ticks`] with one rule left out: the removal seam. Without
/// [`WindowRule::FadeTick`] there is no tick; without
/// [`WindowRule::EstablishedAtStart`] every multiple ticks, whatever the
/// grade. The other rules are [`recall_state_without`]'s and change
/// nothing here.
///
/// [`recall_state_without`]: crate::recall_state_without
pub fn ticks_without(
    h: &History,
    now: i64,
    w: &Windows,
    rule: WindowRule,
) -> Result<u64, GradeError> {
    ticks_with(h, now, w, Some(rule))
}

fn ticks_with(
    h: &History,
    now: i64,
    w: &Windows,
    without: Option<WindowRule>,
) -> Result<u64, GradeError> {
    let on = |rule: WindowRule| without != Some(rule);
    // Two periods of i64 are at most 2^64 − 1 apart, so the age of any
    // `now` at or after the write fits 64 bits (reading 14).
    let age = u64::try_from(i128::from(now) - i128::from(h.write))
        .map_err(|_| GradeError::NegativeAge)?;
    let every = u64::from(w.fade_every);
    if !on(WindowRule::FadeTick) || every == 0 {
        return Ok(0);
    }
    let ends = h.spans.iter().skip(1).map(|&(start, _)| start - 1);
    let mut total = 0;
    for (&(start, grade), end) in h.spans.iter().zip(ends.map(Some).chain([None])) {
        if grade == Grade::Established || !on(WindowRule::EstablishedAtStart) {
            let last = end.map_or(age, |end| end.min(age));
            total += multiples(start.max(1), last, every);
        }
    }
    Ok(total)
}

/// How many multiples of `every` lie in `first..=last`, for `first` at
/// least 1: none when `last` is before `first`.
fn multiples(first: u64, last: u64, every: u64) -> u64 {
    (last / every).saturating_sub((first - 1) / every)
}
