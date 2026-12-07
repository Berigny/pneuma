//! Every case of `spikes/vectors/place/` through the crate, each `without`
//! outcome included (docs/contracts/place.md).

mod common;

use std::collections::BTreeSet;

use common::*;
use pneuma_place::{
    bands, bands_without, default_place, default_place_without, evidences, is_uncovered,
    is_uncovered_without, is_unmet, is_unmet_without, modes_given, uncovered, uncovered_without,
    unmet_pairs, unmet_pairs_without, BandError, BandRule, CountRule, Cover, Mode, TypeList,
    TypeRule,
};
use serde_json::{json, Value};

#[test]
fn every_default_case() {
    let all = cases("defaults.json");
    assert_eq!(all.len(), 274);
    for case in &all {
        let n = name(case);
        let input = &case["input"];
        let expect = &case["expect"];
        let types = types(&input["types"]);
        if let Some(refused) = expect.get("refused") {
            let bad = types.expect_err(n);
            assert_eq!(&refused_json(&bad), refused, "{n}");
            continue;
        }
        let types = types.unwrap_or_else(|b| panic!("{n}: {b:?}"));
        let parts = parts(&input["parts"]);
        let open = open(&input["open"]);
        let got = default_place(&parts, &open, &types);
        let want = json!({"place": expect["place"], "also": expect["also"]});
        assert_eq!(placed_json(&got), want, "{n}");
        let without = expect
            .get("without")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        for key in without.keys() {
            assert!(
                TypeRule::ALL.iter().any(|r| r.name() == key),
                "{n}: {key} is no type rule"
            );
        }
        for rule in TypeRule::ALL {
            let got = default_place_without(&parts, &open, &types, rule);
            let got = got.as_ref().map_or(Value::Null, placed_json);
            let want = without.get(rule.name()).cloned().unwrap_or(want.clone());
            assert_eq!(got, want, "{n} without {}", rule.name());
        }
    }
}

#[test]
fn every_evidence_case() {
    let all = cases("evidences.json");
    assert_eq!(all.len(), 38);
    for case in &all {
        let n = name(case);
        let p = placed(&case["input"]);
        let got: Vec<&str> = Mode::ALL
            .into_iter()
            .filter(|&m| evidences(&p, m))
            .map(Mode::name)
            .collect();
        assert_eq!(Value::from(got), case["expect"]["modes"], "{n}");
    }
}

/// A counts case's four outputs, with every rule or with one left out.
fn counted(
    places: &[pneuma_place::DefaultPlace],
    open: &pneuma_place::Open,
    rule: Option<CountRule>,
) -> Value {
    let flags = |f: &dyn Fn(&pneuma_place::DefaultPlace) -> bool| -> Vec<bool> {
        places.iter().map(f).collect()
    };
    match rule {
        None => json!({
            "unmet": flags(&|p| is_unmet(p, open)),
            "uncovered": flags(&|p| is_uncovered(p, open)),
            "unmet_pair_count": unmet_pairs(places, open).to_string(),
            "uncovered_count": uncovered(places, open).to_string(),
        }),
        Some(r) => json!({
            "unmet": flags(&|p| is_unmet_without(p, open, r)),
            "uncovered": flags(&|p| is_uncovered_without(p, open, r)),
            "unmet_pair_count": unmet_pairs_without(places, open, r).to_string(),
            "uncovered_count": uncovered_without(places, open, r).to_string(),
        }),
    }
}

#[test]
fn every_count_case() {
    let all = cases("counts.json");
    assert_eq!(all.len(), 43);
    for case in &all {
        let n = name(case);
        let input = &case["input"];
        let places: Vec<_> = input["places"]
            .as_array()
            .expect("places")
            .iter()
            .map(placed)
            .collect();
        let open = open(&input["open"]);
        let mut expect = case["expect"].clone();
        let without = expect
            .as_object_mut()
            .and_then(|o| o.remove("without"))
            .and_then(|w| w.as_object().cloned())
            .unwrap_or_default();
        assert_eq!(counted(&places, &open, None), expect, "{n}");
        for key in without.keys() {
            assert!(
                CountRule::ALL.iter().any(|r| r.name() == key),
                "{n}: {key} is no count rule"
            );
        }
        for rule in CountRule::ALL {
            let want = without.get(rule.name()).unwrap_or(&expect);
            assert_eq!(
                &counted(&places, &open, Some(rule)),
                want,
                "{n} without {}",
                rule.name()
            );
        }
    }
}

/// A bands case's outcome as the vectors write it: the bands, or the
/// refusal's code.
fn band_outcome(result: Result<Vec<pneuma_place::Band>, BandError>) -> Value {
    match result {
        Ok(b) => bands_json(&b),
        Err(e) => Value::from(e.code()),
    }
}

/// The record ids of a list, as a set, checking that none repeats.
fn record_set(v: &Value) -> BTreeSet<&str> {
    let list = v.as_array().expect("record ids");
    let set: BTreeSet<&str> = list.iter().map(|r| r.as_str().expect("an id")).collect();
    assert_eq!(set.len(), list.len(), "a record set repeats a record");
    set
}

/// Section 5.1 from record sets: the counts are the sets' sizes and what
/// each shares with the candidate's.
fn covers_from_records(records: &Value) -> (u64, Cover, Vec<Cover>) {
    let n = |count: usize| u64::try_from(count).expect("a count within u64");
    let candidate = record_set(&records["candidate"]);
    let cover_of = |v: &Value| {
        let set = record_set(v);
        Cover {
            size: n(set.len()),
            shared_with_c: n(set.intersection(&candidate).count()),
        }
    };
    let siblings = records["siblings"]
        .as_array()
        .expect("siblings' records")
        .iter()
        .map(cover_of)
        .collect();
    (n(candidate.len()), cover_of(&records["parent"]), siblings)
}

#[test]
fn every_band_case() {
    let all = cases("bands.json");
    assert_eq!(all.len(), 69);
    let mut from_records = 0;
    for case in &all {
        let n = name(case);
        let input = &case["input"];
        let (c, parent, siblings) = band_input(input);
        if let Some(records) = input.get("records") {
            assert_eq!(
                covers_from_records(records),
                (c, parent, siblings.clone()),
                "{n}"
            );
            from_records += 1;
        }
        let got = band_outcome(bands(c, parent, &siblings));
        if let Some(code) = case.get("error") {
            assert_eq!(&got, code, "{n}");
            for rule in BandRule::ALL {
                let other = band_outcome(bands_without(c, parent, &siblings, rule));
                assert_eq!(&other, code, "{n} without {}", rule.name());
            }
            continue;
        }
        let mut expect = case["expect"].clone();
        let without = expect
            .as_object_mut()
            .and_then(|o| o.remove("without"))
            .and_then(|w| w.as_object().cloned())
            .unwrap_or_default();
        assert_eq!(got, expect, "{n}");
        for key in without.keys() {
            assert!(
                BandRule::ALL.iter().any(|r| r.name() == key),
                "{n}: {key} is no band rule"
            );
        }
        for rule in BandRule::ALL {
            let want = without.get(rule.name()).unwrap_or(&expect);
            let other = band_outcome(bands_without(c, parent, &siblings, rule));
            assert_eq!(&other, want, "{n} without {}", rule.name());
        }
    }
    assert_eq!(from_records, 3, "the \"same as\" pair's cases");
}

/// Foundation 5.4: the "same as" pair, two synthetic record sets that
/// cover each other at 4/5 or more, holds "same as" and nothing else,
/// whichever is the candidate.
#[test]
fn the_same_as_pair() {
    for n in ["P41-bills-beside-invoices", "P41-invoices-beside-bills"] {
        let case = case_named(n);
        let (c, parent, siblings) = covers_from_records(&case["input"]["records"]);
        let got = bands(c, parent, &siblings).unwrap();
        assert_eq!(got.len(), 1, "{n}: {got:?}");
        let i = got[0].sibling().expect("a sibling's band");
        assert_eq!(got[0], pneuma_place::Band::SameAs(i), "{n}");
        let x = siblings[i];
        // Each covers 4/5 or more of the other.
        assert!(5 * x.shared_with_c >= 4 * c && 5 * x.shared_with_c >= 4 * x.size);
    }
}

/// Reading 21: the vectors' draft list is the place set's, so a change to
/// the set fails here until the vectors are rebuilt from it.
#[test]
fn the_draft_is_the_place_sets_list() {
    let draft = lists(&case_named("P1-text")["input"]["types"]);
    let as_sets: std::collections::BTreeMap<Mode, BTreeSet<String>> = draft
        .into_iter()
        .map(|(m, entries)| (m, entries.into_iter().collect()))
        .collect();
    assert_eq!(as_sets, place_sets_lists());
    // Every case that names the draft names the same list.
    let first = &case_named("P1-text")["input"]["types"];
    let synthetic = &case_named("P10-gpx")["input"]["types"];
    for case in cases("defaults.json") {
        let t = &case["input"]["types"];
        let n = name(&case);
        if n.starts_with("P10-") || n.starts_with("P7-") || n.starts_with("P8-") {
            assert_eq!(t, synthetic, "{n}");
        } else if !n.starts_with("P11-") && !n.starts_with("P6-empty-list") {
            assert_eq!(t, first, "{n}");
        }
    }
}

#[test]
fn the_draft_gives_each_entry_its_mode() {
    let lists = place_sets_lists()
        .into_iter()
        .map(|(m, entries)| (m, entries.into_iter().collect::<Vec<_>>()))
        .collect();
    let types = TypeList::new(&lists).expect("the place set's list");
    let case = |n: &str| case_named(n)["input"]["parts"].clone();
    for (n, mode) in [
        ("P1-text", Mode::Text),
        ("P1-tool-use", Mode::Actions),
        ("P1-tool-result", Mode::Actions),
        ("P1-image", Mode::Images),
        ("P1-audio", Mode::Sound),
    ] {
        let parts = parts(&case(n));
        assert_eq!(modes_given(&parts, &types), [mode], "{n}");
        assert_eq!(types.mode_of(&parts[0]), Some(mode), "{n}");
    }
    for n in ["P3-pdf-alone", "P3-no-media-type", "P4-type-prefix"] {
        assert_eq!(types.mode_of(&parts(&case(n))[0]), None, "{n}");
    }
}

#[test]
fn list_names_round_trip() {
    for mode in Mode::ALL {
        let name = TypeList::list_name(mode);
        assert_eq!(TypeList::list_mode(&name), Some(mode));
    }
    assert_eq!(
        TypeList::list_name(Mode::Measurements),
        "measurements_parts"
    );
    assert_eq!(TypeList::list_mode("text"), None);
    assert_eq!(TypeList::list_mode("Text_parts"), None);
}
