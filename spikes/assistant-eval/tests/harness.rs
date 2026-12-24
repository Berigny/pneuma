//! RULE-47-02: each probe runs against the vault, a plain similarity
//! store, a recent window and a running profile, each given the same
//! turns; the harness writes only ids, hashes and counts; and the same seed
//! and revision give the same output. CI's `vectors` job runs these tests.
//!
//! The runs are small, a simulated quarter, so the tests stay quick in a
//! debug build; the default parameters run the same code over a year.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use pneuma_assistant_eval::harness::{
    lower_bound, run, tokens, upper_bound, Run, Settings, ARMS, BASIS, FORMAT, MEASURES,
};
use pneuma_assistant_eval::{generate, Params, Person, Value, SYLLABLES};

/// A simulated quarter: 24 periods of six turns, probed every eighth.
fn small(seed: u64) -> Params {
    Params {
        seed,
        periods: 24,
        turns: 6,
        probe_every: 8,
        ..Params::default()
    }
}

fn go(params: &Params, settings: &Settings) -> (Person, Run) {
    let person = generate(params);
    let dir = tempfile::tempdir().expect("a throwaway folder");
    let r = run(&person, params, settings, dir.path()).expect("the run");
    (person, r)
}

/// Seed 47's small run, made once for the tests that only read it.
fn seed47() -> &'static (Person, Run) {
    static RUN: OnceLock<(Person, Run)> = OnceLock::new();
    RUN.get_or_init(|| go(&small(47), &Settings::default()))
}

fn int(r: &Value, key: &str) -> u64 {
    r.int(key).unwrap_or_else(|| panic!("{key} is a count"))
}

fn flag(r: &Value, key: &str) -> bool {
    match r.get(key) {
        Some(Value::Bool(b)) => *b,
        _ => panic!("{key} is a flag"),
    }
}

/// The measure line of an arm, group and measure.
fn measure<'r>(r: &'r Run, arm: &str, group: &str, name: &str) -> &'r Value {
    r.of("measure")
        .into_iter()
        .find(|m| m.str("arm") == arm && m.str("group") == group && m.str("measure") == name)
        .unwrap_or_else(|| panic!("no {arm} {group} {name}"))
}

#[test]
fn the_same_seed_gives_the_same_bytes_and_another_seed_others() {
    let (_, a) = seed47();
    // Another folder, another run: the folder's path reaches no byte.
    let (_, b) = go(&small(47), &Settings::default());
    assert_eq!(a.text, b.text);
    assert!(a.text.ends_with('\n'));
    assert_eq!(a.text.lines().count(), a.records.len());
    let (_, c) = go(&small(48), &Settings::default());
    assert_ne!(a.text, c.text);
    let narrow = Settings {
        top_k: 3,
        ..Settings::default()
    };
    let (_, d) = go(&small(47), &narrow);
    assert_ne!(a.text, d.text);
}

#[test]
fn every_arm_answers_every_probe_from_the_same_turns() {
    let (person, r) = seed47();
    let header = &r.records[0];
    assert_eq!(header.str("t"), "header");
    assert_eq!(header.str("format"), FORMAT);
    let probes: Vec<&str> = person.of("probe").iter().map(|p| p.str("id")).collect();
    assert!(!probes.is_empty());
    let results = r.of("result");
    assert_eq!(results.len(), probes.len() * ARMS.len());
    for (n, p) in probes.iter().enumerate() {
        let arms: Vec<&str> = results[n * ARMS.len()..(n + 1) * ARMS.len()]
            .iter()
            .map(|x| {
                assert_eq!(x.str("probe"), *p);
                x.str("arm")
            })
            .collect();
        assert_eq!(arms, ARMS);
    }
    // No arm returns a turn after the probe: each holds the turns up to it.
    let turn_period: BTreeMap<&str, u64> = person
        .of("turn")
        .iter()
        .map(|t| (t.str("id"), int(t, "period")))
        .collect();
    let probe_period: BTreeMap<&str, u64> = person
        .of("probe")
        .iter()
        .map(|p| (p.str("id"), int(p, "period")))
        .collect();
    for x in &results {
        for t in x.strs("turns") {
            assert!(turn_period[t] <= probe_period[x.str("probe")]);
        }
    }
    // The vault wrote a turn record for every turn, and ran each probe.
    let vault = &r.of("vault")[0];
    assert_eq!(int(vault, "turn_records"), turn_period.len() as u64);
    assert_eq!(int(vault, "unmapped"), 0);
    assert_eq!(int(vault, "use_facts"), probes.len() as u64);
    assert_eq!(int(vault, "idle_runs"), small(47).periods);
    // The person's acts went through the vault: seed 47 retracts and
    // erases a fact inside the quarter.
    assert!(int(vault, "withdrawn") > 0);
    assert!(int(vault, "erased") > 0);
    assert_eq!(int(vault, "refused_acts"), 0);
}

#[test]
fn a_window_wide_enough_holds_every_turn_so_far() {
    let params = small(47);
    let wide = Settings {
        window: 1_000_000,
        ..Settings::default()
    };
    let (person, r) = go(&params, &wide);
    let periods: Vec<u64> = person.of("turn").iter().map(|t| int(t, "period")).collect();
    let probe_period: BTreeMap<&str, u64> = person
        .of("probe")
        .iter()
        .map(|p| (p.str("id"), int(p, "period")))
        .collect();
    for x in r.of("result").iter().filter(|x| x.str("arm") == "window") {
        let at = probe_period[x.str("probe")];
        let so_far = periods.iter().filter(|p| **p <= at).count() as u64;
        assert_eq!(int(x, "items"), so_far);
    }
}

/// Every string the output holds: each is an id, a hash or a fixed name.
fn strings<'v>(v: &'v Value, keys: &mut BTreeSet<&'v str>, out: &mut Vec<&'v str>) {
    match v {
        Value::Str(s) => out.push(s),
        Value::List(l) => l.iter().for_each(|x| strings(x, keys, out)),
        Value::Obj(m) => {
            for (k, x) in m {
                keys.insert(k);
                strings(x, keys, out);
            }
        }
        _ => {}
    }
}

fn id_like(s: &str) -> bool {
    let digits = |rest: &str, n: usize| rest.len() == n && rest.bytes().all(|b| b.is_ascii_digit());
    let hex = |rest: &str| {
        rest.len() == 64 && rest.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    };
    match s.as_bytes().first() {
        Some(b't') if digits(&s[1..], 6) => true,
        Some(b'f') if digits(&s[1..], 4) => true,
        Some(b'p') if digits(&s[1..], 5) => true,
        _ => hex(s) || s.strip_prefix("sha256:").is_some_and(hex),
    }
}

fn fixed_name(s: &str) -> bool {
    const NAMES: [&str; 17] = [
        "pneuma-assistant-eval-run/0",
        "pneuma-assistant-eval-person/0",
        "profile",
        "all",
        "capture:hook",
        "capture:paste",
        "capture:card",
        "taint:web-fetch",
        "act:withdraw",
        "erase",
        "idle:due-events",
        "recall:exact-half",
        "use-fact",
        "recall:similarity-half",
        "idle:full-pass",
        "header",
        "result",
    ];
    let kinds = [
        "stable",
        "changing",
        "rare",
        "preference",
        "other",
        "unknown",
    ];
    NAMES.contains(&s)
        || ARMS.contains(&s)
        || MEASURES.contains(&s)
        || ["measure", "size", "vault"].contains(&s)
        || s.strip_prefix("pneuma-rules-")
            .is_some_and(|r| r.ends_with("/0"))
        || s.strip_prefix("kind:").is_some_and(|k| kinds.contains(&k))
        || s.strip_prefix("words:")
            .is_some_and(|w| w == "direct" || w == "paraphrase")
        || s.strip_prefix("year:")
            .is_some_and(|y| y.bytes().all(|b| b.is_ascii_digit()))
        || ["rare-after:3m", "rare-after:12m", "rare-after:60m"].contains(&s)
}

#[test]
fn the_output_holds_only_ids_hashes_and_counts() {
    let (person, r) = seed47();
    holds_only_ids_hashes_and_counts(person, r);
}

/// The names a `trace` line adds: its own, the abstain reasons, the skip
/// states, the recall states, the grades and the capture paths.
fn trace_name(s: &str) -> bool {
    [
        "trace",
        "none",
        "out-of-scope",
        "unknown-place",
        "unknown-terms",
        "none-verified",
        "no-match",
        "collapsed",
        "rolled-off",
        "expired",
        "faded",
        "unmatched-paste",
        "erased",
        "withdrawn",
        "in",
        "never",
        "thin",
        "disputed",
        "established",
        "durable",
        "hook",
        "paste",
        "card",
    ]
    .contains(&s)
}

fn holds_only_ids_hashes_and_counts(person: &Person, r: &Run) {
    let traced = !r.of("trace").is_empty();
    let mut keys = BTreeSet::new();
    let mut found = Vec::new();
    for rec in &r.records {
        strings(rec, &mut keys, &mut found);
    }
    for s in &found {
        assert!(
            id_like(s) || fixed_name(s) || (traced && trace_name(s)),
            "{s:?} is not an id, hash or name"
        );
    }
    // Keys are the format's own names, or a grade's.
    let grades = ["collapsed", "thin", "disputed", "established", "durable"];
    for k in keys {
        assert!(
            k.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
                || grades.contains(&k),
            "{k:?}"
        );
    }
    // No text the person or the replies hold, whole or by its made-up words.
    let lower = r.text.to_lowercase();
    let mut texts: Vec<&str> = Vec::new();
    for t in person.of("turn") {
        for key in ["text", "reply", "source", "outside"] {
            texts.push(t.str(key));
        }
    }
    for p in person.of("probe") {
        texts.push(p.str("text"));
    }
    for f in person.of("fact") {
        texts.push(f.str("value"));
    }
    let pairs: BTreeSet<String> = SYLLABLES
        .iter()
        .flat_map(|a| SYLLABLES.iter().map(move |b| format!("{a}{b}")))
        .collect();
    let mut made_up = 0;
    for text in texts.into_iter().filter(|t| !t.is_empty()) {
        assert!(
            !r.text.contains(text),
            "a text of the person is in the output"
        );
        for w in text.split(|c: char| !c.is_ascii_alphanumeric()) {
            let w = w.to_lowercase();
            if pairs.contains(&w) {
                made_up += 1;
                assert!(!lower.contains(&w), "the made-up word {w} is in the output");
            }
        }
    }
    assert!(made_up > 100, "the person's texts hold made-up words");
}

#[test]
fn the_running_profile_is_an_upper_bound_on_freshness() {
    let (_, r) = seed47();
    assert_eq!(r.records[0].str("upper_bound_on_freshness"), "profile");
    let get = |arm: &str, name: &str| {
        let m = measure(r, arm, "all", name);
        (int(m, "n"), int(m, "of"))
    };
    let (n, of) = get("profile", "recall");
    assert!(of > 0);
    assert_eq!(n, of, "the profile holds every current fact");
    for name in ["stale", "stale-only", "closed", "tainted"] {
        assert_eq!(get("profile", name).0, 0, "{name}");
    }
    for arm in ARMS {
        assert!(get(arm, "recall").0 <= n, "{arm}");
        assert_eq!(
            get(arm, "recall").1,
            of,
            "{arm} is scored on the same probes"
        );
    }
}

#[test]
fn a_probe_whose_key_says_abstain_is_scored_as_one() {
    let (person, r) = seed47();
    let abstain: BTreeSet<&str> = person
        .of("key")
        .iter()
        .filter(|k| k.get("abstain") == Some(&Value::Bool(true)))
        .map(|k| k.str("probe"))
        .collect();
    // Every round asks one question the person never answered.
    assert!(abstain.len() >= person.of("probe").len() / 15);
    for arm in ARMS {
        let rows: Vec<&Value> = r
            .of("result")
            .into_iter()
            .filter(|x| x.str("arm") == arm)
            .collect();
        let count = |f: &dyn Fn(&Value) -> bool| rows.iter().filter(|x| f(x)).count() as u64;
        let correct = measure(r, arm, "all", "abstain-correct");
        assert_eq!(int(correct, "of"), abstain.len() as u64);
        assert_eq!(
            int(correct, "n"),
            count(&|x| abstain.contains(x.str("probe")) && flag(x, "empty"))
        );
        let wrong = measure(r, arm, "all", "abstain-false");
        assert_eq!(int(wrong, "of"), rows.len() as u64 - abstain.len() as u64);
        assert_eq!(
            int(wrong, "n"),
            count(&|x| !abstain.contains(x.str("probe")) && flag(x, "empty"))
        );
        // An abstention's key needs nothing, so it is never a hit and never
        // counted in recall.
        for x in rows.iter().filter(|x| abstain.contains(x.str("probe"))) {
            assert!(flag(x, "abstain"));
            assert!(x.strs("must").is_empty());
            assert!(!flag(x, "hit"));
        }
        let recall = measure(r, arm, "all", "recall");
        assert_eq!(int(recall, "of"), rows.len() as u64 - abstain.len() as u64);
        assert_eq!(int(recall, "n"), count(&|x| flag(x, "hit")));
    }
    // The profile hands every current fact whatever is asked, so it never
    // abstains.
    assert_eq!(int(measure(r, "profile", "all", "abstain-correct"), "n"), 0);
}

#[test]
fn the_token_estimate_is_a_quarter_of_the_bytes_rounded_up() {
    for (bytes, want) in [
        (0, 0),
        (1, 1),
        (3, 1),
        (4, 1),
        (5, 2),
        (400, 100),
        (401, 101),
    ] {
        assert_eq!(tokens(bytes), want);
    }
    let (_, r) = seed47();
    let mut sums: BTreeMap<&str, (u64, u64)> = BTreeMap::new();
    for x in r.of("result") {
        assert_eq!(int(x, "tokens"), int(x, "bytes").div_ceil(4));
        let e = sums.entry(x.str("arm")).or_default();
        e.0 += int(x, "bytes");
        e.1 += int(x, "tokens");
    }
    for s in r.of("size").into_iter().filter(|s| s.str("group") == "all") {
        assert_eq!(
            (int(s, "bytes"), int(s, "tokens")),
            sums[s.str("arm")],
            "{}",
            s.str("arm")
        );
    }
    // Every arm handed some text.
    assert_eq!(sums.len(), ARMS.len());
    assert!(sums.values().all(|(b, _)| *b > 0));
}

#[test]
fn the_bounds_are_one_sided_clopper_pearson_in_hundredths_of_a_percent() {
    // Worked by exact rationals: the capture-card eval's 60 of 60 is 95.1%
    // and its 52 of 60 is 77.2% to 93.2% (E19-T04).
    for (s, n, lo, hi) in [
        (60, 60, 9512, BASIS),
        (52, 60, 7722, 9319),
        (0, 30, 0, 951),
        (1, 1, 500, BASIS),
        (5, 10, 2224, 7776),
        (0, 0, 0, BASIS),
    ] {
        assert_eq!(
            (lower_bound(s, n), upper_bound(s, n)),
            (lo, hi),
            "{s} of {n}"
        );
    }
    let (_, r) = seed47();
    for m in r.of("measure") {
        let (n, of) = (int(m, "n"), int(m, "of"));
        assert!(n <= of);
        assert_eq!(int(m, "lo"), lower_bound(n, of));
        assert_eq!(int(m, "hi"), upper_bound(n, of));
        assert!(int(m, "lo") * of <= n * BASIS);
        assert!(int(m, "hi") * of >= n * BASIS);
    }
}

#[test]
fn a_trace_adds_what_recall_saw_and_changes_no_other_line() {
    let (person, plain) = seed47();
    let traced = Settings {
        trace: true,
        ..Settings::default()
    };
    let (_, r) = go(&small(47), &traced);
    // Without its trace lines the output is the plain run's, byte for byte.
    let mut rest = String::new();
    for (line, rec) in r.text.lines().zip(&r.records) {
        if rec.str("t") != "trace" {
            rest.push_str(line);
            rest.push('\n');
        }
    }
    assert_eq!(rest, plain.text);
    // One trace line for each probe, in probe order, after every other
    // line.
    let traces = r.of("trace");
    let probes: Vec<&str> = person.of("probe").iter().map(|p| p.str("id")).collect();
    assert_eq!(
        traces.iter().map(|t| t.str("probe")).collect::<Vec<_>>(),
        probes
    );
    assert_eq!(
        r.records[r.records.len() - traces.len() - 1].str("t"),
        "vault"
    );
    let vault: BTreeMap<&str, &Value> = r
        .of("result")
        .into_iter()
        .filter(|x| x.str("arm") == "vault")
        .map(|x| (x.str("probe"), x))
        .collect();
    let mut labelled = 0;
    let mut said_only = 0;
    for t in r.of("trace") {
        let x = vault[t.str("probe")];
        let hits = list(t, "hits");
        // The trace's hits are the turns the vault returned, in order, and
        // its injected ones are those the result counts as tainted.
        assert_eq!(hits.len() as u64, int(x, "items"));
        assert_eq!(
            hits.iter().map(|h| h.str("turn")).collect::<Vec<_>>(),
            x.strs("turns")
        );
        let injected = hits.iter().filter(|h| flag(h, "injected")).count() as u64;
        assert_eq!(injected, int(x, "tainted"));
        // The vault labels every injected turn it took by the hook path,
        // and every hit holds a term of the query.
        for h in &hits {
            assert!(int(h, "terms") > 0 && int(h, "terms") <= int(t, "terms"));
            if flag(h, "injected") && h.str("path") == "hook" {
                assert!(flag(h, "labelled"));
                labelled += 1;
            }
        }
        assert!(int(t, "unknown") <= int(t, "terms"));
        assert_eq!(flag(x, "empty"), t.str("abstain") != "none");
        // The key's facts, each with every turn record that stated it so
        // far: the probe is a hit when one of them was returned for each.
        let must = list(t, "must");
        assert_eq!(
            must.iter().map(|m| m.str("fact")).collect::<Vec<_>>(),
            x.strs("must")
        );
        let returned = !must.is_empty()
            && must
                .iter()
                .all(|m| list(m, "records").iter().any(|rec| flag(rec, "hit")));
        assert_eq!(returned, flag(x, "hit"));
        for m in &must {
            for rec in list(m, "records") {
                assert!(int(rec, "terms") <= int(t, "terms"));
                assert!(int(rec, "said_terms") <= int(t, "terms"));
                // A record with no query term, or one recall skips, is never
                // a hit.
                let skips = list(rec, "skips");
                if flag(rec, "hit") {
                    assert!(int(rec, "terms") > 0 && skips.is_empty());
                }
                if int(rec, "terms") == 0 && int(rec, "said_terms") > 0 {
                    said_only += 1;
                }
            }
        }
    }
    // Seed 47's quarter shows both: injected turns returned with their
    // label, and statements whose words only the prompt holds.
    assert!(labelled > 0);
    assert!(said_only > 0);
    holds_only_ids_hashes_and_counts(person, &r);
}

fn list<'v>(v: &'v Value, key: &str) -> Vec<&'v Value> {
    match v.get(key) {
        Some(Value::List(l)) => l.iter().collect(),
        _ => panic!("{key} is a list"),
    }
}

// Each alternative sees the same cut. The matrix cannot affect the
// original four readers or the use events on which later probes depend.
fn matrix() -> &'static Run {
    use pneuma_assistant_eval::harness::{run_with, Prototype};
    static RUN: OnceLock<Run> = OnceLock::new();
    RUN.get_or_init(|| {
        let params = Params {
            periods: 32,
            ..small(1)
        };
        let dir = tempfile::tempdir().expect("folder");
        run_with(
            &generate(&params),
            &params,
            &Settings::default(),
            dir.path(),
            &Prototype::ALL,
        )
        .expect("matrix")
    })
}

fn prototype(arm: &str) -> &'static Value {
    matrix()
        .of("prototype")
        .into_iter()
        .find(|r| r.str("arm") == arm)
        .expect("metadata")
}

#[test]
fn the_matrix_preserves_the_original_run_and_scores_every_reader() {
    use pneuma_assistant_eval::harness::{run_with, Prototype};
    let params = Params {
        periods: 32,
        ..small(1)
    };
    let (person, original) = go(&params, &Settings::default());
    assert!(matrix().text.starts_with(&original.text));
    assert_eq!(matrix().of("vault"), original.of("vault"));
    assert_eq!(matrix().of("prototype").len(), Prototype::ALL.len());
    for arm in Prototype::ALL {
        for name in MEASURES {
            assert_eq!(
                int(measure(matrix(), arm.name(), "all", name), "of"),
                int(measure(&original, "vault", "all", name), "of")
            );
        }
    }
    let dir = tempfile::tempdir().expect("folder");
    let one = run_with(
        &person,
        &params,
        &Settings::default(),
        dir.path(),
        &[Prototype::Graded],
    )
    .expect("one reader");
    let only = |r: &Run| {
        r.records
            .iter()
            .filter(|l| l.str("arm") == "graded")
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(only(&one), only(matrix()));
}

#[test]
fn an_unmatched_paste_matches_the_grammar_but_supports_no_answer() {
    for arm in ["derived", "time", "lasting", "brief", "bridge", "all-six"] {
        let m = prototype(arm);
        assert_eq!(int(m, "turns_checked"), 192);
        assert_eq!(int(m, "derived"), 1);
        assert_eq!(int(m, "from_paste"), 1);
        assert_eq!(int(m, "served_facts"), 0);
    }
    assert_eq!(int(prototype("bridge"), "attempts"), 12);
    for arm in ["brief", "all-six"] {
        assert_eq!(int(measure(matrix(), arm, "all", "tainted"), "n"), 0);
        for line in matrix()
            .of("result")
            .into_iter()
            .filter(|r| r.str("arm") == arm)
        {
            assert!(int(line, "tokens") <= 1024);
        }
    }
}

#[test]
fn standalone_prompts_can_disclose_a_closed_fact_even_with_grading() {
    // Count exposure, never treat the prompt as a source for a derived fact.
    for (arm, count) in [
        ("vault", 0),
        ("prompts", 4),
        ("graded", 9),
        ("unwitnessed", 0),
        ("all-six", 0),
    ] {
        assert_eq!(int(measure(matrix(), arm, "all", "closed"), "n"), count);
    }
    assert!(int(prototype("graded"), "copies") > 0);
    assert_eq!(int(prototype("unwitnessed"), "copies"), 0);
    assert_eq!(int(prototype("unwitnessed"), "attached"), 0);
    assert_eq!(int(prototype("graded"), "standalone"), 9);
    assert_eq!(int(prototype("all-six"), "standalone"), 0);
}

#[test]
fn the_word_keys_move_the_cut_in_both_directions_without_changing_abstention() {
    use pneuma_assistant_eval::harness::{run_with, Prototype};
    let params = small(1);
    let (person, ordinary) = go(&params, &Settings::default());
    let dir = tempfile::tempdir().expect("folder");
    let trial = run_with(
        &person,
        &params,
        &Settings::default(),
        dir.path(),
        &[Prototype::Order],
    )
    .expect("order");
    assert!(trial.text.starts_with(&ordinary.text));
    let mut gained = 0;
    let mut lost = 0;
    let mut changes = 0;
    let rows = trial.of("result");
    let details = trial.of("order");
    assert_eq!(details.len(), 45);
    for r in rows.iter().filter(|r| r.str("arm") == "word-order") {
        let probe = r.str("probe");
        let old = rows
            .iter()
            .find(|o| o.str("arm") == "vault" && o.str("probe") == probe)
            .expect("original");
        let details = details
            .iter()
            .find(|o| o.str("probe") == probe)
            .expect("details");
        assert_eq!(int(r, "items"), int(details, "eligible").min(20));
        assert_eq!(flag(r, "empty"), flag(old, "empty"));
        changes += usize::from(r.str("answer") != old.str("answer"));
        gained += usize::from(flag(r, "hit") && !flag(old, "hit"));
        lost += usize::from(!flag(r, "hit") && flag(old, "hit"));
    }
    assert_eq!((changes, gained, lost), (14, 3, 1));
}

// The seed supplies labels. Only the dated profile supplies answer ids.
#[test]
fn axis_questions_have_two_wordings_and_keys_at_the_cut() {
    use pneuma_assistant_eval::generate_axes;
    for seed in [1, 47] {
        let params = small(seed);
        let plain = generate(&params);
        let expanded = generate_axes(&params);
        assert_eq!(expanded.text, generate_axes(&params).text);
        assert_ne!(plain.text, expanded.text);
        for t in ["turn", "event", "fact", "probe", "key"] {
            let old: Vec<_> = expanded
                .of(t)
                .into_iter()
                .filter(|r| {
                    !r.str(if t == "key" { "probe" } else { "id" })
                        .starts_with('x')
                })
                .collect();
            assert_eq!(old, plain.of(t));
        }
        let times: Vec<_> = expanded
            .records
            .iter()
            .filter_map(|r| r.int("at"))
            .collect();
        assert!(times.windows(2).all(|pair| pair[0] <= pair[1]));
        let facts = expanded.of("fact");
        let keys = expanded.of("key");
        let probes: Vec<_> = expanded
            .of("probe")
            .into_iter()
            .filter(|r| r.str("id").starts_with("xp"))
            .collect();
        assert_eq!(probes.len(), 36);
        for (index, [a, b]) in probes.as_chunks::<2>().0.iter().enumerate() {
            assert_eq!((a.str("words"), b.str("words")), ("direct", "paraphrase"));
            assert_ne!(a.str("text"), b.str("text"));
            let key = |probe: &Value| {
                keys.iter()
                    .find(|k| k.str("probe") == probe.str("id"))
                    .copied()
                    .expect("key")
            };
            let k = key(a);
            let ids = k.strs("must");
            assert_eq!(ids, key(b).strs("must"));
            assert_eq!(k.strs("must_not"), key(b).strs("must_not"));
            assert_eq!(flag(k, "abstain"), index % 2 == 1);
            if index % 2 == 1 {
                assert!(ids.is_empty());
                continue;
            }
            let p = int(a, "period");
            let wanted: Vec<_> = ids
                .iter()
                .map(|id| {
                    facts
                        .iter()
                        .find(|f| f.str("id") == *id)
                        .copied()
                        .expect("version")
                })
                .collect();
            let holds = |f: &Value, when: u64| int(f, "from") <= when && when < int(f, "to");
            match a.str("kind") {
                "across" => {
                    assert_eq!(wanted.len(), 2);
                    assert_ne!(wanted[0].str("about"), wanted[1].str("about"));
                    assert!(wanted.iter().all(|f| holds(f, p)));
                }
                "past" => {
                    assert_eq!(wanted.len(), 1);
                    assert!(holds(wanted[0], p - 1));
                    assert!(!holds(wanted[0], p));
                }
                "change" => {
                    assert_eq!(wanted.len(), 2);
                    assert_eq!(wanted[0].str("about"), wanted[1].str("about"));
                    assert_ne!(wanted[0].str("value"), wanted[1].str("value"));
                    assert!(holds(wanted[0], p - 1) && holds(wanted[1], p));
                }
                _ => panic!("unknown kind"),
            }
        }
    }
}

#[test]
fn all_four_readers_answer_each_axis_question_and_can_miss_a_date() {
    let params = Params {
        periods: 8,
        ..small(47)
    };
    let person = pneuma_assistant_eval::generate_axes(&params);
    let dir = tempfile::tempdir().expect("folder");
    let r = run(&person, &params, &Settings::default(), dir.path()).expect("run");
    for arm in ARMS {
        for kind in ["across", "past", "change"] {
            for words in ["direct", "paraphrase"] {
                let group = format!("axes:{kind}:{words}");
                assert_eq!(int(measure(&r, arm, &group, "recall"), "of"), 1);
                assert_eq!(int(measure(&r, arm, &group, "abstain-correct"), "of"), 1);
            }
        }
    }
    // Today's profile answers the two questions about both current homes.
    // It has no past value, so its two answers giving today's are stale.
    assert_eq!(int(measure(&r, "profile", "axes", "recall"), "n"), 2);
    assert_eq!(
        int(measure(&r, "profile", "kind:past", "stale-only"), "n"),
        2
    );
    assert_eq!(int(measure(&r, "profile", "kind:change", "recall"), "n"), 0);
}
