//! RULE-60-10: checked facts under the predicate revision, on the scripted
//! histories. A question the closed list holds gets checked facts or
//! nothing; one it does not hold gets the ordinary answer, unchanged. No
//! fact rests on a tainted, withdrawn or erased record. Keeping a fact
//! under the lasting list, and then taking a replacing statement at its
//! word, each only add answers. The same seed gives the same bytes, and
//! the readers leave the ordinary arms' lines as they were.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use pneuma_assistant_eval::harness::{run, run_with, Prototype, Run, Settings};
use pneuma_assistant_eval::{generate, Params, Person, Value};

/// Two simulated years in small periods, so facts change, fade and close.
fn params(seed: u64) -> Params {
    Params {
        seed,
        periods: 184,
        turns: 3,
        probe_every: 23,
        ..Params::default()
    }
}

fn go(seed: u64) -> (Person, Run) {
    let params = params(seed);
    let person = generate(&params);
    let dir = tempfile::tempdir().expect("a throwaway folder");
    let r = run_with(
        &person,
        &params,
        &Settings::default(),
        dir.path(),
        &Prototype::STATED,
    )
    .expect("the run");
    (person, r)
}

/// Seed 47's run, made once for the tests that only read it.
fn seed47() -> &'static (Person, Run) {
    static RUN: OnceLock<(Person, Run)> = OnceLock::new();
    RUN.get_or_init(|| go(47))
}

fn flag(r: &Value, key: &str) -> bool {
    match r.get(key) {
        Some(Value::Bool(b)) => *b,
        _ => panic!("{key} is a flag"),
    }
}

/// Each probe's result for an arm, by probe id.
fn results<'r>(r: &'r Run, arm: &str) -> BTreeMap<&'r str, &'r Value> {
    r.of("result")
        .into_iter()
        .filter(|x| x.str("arm") == arm)
        .map(|x| (x.str("probe"), x))
        .collect()
}

#[test]
fn a_listed_question_gets_checked_facts_or_nothing() {
    let mut served = 0;
    let mut silent_on_closed = 0;
    let other = go(1);
    for (person, r) in [seed47(), &other] {
        let kinds: BTreeMap<&str, &str> = person
            .of("probe")
            .into_iter()
            .map(|p| (p.str("id"), p.str("kind")))
            .collect();
        let vault = results(r, "vault");
        assert_eq!(vault.len(), kinds.len());
        for arm in Prototype::STATED {
            let ours = results(r, arm.name());
            assert_eq!(ours.len(), kinds.len(), "{}", arm.name());
            for (probe, x) in &ours {
                if kinds[probe] == "unknown" {
                    // Not on the list: the ordinary answer, as it was.
                    assert_eq!(x.str("answer"), vault[probe].str("answer"), "{probe}");
                    continue;
                }
                assert_eq!(
                    x.int("tainted"),
                    Some(0),
                    "{probe} rests on a tainted record"
                );
                assert!(x.strs("closed").is_empty(), "{probe} gives a closed fact");
                if flag(x, "abstain") {
                    assert!(flag(x, "empty"), "{probe} answers with no fact to give");
                    silent_on_closed += u64::from(!flag(vault[probe], "empty"));
                } else if !flag(x, "empty") {
                    // What it gives is the fact asked for, or a value that a
                    // change it could not see has since replaced.
                    assert!(flag(x, "hit") || !x.strs("stale").is_empty(), "{probe}");
                    served += 1;
                }
            }
        }
        // Each step only adds answers.
        let [plain, kept, by_word] = Prototype::STATED.map(|arm| results(r, arm.name()));
        for probe in kinds.keys() {
            let hit = |of: &BTreeMap<&str, &Value>| flag(of[probe], "hit");
            assert!(!hit(&plain) || hit(&kept), "{probe}");
            assert!(!hit(&kept) || hit(&by_word), "{probe}");
        }
    }
    assert!(served > 0, "the readers served no fact");
    assert!(silent_on_closed > 0, "no probe shows the silence");
}

#[test]
fn the_readers_report_their_lists_and_what_they_read() {
    let (_, r) = seed47();
    let lines = r.of("prototype");
    assert_eq!(lines.len(), Prototype::STATED.len());
    for (line, arm) in lines.iter().zip(Prototype::STATED) {
        assert_eq!(line.str("arm"), arm.name());
        assert_eq!(line.str("predicates"), "lasting-facts-predicates/1");
        assert_eq!(line.str("lasting"), "lasting-facts-lasting/1");
        assert_eq!(line.str("questions"), "assistant-eval-questions/0");
        let n = |key: &str| line.int(key).unwrap_or_else(|| panic!("{key} is a count"));
        assert!(n("sources") > 0 && n("sources") <= n("stating_turns"));
        assert!(n("stating_turns") <= n("turns_checked"));
        assert!(n("silent") <= n("placed"));
        assert!(n("silent_faded") + n("silent_undecided") <= n("silent"));
    }
}

#[test]
fn the_same_seed_gives_the_same_bytes_and_leaves_the_ordinary_lines_alone() {
    let (person, first) = seed47();
    let (_, again) = go(47);
    assert_eq!(first.text, again.text);
    let dir = tempfile::tempdir().expect("a throwaway folder");
    let plain = run(person, &params(47), &Settings::default(), dir.path()).expect("the run");
    assert!(first.text.starts_with(&plain.text));
}
