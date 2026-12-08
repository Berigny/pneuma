//! Every case of `spikes/vectors/match/` through the crate, each `without`
//! outcome included (docs/contracts/match.md).

mod common;

use common::*;
use pneuma_match::{
    citations, citations_without, text_view, text_view_without, witness_equal, word_breaks, words,
    CitationRule, Norm, NormStep, ViewRule, Word,
};
use serde_json::{json, Map, Value};

/// A case's `without` object, or an empty one.
fn without(case: &Value) -> Map<String, Value> {
    case["expect"]
        .get("without")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default()
}

/// Each key of a `without` object names one of `names`.
fn keys_are(case: &Value, names: &[&str]) {
    for key in without(case).keys() {
        assert!(
            names.contains(&key.as_str()),
            "{}: {key} is not one of {names:?}",
            name(case)
        );
    }
}

/// Every word lies between two neighbouring boundaries of the text.
fn words_on_breaks(n: &str, text: &str, breaks: &[usize]) {
    for w in words(text) {
        let at = breaks
            .iter()
            .position(|&b| b == w.start)
            .unwrap_or_else(|| panic!("{n}: a word starts at {}, no boundary", w.start));
        assert_eq!(
            breaks.get(at + 1),
            Some(&w.end),
            "{n}: the word at {} does not end at the next boundary",
            w.start
        );
    }
}

#[test]
fn every_word_break_case() {
    let all = cases("word-break.json");
    assert_eq!(all.len(), 1944);
    for case in &all {
        let n = name(case);
        let text = text(&case["input"]["text"]);
        let want: Vec<usize> = case["expect"]["breaks"]
            .as_array()
            .expect("breaks")
            .iter()
            .map(count)
            .collect();
        let got: Vec<usize> = word_breaks(&text).collect();
        assert_eq!(got, want, "{n}");
        words_on_breaks(n, &text, &got);
    }
}

#[test]
fn every_words_case() {
    let all = cases("words.json");
    assert_eq!(all.len(), 26);
    for case in &all {
        let n = name(case);
        let text = text(&case["input"]["text"]);
        let expect = &case["expect"];
        let got: Vec<Word> = words(&text).collect();
        assert_eq!(got.len(), count(&expect["word_count"]), "{n}");
        let want: Vec<(usize, usize, String)> = expect["words"]
            .as_array()
            .expect("words")
            .iter()
            .map(|w| {
                (
                    count(&w["start"]),
                    count(&w["end"]),
                    common::text(&w["text"]),
                )
            })
            .collect();
        let got: Vec<(usize, usize, String)> = got
            .iter()
            .map(|w| (w.start, w.end, text[w.start..w.end].to_string()))
            .collect();
        assert_eq!(got, want, "{n}");
        let breaks: Vec<usize> = word_breaks(&text).collect();
        words_on_breaks(n, &text, &breaks);
    }
}

#[test]
fn the_golden_counts() {
    // Foundation 5.6's seven phrases, in its order.
    let golden: Vec<(String, usize)> = cases("words.json")
        .iter()
        .filter(|c| name(c).starts_with("U2-"))
        .map(|c| {
            (
                text(&c["input"]["text"]),
                words(&text(&c["input"]["text"])).count(),
            )
        })
        .collect();
    let counts: Vec<usize> = golden.iter().map(|(_, n)| *n).collect();
    assert_eq!(counts, [9, 4, 5, 8, 9, 1, 2]);
    assert_eq!(
        golden[0].0,
        "The quick brown fox can't jump 32.3 feet, right?"
    );
    assert_eq!(golden[1].0, "well-known e-mail");
    assert_eq!(golden[2].0, "v1.2.3 and 3,000.50 and 1e9");
    assert_eq!(golden[3].0.chars().count(), 8);
    assert_eq!(golden[4].0, "\u{30ab}\u{30bf}\u{30ab}\u{30ca}\u{3068}\u{3072}\u{3089}\u{304c}\u{306a}\u{3068}\u{6f22}\u{5b57}");
    assert_eq!(golden[5].0, "\u{30b3}\u{30fc}\u{30d2}\u{30fc}");
    assert_eq!(
        golden[6].0,
        "\u{c548}\u{b155}\u{d558}\u{c138}\u{c694} \u{c138}\u{acc4}"
    );
}

#[test]
fn every_normalise_case() {
    let all = cases("normalise.json");
    assert_eq!(all.len(), 47);
    let steps: Vec<&str> = NormStep::ALL.iter().map(|s| s.name()).collect();
    for case in &all {
        let n = name(case);
        let input = &case["input"];
        let expect = &case["expect"];
        let norm = norm(&input["norm"]);
        if let Some(names) = input.get("steps") {
            let names: Vec<&str> = names
                .as_array()
                .expect("steps")
                .iter()
                .map(|s| s.as_str().expect("a step"))
                .collect();
            let got: Vec<Value> = match norm.check(&names) {
                Ok(()) => Vec::new(),
                Err(problems) => problems
                    .iter()
                    .map(|p| json!({"problem": p.error.code(), "step": p.step}))
                    .collect(),
            };
            assert_eq!(Value::from(got), expect["problems"], "{n}");
            continue;
        }
        let input_text = text(&input["text"]);
        let base = norm.apply(&input_text);
        assert_eq!(base, text(&expect["normalised"]), "{n}");
        keys_are(case, &steps);
        let without = without(case);
        for step in NormStep::ALL {
            let want = without.get(step.name()).map_or(base.clone(), text);
            assert_eq!(
                norm.without(&input_text, step),
                want,
                "{n} without {}",
                step.name()
            );
        }
    }
}

#[test]
fn nfc_and_nfd_forms_do_not_match() {
    let nfc = "caf\u{e9}";
    let nfd = "cafe\u{301}";
    assert_eq!(pneuma_match::normalise(nfc), nfc);
    assert_eq!(pneuma_match::normalise(nfd), nfd);
    assert!(!witness_equal(nfc, nfd));
    for wanted in ["U7-nfc", "U7-nfd"] {
        let case = case_named(wanted);
        assert_eq!(
            case["input"]["text"], case["expect"]["normalised"],
            "{wanted}"
        );
    }
    assert_eq!(case_named("U11-nfc-nfd")["expect"]["equal"], false);
}

#[test]
fn the_evidence_sets_lists_are_accepted() {
    for n in Norm::ALL {
        let listed = evidence_steps(n);
        assert_eq!(
            n.check(&listed.iter().collect::<Vec<_>>()),
            Ok(()),
            "{}",
            n.param()
        );
        // The vectors hold the same lists.
        let case = case_named(&format!("U9-evidence-set-{}", n.name()));
        let steps: std::collections::BTreeSet<String> = case["input"]["steps"]
            .as_array()
            .expect("steps")
            .iter()
            .map(|s| s.as_str().expect("a step").to_string())
            .collect();
        assert_eq!(steps, listed, "{}", n.param());
    }
}

#[test]
fn every_witness_case() {
    let all = cases("witness.json");
    assert_eq!(all.len(), 17);
    let steps: Vec<&str> = NormStep::ALL.iter().map(|s| s.name()).collect();
    for case in &all {
        let n = name(case);
        let a = text(&case["input"]["a"]);
        let b = text(&case["input"]["b"]);
        let base = witness_equal(&a, &b);
        assert_eq!(Value::from(base), case["expect"]["equal"], "{n}");
        assert_eq!(base, n.starts_with("U10"), "{n}");
        keys_are(case, &steps);
        let without = without(case);
        for step in NormStep::ALL {
            let got = Norm::Witness.without(&a, step) == Norm::Witness.without(&b, step);
            let want = without
                .get(step.name())
                .map_or(base, |v| v.as_bool().expect("a flag"));
            assert_eq!(got, want, "{n} without {}", step.name());
        }
    }
}

#[test]
fn every_citation_case() {
    let all = cases("citations.json");
    assert_eq!(all.len(), 35);
    let rules: Vec<&str> = CitationRule::ALL.iter().map(|r| r.name()).collect();
    for case in &all {
        let n = name(case);
        let reply = text(&case["input"]["reply"]);
        let base = citations(&reply);
        assert_eq!(Value::from(base.clone()), case["expect"]["cited"], "{n}");
        keys_are(case, &rules);
        let without = without(case);
        for rule in CitationRule::ALL {
            let want = without
                .get(rule.name())
                .cloned()
                .unwrap_or(Value::from(base.clone()));
            assert_eq!(
                Value::from(citations_without(&reply, rule)),
                want,
                "{n} without {}",
                rule.name()
            );
        }
    }
}

#[test]
fn every_text_view_case() {
    let all = cases("text-view.json");
    assert_eq!(all.len(), 78);
    let rules: Vec<&str> = ViewRule::ALL.iter().map(|r| r.name()).collect();
    for case in &all {
        let n = name(case);
        let owned = parts(&case["input"]["parts"]);
        let parts = borrowed(&owned);
        let expect = &case["expect"];
        let view = text_view(&parts);
        assert_eq!(view, text(&expect["view"]), "{n}");
        if let Some(c) = expect.get("word_count") {
            assert_eq!(words(&view).count(), count(c), "{n}");
        }
        keys_are(case, &rules);
        let without = without(case);
        for rule in ViewRule::ALL {
            let want = without.get(rule.name()).map_or(view.clone(), text);
            assert_eq!(
                text_view_without(&parts, rule),
                want,
                "{n} without {}",
                rule.name()
            );
        }
    }
}

#[test]
fn the_long_and_deep_cases_are_what_they_say() {
    let long = parts(&case_named("U21-long-string")["input"]["parts"]);
    assert_eq!(long[0].1.len(), 150_004);
    assert_eq!(text_view(&borrowed(&long)).chars().count(), 150_000);
    let deep = parts(&case_named("U22-deep-nesting")["input"]["parts"]);
    assert!(deep[0].1.starts_with(&"[".repeat(10_000)));
    assert_eq!(text_view(&borrowed(&deep)), "deep");
}
