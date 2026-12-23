//! What a record still needs for a named grade (`docs/contracts/grades.md`,
//! section 11; E57-T03), a candidate outside every tool result:
//!
//! - `needs.json`: every case through the crate (N1 to N8), the two cases
//!   the ticket names among them;
//! - the items it gives are the fewest a search finds, over every count
//!   from 0 to 7 of the four and every counted grade as the target: they
//!   are enough however the items of either half are split, and one fewer
//!   of any part never is;
//! - asking changes no count and no grade, over the same counts and all
//!   five grades as the target, and at the ends of the count's width;
//! - section 11.2's table against `Need::ALL`, `Need::takes` and
//!   `Item::persons_act`, and `Level::floor` against the bands;
//! - no other Rust file under `crates/` or `spikes/` names it, so no tool
//!   result, rule or order can carry it.

// Reads the vector file, the contract and the repository's Rust sources
// from disk, which the library never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

mod common;

use std::path::Path;

use common::{cases, code, contract, count, grade, name, root, table};
use pneuma_grade::{
    counted_grade, display, final_grade, levels, needs, product, Counts, Grade, GradeError, Item,
    Level, Need, Needs, Standing,
};
use proptest::prelude::*;
use serde_json::{json, Map, Value};

/// The grades a count gives, lowest first.
const COUNTED: [Grade; 4] = [
    Grade::Collapsed,
    Grade::Thin,
    Grade::Established,
    Grade::Durable,
];

fn counts_of(intact: u32, linked: u32, constraint: u32, adaptation: u32) -> Counts {
    Counts {
        intact,
        linked,
        constraint,
        adaptation,
    }
}

/// Every count from 0 to 7 of the four.
fn small_counts() -> Vec<Counts> {
    let mut out = Vec::new();
    for intact in 0..8 {
        for linked in 0..8 {
            for constraint in 0..8 {
                for adaptation in 0..8 {
                    out.push(counts_of(intact, linked, constraint, adaptation));
                }
            }
        }
    }
    out
}

fn grade_of(c: &Counts) -> Grade {
    counted_grade(&levels(c))
}

/// The counts with more items: `more` in the order intact, linked,
/// constraint, adaptation.
fn with(c: &Counts, more: [u32; 4]) -> Counts {
    counts_of(
        c.intact.checked_add(more[0]).unwrap(),
        c.linked.checked_add(more[1]).unwrap(),
        c.constraint.checked_add(more[2]).unwrap(),
        c.adaptation.checked_add(more[3]).unwrap(),
    )
}

/// The counts once what `n` names is added, `to_constraint` of the items
/// of either half going to constraint and the rest to adaptation.
fn filled(c: &Counts, n: &Needs, to_constraint: u32) -> Counts {
    assert!(to_constraint <= n.either);
    with(
        c,
        [
            n.intact,
            n.linked,
            n.constraint + to_constraint,
            n.adaptation + n.either - to_constraint,
        ],
    )
}

fn names(items: &[Item]) -> Vec<&'static str> {
    items.iter().map(|i| i.name()).collect()
}

/// The kinds that fill each need and, of those, the ones only the person's
/// later acts give, as `N8-kinds` writes them.
fn kinds_json() -> Value {
    let mut kinds = Map::new();
    let mut persons = Map::new();
    for need in Need::ALL {
        let takes: Vec<Item> = Item::ALL.into_iter().filter(|i| need.takes(*i)).collect();
        let acts: Vec<Item> = takes.iter().copied().filter(|i| i.persons_act()).collect();
        kinds.insert(need.name().into(), json!(names(&takes)));
        persons.insert(need.name().into(), json!(names(&acts)));
    }
    json!({"kinds": kinds, "persons_acts": persons})
}

#[test]
fn n1_to_n8_every_needs_case_holds() {
    let all = cases("needs.json");
    assert_eq!(all.len(), 158);
    for case in &all {
        let n = name(case);
        let input = &case["input"];
        if let Some(listed) = input.get("needs") {
            let ours: Vec<&str> = Need::ALL.iter().map(|need| need.name()).collect();
            assert_eq!(listed, &json!(ours), "{n}");
            assert_eq!(case["expect"], kinds_json(), "{n}");
            continue;
        }
        let c = counts_of(
            count(&input["counts"]["intact"]),
            count(&input["counts"]["linked"]),
            count(&input["counts"]["constraint"]),
            count(&input["counts"]["adaptation"]),
        );
        match needs(&c, grade(&input["target"])) {
            Err(e) => {
                assert_eq!(case.get("error"), Some(&json!(e.code())), "{n}");
                assert!(case.get("expect").is_none(), "{n}");
            }
            Ok(got) => {
                let more: Map<String, Value> = Need::ALL
                    .iter()
                    .map(|need| (need.name().to_string(), json!(got.of(*need).to_string())))
                    .collect();
                let ours = json!({
                    "grade": grade_of(&c).name(),
                    "more_counts": more,
                    "total_count": got.total().to_string(),
                    "persons_acts": names(&got.persons_acts()),
                    "reached": grade_of(&filled(&c, &got, got.either)).name(),
                });
                assert_eq!(case.get("expect"), Some(&ours), "{n}");
                assert!(case.get("error").is_none(), "{n}");
            }
        }
    }
}

#[test]
fn the_two_cases_the_ticket_names_hold_under_the_contract() {
    // A prompt graded as a reply is, with no transcript copy: its six
    // checks, its three links, no constraint item, its setting and the
    // next prompt. One constraint item takes it out of Collapsed.
    let prompt = counts_of(6, 3, 0, 2);
    assert_eq!(grade_of(&prompt), Grade::Collapsed);
    let n = needs(&prompt, Grade::Thin).unwrap();
    assert_eq!(
        n,
        Needs {
            constraint: 1,
            ..Needs::default()
        }
    );
    assert_eq!(n.total(), 1);
    assert_eq!(
        n.kinds(),
        [Item::Witness, Item::QuotedCitation, Item::QuoteConstraint]
    );
    assert!(n.persons_acts().is_empty());
    assert!(grade_of(&filled(&prompt, &n, 0)) >= Grade::Thin);

    // A reply with 3 linked items, 1 constraint item and 2 adaptation
    // items: 3 more linked items, and 3 more of either half, for Durable.
    let reply = counts_of(6, 3, 1, 2);
    assert_eq!(grade_of(&reply), Grade::Established);
    let n = needs(&reply, Grade::Durable).unwrap();
    assert_eq!(
        n,
        Needs {
            linked: 3,
            either: 3,
            ..Needs::default()
        }
    );
    assert_eq!(n.total(), 6);
    assert_eq!(
        n.persons_acts(),
        [Item::NextPrompt, Item::Copy, Item::Reuse]
    );
    for to_constraint in 0..=3 {
        assert_eq!(grade_of(&filled(&reply, &n, to_constraint)), Grade::Durable);
    }
}

/// The fewest more items, of any kinds, with which the count gives
/// `target` or better: every number of items of each count from 0 to 6 is
/// tried, with no code of `needs`.
fn fewest_by_search(c: &Counts, target: Grade) -> u32 {
    let mut best = u32::MAX;
    for intact in 0..=6 {
        for linked in 0..=6 {
            for constraint in 0..=6 {
                for adaptation in 0..=6 {
                    let total = intact + linked + constraint + adaptation;
                    if total < best
                        && grade_of(&with(c, [intact, linked, constraint, adaptation])) >= target
                    {
                        best = total;
                    }
                }
            }
        }
    }
    best
}

#[test]
fn the_items_it_gives_are_the_fewest_a_search_finds() {
    for c in small_counts() {
        let now = grade_of(&c);
        let mut last = 0;
        for target in COUNTED {
            let n = needs(&c, target).unwrap();
            let total = n.total();
            assert_eq!(total, fewest_by_search(&c, target), "{c:?} to {target:?}");
            // A record already at the target needs nothing, and only such
            // a record.
            assert_eq!(total == 0, now >= target, "{c:?} to {target:?}");
            // A higher target never takes fewer items.
            assert!(total >= last, "{c:?} to {target:?}");
            last = total;
            // Enough, however the items of either half are split.
            for to_constraint in 0..=n.either {
                let reached = grade_of(&filled(&c, &n, to_constraint));
                assert!(reached >= target, "{c:?} with {n:?} is {reached:?}");
            }
            // One fewer of any part is never enough.
            for need in Need::ALL {
                if n.of(need) == 0 {
                    continue;
                }
                let mut fewer = n;
                match need {
                    Need::Intact => fewer.intact -= 1,
                    Need::Linked => fewer.linked -= 1,
                    Need::Constraint => fewer.constraint -= 1,
                    Need::Adaptation => fewer.adaptation -= 1,
                    Need::Either => fewer.either -= 1,
                }
                for to_constraint in 0..=fewer.either {
                    let reached = grade_of(&filled(&c, &fewer, to_constraint));
                    assert!(reached < target, "{c:?} with {fewer:?} is {reached:?}");
                }
            }
        }
    }
}

/// Everything the crate derives from a record's counts and standing.
#[derive(Debug, PartialEq)]
struct Derived {
    counts: Counts,
    product: String,
    score: u16,
    counted: Grade,
    /// The final grade, or its refusal, under each of the eight standings.
    finals: Vec<Result<Grade, GradeError>>,
}

fn everything(c: &Counts) -> Derived {
    let l = levels(c);
    let counted = counted_grade(&l);
    let mut finals = Vec::new();
    for cap in [false, true] {
        for demoted in [false, true] {
            for disputed in [false, true] {
                let standing = Standing {
                    cap,
                    demoted,
                    disputed,
                };
                finals.push(final_grade(counted, &standing).map(|g| g.grade));
            }
        }
    }
    Derived {
        counts: *c,
        product: product(&l).to_string(),
        score: display::score(&l),
        counted,
        finals,
    }
}

#[test]
fn asking_what_a_record_needs_changes_no_count_and_no_grade() {
    for c in small_counts() {
        let before = everything(&c);
        for target in Grade::ALL {
            let first = needs(&c, target);
            // Disputed is no count's grade, and the refusal changes nothing
            // either.
            assert_eq!(first.is_err(), target == Grade::Disputed);
            assert_eq!(everything(&c), before, "{c:?} after {target:?}");
            // Asked again, the same answer: it keeps nothing between calls.
            assert_eq!(needs(&c, target), first, "{c:?} to {target:?}");
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    /// At any counts, the ends of the 32-bit width among them: each part
    /// is within its bound, nothing read is changed, and the items given
    /// reach the target.
    #[test]
    fn at_any_width_the_parts_are_bounded_and_enough(
        values in proptest::array::uniform4(prop_oneof![0u32..10, (u32::MAX - 9)..=u32::MAX, any::<u32>()]),
        target in proptest::sample::select(COUNTED.to_vec()),
    ) {
        let c = counts_of(values[0], values[1], values[2], values[3]);
        let before = everything(&c);
        let n = needs(&c, target).unwrap();
        prop_assert_eq!(everything(&c), before);
        prop_assert!(n.intact <= 6 && n.linked <= 6 && n.constraint <= 1 && n.adaptation <= 1 && n.either <= 4);
        prop_assert!(n.total() <= 18);
        prop_assert_eq!(n.total() == 0, grade_of(&c) >= target);
        for to_constraint in 0..=n.either {
            prop_assert!(grade_of(&filled(&c, &n, to_constraint)) >= target);
        }
    }
}

#[test]
fn a_target_of_disputed_is_refused_at_any_counts() {
    for c in [
        counts_of(0, 0, 0, 0),
        counts_of(6, 3, 1, 2),
        counts_of(u32::MAX, u32::MAX, u32::MAX, u32::MAX),
    ] {
        assert_eq!(needs(&c, Grade::Disputed), Err(GradeError::NotCounted));
    }
}

#[test]
fn a_levels_floor_is_its_bands_lowest_count() {
    assert_eq!(Level::ALL.map(Level::floor), [0, 1, 3, 6]);
    for l in Level::ALL {
        let floor = u64::from(l.floor());
        assert_eq!(Level::from_count(floor), l);
        if floor > 0 {
            assert!(Level::from_count(floor - 1) < l);
        }
    }
}

#[test]
fn section_11_2_lists_each_need_with_the_kinds_that_fill_it() {
    let spans = |cell: &str| -> Vec<String> {
        cell.split('`')
            .skip(1)
            .step_by(2)
            .map(str::to_string)
            .collect()
    };
    let rows = table(&contract(), "Need");
    assert_eq!(rows.len(), Need::ALL.len());
    for (row, need) in rows.iter().zip(Need::ALL) {
        assert_eq!(code(&row[0]), need.name());
        let takes: Vec<Item> = Item::ALL.into_iter().filter(|i| need.takes(*i)).collect();
        assert_eq!(spans(&row[1]), names(&takes), "{}", need.name());
        let acts: Vec<Item> = takes.iter().copied().filter(|i| i.persons_act()).collect();
        assert_eq!(spans(&row[2]), names(&acts), "{}", need.name());
        if acts.is_empty() {
            assert_eq!(row[2], "none", "{}", need.name());
        }
    }
    // Each kind fills the need of its own count, and a kind of either half
    // fills `either` too; the person's acts are adaptation kinds.
    for i in Item::ALL {
        let fills: Vec<Need> = Need::ALL.into_iter().filter(|n| n.takes(i)).collect();
        let own = Need::ALL[..4]
            .iter()
            .copied()
            .find(|n| n.name() == i.factor().name())
            .unwrap();
        let half = matches!(own, Need::Constraint | Need::Adaptation);
        let want = if half {
            vec![own, Need::Either]
        } else {
            vec![own]
        };
        assert_eq!(fills, want, "{}", i.name());
        assert!(!i.persons_act() || own == Need::Adaptation, "{}", i.name());
    }
}

/// Each `file:line` where a Rust source names what a record still needs
/// through this crate: a path or a `use` of `pneuma_grade` that reaches
/// `needs`, `Needs` or `Need`, takes everything with `*`, or renames the
/// crate.
fn readers(files: &[(String, String)]) -> Vec<String> {
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut found = Vec::new();
    for (file, text) in files {
        for (at, _) in text.match_indices("pneuma_grade") {
            let rest = &text[at..];
            let statement = &rest[..rest.find(';').unwrap_or(rest.len())];
            let mut reads = statement.contains('*') || statement.starts_with("pneuma_grade as ");
            for wanted in ["needs", "Needs", "Need"] {
                for (i, _) in statement.match_indices(wanted) {
                    let before = statement[..i].chars().next_back();
                    let after = statement[i + wanted.len()..].chars().next();
                    reads |= !before.is_some_and(word) && !after.is_some_and(word);
                }
            }
            if reads {
                let line = text[..at].matches('\n').count() + 1;
                found.push(format!("{file}:{line}"));
            }
        }
    }
    found
}

/// Every Rust file under `dir`, by path from the repository's root, but for
/// build folders.
fn rust_files(dir: &Path, out: &mut Vec<(String, String)>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            if path.file_name().unwrap() != "target" {
                rust_files(&path, out);
            }
        } else if path.extension().is_some_and(|e| e == "rs") {
            let file = path.strip_prefix(root()).unwrap().to_str().unwrap();
            out.push((
                file.replace('\\', "/"),
                std::fs::read_to_string(&path).unwrap(),
            ));
        }
    }
}

#[test]
fn no_other_rust_file_reads_what_a_record_needs() {
    // It explains only (section 11.3): until the owner's decision says
    // otherwise, no crate, tool result or spike may carry it. This file is
    // its one reader, and is left out.
    let mut files = Vec::new();
    for dir in ["crates", "spikes"] {
        rust_files(&root().join(dir), &mut files);
    }
    let own = "crates/pneuma-grade/tests/needs.rs";
    assert!(files.iter().any(|(file, _)| file == own));
    files.retain(|(file, _)| file != own);
    assert!(files.len() > 100, "only {} Rust files found", files.len());
    assert_eq!(readers(&files), Vec::<String>::new());
}

#[test]
fn the_scan_for_readers_finds_planted_ones() {
    let planted = [
        (
            "a.rs".to_string(),
            "use pneuma_grade::{levels, Counts};\nlet x = pneuma_grade::needs(&c, g);\n"
                .to_string(),
        ),
        (
            "b.rs".to_string(),
            "use pneuma_grade::{\n    levels,\n    Needs,\n};\nfn needs() {}\n".to_string(),
        ),
        ("c.rs".to_string(), "use pneuma_grade::*;\n".to_string()),
        ("d.rs".to_string(), "use pneuma_grade as g;\n".to_string()),
        (
            "e.rs".to_string(),
            "use pneuma_grade::Needed;\n// a store needs its key\nfn needs() {}\n".to_string(),
        ),
    ];
    assert_eq!(readers(&planted), ["a.rs:2", "b.rs:1", "c.rs:1", "d.rs:1"]);
}
