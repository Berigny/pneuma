//! Foundation step F2.5: the plan's three properties (foundation 5.3;
//! `docs/contracts/grades.md`, section 9) with `proptest`, and the fade
//! ticks against a count made period by period:
//!
//! - adding an item never lowers the counted grade;
//! - a standing supersession never raises the final grade, through the
//!   shipped standing set, under question 5's sixth reading and both
//!   stricter ones (section 4.4);
//! - for a grade that does not change, the recall state is monotone in
//!   age: once out of recall, never in again;
//! - ticks only grow (reading 3), and equal the ages up to now that are
//!   positive multiples of `fade_every` at which the history is
//!   Established as the period starts (reading 2), whatever the spans;
//!   the removal seams give none, or every multiple;
//! - the widths of reading 14 at the ends of `i64` and `u64`.

// Reads the standing set from disk, which the library never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

mod common;

use std::sync::LazyLock;

use common::compiled;
use pneuma_grade::{
    counted_grade, final_grade, levels, recall_state, ticks, ticks_without, Counts, Factor, Grade,
    GradeError, History, Item, RecallState, Standing, WindowRule, Windows,
};
use pneuma_rules::{run, Atom, Compiled};
use proptest::prelude::*;

static STANDING: LazyLock<Compiled> = LazyLock::new(|| compiled("standing"));

fn grade() -> impl Strategy<Value = Grade> {
    proptest::sample::select(Grade::ALL.to_vec())
}

fn item() -> impl Strategy<Value = Item> {
    proptest::sample::select(Item::ALL.to_vec())
}

fn counts(top: u32) -> impl Strategy<Value = Counts> {
    (0..=top, 0..=top, 0..=top, 0..=top).prop_map(|(intact, linked, truth, care)| Counts {
        intact,
        linked,
        truth,
        care,
    })
}

fn windows() -> impl Strategy<Value = Windows> {
    (0u32..6, 0u32..6, 0u32..10, 0u32..5).prop_map(
        |(thin_rolloff, disputed_expiry, fade_every, fade_out)| Windows {
            thin_rolloff,
            disputed_expiry,
            fade_every,
            fade_out,
        },
    )
}

/// A history: a write period and spans from age 0, each a few periods on.
fn history() -> impl Strategy<Value = History> {
    (
        -1_000i64..1_000,
        grade(),
        proptest::collection::vec((1u64..15, grade()), 0..6),
    )
        .prop_map(|(write, first, rest)| {
            let mut spans = vec![(0, first)];
            let mut age = 0;
            for (gap, g) in rest {
                age += gap;
                spans.push((age, g));
            }
            History::new(write, spans).unwrap()
        })
}

/// Question 5's sixth reading and the two stricter ones (section 4.4).
const READINGS: [&str; 3] = ["default", "lowest-level", "cap-wins"];

/// The final grade of a record counted `counted`, with or without a
/// standing supersession, beside a contradiction that stands or not: the
/// facts plain code writes, run through the shipped standing set, with the
/// one fact `thin(t)` written under `reading`.
fn final_through_the_set(
    counted: Grade,
    cap: bool,
    contradiction: bool,
    supersession: bool,
    reading: &str,
) -> Grade {
    // Made-up record ids, in the form the set's record arguments take.
    let id = |c: char| format!("sha256:{}", c.to_string().repeat(64));
    let (t, n, s) = (id('1'), id('2'), id('3'));
    let (t, n, s) = (t.as_str(), n.as_str(), s.as_str());
    let graded = final_grade(
        counted,
        &Standing {
            cap,
            ..Standing::default()
        },
    )
    .unwrap();
    let mut f = STANDING.facts();
    if contradiction {
        f.insert(Atom::new(["contradicts", n, t])).unwrap();
        f.insert(Atom::new(["maker_established", n])).unwrap();
        let thin = match reading {
            "default" => graded.capped == Grade::Thin,
            "lowest-level" => graded.counted == Grade::Thin,
            _ => graded.counted == Grade::Thin && !cap,
        };
        if thin {
            f.insert(Atom::new(["thin", t])).unwrap();
        }
    }
    if supersession {
        f.insert(Atom::new(["supersedes", s, t])).unwrap();
        f.insert(Atom::new(["maker_established", s])).unwrap();
    }
    let held = run(&f).unwrap().held();
    let standing = Standing {
        cap,
        demoted: held.contains(&Atom::new(["demoted", t])),
        disputed: held.contains(&Atom::new(["disputed", t])),
    };
    final_grade(counted, &standing).unwrap().grade
}

/// The fade ticks counted period by period, as design 5 states them.
fn ticks_by_period(h: &History, age: u64, every: u64) -> u64 {
    (1..=age)
        .filter(|a| every > 0 && a % every == 0 && h.at_start(*a) == Grade::Established)
        .map(|_| 1)
        .sum()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn adding_an_item_never_lowers_the_counted_grade(
        c in prop_oneof![counts(8), counts(u32::MAX - 1)],
        i in item(),
    ) {
        let mut more = c;
        match i.factor() {
            Factor::Intact => more.intact += 1,
            Factor::Linked => more.linked += 1,
            Factor::Truth => more.truth += 1,
            Factor::Care => more.care += 1,
        }
        let (before, after) = (levels(&c), levels(&more));
        prop_assert!(counted_grade(&after) >= counted_grade(&before));
        for (b, a) in before.triple().into_iter().zip(after.triple()) {
            prop_assert!(a >= b);
        }
    }

    #[test]
    fn a_standing_supersession_never_raises_the_final_grade(
        c in counts(8),
        cap in any::<bool>(),
        contradiction in any::<bool>(),
        reading in proptest::sample::select(READINGS.to_vec()),
    ) {
        let counted = counted_grade(&levels(&c));
        let plain = final_through_the_set(counted, cap, contradiction, false, reading);
        let superseded = final_through_the_set(counted, cap, contradiction, true, reading);
        prop_assert!(superseded <= plain, "{counted:?} cap {cap}: {plain:?} to {superseded:?}");
    }

    #[test]
    fn the_recall_state_of_a_fixed_grade_is_monotone_in_age(
        g in grade(),
        w in windows(),
        write in -1_000i64..1_000,
        a in 0i64..120,
        later in 0i64..120,
    ) {
        let h = History::new(write, vec![(0, g)]).unwrap();
        let state = |age: i64| recall_state(g, age, ticks(&h, write + age, &w).unwrap(), &w).unwrap();
        if state(a) != RecallState::In {
            prop_assert_ne!(state(a + later), RecallState::In);
        }
    }

    #[test]
    fn ticks_only_grow_and_count_each_established_multiple(
        h in history(),
        w in windows(),
        age in 0u64..120,
    ) {
        let now = h.write() + i64::try_from(age).unwrap();
        let n = ticks(&h, now, &w).unwrap();
        let every = u64::from(w.fade_every);
        prop_assert_eq!(n, ticks_by_period(&h, age, every));
        prop_assert!(ticks(&h, now + 1, &w).unwrap() >= n);
        prop_assert_eq!(ticks_without(&h, now, &w, WindowRule::FadeTick), Ok(0));
        let every_multiple = age.checked_div(every).unwrap_or(0);
        prop_assert_eq!(
            ticks_without(&h, now, &w, WindowRule::EstablishedAtStart),
            Ok(every_multiple)
        );
        prop_assert_eq!(ticks(&h, h.write() - 1, &w), Err(GradeError::NegativeAge));
    }
}

#[test]
fn the_widths_hold_at_the_ends() {
    // Reading 14: an age near the ends of i64 fits, and ticks need 64 bits.
    let w = Windows {
        thin_rolloff: 1,
        disputed_expiry: 2,
        fade_every: 1,
        fade_out: 3,
    };
    let h = History::new(i64::MIN, vec![(0, Grade::Established)]).unwrap();
    assert_eq!(ticks(&h, i64::MAX, &w), Ok(u64::MAX));
    assert_eq!(ticks(&h, i64::MIN, &w), Ok(0));
    let late = History::new(
        i64::MIN,
        vec![(0, Grade::Thin), (u64::MAX, Grade::Established)],
    )
    .unwrap();
    assert_eq!(ticks(&late, i64::MAX, &w), Ok(1));
    assert_eq!(late.at_start(u64::MAX), Grade::Established);
    assert_eq!(late.at_start(u64::MAX - 1), Grade::Thin);
    let h = History::new(i64::MAX, vec![(0, Grade::Established)]).unwrap();
    assert_eq!(ticks(&h, i64::MIN, &w), Err(GradeError::NegativeAge));
    assert_eq!(
        recall_state(Grade::Established, i64::MAX, u64::MAX, &w),
        Ok(RecallState::Faded)
    );
    assert_eq!(
        recall_state(Grade::Thin, i64::MIN, 0, &w),
        Err(GradeError::NegativeAge)
    );
    let wide = Windows {
        thin_rolloff: u32::MAX,
        disputed_expiry: u32::MAX,
        fade_every: u32::MAX,
        fade_out: u32::MAX,
    };
    let age = i64::from(u32::MAX);
    assert_eq!(
        recall_state(Grade::Thin, age - 1, 0, &wide),
        Ok(RecallState::In)
    );
    assert_eq!(
        recall_state(Grade::Thin, age, 0, &wide),
        Ok(RecallState::RolledOff)
    );
    let h = History::new(0, vec![(0, Grade::Established)]).unwrap();
    assert_eq!(ticks(&h, age, &wide), Ok(1));
    assert_eq!(ticks(&h, age - 1, &wide), Ok(0));
}

#[test]
fn a_history_is_refused_unless_it_starts_at_0_and_ascends() {
    let g = Grade::Established;
    assert_eq!(History::new(0, vec![]), Err(GradeError::BadHistory));
    assert_eq!(History::new(0, vec![(1, g)]), Err(GradeError::BadHistory));
    assert_eq!(
        History::new(0, vec![(0, g), (0, g)]),
        Err(GradeError::BadHistory)
    );
    assert_eq!(
        History::new(0, vec![(0, g), (4, g), (3, g)]),
        Err(GradeError::BadHistory)
    );
    let h = History::new(7, vec![(0, Grade::Thin), (3, g)]).unwrap();
    assert_eq!((h.write(), h.spans()), (7, &[(0, Grade::Thin), (3, g)][..]));
}
