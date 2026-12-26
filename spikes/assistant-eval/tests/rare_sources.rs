//! E63-T02. Compare read-only retrieval of fresh synthetic single mentions.
#![allow(clippy::unwrap_used)]

mod rare_support;

use std::collections::BTreeSet;

use pneuma_capture::ActKind;
use pneuma_profile::{FactLog, Seq};
use pneuma_recall::Verifier;
use rare_support::*;

impl Read {
    fn arms(&self) -> [&Option<Answer>; 4] {
        [
            &self.window,
            &self.ordinary,
            &self.retained,
            &self.independent,
        ]
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Counts {
    facts: [usize; 4],
    independent_subjects: BTreeSet<&'static str>,
    two_eligible_pairs: usize,
    questions: [usize; 4],
    withheld: [usize; 4],
    wrong: [usize; 4],
    fact_gains: [usize; 3],
    fact_losses: [usize; 3],
    question_gains: [usize; 3],
    question_losses: [usize; 3],
}

fn paired(candidate: bool, baseline: bool, gains: &mut usize, losses: &mut usize) {
    *gains += usize::from(candidate && !baseline);
    *losses += usize::from(baseline && !candidate);
}

fn measure(person: &Journal, observer: &Journal, age: i64) -> Counts {
    let mut counts = Counts::default();
    for target in TARGETS {
        let mut facts = [false; 4];
        let mut two_eligible_pairs = false;
        for wording in target.predicate.questions() {
            let got = read(
                person,
                observer,
                &format!("{}: {wording}", target.subject),
                age,
            );
            two_eligible_pairs |= got.two_eligible_pairs;
            let mut hit = [false; 4];
            for (arm, answer) in got.arms().into_iter().enumerate() {
                hit[arm] = answer
                    .as_ref()
                    .is_some_and(|answer| answer.value == target.value);
                facts[arm] |= hit[arm];
                counts.questions[arm] += usize::from(hit[arm]);
                counts.withheld[arm] += usize::from(answer.is_none());
                counts.wrong[arm] += usize::from(answer.is_some() && !hit[arm]);
            }
            for baseline in 0..3 {
                paired(
                    hit[3],
                    hit[baseline],
                    &mut counts.question_gains[baseline],
                    &mut counts.question_losses[baseline],
                );
            }
        }
        for (arm, hit) in facts.into_iter().enumerate() {
            counts.facts[arm] += usize::from(hit);
        }
        if facts[3] {
            counts.independent_subjects.insert(target.subject);
        }
        counts.two_eligible_pairs += usize::from(two_eligible_pairs);
        for baseline in 0..3 {
            paired(
                facts[3],
                facts[baseline],
                &mut counts.fact_gains[baseline],
                &mut counts.fact_losses[baseline],
            );
        }
    }
    counts
}

#[test]
fn distinct_rare_facts_and_repeated_questions_at_three_ages() {
    let mut panel = OriginalPanel::new();
    let prompt_grades = |journal: &Journal| {
        journal
            .pairs
            .iter()
            .map(|pair| journal.w.prompts.grade(&pair.prompt))
            .collect::<Vec<_>>()
    };
    let head = |journal: &Journal| {
        journal
            .w
            .vault()
            .facts()
            .upto(Seq(u64::MAX))
            .last()
            .unwrap()
            .seq
    };
    let mut supported = BTreeSet::from(["Nivra", "Pelru", "Cendar", "Ombrin"]);
    for (age, expected) in AGES.into_iter().zip([4, 5, 6]) {
        panel.advance(age);
        let (person, observer) = (&mut panel.person, &mut panel.observer);
        if age == 92 {
            supported.insert("Jalvek");
        }
        if age == 456 {
            supported.insert("Tezri");
        }
        let grades = person.w.state.records().to_vec();
        let observer_grades = observer.w.state.records().to_vec();
        let prompts = (prompt_grades(person), prompt_grades(observer));
        let heads = (head(person), head(observer));
        let counts = measure(person, observer, age);
        assert_eq!(counts.facts, [0, 0, 11, expected], "{age}: {counts:?}");
        assert_eq!(counts.independent_subjects, supported);
        assert_eq!(
            counts.two_eligible_pairs,
            expected + 1,
            "include the disagreeing pair"
        );
        assert_eq!(counts.questions, [0, 0, 22, 2 * expected], "{age}");
        assert_eq!(counts.withheld, [24, 24, 2, 24 - 2 * expected], "{age}");
        assert_eq!(counts.wrong, [0; 4], "{age}");
        assert_eq!(counts.fact_gains, [expected, expected, 0]);
        assert_eq!(counts.fact_losses, [0, 0, 11 - expected]);
        assert_eq!(counts.question_gains, [2 * expected, 2 * expected, 0]);
        assert_eq!(counts.question_losses, [0, 0, 22 - 2 * expected]);
        assert_eq!((head(person), head(observer)), heads);
        assert_eq!(person.w.state.records(), grades.as_slice());
        assert_eq!(observer.w.state.records(), observer_grades.as_slice());
        person.replay();
        observer.replay();
        assert_eq!(measure(person, observer, age), counts);
        assert_eq!((prompt_grades(person), prompt_grades(observer)), prompts);
        assert_eq!(person.w.state.records(), grades.as_slice());
        assert_eq!(observer.w.state.records(), observer_grades.as_slice());
        eprintln!("age {age}: {counts:?}");
    }
}

#[test]
fn a_duplicate_and_a_thin_or_unbound_path_cannot_supply_independent_support() {
    let mut person = Journal::new(Path::Person);
    let mut observer = Journal::new(Path::Observer);
    let source = "Tovrin relies on device Linset dial.";
    let q = "Tovrin: device?";
    report(
        &mut person,
        Some(Origin::Reporter),
        source,
        false,
        false,
        true,
    );
    let early = read(&person, &observer, q, 0);
    assert_eq!(early.window.as_ref().unwrap().value, "Linset dial");
    assert_eq!(early.ordinary.as_ref().unwrap().value, "Linset dial");
    assert!(early.independent.is_none());
    let duplicate = "I state: Tovrin relies on device Linset dial.";
    observer.pair(
        Some(Origin::Reporter),
        duplicate,
        "Recorded report: Tovrin relies on device Linset dial.",
        duplicate,
        false,
    );
    let observation = "I observed: Tovrin uses the device Linset dial.";
    observer.pair(
        Some(Origin::Observer),
        observation,
        "Recorded inspection: Tovrin uses the device Perin lock.",
        observation,
        false,
    );
    report(
        &mut observer,
        Some(Origin::Observer),
        "Tovrin uses the device Linset dial.",
        true,
        false,
        true,
    );
    report(
        &mut observer,
        Some(Origin::Observer),
        "Tovrin uses the device Linset dial.",
        false,
        false,
        false,
    );
    person.paste(source);
    assert!(read(&person, &observer, q, 23).independent.is_none());

    report(
        &mut observer,
        Some(Origin::Observer),
        "Tovrin uses the device Linset dial.",
        false,
        false,
        true,
    );
    let yes = read(&person, &observer, q, 23).independent.unwrap();
    assert_eq!(yes.value, "Linset dial");
    assert_eq!(yes.cites.iter().collect::<BTreeSet<_>>().len(), 4);
    assert_ne!(person.w.folder(), observer.w.folder());
    for (i, id) in yes.cites.iter().enumerate() {
        let owner = if i < 2 { &person } else { &observer };
        let other = if i < 2 { &observer } else { &person };
        assert!(owner.w.vault().verified(id).unwrap());
        assert!(other.w.vault().facts().by_id(id).is_none());
    }
    assert!(read(&person, &observer, "Aderin: device?", 23)
        .independent
        .is_none());
    assert!(read(&person, &observer, "Tovrin: allergy?", 23)
        .independent
        .is_none());
}

#[test]
fn a_copy_recaptured_with_observer_wording_keeps_its_primary_origin() {
    let mut person = Journal::new(Path::Person);
    let mut observer = Journal::new(Path::Observer);
    let question = "Ferlun: device?";
    report(
        &mut person,
        Some(Origin::Reporter),
        "Ferlun uses the device Saren dial.",
        false,
        false,
        true,
    );
    // The same assertion is copied into an observer session and reworded.
    report(
        &mut observer,
        Some(Origin::Reporter),
        "Ferlun relies on device Saren dial.",
        false,
        false,
        true,
    );
    let got = read(&person, &observer, question, 23);
    assert_eq!(got.retained.unwrap().value, "Saren dial");
    assert!(
        got.independent.is_none(),
        "the recaptured copy supplied independent support"
    );
    assert!(!got.two_eligible_pairs);

    report(
        &mut observer,
        None,
        "Ferlun relies on device Saren dial.",
        false,
        false,
        true,
    );
    let got = read(&person, &observer, question, 23);
    assert!(
        got.independent.is_none(),
        "an unknown origin supplied independent support"
    );
    assert!(!got.two_eligible_pairs);
    observer.replay();
    assert_eq!(read(&person, &observer, question, 23), got);

    report(
        &mut observer,
        Some(Origin::Observer),
        "Ferlun relies on device Saren dial.",
        false,
        false,
        true,
    );
    let got = read(&person, &observer, question, 23);
    assert!(got.two_eligible_pairs);
    assert_eq!(got.independent.unwrap().cites[3], observer.pairs[2].reply);

    let binding = observer.origins.remove(&observer.pairs[2].reply).unwrap();
    observer
        .origins
        .insert(observer.pairs[0].reply.clone(), binding);
    let got = read(&person, &observer, question, 23);
    assert!(!got.two_eligible_pairs);
    assert!(
        got.independent.is_none(),
        "a binding for another prompt passed"
    );
}

#[test]
fn corrections_and_late_imports_do_not_resolve_an_independent_disagreement() {
    let mut person = Journal::new(Path::Person);
    let mut observer = Journal::new(Path::Observer);
    let q = "Veltin: device?";
    report(
        &mut person,
        Some(Origin::Reporter),
        "Veltin uses the device Arol reel.",
        false,
        false,
        true,
    );
    report(
        &mut observer,
        Some(Origin::Observer),
        "Veltin relies on device Perra spool.",
        false,
        false,
        true,
    );
    let old = read(&person, &observer, q, 0);
    assert_eq!(old.retained.unwrap().value, "Arol reel");
    assert!(old.independent.is_none());
    assert!(old.two_eligible_pairs);

    person.w.wait(23);
    observer.w.wait(23);
    report(
        &mut person,
        Some(Origin::Reporter),
        "Veltin uses the device Perra spool.",
        false,
        true,
        true,
    );
    let corrected = read(&person, &observer, q, 23);
    assert_eq!(corrected.independent.unwrap().value, "Perra spool");
    person.w.wait(69);
    observer.w.wait(69);
    person.paste("Veltin uses the device Perra spool.");
    assert_eq!(
        read(&person, &observer, q, 92).independent.unwrap().value,
        "Perra spool"
    );
    // An old notebook arrives late. The independent arm withholds a
    // correct available answer, and neither arm selects the imported value.
    person.paste("Veltin uses the device Arol reel.");
    let late = read(&person, &observer, q, 92);
    assert_eq!(late.retained.unwrap().value, "Perra spool");
    assert!(late.independent.is_none());
    let import = person.imports.last().unwrap();
    person.w.act(import, ActKind::Withdraw).unwrap();
    assert_eq!(
        read(&person, &observer, q, 92).independent.unwrap().value,
        "Perra spool"
    );

    report(
        &mut person,
        Some(Origin::Reporter),
        "Veltin relies on device Felran box.",
        false,
        false,
        true,
    );
    let disagreement = read(&person, &observer, q, 92);
    assert!(disagreement.retained.is_none());
    assert!(disagreement.independent.is_none());
}

#[test]
fn withdrawal_and_erasure_of_each_side_block_the_four_citation_answer_after_replay() {
    let q = "Sarevi: what rule persists?";
    for path in [Path::Person, Path::Observer] {
        for is_prompt in [true, false] {
            for erase in [true, false] {
                let mut person = Journal::new(Path::Person);
                let mut observer = Journal::new(Path::Observer);
                report(
                    &mut person,
                    Some(Origin::Reporter),
                    "Sarevi follows the standing rule seal the blue box.",
                    false,
                    false,
                    true,
                );
                report(
                    &mut observer,
                    Some(Origin::Observer),
                    "Sarevi keeps the standing instruction seal the blue box.",
                    false,
                    false,
                    true,
                );
                person.w.wait(456);
                observer.w.wait(456);
                assert_eq!(
                    read(&person, &observer, q, 456)
                        .independent
                        .unwrap()
                        .cites
                        .len(),
                    4
                );
                let changed = if path == Path::Person {
                    &mut person
                } else {
                    &mut observer
                };
                let pair = &changed.pairs[0];
                let id = if is_prompt {
                    pair.prompt.clone()
                } else {
                    pair.reply.clone()
                };
                if erase {
                    erase_source(changed, &id);
                } else {
                    withdraw(changed, &id, is_prompt);
                }
                let after = read(&person, &observer, q, 456);
                assert!(
                    after.independent.is_none(),
                    "{path:?} prompt={is_prompt} erased={erase}"
                );
                if path == Path::Observer {
                    let retained = after.retained.as_ref().unwrap();
                    assert!(!retained.cites.contains(&id));
                } else {
                    assert!(after.retained.is_none());
                }
                person.replay();
                observer.replay();
                assert_eq!(read(&person, &observer, q, 456), after);
            }
        }
    }
}
