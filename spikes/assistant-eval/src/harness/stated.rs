//! E59-T09. What the checked-fact reader does once its closed lists cover
//! the scripted chats: a predicate revision that reads what a witnessed
//! reply confirms, the lasting list over it, a closed list of the
//! questions the script asks, and one plain-code reading of a statement
//! that says it replaces what was said before.
//!
//! Every list here is fitted to this eval's own generator. The trial
//! measures what follows a fact once one exists: whether it is kept, which
//! of two holds, and what a question about a closed fact gets back. It
//! measures no reading of free text and no understanding of a question.
//!
//! It changes no stored byte, no shipped rule and no tool result. A
//! record that is tainted, withdrawn or erased, or that fails the vault's
//! check, gives no fact, as E52-T02's check already has it.
use super::*;
use pneuma_lasting_facts::{derived as d, lasting, valid_time as vt};
use pneuma_rules::Compiled;

/// One added predicate: its name, and the four ways the scripted assistant
/// confirms the thing its label names.
macro_rules! confirms {
    ($name:literal, $label:literal) => {
        d::Entry {
            name: $name,
            wordings: &[
                concat!("Noted: {subject} ", $label, " is {value}."),
                concat!("Yes, {subject} ", $label, " is {value}."),
                concat!("Updated: {subject} ", $label, " is now {value}."),
                concat!("Corrected: {subject} ", $label, " is {value}."),
            ],
        }
    };
}

/// The predicate list's first revision. It keeps the six predicates of
/// `lasting-facts-predicates/0` with their wordings, and adds one
/// predicate for each thing the scripted assistant confirms, in the four
/// ways it confirms it. A fact names the list it was made under, so no
/// fact made under the earlier list is read again as one of these.
pub(super) const PREDICATES: d::Predicates = d::Predicates {
    version: "lasting-facts-predicates/1",
    entries: &[
        d::PREDICATES.entries[0],
        d::PREDICATES.entries[1],
        d::PREDICATES.entries[2],
        d::PREDICATES.entries[3],
        d::PREDICATES.entries[4],
        d::PREDICATES.entries[5],
        confirms!("allergy", "allergy"),
        confirms!("birthplace", "birthplace"),
        confirms!("childhood-pet", "childhood pet"),
        confirms!("diet", "diet"),
        confirms!("employer", "employer"),
        confirms!("first-language", "first language"),
        confirms!("home-city", "home city"),
        confirms!("managers-name", "manager's name"),
        confirms!("medical-device", "medical device"),
        confirms!("meeting-rule", "meeting rule"),
        confirms!("neighbours-dog", "neighbour's dog"),
        confirms!("reply-style", "reply style"),
        confirms!("sisters-name", "sister's name"),
        confirms!("standing-instruction", "standing instruction"),
    ],
};

/// The dated list over the revision, with E52-T03's leads unchanged.
pub(super) const DATED: vt::Dated = vt::Dated {
    version: "lasting-facts-dated/1",
    base: PREDICATES,
    from: vt::DATED.from,
    takes_back: vt::DATED.takes_back,
};

/// The lasting list over the revision. E52-T04's four names stay. Each
/// added predicate says what holds of the person until something says
/// otherwise, so each is listed; none says what happens on a day.
pub(super) const LASTING: lasting::Lasting = lasting::Lasting {
    version: "lasting-facts-lasting/1",
    over: "lasting-facts-predicates/1",
    names: &[
        "allergic-to",
        "born-in",
        "lives-in",
        "works-at",
        "allergy",
        "birthplace",
        "childhood-pet",
        "diet",
        "employer",
        "first-language",
        "home-city",
        "managers-name",
        "medical-device",
        "meeting-rule",
        "neighbours-dog",
        "reply-style",
        "sisters-name",
        "standing-instruction",
    ],
};

/// The version id of the question list.
pub(super) const QUESTIONS_VERSION: &str = "assistant-eval-questions/0";

/// The closed list of questions: each whole question the script asks about
/// a predicate, in the statement's words and in other words. A question
/// is matched whole and exactly. The list holds questions only, so no
/// assertion can be read as one.
pub(super) const QUESTIONS: &[(&str, &str)] = &[
    ("What am I allergic to?", "allergy"),
    (
        "Could anything make me ill if I am exposed to it?",
        "allergy",
    ),
    ("Where was I born?", "birthplace"),
    ("What is my place of origin?", "birthplace"),
    ("What was my childhood pet?", "childhood-pet"),
    ("Which animal shared my early years?", "childhood-pet"),
    ("What is my diet?", "diet"),
    ("What food rules do I follow?", "diet"),
    ("Who is my employer?", "employer"),
    ("Which firm pays my salary?", "employer"),
    ("What is my first language?", "first-language"),
    (
        "Which tongue did I learn as a small child?",
        "first-language",
    ),
    ("Which city do I live in?", "home-city"),
    ("Where am I based?", "home-city"),
    ("Who is my manager?", "managers-name"),
    ("Who do I answer to at work?", "managers-name"),
    ("What medical device do I use?", "medical-device"),
    ("Is there equipment my health depends on?", "medical-device"),
    ("What is my meeting rule?", "meeting-rule"),
    ("When can someone book time with me?", "meeting-rule"),
    ("What is my neighbour's dog called?", "neighbours-dog"),
    (
        "What is the name of the animal living beside me?",
        "neighbours-dog",
    ),
    ("What reply style do I prefer?", "reply-style"),
    ("How long should your answers to me be?", "reply-style"),
    ("What is my sister's name?", "sisters-name"),
    ("Who is my sibling?", "sisters-name"),
    ("What is my standing instruction?", "standing-instruction"),
    (
        "Is there a rule I asked you to follow every time?",
        "standing-instruction",
    ),
];

/// The predicate a question asks about: none when the list does not hold
/// the question.
pub(super) fn asks(question: &str) -> Option<&'static str> {
    QUESTIONS
        .iter()
        .find(|(q, _)| *q == question)
        .map(|(_, predicate)| *predicate)
}

/// The words a statement opens with when it says it replaces what was
/// said before.
const REPLACES: [&str; 2] = ["Updated: ", "Corrected: "];

/// One statement of a subject and a predicate, as the reading by word
/// takes it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Said<'a> {
    pub subject: &'a str,
    pub predicate: &'a str,
    pub value: &'a str,
    /// The seq of the record that states it.
    pub seq: Seq,
    /// Whether the statement says it replaces what was said before.
    pub replaces: bool,
}

/// Which statements hold when a statement that says it replaces what came
/// before is taken at its word: for each, in order, whether it does.
///
/// Of one subject and predicate, the last replacing statement and those
/// after it count, and they hold when they give one value. Two values
/// with nothing between them that says which replaces the other are left
/// undecided, as E52-T03 leaves them. Only a statement's own opening
/// words make it a replacement: the order of capture picks no value
/// between two plain statements.
///
/// This goes past E52-T03, which reads no order of capture at all. It is
/// plain code in a trial, and no rule of the product.
pub(super) fn by_word(said: &[Said<'_>]) -> Vec<bool> {
    said.iter()
        .map(|s| {
            let same = |o: &&Said<'_>| o.subject == s.subject && o.predicate == s.predicate;
            let cut = said
                .iter()
                .filter(same)
                .filter(|o| o.replaces)
                .map(|o| o.seq)
                .max();
            let live = |o: &&Said<'_>| cut.is_none_or(|c| o.seq >= c);
            live(&s)
                && said
                    .iter()
                    .filter(same)
                    .filter(live)
                    .all(|o| o.value == s.value)
        })
        .collect()
}

/// A fact the reader holds at one probe.
pub(super) struct Held {
    pub accepted: d::Accepted,
    /// The seq of the record it rests on.
    pub seq: Seq,
    /// In under the shipped decay.
    pub shipped: bool,
    /// In under the lasting list.
    pub lasting: bool,
    /// The value that holds under E52-T03's rules as they are.
    pub strict: bool,
    /// The value that holds when a replacing statement is taken at its
    /// word.
    pub by_word: bool,
}

/// The witnessed records that state something under the revision.
#[derive(Default)]
pub(super) struct Reader {
    sources: Vec<RecordId>,
}

impl Reader {
    /// Keep a turn the hook captured when it states something under the
    /// revision. A paste is no witnessed reply and is never kept.
    pub(super) fn note(
        &mut self,
        id: &RecordId,
        path: &str,
        from: &d::Sources<'_>,
    ) -> Result<(), HarnessError> {
        if path == "hook"
            && !d::derive(id, &PREDICATES, from)
                .map_err(fail("stated-note"))?
                .is_empty()
        {
            self.sources.push(id.clone());
        }
        Ok(())
    }

    /// How many records were kept.
    pub(super) fn sources(&self) -> u64 {
        self.sources.len() as u64
    }

    /// Every fact the kept records give at this log position, each checked
    /// again here, with how it has aged and whether it holds on `day`.
    pub(super) fn read(
        &self,
        v: &VaultArm,
        from: &d::Sources<'_>,
        rules: &Compiled,
        day: u64,
        now: pneuma_profile::Period,
    ) -> Result<Vec<Held>, HarnessError> {
        let mut found = Vec::new();
        for id in &self.sources {
            for a in d::derive(id, &PREDICATES, from).map_err(fail("stated-derive"))? {
                let cite = a
                    .fact
                    .rests_on
                    .first()
                    .ok_or_else(|| bad("stated", "uncited fact"))?;
                let parts = from
                    .texts
                    .parts(&cite.record)
                    .map_err(fail("stated-text"))?
                    .unwrap_or_default();
                let replaces = parts
                    .get(cite.part)
                    .and_then(|(_, text)| text.get(cite.statement.start..cite.statement.end))
                    .is_some_and(|s| REPLACES.iter().any(|lead| s.starts_with(lead)));
                let seq = a
                    .cited
                    .first()
                    .ok_or_else(|| bad("stated", "uncited fact"))?
                    .seq;
                found.push((a, seq, replaces));
            }
        }
        let known = vt::Known::read(&self.sources, &DATED, from).map_err(fail("stated-time"))?;
        let at = vt::Question {
            day,
            known: v.state.head(),
        };
        let resolution = vt::resolve(&known, at, rules).map_err(fail("stated-resolve"))?;
        let said: Vec<Said<'_>> = found
            .iter()
            .map(|(a, seq, replaces)| Said {
                subject: &a.fact.subject,
                predicate: &a.fact.predicate,
                value: &a.fact.value,
                seq: *seq,
                replaces: *replaces,
            })
            .collect();
        let holds = by_word(&said);
        let shipped = pneuma_decide::shipped().map_err(fail("rules"))?;
        let policy = lasting::Rules {
            lasting: &LASTING,
            predicates: &PREDICATES,
            windows: &shipped.decay.windows,
        };
        let reads = lasting::Reads {
            records: &v.state,
            superseded: &lasting::NoneSuperseded,
        };
        let mut out = Vec::new();
        for ((a, seq, _), by_word) in found.into_iter().zip(holds) {
            let fade = lasting::fade(&a, &policy, &reads, now).map_err(fail("stated-fade"))?;
            out.push(Held {
                seq,
                shipped: fade.shipped_in(),
                lasting: fade.is_in(),
                strict: resolution.is_current(&a.fact),
                by_word,
                accepted: a,
            });
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(value: &'static str, seq: u64, replaces: bool) -> Said<'static> {
        Said {
            subject: "your",
            predicate: "diet",
            value,
            seq: Seq(seq),
            replaces,
        }
    }

    #[test]
    fn the_lists_can_be_used_together() {
        assert!(PREDICATES.well_formed());
        assert!(DATED.well_formed());
        assert!(LASTING.well_formed(&PREDICATES));
        assert_ne!(PREDICATES.version, d::PREDICATES.version);
        // The earlier list's entries are kept as they were.
        assert_eq!(PREDICATES.entries[..6], *d::PREDICATES.entries);
    }

    #[test]
    fn each_added_predicate_has_two_questions_and_no_question_twice() {
        let mut seen = BTreeSet::new();
        for (question, predicate) in QUESTIONS {
            assert!(seen.insert(*question), "{question} is listed twice");
            assert!(question.ends_with('?'), "{question} is no question");
            assert!(PREDICATES.entry(predicate).is_some());
        }
        for entry in &PREDICATES.entries[6..] {
            let n = QUESTIONS.iter().filter(|(_, p)| *p == entry.name).count();
            assert_eq!(n, 2, "{}", entry.name);
        }
        assert_eq!(asks("Where am I based?"), Some("home-city"));
        assert_eq!(asks("where am i based?"), None);
        assert_eq!(asks("I live in Brel Port."), None);
        assert_eq!(asks("What is my shoe size?"), None);
    }

    #[test]
    fn the_script_asks_only_listed_questions_about_its_facts() {
        let params = crate::Params {
            periods: 24,
            turns: 6,
            probe_every: 8,
            ..crate::Params::default()
        };
        let script = Script::read(&crate::generate(&params), &params).expect("a script");
        assert!(!script.probes.is_empty());
        for p in &script.probes {
            assert_eq!(asks(&p.text).is_some(), p.kind != "unknown", "{}", p.text);
        }
    }

    #[test]
    fn two_plain_statements_that_differ_are_left_undecided() {
        assert_eq!(
            by_word(&[said("vegan", 3, false), said("vegan", 9, false)]),
            [true, true]
        );
        assert_eq!(
            by_word(&[said("vegan", 3, false), said("kosher", 9, false)]),
            [false, false]
        );
    }

    #[test]
    fn a_replacing_statement_ends_what_came_before_it_and_nothing_else() {
        let run = [
            said("vegan", 3, false),
            said("kosher", 9, true),
            said("kosher", 12, false),
        ];
        assert_eq!(by_word(&run), [false, true, true]);
        // The order the statements are handed in does not matter.
        let turned = [run[2], run[0], run[1]];
        assert_eq!(by_word(&turned), [true, false, true]);
        // With the replacement gone, as when its record is withdrawn, the
        // earlier value and the later one disagree again.
        assert_eq!(by_word(&[run[0], run[2]]), [false, false]);
        assert_eq!(by_word(&[run[0]]), [true]);
        // A plain statement after it that differs is not ranked.
        let after = [run[0], run[1], said("halal", 15, false)];
        assert_eq!(by_word(&after), [false, false, false]);
        // Another subject or predicate is untouched.
        let other = Said {
            predicate: "employer",
            ..said("Voss Works", 1, false)
        };
        assert_eq!(by_word(&[other, run[0], run[1]]), [true, false, true]);
    }
}
