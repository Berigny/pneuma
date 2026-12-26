//! RULE-59-10: a checked fact rests on the person's own witnessed prompt
//! and the reply that confirms it, on the scripted histories. A question
//! the closed list holds gets paired facts or nothing; one it does not
//! hold gets the ordinary answer, unchanged. No fact rests on a tainted,
//! withdrawn or erased record. Each probe's own line says what the pairing
//! cost and whether another record disputes the value served, and the
//! second reader withholds exactly the topics a later record disputes. The
//! same seed gives the same bytes, and the readers leave the ordinary
//! arms' lines as they were.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use pneuma_assistant_eval::harness::{run, run_with, Prototype, Run, Settings};
use pneuma_assistant_eval::{generate, Params, Person, Value};

/// E59-T09's widest reader, then the two of this ticket, at the same cuts.
const ARMS: [Prototype; 3] = [
    Prototype::StatedReplace,
    Prototype::Paired,
    Prototype::PairedHeld,
];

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
    let r = run_with(&person, &params, &Settings::default(), dir.path(), &ARMS).expect("the run");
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

/// Each probe's line of one kind for an arm, by probe id.
fn lines<'r>(r: &'r Run, kind: &str, arm: &str) -> BTreeMap<&'r str, &'r Value> {
    r.of(kind)
        .into_iter()
        .filter(|x| x.str("arm") == arm)
        .map(|x| (x.str("probe"), x))
        .collect()
}

#[test]
fn a_listed_question_gets_paired_facts_or_nothing() {
    let mut served = 0;
    let mut doubted = 0;
    let mut withheld = 0;
    // Seed 3's history holds a record off the hook path that gives a
    // later value for a topic, which seed 47's does not.
    let other = go(3);
    for (person, r) in [seed47(), &other] {
        let kinds: BTreeMap<&str, &str> = person
            .of("probe")
            .into_iter()
            .map(|p| (p.str("id"), p.str("kind")))
            .collect();
        let vault = lines(r, "result", "vault");
        let alone = lines(r, "result", "stated-replace");
        let paired = lines(r, "result", "paired");
        let held = lines(r, "result", "paired-held");
        let notes = lines(r, "paired", "paired");
        let held_notes = lines(r, "paired", "paired-held");
        assert_eq!(paired.len(), kinds.len());
        assert_eq!(held.len(), kinds.len());
        for (probe, x) in &paired {
            let y = held[probe];
            if kinds[probe] == "unknown" {
                // Not on the list: the ordinary answer, as it was, and no
                // line of the pairing.
                assert_eq!(x.str("answer"), vault[probe].str("answer"), "{probe}");
                assert_eq!(y.str("answer"), vault[probe].str("answer"), "{probe}");
                assert!(!notes.contains_key(probe), "{probe}");
                continue;
            }
            let note = notes[probe];
            for answer in [x, y] {
                assert_eq!(
                    answer.int("tainted"),
                    Some(0),
                    "{probe} rests on a tainted record"
                );
                assert!(
                    answer.strs("closed").is_empty(),
                    "{probe} gives a closed fact"
                );
                if flag(answer, "abstain") {
                    assert!(
                        flag(answer, "empty"),
                        "{probe} answers with no fact to give"
                    );
                }
            }
            // The line says what the answer holds.
            let values = note.int("values").expect("a count");
            assert_eq!(values == 0, flag(x, "empty"), "{probe}");
            // A reply alone supports nothing, so the pairing never answers
            // where the reply-only reader has no value of its own to give.
            let lost = note.str("lost");
            if !lost.is_empty() {
                assert!(flag(note, "reply_alone") && values == 0, "{probe}");
                assert!(!flag(alone[probe], "empty"), "{probe}");
            }
            // Doubt is of a value served, and a later record is a record.
            let doubt = flag(note, "doubt");
            let later = flag(note, "doubt_later");
            assert!(!doubt || values > 0, "{probe}");
            assert!(!later || doubt, "{probe}");
            assert!(
                !flag(note, "withheld"),
                "{probe}: the first reader withholds nothing"
            );
            // The second reader differs only where a later record disputes
            // the value: there it gives nothing.
            let kept_back = flag(held_notes[probe], "withheld");
            assert_eq!(kept_back, later, "{probe}");
            if kept_back {
                assert!(flag(y, "empty"), "{probe}");
                withheld += 1;
            } else {
                assert_eq!(y.str("answer"), x.str("answer"), "{probe}");
            }
            served += u64::from(values > 0);
            doubted += u64::from(doubt);
        }
    }
    assert!(served > 0, "the readers served no fact");
    assert!(doubted > 0, "no probe shows a topic in doubt");
    assert!(withheld > 0, "no probe shows a withheld topic");
}

#[test]
fn the_readers_report_their_lists_and_what_the_pairing_cost() {
    let (_, r) = seed47();
    let protos = r.of("prototype");
    assert_eq!(protos.len(), ARMS.len());
    for arm in Prototype::PAIRED {
        let line = protos
            .iter()
            .find(|l| l.str("arm") == arm.name())
            .expect("the arm's line");
        assert_eq!(line.str("predicates"), "lasting-facts-predicates/1");
        assert_eq!(line.str("lasting"), "lasting-facts-lasting/1");
        assert_eq!(line.str("questions"), "assistant-eval-questions/0");
        assert_eq!(line.str("says"), "assistant-eval-says/0");
        assert_eq!(line.str("replaces"), "assistant-eval-replaces/0");
        let n = |key: &str| line.int(key).unwrap_or_else(|| panic!("{key} is a count"));
        assert!(n("witnessed_prompts") > 0);
        assert!(n("sources") > 0 && n("sources") <= n("stating_turns"));
        assert!(n("silent") <= n("placed"));
        assert!(n("lost_unpaired") + n("lost_grade") + n("lost_undecided") <= n("silent"));
        assert!(n("in_doubt_later") <= n("in_doubt") && n("in_doubt") <= n("placed"));
        // The counts are the probes' own lines, added up.
        let notes = lines(r, "paired", arm.name());
        assert_eq!(notes.len() as u64, n("placed"));
        let count = |f: &dyn Fn(&Value) -> bool| notes.values().filter(|x| f(x)).count() as u64;
        assert_eq!(count(&|x| x.int("values") == Some(0)), n("silent"));
        assert_eq!(count(&|x| x.str("lost") == "unpaired"), n("lost_unpaired"));
        assert_eq!(count(&|x| x.str("lost") == "grade"), n("lost_grade"));
        assert_eq!(
            count(&|x| x.str("lost") == "undecided"),
            n("lost_undecided")
        );
        assert_eq!(count(&|x| flag(x, "doubt")), n("in_doubt"));
        assert_eq!(count(&|x| flag(x, "doubt_later")), n("in_doubt_later"));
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
