//! The contract's tables against the crate (docs/contracts/place.md):
//! section 1.1's part kinds, section 5.3's bands, "Ablation" and
//! "Conformance"; removal of every rule; and the claim that the draft list
//! reaches only four modes.

// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::BTreeSet;

use common::*;
use pneuma_lattice::modes_of;
use pneuma_place::{
    bands, bands_without, default_place, default_place_without, evidences, is_uncovered,
    is_uncovered_without, is_unmet, is_unmet_without, modes_given, Band, BandError, BandRule,
    Category, CountRule, DefaultPlace, Mode, Open, Part, PartKind, PlaceError, TypeList, TypeRule,
};
use serde_json::Value;

#[test]
fn part_kind_table_is_part_kind_all() {
    let rows = table(&contract(), "Part kind");
    let names: Vec<&str> = rows.iter().map(|r| code(&r[0])).collect();
    let all: Vec<&str> = PartKind::ALL.iter().map(|k| k.name()).collect();
    assert_eq!(names, all);
    for k in PartKind::ALL {
        assert_eq!(PartKind::from_name(k.name()), Some(k));
        let by = if k == PartKind::Attachment {
            "by its declared media type"
        } else {
            "by kind"
        };
        let row = rows.iter().find(|r| code(&r[0]) == k.name()).unwrap();
        assert_eq!(row[2], by, "{}", k.name());
    }
    assert_eq!(PartKind::from_name("image"), None);
}

/// The places a counts case reads, and its open set.
fn count_input(case: &Value) -> (Vec<DefaultPlace>, Open) {
    let input = &case["input"];
    let places = input["places"]
        .as_array()
        .unwrap()
        .iter()
        .map(placed)
        .collect();
    (places, open(&input["open"]))
}

/// Whether removing `part` changes the named case through the seam the
/// Ablation table names.
fn changes(part: &str, seam: &str, case: &Value) -> bool {
    let input = &case["input"];
    if let Some(rule) = TypeRule::ALL.into_iter().find(|r| r.name() == part) {
        assert_eq!(seam, "default_place_without", "{part}");
        let types = types(&input["types"]).unwrap();
        let (parts, open) = (parts(&input["parts"]), open(&input["open"]));
        let base = default_place(&parts, &open, &types);
        return default_place_without(&parts, &open, &types, rule) != Some(base);
    }
    if let Some(rule) = BandRule::ALL.into_iter().find(|r| r.name() == part) {
        assert_eq!(seam, "bands_without", "{part}");
        let (c, parent, siblings) = band_input(input);
        return bands_without(c, parent, &siblings, rule) != bands(c, parent, &siblings);
    }
    let rule = CountRule::ALL
        .into_iter()
        .find(|r| r.name() == part)
        .unwrap_or_else(|| panic!("{part} is no rule"));
    let (places, open) = count_input(case);
    places.iter().any(|p| match seam {
        "is_unmet_without" => is_unmet_without(p, &open, rule) != is_unmet(p, &open),
        "is_uncovered_without" => is_uncovered_without(p, &open, rule) != is_uncovered(p, &open),
        other => panic!("{part}: {other} is no count seam"),
    })
}

#[test]
fn ablation_table_is_the_rules_all() {
    let rows = table(&contract(), "Part");
    let parts: Vec<&str> = rows.iter().map(|r| code(&r[0])).collect();
    let all: Vec<&str> = TypeRule::ALL
        .iter()
        .map(|r| r.name())
        .chain(CountRule::ALL.iter().map(|r| r.name()))
        .chain(BandRule::ALL.iter().map(|r| r.name()))
        .collect();
    assert_eq!(parts, all);
    for (i, row) in rows.iter().enumerate() {
        let part = code(&row[0]);
        let list = if i < TypeRule::ALL.len() {
            "TypeRule::ALL"
        } else if i < TypeRule::ALL.len() + CountRule::ALL.len() {
            "CountRule::ALL"
        } else {
            "BandRule::ALL"
        };
        assert_eq!(code(&row[1]), list, "{part}");
        let case = case_named(code(&row[3]));
        assert!(
            changes(part, code(&row[2]), &case),
            "{part}: {} does not change",
            row[3]
        );
    }
}

/// Foundation 2.5: removing any one rule changes some case.
#[test]
fn removing_any_rule_changes_some_case() {
    let defaults = cases("defaults.json");
    for rule in TypeRule::ALL {
        let changed = defaults
            .iter()
            .filter(|c| c["expect"].get("refused").is_none())
            .any(|c| {
                let input = &c["input"];
                let types = types(&input["types"]).unwrap();
                let (parts, open) = (parts(&input["parts"]), open(&input["open"]));
                default_place_without(&parts, &open, &types, rule)
                    != Some(default_place(&parts, &open, &types))
            });
        assert!(changed, "removing {} changes no case", rule.name());
    }
    let counts = cases("counts.json");
    for rule in CountRule::ALL {
        let changed = counts.iter().any(|c| {
            let (places, open) = count_input(c);
            places.iter().any(|p| {
                is_unmet_without(p, &open, rule) != is_unmet(p, &open)
                    || is_uncovered_without(p, &open, rule) != is_uncovered(p, &open)
            })
        });
        assert!(changed, "removing {} changes no case", rule.name());
    }
    let banded = cases("bands.json");
    for rule in BandRule::ALL {
        let changed = banded.iter().any(|c| {
            let (n, parent, siblings) = band_input(&c["input"]);
            bands_without(n, parent, &siblings, rule) != bands(n, parent, &siblings)
        });
        assert!(changed, "removing {} changes no case", rule.name());
    }
}

/// Section 5.3's table names the bands in `Band`'s order, the result's.
#[test]
fn band_table_is_the_bands() {
    let rows = table(&contract(), "Band");
    let names: Vec<&str> = rows.iter().map(|r| code(&r[0])).collect();
    let mut every = [
        Band::Exclusive,
        Band::RefinementOf(0),
        Band::SameAs(0),
        Band::SameAsParent,
    ];
    every.sort();
    let all: Vec<&str> = every.iter().map(|b| b.name()).collect();
    assert_eq!(names, all);
    assert_eq!(Band::SameAs(3).sibling(), Some(3));
    assert_eq!(Band::RefinementOf(2).sibling(), Some(2));
    assert_eq!(Band::SameAsParent.sibling(), None);
    assert_eq!(Band::Exclusive.sibling(), None);
}

#[test]
fn band_error_table_is_band_error_all() {
    let rows = table(&contract(), "Band error");
    let codes: Vec<&str> = rows.iter().map(|r| code(&r[0])).collect();
    let all: Vec<&str> = BandError::ALL.iter().map(|e| e.code()).collect();
    assert_eq!(codes, all);
    for (row, error) in rows.iter().zip(BandError::ALL) {
        assert_eq!(error.to_string(), error.code());
        let case = case_named(code(&row[2]));
        let (c, parent, siblings) = band_input(&case["input"]);
        assert_eq!(bands(c, parent, &siblings), Err(error), "{}", error.code());
        assert_eq!(case["error"], error.code());
    }
}

#[test]
fn code_table_is_place_error_all() {
    let rows = table(&contract(), "Code");
    let codes: Vec<&str> = rows.iter().map(|r| code(&r[0])).collect();
    let all: Vec<&str> = PlaceError::ALL.iter().map(|e| e.code()).collect();
    assert_eq!(codes, all);
    for (row, error) in rows.iter().zip(PlaceError::ALL) {
        assert_eq!(error.to_string(), error.code());
        let case = case_named(code(&row[2]));
        let bad = types(&case["input"]["types"]).expect_err(code(&row[2]));
        assert!(bad.iter().any(|b| b.error == error), "{}", error.code());
    }
}

/// The open set design 8 allows: a trio opens only after its three pairs.
// A test builds open sets other than Open::none() (section 7).
#[allow(clippy::disallowed_methods)]
fn with_prerequisites(opened: &[u8]) -> Open {
    let mut blocks: BTreeSet<u8> = opened.iter().copied().collect();
    for &t in opened.iter().filter(|&&b| b >= 19) {
        let trio = modes_of(t);
        blocks.extend((7..19).filter(|&p| modes_of(p).iter().all(|m| trio.contains(m))));
    }
    Open::new(blocks.into_iter().filter_map(Category::block))
}

/// "Claims": under the place set's list, no part gives Motion or
/// Measurements, and with design 8's prerequisite every default over every
/// open set evidences exactly the modes its parts give, in eleven blocks.
#[test]
fn the_draft_reaches_only_four_modes() {
    let lists = place_sets_lists()
        .into_iter()
        .map(|(m, e)| (m, e.into_iter().collect::<Vec<_>>()))
        .collect();
    let types = TypeList::new(&lists).unwrap();
    let gives = |m: Mode| -> Part {
        let (kind, media) = match m {
            Mode::Text => (PartKind::Text, None),
            Mode::Images => (PartKind::Attachment, Some("image/png")),
            Mode::Sound => (PartKind::Attachment, Some("audio/ogg")),
            _ => (PartKind::ToolUse, None),
        };
        Part {
            kind,
            media_type: media.map(str::to_string),
        }
    };
    let four = [Mode::Text, Mode::Images, Mode::Sound, Mode::Actions];
    let mut reached = BTreeSet::new();
    for mask in 1u8..16 {
        let modes: Vec<Mode> = (0..4)
            .filter(|i| mask & (1 << i) != 0)
            .map(|i| four[i])
            .collect();
        let parts: Vec<Part> = modes.iter().map(|&m| gives(m)).collect();
        let holding: Vec<u8> = (7..27)
            .filter(|&b| modes.iter().all(|m| modes_of(b).contains(m)))
            .collect();
        for sub in 0u32..(1 << holding.len()) {
            let opened: Vec<u8> = holding
                .iter()
                .enumerate()
                .filter(|(i, _)| sub & (1 << i) != 0)
                .map(|(_, &b)| b)
                .collect();
            let d = default_place(&parts, &with_prerequisites(&opened), &types);
            let got: Vec<Mode> = Mode::ALL
                .into_iter()
                .filter(|&m| evidences(&d, m))
                .collect();
            let mut want = modes.clone();
            want.sort();
            assert_eq!(got, want, "{modes:?} under {opened:?}");
            reached.insert(d.place.category().top_block());
        }
    }
    let want: BTreeSet<u8> = [1, 2, 3, 6, 7, 8, 11, 12, 15, 19, 20].into();
    assert_eq!(reached, want);
    for kind in PartKind::ALL {
        for media in [
            None,
            Some("image/png"),
            Some("audio/x"),
            Some("application/gpx+xml"),
            Some("text/csv"),
        ] {
            let part = Part {
                kind,
                media_type: media.map(str::to_string),
            };
            let given = modes_given(&[part], &types);
            assert!(
                !given.contains(&Mode::Motion) && !given.contains(&Mode::Measurements),
                "{kind:?} {media:?}"
            );
        }
    }
}
