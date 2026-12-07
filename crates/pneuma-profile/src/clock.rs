//! Log positions, periods, days and the deterministic `at` of events
//! (contract sections 6 and 7; foundation 2.4). Nothing here reads a
//! clock: every time is an argument.

use std::fmt;

use evidence_core::time::Timestamp;
use evidence_log::clock::{format_millis, service_at};

/// The seconds in a period, the four-day unit decay counts in.
pub const PERIOD_SECS: i64 = 345_600;

/// The seconds in a day.
pub const DAY_SECS: i64 = 86_400;

const NANOS_PER_SEC: u32 = 1_000_000_000;

/// A position in CER's log.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Seq(pub u64);

impl fmt::Display for Seq {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// A period: a time's seconds divided by 345,600, rounding down.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Period(pub i64);

impl fmt::Display for Period {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// The `at` of an event derived from a read of the log:
/// `format_millis(service_at(read, prev_ats))` (CER
/// `crates/evidence-log/src/clock.rs:88`, `:99`). `read` is the
/// `received_at` of the event's read seq, so the `at` is that time
/// truncated to the millisecond, or a prev's `at` rounded up to the next
/// millisecond if that is later. There is no salt: a re-run writes the same
/// bytes. Captures and the person's acts use the writer's clock instead.
pub fn deterministic_at(read: Timestamp, prev_ats: &[Timestamp]) -> String {
    format_millis(service_at(read, prev_ats))
}

/// A time's whole seconds, carrying any whole seconds held in `nanos`, as
/// CER's clock functions do, so a time built by hand means the instant it
/// adds up to.
fn seconds(t: Timestamp) -> i64 {
    t.secs.saturating_add(i64::from(t.nanos / NANOS_PER_SEC))
}

/// The instant a time adds up to, as `(seconds, nanos below a second)`,
/// carrying as [`period_of`] does, so two times compare as instants: a
/// time built by hand with `nanos` of a second or more is not taken as
/// earlier than the instant it means.
pub(crate) fn instant(t: Timestamp) -> (i64, u32) {
    (seconds(t), t.nanos % NANOS_PER_SEC)
}

/// The period of a time: its seconds divided by 345,600, rounding down, in
/// UTC. Defined for every time CER parses, before 1970 too.
pub fn period_of(t: Timestamp) -> Period {
    Period(seconds(t).div_euclid(PERIOD_SECS))
}

/// The day of a time: its seconds divided by 86,400, rounding down, in
/// UTC.
pub fn day_of(t: Timestamp) -> i64 {
    seconds(t).div_euclid(DAY_SECS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nanos_of_a_second_or_more_carry_into_the_seconds() {
        let t = Timestamp {
            secs: PERIOD_SECS - 1,
            nanos: NANOS_PER_SEC,
        };
        assert_eq!(period_of(t), Period(1));
        let t = Timestamp {
            secs: -1,
            nanos: NANOS_PER_SEC,
        };
        assert_eq!(day_of(t), 0);
        let t = Timestamp {
            secs: i64::MAX,
            nanos: NANOS_PER_SEC,
        };
        assert_eq!(day_of(t), i64::MAX.div_euclid(DAY_SECS));
    }

    #[test]
    fn instants_carry_whole_seconds_out_of_nanos() {
        let carried = Timestamp {
            secs: PERIOD_SECS - 2,
            nanos: 2 * NANOS_PER_SEC,
        };
        let plain = Timestamp {
            secs: PERIOD_SECS - 1,
            nanos: 0,
        };
        assert_eq!(instant(carried), (PERIOD_SECS, 0));
        assert!(instant(plain) < instant(carried));
        let top = Timestamp {
            secs: i64::MAX,
            nanos: NANOS_PER_SEC + 7,
        };
        assert_eq!(instant(top), (i64::MAX, 7));
    }

    #[test]
    fn positions_and_periods_print_as_decimals() {
        assert_eq!(Seq(41).to_string(), "41");
        assert_eq!(Period(-2).to_string(), "-2");
    }
}
