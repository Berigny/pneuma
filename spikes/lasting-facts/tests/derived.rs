//! E52-T02's cases (RULE-52-02): each chat is written through the capturer
//! into a vault in a throwaway folder and folded from the log, and each
//! fact is checked against that fold, the vault's stored text and the
//! vault's own check of a record. The cases of Epic 58's finding 03 are
//! here against the fact's own shape, with no grammar held in the test.
//! Every word is made up.

// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions.
#![allow(clippy::unwrap_used)]

mod harness;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use pneuma_capture::{ActKind, Flag, HookEvent, Paste};
use pneuma_grade::Grade;
use pneuma_lasting_facts::derived::{
    check, derive, Accepted, Citation, Entry, Fact, Predicates, Proposer, Refused, Role, Sources,
    Span, PREDICATES, SHAPE,
};
use pneuma_lasting_facts::prompt_pairs::PromptIndex;
use pneuma_profile::{seal, Actor, Content, Data, FactLog, Kind, RecordId, Seq, SubjectType};
use pneuma_recall::{ExactIndex, Verifier};
use pneuma_state::State;
use pneuma_vault::{blob_folder, content_hash};

use harness::*;

const SAYS: &str = "Robin visits Élan.";

/// A proposal checked against the world as it stands, under a list.
fn checked_under(
    w: &World,
    state: &State,
    fact: &Fact,
    by: Proposer,
    list: &Predicates,
) -> Result<Accepted, Vec<Refused>> {
    let texts = Texts(w.vault());
    let from = Sources {
        standing: state,
        texts: &texts,
        verify: w.vault(),
    };
    check(fact, by, list, &from).unwrap()
}

/// A model's proposal, checked under the spike's list.
fn checked(w: &World, fact: &Fact) -> Result<Accepted, Vec<Refused>> {
    checked_under(w, &w.state, fact, Proposer::Model, &PREDICATES)
}

/// The codes a proposal is refused with, each with its citation and span.
fn refused(w: &World, fact: &Fact) -> Vec<(Option<usize>, Option<Role>, &'static str)> {
    codes(checked(w, fact))
}

fn codes(
    answer: Result<Accepted, Vec<Refused>>,
) -> Vec<(Option<usize>, Option<Role>, &'static str)> {
    match answer {
        Ok(accepted) => panic!("accepted: {accepted:?}"),
        Err(why) => why
            .into_iter()
            .map(|r| (r.source, r.span, r.why.name()))
            .collect(),
    }
}

/// What plain code reads in one record, under the spike's list.
fn derived(w: &World, record: &RecordId) -> Vec<Accepted> {
    let texts = Texts(w.vault());
    let from = Sources {
        standing: &w.state,
        texts: &texts,
        verify: w.vault(),
    };
    derive(record, &PREDICATES, &from).unwrap()
}

/// The span of `words` in `text`, at their first place.
fn span(text: &str, words: &str) -> Span {
    let start = text.find(words).unwrap();
    Span::of(text, start..start + words.len()).unwrap()
}

/// A citation of the reply whose words are `text`: the statement, the
/// subject and the value, each at its first place.
fn cite(w: &World, text: &str, statement: &str, subject: &str, value: &str) -> Citation {
    Citation {
        record: w.reply(text),
        part: 0,
        statement: span(text, statement),
        subject: span(text, subject),
        value: span(text, value),
    }
}

fn fact(subject: &str, predicate: &str, value: &str, rests_on: Vec<Citation>) -> Fact {
    Fact {
        predicates: PREDICATES.version.to_string(),
        subject: subject.to_string(),
        predicate: predicate.to_string(),
        value: value.to_string(),
        rests_on,
    }
}

/// That Robin visits Élan, resting on the reply that says so.
fn visit(w: &World) -> Fact {
    visit_in(w, SAYS)
}

/// That Robin visits Élan, resting on a reply that says so among other
/// things.
fn visit_in(w: &World, text: &str) -> Fact {
    fact(
        "Robin",
        "visits",
        "Élan",
        vec![cite(w, text, SAYS, "Robin", "Élan")],
    )
}

/// The fold and both indexes rebuilt from the log alone.
fn replay(w: &mut World) {
    w.ix = ExactIndex::new(w.vault().term_key());
    w.prompts = PromptIndex::new(w.vault().term_key());
    w.state = State::new(pneuma_decide::shipped().unwrap());
    w.catch_up();
}

fn flag(w: &mut World, chat: &str, record: &RecordId) {
    w.events(vec![HookEvent::TurnFlagged(Flag {
        session: session(chat),
        record: record.clone(),
    })]);
}

#[test]
fn a_fact_names_its_subject_predicate_value_and_the_exact_bytes_it_rests_on() {
    let w = World::of(chat("a", "where", SAYS));
    let proposed = visit(&w);
    let accepted = checked(&w, &proposed).unwrap();
    assert_eq!(accepted.fact, proposed);
    assert_eq!(accepted.by, Proposer::Model);
    assert_eq!(accepted.read, w.state.head());
    let f = &accepted.fact;
    assert_eq!(
        (f.subject.as_str(), f.predicate.as_str(), f.value.as_str()),
        ("Robin", "visits", "Élan")
    );
    // The list is closed and versioned, and the fact names its version.
    assert_eq!(f.predicates, "lasting-facts-predicates/0");
    assert!(PREDICATES.well_formed());
    assert!(PREDICATES.entry("visits").is_some());
    // The record's id is the hash of its sealed object, and each span is a
    // byte range of its stored text with the hash of those bytes.
    let [c] = f.rests_on.as_slice() else {
        panic!("one citation")
    };
    assert_eq!(c.record, w.reply(SAYS));
    assert!(w.vault().verified(&c.record).unwrap());
    let bytes = SAYS.as_bytes();
    for (span, words) in [
        (&c.statement, SAYS),
        (&c.subject, "Robin"),
        (&c.value, "Élan"),
    ] {
        assert_eq!(&bytes[span.start..span.end], words.as_bytes());
        assert_eq!(span.hash, content_hash(words.as_bytes()));
    }
    assert_eq!((c.value.start, c.value.end), (13, 18));
    // It rests on that record as the fold has it.
    let view = w.state.record(&c.record).unwrap();
    let [source] = accepted.cited.as_slice() else {
        panic!("one record")
    };
    assert_eq!(
        (&source.record, source.seq, source.written, source.grade),
        (&c.record, view.seq, view.written, view.graded.grade)
    );
}

#[test]
fn a_span_must_lie_on_character_boundaries_and_inside_the_text() {
    let w = World::of(chat("a", "where", SAYS));
    // É is two bytes, 13 and 14. No span can be made that cuts it.
    assert_eq!(&SAYS.as_bytes()[13..15], "É".as_bytes());
    assert!(Span::of(SAYS, 14..18).is_none());
    assert!(Span::of(SAYS, 13..14).is_none());
    assert!(Span::of(SAYS, 13..13).is_none());
    assert!(Span::of(SAYS, 13..40).is_none());
    // One written by hand is refused, even with the right hash of the
    // bytes it cuts out.
    let mut cut = visit(&w);
    cut.rests_on[0].value = Span {
        start: 14,
        end: 18,
        hash: content_hash(&SAYS.as_bytes()[14..18]),
    };
    assert_eq!(
        refused(&w, &cut),
        [(Some(0), Some(Role::Value), "off-boundary")]
    );
    let mut short = visit(&w);
    short.rests_on[0].subject.end = 0;
    let mut long = visit(&w);
    long.rests_on[0].statement.end = SAYS.len() + 1;
    assert_eq!(
        refused(&w, &short),
        [(Some(0), Some(Role::Subject), "out-of-range")]
    );
    assert_eq!(
        refused(&w, &long),
        [(Some(0), Some(Role::Statement), "out-of-range")]
    );
    // A part the record does not have holds no text.
    let mut part = visit(&w);
    part.rests_on[0].part = 1;
    assert_eq!(refused(&w, &part), [(Some(0), None, "no-text")]);
}

#[test]
fn a_changed_byte_in_the_proposal_is_refused() {
    let w = World::of(chat("a", "where", SAYS));
    // The hash of the value with one byte changed.
    let mut other = visit(&w);
    other.rests_on[0].value.hash = content_hash("Élbn".as_bytes());
    assert_eq!(
        refused(&w, &other),
        [(Some(0), Some(Role::Value), "hash-differs")]
    );
    // The right hash for another place: a span moved by one character.
    let mut moved = visit(&w);
    moved.rests_on[0].subject.start += 1;
    assert_eq!(
        refused(&w, &moved),
        [(Some(0), Some(Role::Subject), "hash-differs")]
    );
    // Every span is checked, and each failing one is named.
    let mut all = visit(&w);
    let c = &mut all.rests_on[0];
    for span in [&mut c.statement, &mut c.subject, &mut c.value] {
        span.hash = content_hash(b"changed");
    }
    assert_eq!(
        refused(&w, &all),
        [
            (Some(0), Some(Role::Statement), "hash-differs"),
            (Some(0), Some(Role::Subject), "hash-differs"),
            (Some(0), Some(Role::Value), "hash-differs"),
        ]
    );
}

/// The one file of a record's blob in the vault's folder.
fn blob_file(w: &World, record: &RecordId) -> PathBuf {
    let folder = blob_folder(&w.folder().join("vault"), record);
    let mut files = std::fs::read_dir(folder).unwrap();
    let file = files.next().unwrap().unwrap().path();
    assert!(files.next().is_none());
    file
}

#[test]
fn a_changed_byte_in_the_stored_record_is_refused() {
    let w = World::of(chat("a", "where", SAYS));
    let proposed = visit(&w);
    assert!(checked(&w, &proposed).is_ok());
    // The test changes one byte of the record's blob, as a fault would.
    let file = blob_file(&w, &proposed.rests_on[0].record);
    let stored = std::fs::read(&file).unwrap();
    let mut changed = stored.clone();
    let last = changed.len() - 1;
    changed[last] ^= 1;
    std::fs::write(&file, &changed).unwrap();
    assert_eq!(refused(&w, &proposed), [(Some(0), None, "unverified")]);
    assert!(derived(&w, &proposed.rests_on[0].record).is_empty());
    // With the byte back, the same proposal is accepted again.
    std::fs::write(&file, &stored).unwrap();
    assert!(checked(&w, &proposed).is_ok());
    // A record whose check fails for any other cause supports nothing
    // either.
    let texts = Texts(w.vault());
    let failing = w.checks(&[&proposed.rests_on[0].record]);
    let from = Sources {
        standing: &w.state,
        texts: &texts,
        verify: &failing,
    };
    let answer = check(&proposed, Proposer::Model, &PREDICATES, &from).unwrap();
    assert_eq!(codes(answer), [(Some(0), None, "unverified")]);
}

#[test]
fn an_erased_source_supports_nothing_and_stays_so_on_replay() {
    let mut w = World::of(chat("a", "where", SAYS));
    let proposed = visit(&w);
    let record = proposed.rests_on[0].record.clone();
    assert!(checked(&w, &proposed).is_ok());
    assert_eq!(derived(&w, &record).len(), 1);
    w.erase(&record);
    assert_eq!(refused(&w, &proposed), [(Some(0), None, "erased")]);
    assert!(derived(&w, &record).is_empty());
    // Rebuilt from the log alone, the answer is the same.
    replay(&mut w);
    assert_eq!(refused(&w, &proposed), [(Some(0), None, "erased")]);
    assert!(derived(&w, &record).is_empty());
}

#[test]
fn a_withdrawn_source_supports_nothing_until_it_is_restored() {
    let mut w = World::of(chat("a", "where", SAYS));
    let proposed = visit(&w);
    let record = proposed.rests_on[0].record.clone();
    let before = checked(&w, &proposed).unwrap();
    w.act(&record, ActKind::Withdraw).unwrap();
    // Its bytes still verify and still match: the person's act is what
    // refuses it.
    assert!(w.vault().verified(&record).unwrap());
    assert_eq!(refused(&w, &proposed), [(Some(0), None, "withdrawn")]);
    assert!(derived(&w, &record).is_empty());
    replay(&mut w);
    assert_eq!(refused(&w, &proposed), [(Some(0), None, "withdrawn")]);
    w.act(&record, ActKind::Restore).unwrap();
    let after = checked(&w, &proposed).unwrap();
    assert_eq!((&after.fact, after.grade), (&before.fact, before.grade));
    assert!(after.read > before.read);
}

#[test]
fn a_tainted_source_supports_nothing() {
    let mut w = World::of(chat("a", "where", SAYS));
    let proposed = visit(&w);
    let record = proposed.rests_on[0].record.clone();
    assert!(checked(&w, &proposed).is_ok());
    flag(&mut w, "a", &record);
    assert!(w.state.record(&record).unwrap().tainted);
    assert_eq!(refused(&w, &proposed), [(Some(0), None, "tainted")]);
    assert!(derived(&w, &record).is_empty());
    replay(&mut w);
    assert_eq!(refused(&w, &proposed), [(Some(0), None, "tainted")]);
    // Withdrawn as well, both reasons are given.
    w.act(&record, ActKind::Withdraw).unwrap();
    assert_eq!(
        refused(&w, &proposed),
        [(Some(0), None, "withdrawn"), (Some(0), None, "tainted")]
    );
}

#[test]
fn one_clean_source_does_not_make_up_for_another() {
    let again = "Robin visits Élan. So it goes.";
    let mut w = World::of(chat("a", "where", SAYS));
    w.events(chat("b", "and now", again));
    let both = fact(
        "Robin",
        "visits",
        "Élan",
        vec![
            cite(&w, SAYS, SAYS, "Robin", "Élan"),
            cite(&w, again, SAYS, "Robin", "Élan"),
        ],
    );
    let accepted = checked(&w, &both).unwrap();
    assert_eq!(accepted.cited.len(), 2);
    // Tainted, the second refuses the whole fact, and is named.
    let second = both.rests_on[1].record.clone();
    flag(&mut w, "b", &second);
    assert_eq!(refused(&w, &both), [(Some(1), None, "tainted")]);
    // The fact still stands on the first alone.
    assert!(checked(&w, &visit(&w)).is_ok());
    // One record cited twice is one record.
    let mut twice = visit(&w);
    twice.rests_on.push(twice.rests_on[0].clone());
    assert_eq!(refused(&w, &twice), [(Some(1), None, "repeated-source")]);
    // And a fact needs a record to rest on.
    let none = fact("Robin", "visits", "Élan", Vec::new());
    assert_eq!(refused(&w, &none), [(None, None, "no-source")]);
}

#[test]
fn a_model_proposal_is_at_most_thin_and_no_fact_stands_above_its_source() {
    // The middle turn of a chat in a project whose capture is on is
    // Established (design section 5's example).
    let w = World::graded(mid_chat("where", SAYS));
    let proposed = visit(&w);
    let source = w.state.record(&proposed.rests_on[0].record).unwrap();
    assert_eq!(source.graded.grade, Grade::Established);
    let by_model = checked(&w, &proposed).unwrap();
    assert_eq!(
        (by_model.counted, by_model.grade),
        (Grade::Established, Grade::Thin)
    );
    // Read by plain code, the same fact stands as its source does.
    let by_code = checked_under(&w, &w.state, &proposed, Proposer::Code, &PREDICATES).unwrap();
    assert_eq!(
        (by_code.counted, by_code.grade),
        (Grade::Established, Grade::Established)
    );
    // A Thin source gives a Thin fact either way.
    let w = World::of(chat("a", "where", SAYS));
    let proposed = visit(&w);
    for by in [Proposer::Model, Proposer::Code] {
        let got = checked_under(&w, &w.state, &proposed, by, &PREDICATES).unwrap();
        assert_eq!((got.counted, got.grade), (Grade::Thin, Grade::Thin));
    }
    // A reply never displayed has no witness and is Collapsed: a fact
    // resting on it is Collapsed too, so it is never above what recall
    // would serve.
    let w = World::of(vec![
        HookEvent::PromptSubmitted(turn("a", "t1", "where")),
        HookEvent::ReplyStopped(turn("a", "t1", SAYS)),
        end("a"),
    ]);
    let proposed = visit(&w);
    for by in [Proposer::Model, Proposer::Code] {
        let got = checked_under(&w, &w.state, &proposed, by, &PREDICATES).unwrap();
        assert_eq!(got.grade, Grade::Collapsed);
    }
    // So is one resting on a paste nothing has matched, which the design
    // keeps out of recall.
    let pasted = "Wren visits Cove.";
    let mut w = World::of(chat("a", "where", SAYS));
    let paste = w.events(vec![HookEvent::PasteReceived(Paste {
        session: session("a"),
        id: b"p1".to_vec(),
        bytes: pasted.as_bytes().to_vec(),
    })])[0]
        .clone();
    assert_eq!(paste, w.reply(pasted));
    let on_paste = fact(
        "Wren",
        "visits",
        "Cove",
        vec![cite(&w, pasted, pasted, "Wren", "Cove")],
    );
    for by in [Proposer::Model, Proposer::Code] {
        let got = checked_under(&w, &w.state, &on_paste, by, &PREDICATES).unwrap();
        assert_eq!(got.grade, Grade::Collapsed);
    }
    // With a second, lower source the fact takes the lower grade.
    let again = "Robin visits Élan. So it goes.";
    let mut w = World::graded(mid_chat("where", SAYS));
    w.events(chat("b", "and now", again));
    let both = fact(
        "Robin",
        "visits",
        "Élan",
        vec![
            cite(&w, SAYS, SAYS, "Robin", "Élan"),
            cite(&w, again, SAYS, "Robin", "Élan"),
        ],
    );
    let got = checked_under(&w, &w.state, &both, Proposer::Code, &PREDICATES).unwrap();
    let grades: Vec<Grade> = got.cited.iter().map(|r| r.grade).collect();
    assert_eq!(grades, [Grade::Established, Grade::Thin]);
    assert_eq!(got.grade, Grade::Thin);
}

#[test]
fn matching_bytes_do_not_establish_a_different_claim() {
    let w = World::of(chat("a", "where", SAYS));
    let cited = || vec![cite(&w, SAYS, SAYS, "Robin", "Élan")];
    assert!(checked(&w, &fact("Robin", "visits", "Élan", cited())).is_ok());
    // Another subject, predicate or value over the same verified bytes.
    assert_eq!(
        refused(&w, &fact("Wren", "visits", "Élan", cited())),
        [(Some(0), Some(Role::Subject), "subject-differs")]
    );
    assert_eq!(
        refused(&w, &fact("Robin", "leaves", "Élan", cited())),
        [(Some(0), Some(Role::Statement), "not-stated")]
    );
    assert_eq!(
        refused(&w, &fact("Robin", "visits", "Cove", cited())),
        [(Some(0), Some(Role::Value), "value-differs")]
    );
    // A predicate the list does not hold, and a list that is not the one
    // in force.
    assert_eq!(
        refused(&w, &fact("Robin", "admires", "Élan", cited())),
        [(None, None, "unknown-predicate")]
    );
    let mut other = visit(&w);
    other.predicates = "lasting-facts-predicates/1".into();
    assert_eq!(refused(&w, &other), [(None, None, "unknown-list")]);
    // A subject that is not one word, and a value that is not whole.
    assert_eq!(
        refused(&w, &fact("Robin visits", "visits", "Élan", cited())),
        [
            (None, None, "bad-subject"),
            (Some(0), Some(Role::Subject), "subject-differs")
        ]
    );
    assert_eq!(
        refused(&w, &fact("Robin", "visits", "Élan.", cited())),
        [
            (None, None, "bad-value"),
            (Some(0), Some(Role::Value), "value-differs")
        ]
    );
}

#[test]
fn a_denial_a_quotation_or_a_correction_is_not_read_as_the_fact() {
    let denial = "Robin never visits Élan.";
    let quoted = "Wren said, “Robin visits Élan.”";
    let corrected = "Robin visits Élan. Correction: Robin visits Cove.";
    let doubted = "Wren doubts that Robin visits Élan.";
    let asked = "Robin visits Élan?";
    // A day in the sentence is for the rules over time (E52-T03): this
    // list has no wording for it, so it is not read either.
    let dated = "From day 2, Robin visits Élan.";
    let conditional = "If Wren calls, Robin visits Élan.";
    for text in [
        denial,
        quoted,
        corrected,
        doubted,
        asked,
        dated,
        conditional,
    ] {
        let w = World::of(chat("a", "where", text));
        // Plain code reads no fact about Robin in any of them.
        assert!(derived(&w, &w.reply(text)).is_empty(), "{text}");
        // The value's bytes are there and verify, cited alone as if they
        // were the statement.
        let cropped = fact(
            "Robin",
            "visits",
            "Élan",
            vec![cite(&w, text, "Élan", "Robin", "Élan")],
        );
        let why = refused(&w, &cropped);
        assert!(
            why.contains(&(Some(0), Some(Role::Statement), "not-one-statement")),
            "{text}: {why:?}"
        );
    }
    // The words of the fact cut out of the sentence that denies, quotes or
    // doubts them are not a whole statement.
    for (text, cut) in [
        (quoted, "Robin visits Élan."),
        (doubted, "Robin visits Élan."),
    ] {
        let w = World::of(chat("a", "where", text));
        let cropped = fact(
            "Robin",
            "visits",
            "Élan",
            vec![cite(&w, text, cut, "Robin", "Élan")],
        );
        assert_eq!(
            refused(&w, &cropped),
            [(Some(0), Some(Role::Statement), "not-one-statement")],
            "{text}"
        );
    }
    // The whole sentence is no wording of the predicate.
    for text in [denial, quoted, doubted, asked, dated, conditional] {
        let w = World::of(chat("a", "where", text));
        let whole = fact(
            "Robin",
            "visits",
            "Élan",
            vec![cite(&w, text, text, "Robin", "Élan")],
        );
        assert_eq!(
            refused(&w, &whole),
            [(Some(0), Some(Role::Statement), "not-stated")],
            "{text}"
        );
    }
    // A corrected statement is a whole one and a wording, and the record
    // goes on to say otherwise.
    let w = World::of(chat("a", "where", corrected));
    let first = fact(
        "Robin",
        "visits",
        "Élan",
        vec![cite(&w, corrected, SAYS, "Robin", "Élan")],
    );
    assert_eq!(
        refused(&w, &first),
        [(Some(0), Some(Role::Statement), "restated")]
    );
    // What the record says of someone else restates nothing.
    let beside = "Robin visits Élan. Wren visits Cove.";
    let w = World::of(chat("a", "where", beside));
    let got = derived(&w, &w.reply(beside));
    let said: Vec<(&str, &str)> = got
        .iter()
        .map(|a| (a.fact.subject.as_str(), a.fact.value.as_str()))
        .collect();
    assert_eq!(said, [("Robin", "Élan"), ("Wren", "Cove")]);
}

#[test]
fn the_value_must_be_whole_and_in_its_own_place() {
    let text = "Élan visits Élan.";
    let w = World::of(chat("a", "where", text));
    let second = text.rfind("Élan").unwrap();
    let (first, second) = (
        Span::of(text, 0..5).unwrap(),
        Span::of(text, second..second + 5).unwrap(),
    );
    assert_eq!(first.hash, second.hash);
    let cited = |subject: &Span, value: &Span| Citation {
        record: w.reply(text),
        part: 0,
        statement: span(text, text),
        subject: subject.clone(),
        value: value.clone(),
    };
    let visits = |c: Citation| fact("Élan", "visits", "Élan", vec![c]);
    assert!(checked(&w, &visits(cited(&first, &second))).is_ok());
    // The same bytes with the same hash, in the subject's place.
    for c in [cited(&first, &first), cited(&second, &first)] {
        assert_eq!(
            refused(&w, &visits(c)),
            [(Some(0), Some(Role::Statement), "not-stated")]
        );
    }
    // Part of the value, with the right hash for that part.
    let part = Span::of(text, second.start..second.start + 3).unwrap();
    let cropped = fact("Élan", "visits", "Él", vec![cited(&first, &part)]);
    assert_eq!(
        refused(&w, &cropped),
        [(Some(0), Some(Role::Statement), "not-stated")]
    );
    // A span outside the statement it is cited in.
    let two = "Robin visits Élan. Wren visits Cove.";
    let w = World::of(chat("a", "where", two));
    let outside = fact(
        "Robin",
        "visits",
        "Cove",
        vec![cite(&w, two, SAYS, "Robin", "Cove")],
    );
    assert_eq!(
        refused(&w, &outside),
        [(Some(0), Some(Role::Value), "outside-statement")]
    );
}

#[test]
fn a_list_is_closed_and_a_predicate_may_have_several_wordings() {
    // The spike's list reads the first person and the third.
    let lives = "I live in Nar Harbour. Wren lives in Cove.";
    let w = World::of(chat("a", "where", lives));
    let got = derived(&w, &w.reply(lives));
    let said: Vec<[&str; 3]> = got
        .iter()
        .map(|a| {
            let f = &a.fact;
            [f.subject.as_str(), f.predicate.as_str(), f.value.as_str()]
        })
        .collect();
    assert_eq!(
        said,
        [
            ["I", "lives-in", "Nar Harbour"],
            ["Wren", "lives-in", "Cove"]
        ]
    );
    // Another list is another version: a fact made under one is not read
    // under the other, and a wording may take the value first.
    const HOSTS: Predicates = Predicates {
        version: "test-hosts/0",
        entries: &[Entry {
            name: "hosts",
            wordings: &["{value} is hosted by {subject}."],
        }],
    };
    assert!(HOSTS.well_formed());
    let text = "Élan is hosted by Robin.";
    let w = World::of(chat("a", "who", text));
    let mut hosts = fact(
        "Robin",
        "hosts",
        "Élan",
        vec![cite(&w, text, text, "Robin", "Élan")],
    );
    assert_eq!(refused(&w, &hosts), [(None, None, "unknown-predicate")]);
    let under = |f: &Fact| checked_under(&w, &w.state, f, Proposer::Model, &HOSTS);
    assert_eq!(codes(under(&hosts)), [(None, None, "unknown-list")]);
    hosts.predicates = HOSTS.version.into();
    assert!(under(&hosts).is_ok());
    assert_eq!(refused(&w, &hosts), [(None, None, "unknown-list")]);
}

/// The facts plain code reads in the one reply of a chat, as subject,
/// predicate and value.
fn read_in(text: &str) -> Vec<[String; 3]> {
    let w = World::of(chat("a", "where", text));
    derived(&w, &w.reply(text))
        .into_iter()
        .map(|a| [a.fact.subject, a.fact.predicate, a.fact.value])
        .collect()
}

fn said(subject: &str, predicate: &str, value: &str) -> [String; 3] {
    [subject.into(), predicate.into(), value.into()]
}

#[test]
fn a_text_is_read_one_whole_statement_at_a_time() {
    // A statement ends at a full stop, a question mark or an exclamation
    // mark that a space or the text's end follows, and at a line break.
    // Only one that ends as its wording does is read.
    let text = "Is that so? Robin visits Élan.\nWren visits Cove! Wren leaves Elm";
    let w = World::of(chat("a", "where", text));
    let got = derived(&w, &w.reply(text));
    let [only] = got.as_slice() else {
        panic!("{got:?}")
    };
    assert_eq!(only.fact, visit_in(&w, text));
    assert_eq!(only.fact.rests_on[0].statement.start, 12);
    // A stop inside a number ends nothing.
    assert_eq!(
        read_in("Robin visits Area 1.2 West."),
        [said("Robin", "visits", "Area 1.2 West")]
    );
    // A name inside a longer word is another name, and a predicate's
    // words inside a longer word are other words: neither restates.
    assert_eq!(
        read_in("Robin visits Élan. Robina visits Cove."),
        [
            said("Robin", "visits", "Élan"),
            said("Robina", "visits", "Cove")
        ]
    );
    assert_eq!(
        read_in("Robin visits Élan. Robin revisits Cove."),
        [said("Robin", "visits", "Élan")]
    );
    // Said twice in one record, even alike, it is not said once.
    assert!(read_in("Robin visits Élan. Robin visits Élan.").is_empty());
    // A subject of more than one word and a statement with the
    // predicate's words twice are not read.
    assert!(read_in("Robin and Wren visit Élan.").is_empty());
    assert!(read_in("Robin visits Wren who visits Élan.").is_empty());
}

/// A list of one predicate with one wording.
fn list_of(name: &'static str, wording: &'static str) -> Predicates {
    let wordings: &'static [&'static str] = Box::leak(Box::new([wording]));
    Predicates {
        version: "test-list/0",
        entries: Box::leak(Box::new([Entry { name, wordings }])),
    }
}

#[test]
fn a_wording_needs_each_slot_once_and_a_word_between_them() {
    assert!(list_of("visits", "{subject} visits {value}.").well_formed());
    assert!(list_of("hosts", "{value} is hosted by {subject}.").well_formed());
    for bad in [
        "{subject} visits Élan.",
        "Robin visits {value}.",
        "{subject} visits {value} and {value}.",
        "{subject}{value}.",
        "{subject} {value}.",
        "{subject}, {value}.",
    ] {
        let list = list_of("visits", bad);
        assert!(!list.well_formed(), "{bad}");
        // A fact is never read by such a wording.
        let text = "Robin visits Élan.";
        let w = World::of(chat("a", "where", text));
        let mut f = visit(&w);
        f.predicates = list.version.into();
        assert_eq!(
            codes(checked_under(&w, &w.state, &f, Proposer::Model, &list)),
            [(Some(0), Some(Role::Statement), "not-stated")],
            "{bad}"
        );
    }
    // A name is in lowercase with hyphens, each name comes once, every
    // predicate has a wording and the list has a version.
    assert!(!list_of("Visits", "{subject} visits {value}.").well_formed());
    assert!(!list_of("", "{subject} visits {value}.").well_formed());
    const VISITS: Entry = Entry {
        name: "visits",
        wordings: &["{subject} visits {value}."],
    };
    for (version, entries) in [
        ("twice/0", &[VISITS, VISITS][..]),
        ("", &[VISITS][..]),
        (
            "none/0",
            &[Entry {
                name: "visits",
                wordings: &[],
            }][..],
        ),
    ] {
        let entries: &'static [Entry] = Box::leak(entries.to_vec().into_boxed_slice());
        assert!(!Predicates { version, entries }.well_formed(), "{version}");
    }
}

#[test]
fn plain_code_derives_the_same_facts_from_the_same_log() {
    let mut w = World::of(chat("a", "where", SAYS));
    w.events(chat(
        "b",
        "and",
        "Wren leaves Cove. Wren works at Elm Yard.",
    ));
    w.events(chat("c", "so", "Robin never visits Cove."));
    let all = |w: &World| -> Vec<Accepted> {
        let records = w.state.records().iter();
        records
            .filter_map(|v| RecordId::parse(&v.record))
            .flat_map(|id| derived(w, &id))
            .collect()
    };
    let first = all(&w);
    let said: Vec<String> = first
        .iter()
        .map(|a| format!("{} {} {}", a.fact.subject, a.fact.predicate, a.fact.value))
        .collect();
    assert_eq!(
        said,
        [
            "Robin visits Élan",
            "Wren leaves Cove",
            "Wren works-at Elm Yard"
        ]
    );
    // Each was read by plain code, cites one record and passes the check a
    // proposal passes.
    for a in &first {
        assert_eq!((a.by, a.cited.len()), (Proposer::Code, 1));
        assert_eq!(checked(&w, &a.fact).unwrap().fact, a.fact);
    }
    // The same log gives the same facts, twice over and after a rebuild.
    assert_eq!(all(&w), first);
    replay(&mut w);
    assert_eq!(all(&w), first);
}

#[test]
fn a_record_later_than_the_position_read_is_unknown() {
    let later = "Wren visits Cove.";
    let mut w = World::of(chat("a", "where", SAYS));
    let cut = w.state.head();
    w.events(chat("b", "and", later));
    let mut early = State::new(pneuma_decide::shipped().unwrap());
    for item in w.vault().facts().upto(cut) {
        early.apply(item).unwrap();
    }
    let robin = visit(&w);
    let wren = fact(
        "Wren",
        "visits",
        "Cove",
        vec![cite(&w, later, later, "Wren", "Cove")],
    );
    let at = |state: &State, f: &Fact| checked_under(&w, state, f, Proposer::Model, &PREDICATES);
    assert_eq!(at(&early, &robin).unwrap().read, cut);
    assert_eq!(
        codes(at(&early, &wren)),
        [(Some(0), None, "unknown-record")]
    );
    assert_eq!(at(&w.state, &wren).unwrap().read, w.state.head());
}

#[test]
fn a_prompt_is_not_a_source_through_the_fold() {
    // The fold grades no prompt, so it has no standing to give one: a fact
    // cannot rest on the person's own prompt until something says how a
    // prompt stands (README.md).
    let w = World::of(chat("a", SAYS, "noted"));
    let asked = fact(
        "Robin",
        "visits",
        "Élan",
        vec![Citation {
            record: w.prompt(SAYS),
            part: 0,
            statement: span(SAYS, SAYS),
            subject: span(SAYS, "Robin"),
            value: span(SAYS, "Élan"),
        }],
    );
    assert_eq!(refused(&w, &asked), [(Some(0), None, "unknown-record")]);
    assert!(derived(&w, &w.prompt(SAYS)).is_empty());
}

/// Every file under a folder, by its path, with its bytes.
fn files(folder: &Path, out: &mut BTreeMap<PathBuf, Vec<u8>>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, out);
        } else {
            out.insert(path.clone(), std::fs::read(&path).unwrap());
        }
    }
}

#[test]
fn deriving_and_checking_change_no_stored_byte() {
    let mut w = World::of(chat("a", "where", SAYS));
    w.events(chat("b", "and", "Wren leaves Cove."));
    w.events(chat("c", "so", "Wren visits Elm."));
    let gone = w.reply("Wren leaves Cove.");
    w.erase(&gone);
    let flagged = w.reply("Wren visits Elm.");
    flag(&mut w, "c", &flagged);
    let stored = |w: &World| {
        let mut held = BTreeMap::new();
        files(w.folder(), &mut held);
        (held, w.vault().facts().upto(Seq(u64::MAX)).to_vec())
    };
    let before = stored(&w);
    assert!(before.0.len() > 1 && before.1.len() > 10);
    let head = w.state.head();
    // Facts accepted and refused, by each proposer, and every record read.
    let proposed = visit(&w);
    let mut wrong = proposed.clone();
    wrong.rests_on[0].value.hash = content_hash(b"changed");
    let mut erased = proposed.clone();
    erased.rests_on[0].record = gone.clone();
    let mut tainted = proposed.clone();
    tainted.rests_on[0].record = flagged.clone();
    let mut accepted = 0;
    let mut refusals = 0;
    for f in [&proposed, &wrong, &erased, &tainted] {
        for by in [Proposer::Model, Proposer::Code] {
            match checked_under(&w, &w.state, f, by, &PREDICATES) {
                Ok(_) => accepted += 1,
                Err(_) => refusals += 1,
            }
        }
    }
    assert_eq!((accepted, refusals), (2, 6));
    let records: Vec<RecordId> = w
        .vault()
        .facts()
        .upto(Seq(u64::MAX))
        .iter()
        .map(|i| i.id.clone())
        .collect();
    let read: usize = records.iter().map(|id| derived(&w, id).len()).sum();
    assert_eq!(read, 1);
    let _ = (proposed.text(), proposed.id());
    // Every file of the vault's folder holds the bytes it held, none is
    // new or gone, and the log holds the same items.
    let after = stored(&w);
    assert_eq!(
        after.0.keys().collect::<Vec<_>>(),
        before.0.keys().collect::<Vec<_>>()
    );
    assert!(after == before);
    assert_eq!(w.state.head(), head);
}

#[test]
fn a_fact_has_one_text_and_fits_an_ordinary_note() {
    let again = "Robin visits Élan. So it goes.";
    let mut w = World::of(chat("a", "where", SAYS));
    w.events(chat("b", "and now", again));
    let (one, two) = (
        cite(&w, SAYS, SAYS, "Robin", "Élan"),
        cite(&w, again, SAYS, "Robin", "Élan"),
    );
    let f = fact("Robin", "visits", "Élan", vec![one.clone(), two.clone()]);
    let text = f.text();
    // Its first line is the shape's id, and every number is a decimal.
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines[..5],
        [
            SHAPE,
            "predicates lasting-facts-predicates/0",
            "predicate visits",
            "subject Robin",
            "value Élan"
        ]
    );
    assert_eq!(lines.len(), 7);
    let value = content_hash("Élan".as_bytes());
    assert!(
        lines[5].ends_with(&format!(" 13 18 {value}")),
        "{}",
        lines[5]
    );
    // The text does not depend on the order the citations were given in,
    // and reads back to the same fact.
    let turned = fact("Robin", "visits", "Élan", vec![two, one]);
    assert_eq!(turned.text(), text);
    assert_eq!(turned.id(), f.id());
    assert_eq!(f.id(), content_hash(text.as_bytes()));
    let back = Fact::parse(&text).unwrap();
    assert_eq!(back.text(), text);
    assert!(checked(&w, &back).is_ok());
    // A text that is not exactly a fact's own is no fact.
    for bad in [
        text.replace(" 13 18 ", " 013 18 "),
        text.replace(" 13 18 ", " +13 18 "),
        text.replace("derived-fact/0", "derived-fact/1"),
        text.trim_end().to_string(),
        format!("{text}\n"),
        text.replace("subject Robin\n", ""),
    ] {
        assert!(Fact::parse(&bad).is_none(), "{bad}");
    }
    // Another value is another id.
    assert_ne!(fact("Robin", "visits", "Cove", Vec::new()).id(), f.id());
    // The text fits the body of a model's note, a kind the profile has
    // and the fold caps at Thin: the record seals under the profile as it
    // is. It is never written.
    let head = w.vault().facts().upto(Seq(u64::MAX)).len();
    let like = w.vault().facts().by_id(&w.reply(SAYS)).unwrap();
    let mut note = like.record.clone();
    note.kind = Kind::Note;
    note.subject.kind = SubjectType::SelfKey;
    note.actor = Actor::Agent {
        id: "agent:cccccccccccccccccccccccccccccccc".into(),
        on_behalf_of: PERSON.into(),
    };
    note.content = Content::Blob {
        hash: content_hash(text.as_bytes()),
    };
    let field = |name: &'static str| (name, like.record.data.get(name).unwrap().clone());
    note.data = Data::map([field("client"), field("scope"), field("screen")]);
    let (id, _) = seal(&note).unwrap();
    assert!(w.vault().facts().by_id(&id).is_none());
    assert_eq!(w.vault().facts().upto(Seq(u64::MAX)).len(), head);
}
