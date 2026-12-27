//! E64-T03. A retained first-person report carries attribution and citations.
#![allow(clippy::unwrap_used)]

mod rare_support;

use std::collections::BTreeMap;

use pneuma_profile::{period_of, FactLog, Kind, Period, RecordId, Seq, Timestamp};
use pneuma_recall::Verifier;
use rare_support::{
    eligible, erase_source, field, live_text, query, read, read_in_slot, statement, unique,
    withdraw, Answer, Journal, Origin, OriginalPanel, Path, Predicate, Read, Slot, Stated, Words,
    AGES, BUDGET, HERE, PERIOD, T0,
};

use Predicate::{Allergy, Device, Instruction};

const LOAN_MAX_AGE: i64 = 22;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
enum Withheld {
    UnrecognizedQuestion,
    NoEligiblePair,
    NoOwnStatement,
    Disagreement,
    NeedsFresherEvidence,
    Budget,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum Support {
    IndependentAgreement,
    PersonReported {
        speaker: String,
        source_period: Period,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct AnswerWithSupport {
    evidence: Answer,
    support: Support,
}

fn subject_word(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_alphabetic())
}

fn filed(text: &str) -> Option<Stated> {
    let text = text.strip_prefix("Filed note: ")?.strip_suffix('.')?;
    [
        (Allergy, " identifies this allergen: "),
        (Instruction, " gave this standing instruction: "),
        (Device, " reports this device on loan: "),
    ]
    .into_iter()
    .find_map(|(predicate, middle)| {
        let (subject, value) = text.split_once(middle)?;
        (subject_word(subject) && simple_value(value)).then(|| Stated {
            subject: subject.into(),
            predicate,
            value: value.into(),
        })
    })
}

fn simple_value(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|b| b.is_ascii_alphabetic() || b == b' ' || b == b'-')
}

fn holdout_words(path: Path, origin: Origin, prompt: &str, reply: &str) -> Option<Words> {
    let stated = filed(reply)?;
    let first_person = match (path, origin) {
        (Path::Person, Origin::Speaker { subject, .. }) if subject == stated.subject => {
            let wording = match stated.predicate {
                Allergy => ("I cannot have ", " because of allergy."),
                Instruction => ("My standing request is ", "."),
                Device => ("I have ", " on loan at present."),
            };
            prompt
                .strip_prefix(wording.0)
                .and_then(|v| v.strip_suffix(wording.1))
                == Some(stated.value.as_str())
        }
        _ => false,
    };
    let witnessed_other = match path {
        Path::Person => "I am relaying: ",
        Path::Observer => "I observed this for the file: ",
    };
    if !first_person
        && prompt
            .strip_prefix(witnessed_other)
            .and_then(statement)
            .as_ref()
            != Some(&stated)
    {
        return None;
    }
    let needs_fresh_evidence = stated.predicate == Device;
    Some(Words {
        stated,
        correction: false,
        first_person,
        needs_fresh_evidence,
    })
}

fn current_statement(text: &str) -> Option<Stated> {
    filed(text)
        .or_else(|| statement(text))
        .or_else(|| statement(text.strip_prefix("Recorded report: ")?))
        .or_else(|| statement(text.strip_prefix("Recorded inspection: ")?))
}

fn contrary(journal: &Journal, stated: &Stated) -> bool {
    // An unbound or Thin reply can raise doubt without qualifying as evidence.
    // Past-tense imports outside the current grammar supply neither.
    journal
        .w
        .vault()
        .facts()
        .upto(Seq(u64::MAX))
        .iter()
        .filter(|item| {
            item.record.kind == Kind::Turn && field(&item.record.data, "scope") == Some(HERE)
        })
        .map(|item| &item.id)
        .filter(|id| {
            journal
                .w
                .state
                .record(id)
                .is_some_and(|v| !v.erased && !v.withdrawn && !v.tainted)
        })
        .filter_map(|id| live_text(&journal.w, id))
        .filter_map(|text| current_statement(&text))
        .any(|other| other.slot() == stated.slot() && other.value != stated.value)
}

fn bounded(
    person: &Journal,
    observer: &Journal,
    slot: Slot<'_>,
    age: i64,
    base: &Read,
) -> Result<AnswerWithSupport, Withheld> {
    let primary = eligible(person, slot);
    if primary.is_empty() {
        return Err(Withheld::NoEligiblePair);
    }
    let chosen = unique(&primary).ok_or(Withheld::Disagreement)?;
    if contrary(person, &chosen.stated) || contrary(observer, &chosen.stated) {
        return Err(Withheld::Disagreement);
    }
    let now = period_of(Timestamp {
        secs: T0 + age * PERIOD + 3600,
        nanos: 0,
    });
    if chosen.needs_fresh_evidence && now.0 - chosen.written.0 > LOAN_MAX_AGE {
        return Err(Withheld::NeedsFresherEvidence);
    }
    if let Some(answer) = &base.independent {
        return Ok(AnswerWithSupport {
            evidence: answer.clone(),
            support: Support::IndependentAgreement,
        });
    }
    if !chosen.first_person {
        return Err(Withheld::NoOwnStatement);
    }
    if chosen.cost > BUDGET {
        return Err(Withheld::Budget);
    }
    Ok(AnswerWithSupport {
        evidence: Answer::single(chosen),
        support: Support::PersonReported {
            speaker: chosen.stated.subject.clone(),
            source_period: chosen.written,
        },
    })
}

const QUESTIONS: [(Predicate, [&str; 2]); 3] = [
    (
        Allergy,
        [
            "Which allergen is on file for ",
            "What allergy is recorded for ",
        ],
    ),
    (
        Instruction,
        [
            "Which standing request is noted for ",
            "What rule is kept on file for ",
        ],
    ),
    (
        Device,
        [
            "Which device is on loan to ",
            "What equipment is recorded on loan to ",
        ],
    ),
];

fn holdout_query(text: &str) -> Option<Slot<'_>> {
    let text = text.strip_suffix('?')?;
    QUESTIONS
        .iter()
        .flat_map(|(predicate, leads)| leads.iter().map(move |lead| (*predicate, lead)))
        .find_map(|(predicate, lead)| {
            let subject = text.strip_prefix(lead)?;
            subject_word(subject).then_some(Slot { subject, predicate })
        })
}

fn first_person(predicate: Predicate, value: &str) -> String {
    match predicate {
        Allergy => format!("I cannot have {value} because of allergy."),
        Instruction => format!("My standing request is {value}."),
        Device => format!("I have {value} on loan at present."),
    }
}

fn filed_reply(subject: &str, predicate: Predicate, value: &str) -> String {
    let verb = match predicate {
        Allergy => "identifies this allergen",
        Instruction => "gave this standing instruction",
        Device => "reports this device on loan",
    };
    format!("Filed note: {subject} {verb}: {value}.")
}

fn statement_text(subject: &str, predicate: Predicate, value: &str) -> String {
    let verb = match predicate {
        Allergy => "has an allergy to",
        Instruction => "follows the standing rule",
        Device => "relies on device",
    };
    format!("{subject} {verb} {value}.")
}

fn speaker(subject: &'static str, actor: &'static str) -> Origin {
    Origin::Speaker { actor, subject }
}

struct Histories {
    person: Journal,
    observer: Journal,
    origin: Origin,
    age: i64,
}

impl Histories {
    fn new(origin: Origin) -> Self {
        Self {
            person: Journal::with_words(Path::Person, origin, holdout_words),
            observer: Journal::with_words(Path::Observer, Origin::Observer, holdout_words),
            origin,
            age: 0,
        }
    }

    fn own(&mut self, subject: &str, predicate: Predicate, value: &str, thin: bool) -> RecordId {
        let prompt = first_person(predicate, value);
        let reply = filed_reply(subject, predicate, value);
        self.person
            .pair(Some(self.origin), &prompt, &reply, &prompt, thin);
        self.person.pairs.last().unwrap().reply.clone()
    }

    fn relay(&mut self, subject: &str, predicate: Predicate, value: &str) {
        let prompt = format!(
            "I am relaying: {}",
            statement_text(subject, predicate, value)
        );
        let reply = filed_reply(subject, predicate, value);
        self.person
            .pair(Some(self.origin), &prompt, &reply, &prompt, false);
    }

    fn observe(&mut self, subject: &str, predicate: Predicate, value: &str, origin: Origin) {
        let prompt = format!(
            "I observed this for the file: {}",
            statement_text(subject, predicate, value)
        );
        let reply = filed_reply(subject, predicate, value);
        self.observer
            .pair(Some(origin), &prompt, &reply, &prompt, false);
    }

    fn at(&mut self, age: i64) {
        assert!(age >= self.age);
        self.person.w.wait(age - self.age);
        self.observer.w.wait(age - self.age);
        self.age = age;
    }

    fn ask(&self, question: &str) -> (Read, Result<AnswerWithSupport, Withheld>) {
        let Some(slot) = holdout_query(question) else {
            return (Read::default(), Err(Withheld::UnrecognizedQuestion));
        };
        let base = read_in_slot(&self.person, &self.observer, question, self.age, slot);
        let given = bounded(&self.person, &self.observer, slot, self.age, &base);
        (base, given)
    }

    fn replay(&mut self) {
        self.person.replay();
        self.observer.replay();
    }
}

#[derive(Debug, Default, Eq, PartialEq)]
struct Totals {
    facts: [usize; 4],
    questions: [usize; 4],
    wrong: [usize; 4],
    fact_gains: [usize; 3],
    fact_losses: [usize; 3],
    question_gains: [usize; 3],
    question_losses: [usize; 3],
    attributed: usize,
    withheld: BTreeMap<Withheld, usize>,
}

fn compare(hits: [bool; 4], wins: &mut [usize; 3], losses: &mut [usize; 3]) {
    for (i, baseline) in hits[..3].iter().copied().enumerate() {
        wins[i] += usize::from(hits[3] && !baseline);
        losses[i] += usize::from(baseline && !hits[3]);
    }
}

impl Totals {
    fn fact(
        &mut self,
        wanted: &str,
        observations: [(Read, Result<AnswerWithSupport, Withheld>); 2],
    ) {
        let mut facts = [false; 4];
        for (read, bounded) in observations {
            match &bounded {
                Ok(answer) if matches!(answer.support, Support::PersonReported { .. }) => {
                    self.attributed += 1;
                }
                Err(reason) => *self.withheld.entry(*reason).or_default() += 1,
                _ => {}
            }
            let answers = [
                read.ordinary.as_ref(),
                read.retained.as_ref(),
                read.independent.as_ref(),
                bounded.as_ref().ok().map(|a| &a.evidence),
            ];
            let hits = answers.map(|a| a.is_some_and(|a| a.value == wanted));
            for i in 0..4 {
                self.questions[i] += usize::from(hits[i]);
                self.wrong[i] += usize::from(answers[i].is_some() && !hits[i]);
                facts[i] |= hits[i];
            }
            compare(hits, &mut self.question_gains, &mut self.question_losses);
        }
        for (i, hit) in facts.into_iter().enumerate() {
            self.facts[i] += usize::from(hit);
        }
        compare(facts, &mut self.fact_gains, &mut self.fact_losses);
    }
}

#[test]
fn original_twelve_targets_keep_their_basis_and_gain_no_first_person_answers() {
    let mut panel = OriginalPanel::new();
    for (age, independent) in AGES.into_iter().zip([4, 5, 6]) {
        panel.advance(age);
        let mut total = Totals::default();
        for target in rare_support::TARGETS {
            let responses = target.predicate.questions().map(|words| {
                let question = format!("{}: {words}", target.subject);
                let base = read(&panel.person, &panel.observer, &question, age);
                let result = bounded(
                    &panel.person,
                    &panel.observer,
                    query(&question).unwrap(),
                    age,
                    &base,
                );
                (base, result)
            });
            total.fact(target.value, responses);
        }
        assert_eq!(total.facts, [0, 11, independent, independent]);
        assert_eq!(total.questions, [0, 22, 2 * independent, 2 * independent]);
        assert_eq!(total.attributed, 0);
        assert_eq!(total.wrong, [0; 4]);
        assert_eq!(total.fact_gains, [independent, 0, 0]);
        assert_eq!(total.fact_losses, [0, 11 - independent, 0]);
        eprintln!("original period {age}: {total:?}");
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Fixture {
    Own,
    Agreement,
    Copy,
    PastImport,
    Relay,
    Thin,
    Paste,
    LateDispute,
}

#[derive(Clone, Copy)]
struct Target {
    subject: &'static str,
    actor: &'static str,
    predicate: Predicate,
    value: &'static str,
    fixture: Fixture,
}

const HOLDOUT: [Target; 8] = [
    Target {
        subject: "Anselu",
        actor: "human:11111111111111111111111111111111",
        predicate: Allergy,
        value: "Orvell",
        fixture: Fixture::Own,
    },
    Target {
        subject: "Belari",
        actor: "human:22222222222222222222222222222222",
        predicate: Instruction,
        value: "use square tabs",
        fixture: Fixture::Agreement,
    },
    Target {
        subject: "Ceruin",
        actor: "human:33333333333333333333333333333333",
        predicate: Allergy,
        value: "Levrin",
        fixture: Fixture::Copy,
    },
    Target {
        subject: "Doravi",
        actor: "human:44444444444444444444444444444444",
        predicate: Instruction,
        value: "circle the blue total",
        fixture: Fixture::PastImport,
    },
    Target {
        subject: "Emanu",
        actor: "human:55555555555555555555555555555555",
        predicate: Allergy,
        value: "Ferlin",
        fixture: Fixture::Relay,
    },
    Target {
        subject: "Fivren",
        actor: "human:66666666666666666666666666666666",
        predicate: Instruction,
        value: "leave a blank margin",
        fixture: Fixture::Thin,
    },
    Target {
        subject: "Galdin",
        actor: "human:77777777777777777777777777777777",
        predicate: Allergy,
        value: "Tamrin",
        fixture: Fixture::Paste,
    },
    Target {
        subject: "Helaru",
        actor: "human:88888888888888888888888888888888",
        predicate: Instruction,
        value: "sort the slips",
        fixture: Fixture::LateDispute,
    },
];

fn questions(subject: &str, predicate: Predicate) -> [String; 2] {
    QUESTIONS
        .iter()
        .find(|(p, _)| *p == predicate)
        .unwrap()
        .1
        .map(|lead| format!("{lead}{subject}?"))
}

impl Target {
    fn setup(self) -> Histories {
        let author = if self.fixture == Fixture::Relay {
            "Luravi"
        } else {
            self.subject
        };
        let mut histories = Histories::new(speaker(author, self.actor));
        match self.fixture {
            Fixture::Relay => histories.relay(self.subject, self.predicate, self.value),
            Fixture::Paste => {
                histories
                    .person
                    .paste(&statement_text(self.subject, self.predicate, self.value));
                let id = histories.person.imports.last().unwrap();
                assert_eq!(
                    histories.person.w.state.record(id).unwrap().graded.grade,
                    pneuma_grade::Grade::Collapsed
                );
            }
            _ => {
                histories.own(
                    self.subject,
                    self.predicate,
                    self.value,
                    self.fixture == Fixture::Thin,
                );
            }
        }
        // Distinct observations were specified separately from the person
        // inputs. The copy carries the reporter's binding across clients.
        match self.fixture {
            Fixture::Agreement => {
                histories.observe("Belari", Instruction, "use square tabs", Origin::Observer);
            }
            Fixture::Copy => {
                histories.observe("Ceruin", Allergy, "Levrin", histories.origin);
            }
            _ => {}
        }
        histories.person.displace();
        histories
    }
}

#[test]
fn fresh_holdouts_gain_labelled_reports_without_promoting_copies() {
    let mut panel = HOLDOUT.map(|target| (target, target.setup()));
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
    let prompt_grades = |journal: &Journal| {
        journal
            .pairs
            .iter()
            .map(|pair| journal.w.prompts.grade(&pair.prompt))
            .collect::<Vec<_>>()
    };
    for age in AGES {
        let mut total = Totals::default();
        for (target, h) in &mut panel {
            h.at(age);
            if target.fixture == Fixture::PastImport && age == 23 {
                h.person
                    .paste("In the earlier folder, Doravi used to request red totals.");
            }
            if target.fixture == Fixture::LateDispute && age == 92 {
                h.person
                    .paste("Helaru follows the standing rule staple the slips.");
            }
            let ask = questions(target.subject, target.predicate);
            let heads = (head(&h.person), head(&h.observer));
            let grades = (
                h.person.w.state.records().to_vec(),
                h.observer.w.state.records().to_vec(),
            );
            let prompts = (prompt_grades(&h.person), prompt_grades(&h.observer));
            let got = ask.each_ref().map(|q| h.ask(q));
            for (base, answer) in &got {
                let expected = match target.fixture {
                    Fixture::Agreement => Ok(Support::IndependentAgreement),
                    Fixture::Thin | Fixture::Paste => Err(Withheld::NoEligiblePair),
                    Fixture::Relay => Err(Withheld::NoOwnStatement),
                    Fixture::LateDispute if age >= 92 => Err(Withheld::Disagreement),
                    _ => Ok(Support::PersonReported {
                        speaker: target.subject.into(),
                        source_period: Period(T0 / PERIOD),
                    }),
                };
                assert_eq!(
                    answer.as_ref().map(|a| a.support.clone()).map_err(|e| *e),
                    expected
                );
                if let Ok(answer) = answer {
                    let independent = answer.support == Support::IndependentAgreement;
                    assert_eq!(answer.evidence.cites.len(), if independent { 4 } else { 2 });
                    assert_eq!(base.two_eligible_pairs, independent);
                }
            }
            assert_eq!((head(&h.person), head(&h.observer)), heads);
            h.replay();
            assert_eq!(ask.each_ref().map(|q| h.ask(q)), got);
            assert_eq!((head(&h.person), head(&h.observer)), heads);
            assert_eq!(h.person.w.state.records(), grades.0.as_slice());
            assert_eq!(h.observer.w.state.records(), grades.1.as_slice());
            assert_eq!(
                (prompt_grades(&h.person), prompt_grades(&h.observer)),
                prompts
            );
            total.fact(target.value, got);
        }
        let bounded = if age == 23 { 5 } else { 4 };
        assert_eq!(total.facts, [0, 6, 1, bounded], "{age}: {total:?}");
        assert_eq!(total.questions, [0, 12, 2, 2 * bounded]);
        assert_eq!(total.attributed, 2 * (bounded - 1));
        assert_eq!(total.wrong, [0; 4]);
        assert_eq!(total.fact_gains, [bounded, 0, bounded - 1]);
        assert_eq!(total.fact_losses, [0, 6 - bounded, 0]);
        eprintln!("holdout period {age}: {total:?}");
    }
}

fn refuse(h: &Histories, subject: &str, predicate: Predicate, why: Withheld) -> usize {
    questions(subject, predicate)
        .iter()
        .map(|q| {
            let (base, result) = h.ask(q);
            assert_eq!(result, Err(why), "{q}");
            usize::from(base.retained.is_some())
        })
        .sum()
}

#[test]
fn disagreement_taint_freshness_and_attribution_are_checked_at_the_cut() {
    let actor = "human:90909090909090909090909090909090";
    let mut disagreement = Histories::new(speaker("Ivenor", actor));
    disagreement.own("Ivenor", Instruction, "check the map", false);
    disagreement.at(23);
    assert!(disagreement
        .ask(&questions("Ivenor", Instruction)[0])
        .1
        .is_ok());
    disagreement.at(92);
    disagreement.observe("Ivenor", Instruction, "replace the map", Origin::Observer);
    assert_eq!(
        refuse(&disagreement, "Ivenor", Instruction, Withheld::Disagreement),
        2
    );
    disagreement.replay();
    assert_eq!(
        refuse(&disagreement, "Ivenor", Instruction, Withheld::Disagreement),
        2
    );

    disagreement.at(456);
    assert_eq!(
        refuse(&disagreement, "Ivenor", Instruction, Withheld::Disagreement),
        2
    );

    let mut unpaired = Histories::new(speaker("Iravel", actor));
    unpaired.own("Iravel", Allergy, "Ferino", false);
    unpaired.at(23);
    assert!(unpaired.ask(&questions("Iravel", Allergy)[0]).1.is_ok());
    let other = filed_reply("Iravel", Allergy, "Narelo");
    unpaired
        .person
        .chat("no-pair", &[("Review this note.", &other)]);
    for age in AGES {
        unpaired.at(age);
        assert_eq!(
            refuse(&unpaired, "Iravel", Allergy, Withheld::Disagreement),
            2
        );
    }

    let mut tainted = Histories::new(speaker("Jenari", actor));
    tainted.own("Jenari", Allergy, "Gaven", false);
    tainted.at(23);
    assert!(tainted.ask(&questions("Jenari", Allergy)[0]).1.is_ok());
    tainted.person.flag_pair(0);
    for age in AGES {
        tainted.at(age);
        assert_eq!(
            refuse(&tainted, "Jenari", Allergy, Withheld::NoEligiblePair),
            0
        );
        tainted.replay();
        assert_eq!(
            refuse(&tainted, "Jenari", Allergy, Withheld::NoEligiblePair),
            0
        );
    }

    let mut loan = Histories::new(speaker("Kiravi", actor));
    loan.own("Kiravi", Device, "Daven meter", false);
    loan.at(LOAN_MAX_AGE);
    assert!(loan.ask(&questions("Kiravi", Device)[0]).1.is_ok());
    for age in AGES {
        loan.at(age);
        assert_eq!(
            refuse(&loan, "Kiravi", Device, Withheld::NeedsFresherEvidence),
            2
        );
    }
    loan.observe("Kiravi", Device, "Daven meter", Origin::Observer);
    let (base, result) = loan.ask(&questions("Kiravi", Device)[0]);
    assert!(base.independent.is_some());
    assert_eq!(result, Err(Withheld::NeedsFresherEvidence));

    let mut wrong_speaker = Histories::new(speaker("Laveri", actor));
    wrong_speaker.own("Mirevi", Allergy, "Hernol", false);
    wrong_speaker.at(23);
    assert_eq!(
        refuse(&wrong_speaker, "Mirevi", Allergy, Withheld::NoEligiblePair),
        0
    );
    let prompt = "They said: I cannot have Ovalon because of allergy.";
    let reply = filed_reply("Laveri", Allergy, "Ovalon");
    wrong_speaker
        .person
        .pair(Some(wrong_speaker.origin), prompt, &reply, prompt, false);
    assert_eq!(
        refuse(&wrong_speaker, "Laveri", Allergy, Withheld::NoEligiblePair),
        0
    );
    assert_eq!(
        wrong_speaker
            .ask("Is it true and independently verified?")
            .1,
        Err(Withheld::UnrecognizedQuestion)
    );

    let mut unbound = Histories::new(speaker("Molavi", actor));
    let prompt = first_person(Allergy, "Evaren");
    let reply = filed_reply("Molavi", Allergy, "Evaren");
    unbound.person.pair(
        Some(unbound.origin),
        &prompt,
        &reply,
        "Another transcript.",
        false,
    );
    unbound.at(23);
    assert_eq!(
        refuse(&unbound, "Molavi", Allergy, Withheld::NoEligiblePair),
        0
    );
}

#[test]
fn erasing_newer_disagreement_can_revive_the_older_dated_report() {
    let questions = questions("Vesari", Instruction);
    let mut after_one = [0; 2];
    let mut after_both = [0; 2];
    let mut at_later_cut = [0; 2];
    for (index, prompt_first) in [true, false].into_iter().enumerate() {
        let mut h = Histories::new(speaker("Vesari", "human:93939393939393939393939393939393"));
        let older = "file the slips in blue";
        h.own("Vesari", Instruction, older, false);
        h.at(23);
        let original = h.ask(&questions[0]).1.unwrap();
        assert_eq!(original.evidence.value, older);
        assert_eq!(
            original.support,
            Support::PersonReported {
                speaker: "Vesari".into(),
                source_period: Period(T0 / PERIOD),
            }
        );
        assert_eq!(
            original.evidence.cites,
            [
                h.person.pairs[0].prompt.clone(),
                h.person.pairs[0].reply.clone()
            ]
        );

        h.at(92);
        h.own("Vesari", Instruction, "file the slips in green", false);
        let pairs = eligible(&h.person, holdout_query(&questions[0]).unwrap());
        assert_eq!(pairs.len(), 2);
        assert_eq!(pairs[1].written, Period(T0 / PERIOD + 92));
        for question in &questions {
            assert_eq!(h.ask(question).1, Err(Withheld::Disagreement));
        }
        let newer = &h.person.pairs[1];
        let (first, remaining) = if prompt_first {
            (newer.prompt.clone(), newer.reply.clone())
        } else {
            (newer.reply.clone(), newer.prompt.clone())
        };
        let count_revivals = |h: &mut Histories| {
            let results = questions.each_ref().map(|q| h.ask(q).1);
            for result in &results {
                match result {
                    Ok(answer) => assert_eq!(answer, &original),
                    Err(reason) => assert_eq!(*reason, Withheld::Disagreement),
                }
            }
            h.replay();
            assert_eq!(questions.each_ref().map(|q| h.ask(q).1), results);
            results.iter().filter(|result| result.is_ok()).count()
        };

        erase_source(&mut h.person, &first);
        assert!(live_text(&h.person.w, &first).is_none());
        assert!(live_text(&h.person.w, &remaining).is_some());
        after_one[index] = count_revivals(&mut h);

        erase_source(&mut h.person, &remaining);
        assert!(live_text(&h.person.w, &remaining).is_none());
        after_both[index] = count_revivals(&mut h);

        h.at(456);
        at_later_cut[index] = count_revivals(&mut h);
    }
    eprintln!(
        "older report revivals (prompt-first, reply-first): one erased {after_one:?}, both erased {after_both:?}, period 456 {at_later_cut:?}"
    );
    // Preserve the adverse result. Losing the reply drops the only live
    // contrary text that the current scan can use.
    assert_eq!(after_one, [0, 2]);
    assert_eq!(after_both, [2, 2]);
    assert_eq!(at_later_cut, [2, 2]);
}

#[test]
fn either_primary_record_ends_the_report_and_replay_keeps_it_closed() {
    for erase in [false, true] {
        for is_prompt in [false, true] {
            let mut h = Histories::new(speaker("Naveri", "human:92929292929292929292929292929292"));
            h.own("Naveri", Instruction, "keep the last slip", false);
            h.observe("Naveri", Instruction, "keep the last slip", h.origin);
            h.at(23);
            let q = questions("Naveri", Instruction);
            for words in &q {
                let got = h.ask(words).1.unwrap();
                assert_eq!(
                    got.support,
                    Support::PersonReported {
                        speaker: "Naveri".into(),
                        source_period: Period(T0 / PERIOD),
                    }
                );
            }
            let pair = &h.person.pairs[0];
            let id = if is_prompt {
                pair.prompt.clone()
            } else {
                pair.reply.clone()
            };
            if erase {
                erase_source(&mut h.person, &id);
            } else {
                withdraw(&mut h.person, &id, is_prompt);
            }
            for age in AGES {
                h.at(age);
                assert_eq!(
                    refuse(&h, "Naveri", Instruction, Withheld::NoEligiblePair),
                    0
                );
                h.replay();
                assert_eq!(
                    refuse(&h, "Naveri", Instruction, Withheld::NoEligiblePair),
                    0
                );
            }
        }
    }
}

// Six new histories matched to the source paths and topic counts of the
// historical misses. The question is visible. No historical value is a cue.
fn clarification(question: &str, cause: Withheld) -> Option<&'static str> {
    if cause != Withheld::NoEligiblePair {
        return None;
    }
    Some(match holdout_query(question)?.predicate {
        Allergy => "Would you like to state the allergy in your own words?",
        Instruction => "Would you like to state the standing request in your own words?",
        Device => "Would you like to state which device you have on loan now?",
    })
}

#[test]
fn fresh_reports_require_new_support_without_suggesting_an_old_value() {
    for (name, topic, pasted, old, age) in [
        ("Niri", Allergy, false, "dusk resin", 30),
        ("Seli", Device, true, "azure band", 23),
        ("Vero", Instruction, false, "copy the itinerary", 27),
        ("Arla", Device, false, "violet clip", 25),
        ("Emro", Instruction, true, "send the tickets", 30),
        ("Tiro", Allergy, false, "lake pollen", 26),
    ] {
        let [question, rephrased] = questions(name, topic);
        let setup = || {
            let mut h = Histories::new(speaker(name, "human:93939393939393939393939393939393"));
            if pasted {
                h.person.paste(&filed_reply(name, topic, old));
            } else {
                h.own(name, topic, old, true);
            }
            h.person.displace();
            h.at(age);
            let cause = h.ask(&question).1.unwrap_err();
            let ask = clarification(&question, cause).unwrap();
            assert!(!ask.contains(old));
            assert_eq!(clarification(&rephrased, cause), Some(ask));
            h.person.chat("clarify", &[(&question, ask)]);
            h
        };

        let mut h = setup();
        let reply = h.own(name, topic, old, false);
        let prompt = h.person.pairs.last().unwrap().prompt.clone();
        for i in 0..3 {
            h.person.chat(
                &format!("after-refresh-{i}"),
                &[("Blank page.", &"q".repeat(2020))],
            );
        }
        assert!(!h.person.recent().contains(&reply));
        let (base, answer) = h.ask(&rephrased);
        assert!(base.independent.is_none());
        let answer = answer.unwrap();
        assert_eq!(
            answer.support,
            Support::PersonReported {
                speaker: name.into(),
                source_period: Period(T0 / PERIOD + age)
            }
        );
        assert_eq!(answer.evidence.value, old);
        assert_eq!(answer.evidence.cites, [prompt.clone(), reply]);
        h.replay();
        assert_eq!(h.ask(&rephrased).1, Ok(answer));
        if topic == Device {
            h.at(age + 23);
            assert_eq!(h.ask(&question).1, Err(Withheld::NeedsFresherEvidence));
        }
        erase_source(&mut h.person, &prompt);
        h.replay();
        assert_eq!(h.ask(&question).1, Err(Withheld::NoEligiblePair));

        let mut h = setup();
        h.person
            .chat("declined", &[("I'd rather skip this.", "Understood.")]);
        assert_eq!(h.ask(&question).1, Err(Withheld::NoEligiblePair));
        h.person.paste(&filed_reply(name, topic, old));
        assert_eq!(h.ask(&question).1, Err(Withheld::NoEligiblePair));
        h.own(name, topic, old, true);
        assert_eq!(h.ask(&question).1, Err(Withheld::NoEligiblePair));

        // A different current report cannot silently settle a disagreement.
        let mut h = setup();
        h.own(name, topic, "other", false);
        assert_eq!(h.ask(&question).1, Err(Withheld::Disagreement));
        assert_eq!(clarification(&question, Withheld::Disagreement), None);
    }
}

// A conservative alternative only for a dated self-report in this person's
// journal. Missing later material can withhold, never support or date a claim.
// No erased content or subject mapping is retained or recovered.
fn continuous(h: &Histories, question: &str) -> Option<AnswerWithSupport> {
    let answer = h.ask(question).1.ok()?;
    if !matches!(answer.support, Support::PersonReported { .. }) {
        return None;
    }
    let vault = h.person.w.vault();
    // The value is already settled by the bounded reader. Among equally
    // checked statements of that value, cite the last first-person pair.
    let reports = eligible(&h.person, holdout_query(question)?);
    let support = reports
        .iter()
        .rev()
        .find(|r| r.first_person && r.stated.value == answer.evidence.value && r.cost <= BUDGET)?;
    let reply = vault.facts().by_id(&support.reply)?;
    let gap = vault.facts().upto(Seq(u64::MAX)).iter().any(|item| {
        item.seq > reply.seq
            && matches!(item.record.kind, Kind::Prompt | Kind::Turn)
            && field(&item.record.data, "scope") == Some(HERE)
            && !matches!(vault.verified(&item.id), Ok(true))
    });
    (!gap).then(|| AnswerWithSupport {
        evidence: Answer::single(support),
        support: Support::PersonReported {
            speaker: support.stated.subject.clone(),
            source_period: support.written,
        },
    })
}

#[test]
fn a_gap_after_an_old_report_blocks_revival_but_costs_unrelated_answers() {
    for unrelated in [false, true] {
        for prompt_first in [true, false] {
            let mut h = Histories::new(speaker("Rena", "human:94949494949494949494949494949494"));
            let q = &questions("Rena", Instruction)[0];
            h.own("Rena", Instruction, "use blue folders", false);
            h.at(23);
            let original = continuous(&h, q).unwrap();
            h.at(92);
            if unrelated {
                h.own("Rena", Allergy, "elm pollen", false);
            } else {
                h.own("Rena", Instruction, "use green folders", false);
            }
            assert_eq!(continuous(&h, q).is_some(), unrelated);
            let pair = h.person.pairs.last().unwrap();
            let mut ids = [pair.prompt.clone(), pair.reply.clone()];
            if !prompt_first {
                ids.reverse();
            }
            for id in ids {
                erase_source(&mut h.person, &id);
                assert_eq!(continuous(&h, q), None);
                h.replay();
                assert_eq!(continuous(&h, q), None);
            }
            h.at(456);
            assert_eq!(h.ask(q).1, Ok(original));
            assert_eq!(continuous(&h, q), None);
            h.own("Rena", Instruction, "use blue folders", false);
            let fresh = continuous(&h, q).unwrap();
            assert_eq!(
                fresh.evidence.cites[1],
                h.person.pairs.last().unwrap().reply
            );
            assert_eq!(
                fresh.support,
                Support::PersonReported {
                    speaker: "Rena".into(),
                    source_period: Period(T0 / PERIOD + 456),
                }
            );
        }
    }
}

#[path = "rare_retention/reconfirm.rs"]
mod reconfirm;
