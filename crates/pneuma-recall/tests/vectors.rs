//! Every case of `spikes/vectors/recall/` through the crate
//! (docs/contracts/recall.md, "Cases").

// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::BTreeSet;

use common::{candidate, cases, dec, id, item, key, name, parts, strings, text};
use pneuma_match::Form;
use pneuma_profile::{Period, Seq};
use pneuma_recall::{
    answer, record_terms, use_fact, Caller, ExactIndex, Hit, MemTexts, Query, RecallError, Scope,
    Search, TermId,
};
use serde_json::Value;

#[test]
fn terms_and_ids() {
    let all = cases("terms.json");
    assert_eq!(all.len(), 8);
    for case in all {
        let k = key(case["input"]["key_hex"].as_str().unwrap());
        let ps = parts(&case["input"]["parts"]);
        let borrowed: Vec<(Form, &str)> = ps.iter().map(|(f, t)| (*f, t.as_str())).collect();
        let e = &case["expect"];
        assert_eq!(
            pneuma_match::text_view(&borrowed),
            text(&e["view"]),
            "{}",
            name(&case)
        );
        let ts = record_terms(&borrowed);
        assert_eq!(ts, strings(&e["terms"]), "{}", name(&case));
        let ids: Vec<String> = ts.iter().map(|t| TermId::of(&k, t).to_hex()).collect();
        assert_eq!(ids, strings(&e["ids"]), "{}", name(&case));
    }
}

/// The index of an index case's items, or the error applying them gave.
fn build(case: &Value) -> Result<ExactIndex, RecallError> {
    let k = key(case["input"]["key_hex"].as_str().unwrap());
    let mut texts = MemTexts::new();
    let items: Vec<_> = case["input"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| item(i, &mut texts))
        .collect();
    let mut ix = ExactIndex::new(&k);
    for i in &items {
        ix.apply(i, &texts)?;
    }
    Ok(ix)
}

fn joined(lines: &Value) -> Vec<u8> {
    strings(lines)
        .iter()
        .flat_map(|l| format!("{l}\n").into_bytes())
        .collect()
}

#[test]
fn index_bytes_and_lookups() {
    let all = cases("index.json");
    assert_eq!(all.len(), 8);
    for case in all {
        let n = name(&case);
        if let Some(code) = case.get("error") {
            let err = build(&case).expect_err(n);
            assert_eq!(err.code(), code.as_str().unwrap(), "{n}");
            continue;
        }
        let ix = build(&case).unwrap();
        let before = ix.bytes();
        assert_eq!(
            String::from_utf8(before.clone()).unwrap(),
            String::from_utf8(joined(&case["expect"]["lines"])).unwrap(),
            "{n}"
        );
        // The form it is saved in (section 2.3a).
        assert_eq!(
            String::from_utf8(ix.saved()).unwrap(),
            String::from_utf8(joined(&case["expect"]["saved"])).unwrap(),
            "{n}"
        );
        let Some(lookups) = case["input"].get("lookups") else {
            continue;
        };
        for (l, want) in lookups
            .as_array()
            .unwrap()
            .iter()
            .zip(case["expect"]["lookups"].as_array().unwrap())
        {
            let scope = Scope {
                client: l["client"].as_str().unwrap().to_string(),
                scope: l["scope"].as_str().unwrap().to_string(),
            };
            let mut distinct: Vec<String> = Vec::new();
            for t in pneuma_recall::terms(l["text"].as_str().unwrap()) {
                if !distinct.contains(&t) {
                    distinct.push(t);
                }
            }
            let want = want["terms"].as_array().unwrap();
            assert_eq!(distinct.len(), want.len(), "{n}");
            for (t, w) in distinct.iter().zip(want) {
                assert_eq!(t, w["term"].as_str().unwrap(), "{n}");
                let got = ix
                    .lookup(&scope, &ix.term_id(t))
                    .map(|ids| ids.iter().map(|i| i.as_str().to_string()).collect());
                let expect = (!w["records"].is_null()).then(|| strings(&w["records"]));
                assert_eq!(got, expect, "{n}: {t}");
            }
        }
        assert_eq!(ix.bytes(), before, "{n}: a lookup changes nothing");
    }
}

#[test]
fn refusals() {
    let all = cases("refusals.json");
    assert_eq!(all.len(), 11);
    for case in all {
        let input = &case["input"];
        let q = Query {
            text: String::new(),
            place: None,
            includes: None,
            cites: input.get("cites").map(|c| c.as_str().unwrap().to_string()),
            // A limit past u32 is never written; "21" is the largest.
            limit: u32::try_from(dec(&input["limit"])).unwrap(),
        };
        let got: Vec<&str> = q.refusals().iter().map(|r| r.code()).collect();
        assert_eq!(got, strings(&case["expect"]["refused"]), "{}", name(&case));
    }
}

fn opt(v: &Value, member: &str) -> Option<String> {
    v.get(member).map(|x| x.as_str().unwrap().to_string())
}

/// The answer to a query case through `answer`.
pub fn run(case: &Value) -> pneuma_recall::Answer {
    let input = &case["input"];
    let q = Query {
        text: String::new(),
        place: opt(input, "place"),
        includes: opt(input, "includes"),
        cites: opt(input, "cites"),
        limit: u32::try_from(dec(&input["limit"])).unwrap(),
    };
    let s = Search {
        read: Seq(dec(&input["read"])),
        now: Period(i64::try_from(dec(&input["now"])).unwrap()),
        place: q.place.clone(),
        includes: q.includes.clone(),
        filter: q.filter(),
        limit: q.limit,
        of: usize::try_from(dec(&input["of"])).unwrap(),
        unknown: usize::try_from(dec(&input["unknown"])).unwrap(),
    };
    let cands: Vec<_> = input["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .map(candidate)
        .collect();
    let fails: BTreeSet<String> = strings(&input["fails"]).into_iter().collect();
    let shipped = pneuma_decide::shipped().unwrap();
    answer(
        shipped,
        &s,
        &cands,
        &mut |r| Ok(!fails.contains(r.as_str())),
    )
    .unwrap()
}

#[test]
fn queries() {
    let all = cases("queries.json");
    assert_eq!(all.len(), 28);
    for case in all {
        let n = name(&case);
        let a = run(&case);
        let e = &case["expect"];
        let hits: Vec<(String, Vec<String>)> = e["hits"]
            .as_array()
            .unwrap()
            .iter()
            .map(|h| {
                (
                    h["record"].as_str().unwrap().to_string(),
                    strings(&h["why"]),
                )
            })
            .collect();
        let got: Vec<(String, Vec<String>)> = a
            .hits
            .iter()
            .map(|h: &Hit| {
                (
                    h.record.as_str().to_string(),
                    h.why.iter().map(|w| w.text()).collect(),
                )
            })
            .collect();
        assert_eq!(got, hits, "{n}");
        assert_eq!(
            a.abstain.map(|r| r.name()),
            e["abstain"].as_str(),
            "{n}: abstain"
        );
        assert_eq!(
            a.why_not.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            strings(&e["why_not"]),
            "{n}: why_not"
        );
        assert_eq!(a.unknown as u64, dec(&e["unknown"]), "{n}");
        assert_eq!(
            a.checked
                .iter()
                .map(|r| r.as_str().to_string())
                .collect::<Vec<_>>(),
            strings(&e["checked"]),
            "{n}: checked"
        );
    }
}

#[test]
fn use_facts() {
    let all = cases("use.json");
    assert_eq!(all.len(), 5);
    for case in all {
        let n = name(&case);
        let input = &case["input"];
        let c = &input["caller"];
        let caller = Caller {
            client: c["client"].as_str().unwrap().to_string(),
            scope: c["scope"].as_str().unwrap().to_string(),
            session: c["session"].as_str().unwrap().to_string(),
        };
        let now = pneuma_evidence::time::parse(input["now"].as_str().unwrap()).unwrap();
        let answer = pneuma_recall::Answer {
            hits: input["hits"]
                .as_array()
                .unwrap()
                .iter()
                .map(|h| Hit {
                    record: id(h),
                    why: Vec::new(),
                })
                .collect(),
            abstain: None,
            why_not: Vec::new(),
            unknown: 0,
            checked: Vec::new(),
        };
        match use_fact(&caller, now, &answer) {
            Ok(f) => {
                let (rid, bytes) = pneuma_profile::seal(&f.record).unwrap();
                assert_eq!(rid, f.id, "{n}");
                assert_eq!(f.id.as_str(), case["expect"]["id"].as_str().unwrap(), "{n}");
                assert_eq!(
                    String::from_utf8(bytes).unwrap(),
                    case["expect"]["canonical"].as_str().unwrap(),
                    "{n}"
                );
            }
            Err(e) => assert_eq!(e.code(), case["error"].as_str().unwrap(), "{n}"),
        }
    }
}
