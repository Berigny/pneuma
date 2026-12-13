//! The screen on every stream a capture seals (contract section 3;
//! foundation 3.3, `pneuma-screen`, "Streams"): each part is redacted to a
//! fixed point, then scanned again for leftovers, before its bytes reach a
//! blob. A record's profile data counts both, per class, over its parts.

use std::collections::BTreeMap;

use pneuma_match::Form;
use pneuma_place::PartKind;
use pneuma_profile::Data;
use pneuma_screen::{leftovers, redact, Class, VERSION};

use crate::body::StoredPart;

/// A record's screen counts: per class, the hits redacted and the leftovers
/// found after, summed over its parts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScreenCounts {
    /// Hits redacted, per class.
    pub redacted: BTreeMap<Class, u32>,
    /// Leftovers, per class.
    pub leftovers: BTreeMap<Class, u32>,
}

impl Default for ScreenCounts {
    fn default() -> ScreenCounts {
        let zeros = || Class::ALL.iter().map(|&c| (c, 0)).collect();
        ScreenCounts {
            redacted: zeros(),
            leftovers: zeros(),
        }
    }
}

impl ScreenCounts {
    /// The profile data's `screen`: the screen's version and both counts by
    /// class name, as decimal strings.
    pub fn data(&self) -> Data {
        let by_name = |counts: &BTreeMap<Class, u32>| {
            Data::map(
                counts
                    .iter()
                    .map(|(c, n)| (c.name(), Data::decimal(u64::from(*n)))),
            )
        };
        Data::map([
            ("version", Data::decimal(u64::from(VERSION))),
            ("redacted", by_name(&self.redacted)),
            ("leftovers", by_name(&self.leftovers)),
        ])
    }

    fn add(into: &mut BTreeMap<Class, u32>, from: &BTreeMap<Class, u32>) {
        for (class, n) in from {
            let slot = into.entry(*class).or_insert(0);
            *slot = slot.saturating_add(*n);
        }
    }
}

/// One stream before the screen: its part kind, its form and its bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stream<'a> {
    /// `text`, `tool-use` or `tool-result`.
    pub kind: PartKind,
    /// Text, or JSON.
    pub form: Form,
    /// The bytes as delivered.
    pub bytes: &'a [u8],
}

/// Screen each stream: its redacted bytes as a stored part, in order, and
/// the counts over all of them.
pub fn screen_streams(streams: &[Stream<'_>]) -> (Vec<StoredPart>, ScreenCounts) {
    let mut counts = ScreenCounts::default();
    let mut parts = Vec::with_capacity(streams.len());
    for s in streams {
        let r = redact(s.bytes);
        ScreenCounts::add(&mut counts.redacted, &r.counts);
        ScreenCounts::add(&mut counts.leftovers, &leftovers(&r.bytes));
        parts.push(StoredPart {
            kind: s.kind,
            form: s.form,
            bytes: r.bytes,
        });
    }
    (parts, counts)
}
