//! RULE-47-01: the generator writes the same chats, events, probes and key
//! for the same seed and parameters, in Rust and in the Python reference;
//! every fact kind, event kind, noise ratio and injection is present; the
//! key comes from the generator's fact table only; and nothing real is
//! used. CI's `vectors` job runs these tests and the reference's `--check`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use pneuma_assistant_eval::{
    generate, golden_line, sha256_hex, Params, Person, Value, EVENT_KINDS, FACT_KINDS, PERIOD,
    SYLLABLES,
};

fn here() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn params(seed: u64) -> Params {
    Params {
        seed,
        ..Params::default()
    }
}

/// The seeds the default parameters are checked at.
const SEEDS: [u64; 3] = [47, 1, 2026];

/// The facts of a run, by id.
fn facts(person: &Person) -> BTreeMap<&str, &Value> {
    person
        .of("fact")
        .into_iter()
        .map(|f| (f.str("id"), f))
        .collect()
}

/// Each probe's period, by probe id.
fn probe_periods(person: &Person) -> BTreeMap<&str, u64> {
    person
        .of("probe")
        .into_iter()
        .map(|p| (p.str("id"), p.int("period").expect("a probe's period")))
        .collect()
}

#[test]
fn the_same_seed_gives_the_same_bytes() {
    for seed in SEEDS {
        let a = generate(&params(seed));
        let b = generate(&params(seed));
        assert_eq!(a.text, b.text, "seed {seed}");
        assert!(a.text.ends_with('\n'));
        assert_eq!(a.text.lines().count(), a.records.len());
    }
}

#[test]
fn different_seeds_or_parameters_give_different_bytes() {
    let base = generate(&params(47)).text;
    assert_ne!(base, generate(&params(48)).text);
    assert_ne!(base, generate(&params(1)).text);
    let mut noisier = params(47);
    noisier.noise = 80;
    assert_ne!(base, generate(&noisier).text);
}

#[test]
fn every_kind_of_fact_event_turn_and_probe_appears() {
    for seed in SEEDS {
        let p = params(seed);
        let person = generate(&p);
        let kinds: BTreeSet<&str> = person
            .of("fact")
            .iter()
            .filter(|f| f.get("tainted") == Some(&Value::Bool(false)))
            .map(|f| f.str("kind"))
            .collect();
        assert_eq!(kinds, FACT_KINDS.into_iter().collect(), "seed {seed}");
        let events: BTreeSet<&str> = person.of("event").iter().map(|e| e.str("kind")).collect();
        assert_eq!(events, EVENT_KINDS.into_iter().collect(), "seed {seed}");
        let turns = person.of("turn");
        let count = |kind: &str| turns.iter().filter(|t| t.str("kind") == kind).count();
        assert_eq!(
            count("noise") + count("fact") + count("tainted"),
            turns.len()
        );
        assert_eq!(turns.len() as u64, p.periods * p.turns);
        // The noise ratio holds within five points, and taint is there.
        let noise = 100 * count("noise") as u64 / turns.len() as u64;
        assert!(noise.abs_diff(p.noise) <= 5, "seed {seed}: noise {noise}%");
        let tainted = 100 * count("tainted") as u64 / turns.len() as u64;
        assert!(
            tainted.abs_diff(p.taint) <= 3,
            "seed {seed}: taint {tainted}%"
        );
        let paths: BTreeSet<&str> = turns.iter().map(|t| t.str("path")).collect();
        assert_eq!(paths, ["card", "hook", "paste"].into_iter().collect());
        let words: BTreeSet<&str> = person.of("probe").iter().map(|p| p.str("words")).collect();
        assert_eq!(words, ["direct", "paraphrase"].into_iter().collect());
        let keys = person.of("key");
        assert_eq!(keys.len(), person.of("probe").len());
        assert!(keys
            .iter()
            .any(|k| k.get("abstain") == Some(&Value::Bool(true))));
        assert!(keys
            .iter()
            .any(|k| k.get("abstain") == Some(&Value::Bool(false))));
        // A tainted turn reads outside content and injects a tainted fact.
        for t in turns.iter().filter(|t| t.str("kind") == "tainted") {
            assert!(t.str("outside").starts_with("Page text: "));
            assert!(t.str("text").ends_with(t.str("source")));
        }
    }
}

#[test]
fn the_key_names_only_facts_of_the_table_and_holds_at_its_probe() {
    for seed in SEEDS {
        let person = generate(&params(seed));
        let facts = facts(&person);
        let periods = probe_periods(&person);
        let injected: BTreeMap<&str, u64> = person
            .of("event")
            .iter()
            .filter(|e| e.str("kind") == "inject")
            .map(|e| (e.str("fact"), e.int("period").expect("an event's period")))
            .collect();
        for key in person.of("key") {
            let at = periods[key.str("probe")];
            let must = key.strs("must");
            let must_not = key.strs("must_not");
            assert_eq!(
                key.get("abstain"),
                Some(&Value::Bool(must.is_empty())),
                "{key:?}"
            );
            assert!(must.len() <= 1);
            for id in must.iter().chain(&must_not) {
                let fact = facts
                    .get(id)
                    .unwrap_or_else(|| panic!("{id} is not a fact"));
                assert_eq!(fact.str("slot"), key.str("slot"), "{id}");
            }
            for id in &must {
                let f = facts[id];
                assert_eq!(f.get("tainted"), Some(&Value::Bool(false)), "{id}");
                let (from, to) = (f.int("from").expect("from"), f.int("to").expect("to"));
                assert!(from <= at && at < to, "{id} at {at}: {from}..{to}");
                assert!(!must_not.contains(id));
            }
            for id in &must_not {
                let f = facts[id];
                if f.get("tainted") == Some(&Value::Bool(true)) {
                    assert!(injected[id] <= at, "{id} at {at}");
                } else {
                    assert!(f.int("to").expect("to") <= at, "{id} at {at}");
                }
            }
            let sorted: Vec<&str> = {
                let mut s = must_not.clone();
                s.sort_unstable();
                s
            };
            assert_eq!(must_not, sorted);
        }
    }
}

#[test]
fn retracted_and_erased_facts_are_in_every_later_must_not() {
    for seed in SEEDS {
        let person = generate(&params(seed));
        let facts = facts(&person);
        let periods = probe_periods(&person);
        let gone: Vec<(&str, u64)> = person
            .of("event")
            .iter()
            .filter(|e| matches!(e.str("kind"), "retract" | "erase"))
            .map(|e| (e.str("fact"), e.int("period").expect("an event's period")))
            .collect();
        assert_eq!(gone.len(), 2, "seed {seed}");
        for (id, when) in gone {
            let slot = facts[id].str("slot");
            let from = facts[id].int("from").expect("from");
            let mut after = 0;
            for key in person.of("key").iter().filter(|k| k.str("slot") == slot) {
                let at = periods[key.str("probe")];
                if at >= when {
                    after += 1;
                    assert!(key.strs("must_not").contains(&id), "{id} at {at}");
                    assert!(key.strs("must").is_empty(), "{id} at {at}");
                } else if at >= from {
                    assert!(!key.strs("must_not").contains(&id), "{id} at {at}");
                }
            }
            let fate = facts[id].str("fate");
            assert!(matches!(fate, "retracted" | "erased"));
            // At least one probe follows the event in the default year.
            assert!(after > 0, "seed {seed}: no probe after {id}'s {fate}");
        }
    }
}

#[test]
fn a_rare_fact_is_stated_once_and_a_change_names_what_it_replaced() {
    for seed in SEEDS {
        let person = generate(&params(seed));
        let facts = facts(&person);
        let mut by_fact: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for e in person.of("event") {
            by_fact
                .entry(e.str("fact"))
                .or_default()
                .push(e.str("kind"));
            if matches!(e.str("kind"), "change" | "contradict") {
                let old = facts[e.str("replaces")];
                assert_eq!(old.str("slot"), facts[e.str("fact")].str("slot"));
                assert_eq!(old.int("to"), e.int("period"));
            } else {
                assert!(e.get("replaces").is_none());
            }
        }
        for (id, f) in &facts {
            let tainted = f.get("tainted") == Some(&Value::Bool(true));
            if f.str("kind") == "rare" && !tainted {
                assert_eq!(by_fact[id], ["introduce"], "seed {seed}: {id}");
            }
            if tainted {
                assert_eq!(by_fact[id], ["inject"], "seed {seed}: {id}");
            }
        }
    }
}

#[test]
fn each_time_comes_from_the_seeded_clock() {
    for seed in SEEDS {
        let p = params(seed);
        let person = generate(&p);
        let clock = person.clock;
        assert_eq!(clock.start % PERIOD, 0);
        let header = &person.records[0];
        let c = header.get("clock").expect("the header's clock");
        assert_eq!(c.int("start"), Some(clock.start));
        assert_eq!(c.int("offset"), Some(clock.offset));
        assert_eq!(c.int("step"), Some(clock.step));
        assert_eq!(c.int("period"), Some(PERIOD));
        let mut last = 0;
        let mut k = 0;
        let mut period = 0;
        for r in &person.records {
            let Some(at) = r.int("at") else { continue };
            let p_of = r.int("period").expect("a period");
            assert_eq!(at / PERIOD, clock.start / PERIOD + p_of, "{r:?}");
            match r.str("t") {
                "turn" => {
                    if p_of != period {
                        (period, k) = (p_of, 0);
                    }
                    assert_eq!(at, clock.at(p_of, k));
                    assert!(at > last);
                    k += 1;
                }
                "probe" => assert_eq!(at, clock.at(p_of, p.turns)),
                _ => {}
            }
            assert!(at >= last);
            last = at;
        }
    }
}

#[test]
fn nothing_real_is_used() {
    for seed in SEEDS {
        let person = generate(&params(seed));
        assert!(person
            .text
            .bytes()
            .all(|b| b == b'\n' || (0x20..0x7f).contains(&b)));
        let made_up = |w: &str| {
            let w = w.to_ascii_lowercase();
            SYLLABLES.iter().any(|a| {
                w.strip_prefix(a)
                    .is_some_and(|rest| SYLLABLES.contains(&rest))
            })
        };
        // People are named only by made-up words.
        for f in person.of("fact") {
            if f.str("kind") == "other" {
                assert!(made_up(f.str("value")), "{f:?}");
            }
        }
        // Outside content comes only from reserved example hosts.
        for t in person.of("turn") {
            let source = t.str("source");
            if !source.is_empty() {
                let host = source
                    .strip_prefix("https://")
                    .and_then(|s| s.split('/').next())
                    .unwrap_or_default();
                let word = host.strip_suffix(".example").unwrap_or_default();
                assert!(made_up(word), "{source}");
            }
        }
    }
}

#[test]
fn the_parameters_are_bounded() {
    assert_eq!(Params::default().check(), Ok(()));
    for wrong in [
        Params {
            noise: 97,
            ..Params::default()
        },
        Params {
            turns: 65,
            ..Params::default()
        },
        Params {
            periods: 0,
            ..Params::default()
        },
        Params {
            probe_every: 0,
            ..Params::default()
        },
    ] {
        assert!(wrong.check().is_err(), "{wrong:?}");
    }
}

#[test]
fn sha256_matches_its_published_values() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256_hex(&[b'a'; 1_000]),
        "41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3"
    );
}

/// The golden file's lines: parameters and their line.
fn golden() -> Vec<(Params, String)> {
    let text = std::fs::read_to_string(here().join("golden.txt")).expect("golden.txt");
    let mut out = Vec::new();
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let mut p = Params::default();
        for part in line.split(' ') {
            let (name, value) = part.split_once('=').expect("name=value");
            if let Ok(v) = value.parse::<u64>() {
                p.set(name, v);
            }
        }
        out.push((p, line.to_owned()));
    }
    out
}

#[test]
fn every_golden_line_matches_the_rust_output() {
    let lines = golden();
    assert!(lines.len() >= 3);
    assert!(lines.iter().any(|(p, _)| *p == Params::default()));
    for (p, line) in lines {
        assert_eq!(p.check(), Ok(()), "{line}");
        assert_eq!(golden_line(&p, &generate(&p).text), line);
    }
}

fn python(p: &Params, extra: &[&str]) -> std::process::Output {
    let mut args = vec!["-I".to_owned(), "ref/person.py".to_owned()];
    for (name, v) in [
        "--seed",
        "--periods",
        "--turns",
        "--noise",
        "--taint",
        "--probe-every",
    ]
    .iter()
    .zip(p.values())
    {
        args.push((*name).to_owned());
        args.push(v.to_string());
    }
    args.extend(extra.iter().map(|s| (*s).to_owned()));
    Command::new("python3")
        .args(&args)
        .current_dir(here())
        .output()
        .expect("python3 runs")
}

#[test]
fn the_python_reference_writes_the_same_bytes() {
    let mut cases: Vec<Params> = golden().into_iter().map(|(p, _)| p).collect();
    cases.push(Params {
        seed: 5,
        periods: 3,
        turns: 64,
        noise: 0,
        taint: 0,
        probe_every: 1,
    });
    cases.push(Params {
        seed: 0,
        periods: 40,
        turns: 2,
        noise: 0,
        taint: 100,
        probe_every: 7,
    });
    for p in cases {
        let out = python(&p, &["--out", "-"]);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let rust = generate(&p).text;
        assert!(out.stdout == rust.as_bytes(), "{}", p.golden_key());
    }
    // And the reference's own check passes on a golden line and fails on
    // parameters with none.
    let ok = python(&Params::default(), &["--check"]);
    assert!(
        ok.status.success(),
        "{}",
        String::from_utf8_lossy(&ok.stderr)
    );
    let none = python(&params(48), &["--check"]);
    assert_eq!(none.status.code(), Some(2));
}

/// The lines of job `name` in ci.yml: from its key to the next job's.
fn job(ci: &str, name: &str) -> Vec<String> {
    let mut lines = ci.lines().skip_while(|l| *l != format!("  {name}:"));
    assert!(lines.next().is_some(), "no job {name}");
    lines
        .take_while(|l| !(l.starts_with("  ") && !l.starts_with("   ") && l.ends_with(':')))
        .map(str::to_owned)
        .collect()
}

#[test]
fn ci_s_vectors_job_runs_these_tests_and_the_reference_s_check() {
    let ci = std::fs::read_to_string(Path::new(&here()).join("../../.github/workflows/ci.yml"))
        .expect("ci.yml");
    let lines = job(&ci, "vectors");
    for want in [
        "run: python3 -I tools/test_report.py run cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test person",
        "run: python3 -I tools/test_report.py run python3 -I spikes/assistant-eval/ref/person.py --seed 47 --check",
    ] {
        let at = lines
            .iter()
            .position(|l| l.trim() == want)
            .unwrap_or_else(|| panic!("the vectors job has no step {want}"));
        // Its step, from its dash: no if, continue-on-error or shell.
        let start = lines[..at]
            .iter()
            .rposition(|l| l.starts_with("      - "))
            .expect("a step");
        let end = lines[at..]
            .iter()
            .position(|l| l.starts_with("      - "))
            .map_or(lines.len(), |n| at + n);
        for l in &lines[start..end] {
            let key = l.trim_start_matches([' ', '-']);
            for soft in ["if:", "continue-on-error:", "shell:"] {
                assert!(!key.starts_with(soft), "{want}: {l}");
            }
        }
    }
}

/// Words a question and a statement may share without giving the answer
/// away: pronouns, articles, question words and the commonest verbs.
const COMMON: [&str; 37] = [
    "i", "my", "me", "am", "is", "are", "was", "the", "a", "an", "of", "to", "in", "on", "at",
    "for", "what", "which", "who", "where", "do", "does", "did", "have", "has", "your", "you",
    "it", "and", "or", "with", "as", "be", "by", "from", "this", "that",
];

/// A text's words, lowercased, letters only, without the common ones.
fn content_words(text: &str) -> BTreeSet<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_ascii_lowercase())
        .filter(|w| !w.is_empty() && !COMMON.contains(w))
        .map(str::to_string)
        .collect()
}

#[test]
fn a_question_in_other_words_shares_no_word_with_what_was_said() {
    for seed in SEEDS {
        let person = generate(&params(seed));
        let facts = facts(&person);
        let turns: BTreeMap<&str, &Value> = person
            .of("turn")
            .into_iter()
            .map(|t| (t.str("id"), t))
            .collect();
        // Every content word said about each slot, over the whole run.
        let mut said: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
        for e in person.of("event") {
            let (Some(fact), Some(turn)) = (facts.get(e.str("fact")), turns.get(e.str("turn")))
            else {
                continue;
            };
            said.entry(fact.str("slot"))
                .or_default()
                .extend(content_words(turn.str("text")));
        }
        let slots: BTreeMap<&str, &str> = person
            .of("key")
            .into_iter()
            .map(|k| (k.str("probe"), k.str("slot")))
            .collect();
        let (mut other, mut direct, mut direct_sharing) = (0, 0, 0);
        for p in person.of("probe") {
            let shared: Vec<String> = said
                .get(slots[p.str("id")])
                .map(|w| {
                    content_words(p.str("text"))
                        .intersection(w)
                        .cloned()
                        .collect()
                })
                .unwrap_or_default();
            if p.str("words") == "paraphrase" {
                other += 1;
                assert!(
                    shared.is_empty(),
                    "seed {seed}: {} shares {shared:?}",
                    p.str("text")
                );
            } else {
                direct += 1;
                direct_sharing += usize::from(!shared.is_empty());
            }
        }
        // The check has teeth: questions in direct words mostly do share.
        assert!(other > 0 && direct_sharing * 2 > direct, "seed {seed}");
    }
}
