//! Synthetic item histories for E44-T05. The candidate is confined to this test.

use std::collections::BTreeSet;

use pneuma_grade::{
    counted_grade, display, final_grade, levels, product, recall_state, ticks, Counts, Grade,
    History, Level, RecallState, Standing, Windows,
};
use pneuma_profile::{DAY_SECS, PERIOD_SECS};

#[derive(Clone, Copy)]
enum Uptake {
    Quote(&'static str),
    Citation(&'static str),
    TaintedQuote,
    ModelCitation,
    PersonCopy,
    PersonAttach,
}

#[derive(Clone, Copy)]
struct Fixture {
    links: u32,
    quotes: u32,
    witness: bool,
    next_prompt: bool,
    model_written: bool,
    later: &'static [Uptake],
}

const MIDDLE: Fixture = Fixture {
    links: 3,
    quotes: 3,
    witness: true,
    next_prompt: true,
    model_written: false,
    later: &[],
};

const CASES: &[(&str, Fixture)] = &[
    (
        "first",
        Fixture {
            links: 2,
            quotes: 0,
            ..MIDDLE
        },
    ),
    ("first-quotes", Fixture { links: 2, ..MIDDLE }),
    ("middle-quotes", MIDDLE),
    (
        "no-witness",
        Fixture {
            witness: false,
            ..MIDDLE
        },
    ),
    (
        "last",
        Fixture {
            next_prompt: false,
            ..MIDDLE
        },
    ),
    (
        "later-quote",
        Fixture {
            later: &[Uptake::Quote("separate")],
            ..MIDDLE
        },
    ),
    (
        "later-id",
        Fixture {
            later: &[Uptake::Citation("separate")],
            ..MIDDLE
        },
    ),
    (
        "later-quotes-without-outbound",
        Fixture {
            quotes: 0,
            later: &[
                Uptake::Quote("one"),
                Uptake::Quote("two"),
                Uptake::Quote("three"),
            ],
            ..MIDDLE
        },
    ),
    (
        "person-copy",
        Fixture {
            later: &[Uptake::PersonCopy],
            ..MIDDLE
        },
    ),
    (
        "person-attach",
        Fixture {
            later: &[Uptake::PersonAttach],
            ..MIDDLE
        },
    ),
    (
        "note",
        Fixture {
            model_written: true,
            later: &[Uptake::PersonCopy],
            ..MIDDLE
        },
    ),
];

fn items(fixture: Fixture, later: &[Uptake]) -> (Counts, bool, bool) {
    let mut counts = Counts {
        intact: 6,
        linked: fixture.links + fixture.quotes,
        constraint: u32::from(fixture.witness) + fixture.quotes,
        adaptation: 1 + u32::from(fixture.next_prompt),
    };
    let mut families = BTreeSet::new();
    let mut qualifies = false;
    let mut later_item = false;
    for use_fact in later {
        match *use_fact {
            Uptake::Quote(family) if families.insert(family) => {
                counts.linked += 1;
                counts.constraint += 1;
                counts.adaptation += 1;
                qualifies = true;
                later_item = true;
            }
            Uptake::Citation(family) if families.insert(family) => {
                counts.linked += 1;
                later_item = true;
            }
            Uptake::PersonCopy | Uptake::PersonAttach => {
                counts.adaptation += 1;
                qualifies = true;
                later_item = true;
            }
            _ => {}
        }
    }
    (counts, qualifies, later_item)
}

#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    grade: Grade,
    fraction: String,
    score: u16,
}

fn outcome(fixture: Fixture, later: &[Uptake], candidate: bool) -> Outcome {
    let (counts, qualifies, later_item) = items(fixture, later);
    let mut levels = levels(&counts);
    if candidate && fixture.quotes > 0 && !qualifies {
        levels.linked = levels.linked.min(Level::L2);
        levels.constraint_and_adaptation = levels.constraint_and_adaptation.min(Level::L2);
    }
    let standing = Standing {
        cap: fixture.model_written && !later_item,
        ..Standing::default()
    };
    Outcome {
        grade: final_grade(counted_grade(&levels), &standing)
            .expect("valid counted grade and standing")
            .grade,
        fraction: product(&levels).to_string(),
        score: display::score(&levels),
    }
}

#[test]
fn three_outbound_quotes_can_promote_at_write_and_the_candidate_preserves_counts() {
    use Grade::{Durable, Established, Thin};
    let expected = [
        ((Thin, "2/9", 60), (Thin, "2/9", 60)),
        ((Established, "2/3", 192), (Established, "4/9", 120)),
        ((Durable, "1/1", 336), (Established, "4/9", 120)),
        ((Established, "2/3", 210), (Established, "4/9", 120)),
        ((Established, "2/3", 210), (Established, "4/9", 120)),
        ((Durable, "1/1", 336), (Established, "4/9", 120)),
        ((Durable, "1/1", 336), (Established, "4/9", 120)),
        ((Established, "4/9", 120), (Established, "4/9", 120)),
        ((Durable, "1/1", 336), (Established, "4/9", 120)),
        ((Durable, "1/1", 336), (Established, "4/9", 120)),
        ((Thin, "1/1", 336), (Thin, "4/9", 120)),
    ];
    assert_eq!(CASES.len(), expected.len());
    for (&(name, fixture), (current, candidate)) in CASES.iter().zip(expected) {
        for (proposed, (grade, fraction, score)) in [(false, current), (true, candidate)] {
            let got = outcome(fixture, &[], proposed);
            assert_eq!(
                (got.grade, got.fraction.as_str(), got.score),
                (grade, fraction, score),
                "{name}"
            );
        }
    }
    assert_eq!(
        items(MIDDLE, &[]).0,
        Counts {
            intact: 6,
            linked: 6,
            constraint: 4,
            adaptation: 2
        }
    );
}

#[test]
fn later_uptake_counts_once_per_joined_family_and_ignores_unsupported_sources() {
    use Uptake::{Citation, ModelCitation, Quote, TaintedQuote};
    let uses = [
        TaintedQuote,
        ModelCitation,
        Quote("joined"),
        Quote("joined"),
        Citation("id-only"),
        Quote("separate"),
    ];
    assert_eq!(items(MIDDLE, &uses[..2]), items(MIDDLE, &[]));
    assert_eq!(items(MIDDLE, &uses[..4]), items(MIDDLE, &uses[..3]));
    let (counts, qualifies, _) = items(MIDDLE, &uses);
    assert_eq!(
        counts,
        Counts {
            intact: 6,
            linked: 9,
            constraint: 6,
            adaptation: 4
        }
    );
    assert!(qualifies);
    assert_eq!(outcome(MIDDLE, &uses[..2], true).grade, Grade::Established);
    assert_eq!(
        outcome(MIDDLE, &[Citation("id-only")], true).grade,
        Grade::Established
    );
    assert_eq!(outcome(MIDDLE, &uses, true).grade, Grade::Durable);
}

fn windows(days: u32, fade_out: u32) -> Windows {
    Windows {
        thin_rolloff: 4_u32.div_ceil(days),
        disputed_expiry: 8_u32.div_ceil(days),
        fade_every: 28 / days,
        fade_out,
    }
}

fn distribution(candidate: bool, now: i64) -> ([usize; 5], usize) {
    let mut counts = [0; 5];
    let mut visible = 0;
    let time_of_use = 2 * DAY_SECS;
    let period = now.div_euclid(PERIOD_SECS);
    let defaults = windows(4, 3);
    for &(_, fixture) in CASES {
        let at_write = outcome(fixture, &[], candidate).grade;
        let after_use = outcome(fixture, fixture.later, candidate).grade;
        let current = if now >= time_of_use {
            after_use
        } else {
            at_write
        };
        // A use in the first period contributes as the second period starts.
        let history = History::new(0, vec![(0, at_write), (1, after_use)])
            .expect("history starts at write and advances one period");
        let slot = Grade::ALL
            .iter()
            .position(|g| *g == current)
            .expect("grade has a distribution slot");
        counts[slot] += 1;
        let fade_ticks = ticks(&history, period, &defaults).expect("period is after the write");
        visible += usize::from(
            recall_state(current, period, fade_ticks, &defaults).expect("positive age")
                == RecallState::In,
        );
    }
    (counts, visible)
}

#[test]
fn distributions_keep_grade_and_recall_state_separate() {
    assert_eq!(
        Grade::ALL,
        [
            Grade::Collapsed,
            Grade::Thin,
            Grade::Disputed,
            Grade::Established,
            Grade::Durable
        ]
    );
    assert_eq!(distribution(false, 0), ([0, 2, 0, 4, 5], 11));
    assert_eq!(distribution(true, 0), ([0, 2, 0, 9, 0], 11));
    for when in [PERIOD_SECS, 30 * DAY_SECS] {
        assert_eq!(distribution(false, when), ([0, 1, 0, 3, 7], 10));
        assert_eq!(distribution(true, when), ([0, 1, 0, 5, 5], 10));
    }
}

#[test]
fn one_four_and_seven_day_buckets_apply_rolloff_expiry_and_two_to_four_ticks_at_boundaries() {
    use Grade::{Disputed, Established, Thin};
    use RecallState::{Expired, Faded, In, RolledOff};
    assert_eq!(
        windows(4, 3),
        Windows {
            thin_rolloff: 1,
            disputed_expiry: 2,
            fade_every: 7,
            fade_out: 3
        }
    );

    for (days, rolloff, expiry) in [(1, 4, 8), (4, 4, 8), (7, 7, 14)] {
        let unit = i64::from(days) * DAY_SECS;
        for limit in [2, 3, 4] {
            let rules = windows(days, limit);
            // Take a write at the first or last second of its UTC bucket.
            for write in [0, unit - 1] {
                let at_write = write.div_euclid(unit);
                for (grade, due, leaves) in
                    [(Thin, rolloff, RolledOff), (Disputed, expiry, Expired)]
                {
                    let boundary = due * DAY_SECS;
                    for (at, expected) in [(boundary - 1, In), (boundary, leaves)] {
                        assert_eq!(
                            recall_state(grade, at.div_euclid(unit) - at_write, 0, &rules)
                                .expect("boundary does not precede the write"),
                            expected
                        );
                    }
                }
                let history =
                    History::new(at_write, vec![(0, Established)]).expect("constant history");
                let fade_at = 28 * i64::from(limit) * DAY_SECS;
                for (at, want_ticks, expected) in
                    [(fade_at - 1, limit - 1, In), (fade_at, limit, Faded)]
                {
                    let period = at.div_euclid(unit);
                    let observed = ticks(&history, period, &rules).expect("positive age");
                    assert_eq!(observed, u64::from(want_ticks));
                    assert_eq!(
                        recall_state(Established, period - at_write, observed, &rules)
                            .expect("positive age"),
                        expected
                    );
                }
            }
        }
    }
}
