//! E52-T04's cases (RULE-52-04): each chat is written through the capturer
//! into a vault in a throwaway folder and folded from the log, each fact
//! is read from a stored record by E52-T02's own check, and the policy
//! ages it beside the shipped decay, from the same grade history and the
//! shipped windows. Whether a fact is superseded is E52-T03's answer, so a
//! stand-in states it here. Every word is made up.

// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions.
#![allow(clippy::unwrap_used)]

mod harness;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use pneuma_capture::{ActKind, Flag, HookEvent, Paste};
use pneuma_grade::{Grade, History, RecallState, Windows};
use pneuma_lasting_facts::derived::{
    check, derive, Accepted, Entry, Fact, Predicates, Proposer, Sources, PREDICATES,
};
use pneuma_lasting_facts::lasting::{
    fade, Act, End, Fade, Kept, Lasting, Mark, NoneSuperseded, Reads, Records, Refused, Rules,
    Superseding, LASTING, PROBES, SHAPE,
};
use pneuma_lasting_facts::prompt_pairs::PromptIndex;
use pneuma_profile::{FactLog, Kind, Period, RecordId, Seq};
use pneuma_recall::ExactIndex;
use pneuma_state::{Counted, State};

use harness::*;

/// A lasting predicate's statement, and one of a predicate that is not in
/// the list.
const BORN: &str = "Robin was born in Élan.";
const VISITS: &str = "Robin visits Élan.";

/// The period every script starts in.
const START: Period = Period(5198);

fn windows() -> &'static Windows {
    &pneuma_decide::shipped().unwrap().decay.windows
}

/// Three turns in a chat of its own name, the fact in the middle one: a
/// turn before it and the person's next prompt after it.
fn middle(chat: &str, reply: &str) -> Vec<HookEvent> {
    let mut out = asked(
        chat,
        "t1",
        &format!("hello from {chat}"),
        &format!("hello {chat}"),
    );
    out.extend(asked(chat, "t2", &format!("tell me {chat}"), reply));
    out.extend(asked(
        chat,
        "t3",
        &format!("go on {chat}"),
        &format!("going on {chat}"),
    ));
    out.push(end(chat));
    out
}

/// The one fact plain code reads in the reply with these words, or the
/// same fact as a model's proposal.
fn read(w: &World, words: &str, by: Proposer) -> Accepted {
    let texts = Texts(w.vault());
    let from = Sources {
        standing: &w.state,
        texts: &texts,
        verify: w.vault(),
    };
    let mut got = derive(&w.reply(words), &PREDICATES, &from).unwrap();
    assert_eq!(got.len(), 1, "{words}");
    let by_code = got.remove(0);
    match by {
        Proposer::Code => by_code,
        Proposer::Model => check(&by_code.fact, by, &PREDICATES, &from)
            .unwrap()
            .unwrap(),
    }
}

fn rules() -> Rules<'static> {
    Rules {
        lasting: &LASTING,
        predicates: &PREDICATES,
        windows: windows(),
    }
}

/// The policy's answer against the fold as it stands, `later` periods
/// after the scripts' start.
fn aged_with(
    state: &dyn Records,
    a: &Accepted,
    newer: &dyn Superseding,
    later: i64,
) -> Result<Fade, Vec<Refused>> {
    let from = Reads {
        records: state,
        superseded: newer,
    };
    fade(a, &rules(), &from, Period(START.0 + later))
}

/// The same, with nothing superseded.
fn aged(w: &World, a: &Accepted, later: i64) -> Fade {
    aged_with(&w.state, a, &NoneSuperseded, later).unwrap()
}

fn codes(answer: Result<Fade, Vec<Refused>>) -> Vec<(Option<usize>, &'static str)> {
    match answer {
        Ok(fade) => panic!("answered: {fade:?}"),
        Err(why) => why.into_iter().map(|r| (r.source, r.why.name())).collect(),
    }
}

/// A stand-in for E52-T03's answer: each fact named is superseded from a
/// period, once the log has reached a position.
#[derive(Default)]
struct Newer(BTreeMap<String, (Seq, Period)>);

impl Newer {
    fn of(fact: &Fact, known: Seq, since: Period) -> Newer {
        Newer([(fact.id(), (known, since))].into())
    }
}

impl Superseding for Newer {
    fn superseded(&self, fact: &Fact, read: Seq) -> Option<Period> {
        let (known, since) = self.0.get(&fact.id())?;
        (read >= *known).then_some(*since)
    }
}

/// Records stated by hand, for the grades no short script reaches.
struct Stated(BTreeMap<RecordId, Kept>);

impl Records for Stated {
    fn head(&self) -> Seq {
        Seq(100)
    }

    fn record(&self, record: &RecordId) -> Option<Kept> {
        self.0.get(record).cloned()
    }
}

/// A record written at the start with this grade history, and a fact of
/// `predicate` that rests on it, as if checked.
fn stated(spans: Vec<(u64, Grade)>, predicate: &str) -> (Stated, Accepted) {
    stated_at(START, spans, predicate)
}

fn stated_at(written: Period, spans: Vec<(u64, Grade)>, predicate: &str) -> (Stated, Accepted) {
    let w = World::graded(middle("a", BORN));
    let mut a = read(&w, BORN, Proposer::Code);
    a.fact.predicate = predicate.to_string();
    a.read = Seq(1);
    let grade = spans.last().unwrap().1;
    let kept = Kept {
        written,
        grade,
        history: History::new(written.0, spans).unwrap(),
        matched: None,
        erased: false,
        withdrawn: false,
        tainted: false,
        acts: Vec::new(),
    };
    let record = a.fact.rests_on[0].record.clone();
    (Stated([(record, kept)].into()), a)
}

/// The fold and both indexes rebuilt from the log alone.
fn replay(w: &mut World) {
    w.ix = ExactIndex::new(w.vault().term_key());
    w.prompts = PromptIndex::new(w.vault().term_key());
    w.state = State::new(pneuma_decide::shipped().unwrap());
    w.catch_up();
}

/// The seq of the last act the log holds.
fn last_act(w: &World) -> Seq {
    let log = w.vault().facts().upto(Seq(u64::MAX));
    let acts = log.iter().filter(|i| i.record.kind == Kind::Act);
    acts.map(|i| i.seq).next_back().unwrap()
}

/// The states of a fact's one source: under the shipped decay, then under
/// the policy.
fn states(f: &Fade) -> (Vec<&'static str>, Vec<&'static str>) {
    let [s] = f.sources.as_slice() else {
        panic!("one source")
    };
    (s.shipped.clone(), s.states.clone())
}

#[test]
fn a_lasting_fact_stated_once_takes_no_fade_tick_at_3_12_and_60_months() {
    // Stated once, in the middle turn of a chat in a project whose capture
    // is on: an Established record (design section 5's example).
    let mut w = World::graded(middle("a", BORN));
    let record = w.reply(BORN);
    let a = read(&w, BORN, Proposer::Code);
    assert_eq!(a.grade, Grade::Established);
    assert_eq!(w.state.record(&record).unwrap().written, START);
    assert_eq!(PROBES, [("3m", 23), ("12m", 92), ("60m", 456)]);
    // The shipped decay gives it a tick every seventh period and fades it
    // at the third, so each probe finds it faded. The policy counts none.
    for ((_, later), ticks) in PROBES.into_iter().zip([3, 13, 65]) {
        let f = aged(&w, &a, later);
        assert_eq!((f.grade, f.exempt), (Grade::Established, true));
        assert_eq!(f.marks, [Mark::Predicate]);
        assert!(f.ends.is_empty());
        let [s] = f.sources.as_slice() else {
            panic!("one source")
        };
        assert_eq!((&s.record, s.grade), (&record, Grade::Established));
        assert_eq!(
            (s.age, s.shipped_ticks, s.ticks),
            (later.unsigned_abs(), ticks, 0)
        );
        assert_eq!(
            (s.shipped.as_slice(), s.states.is_empty()),
            (&["faded"][..], true)
        );
        assert!(f.is_in() && !f.shipped_in());
    }
    // The shipped side is the shipped decay's own count: two ticks and in
    // the day before the third, three and faded from it.
    let before = aged(&w, &a, 20);
    assert_eq!(before.sources[0].shipped_ticks, 2);
    assert!(before.shipped_in() && before.is_in());
    let at = aged(&w, &a, 21);
    assert_eq!(at.sources[0].shipped_ticks, 3);
    assert!(!at.shipped_in() && at.is_in());
    // With the log itself at each probe, the fold's own view of the record
    // agrees with the shipped side, and the fact still passes its check.
    let mut waited = 0;
    for ((name, later), ticks) in PROBES.into_iter().zip([3, 13, 65]) {
        w.wait(later - waited);
        waited = later;
        w.events(middle(name, &format!("nothing new at {name}")));
        assert_eq!(w.state.head_period(), Some(Period(START.0 + later)));
        let view = w.state.record(&record).unwrap();
        assert_eq!((view.ticks, view.state), (ticks, RecallState::Faded));
        let again = read(&w, BORN, Proposer::Code);
        assert!(again.read > a.read);
        // The fact as first checked and as checked now age alike.
        for checked in [&a, &again] {
            let f = aged(&w, checked, later);
            assert_eq!(f.read, w.state.head());
            assert_eq!(f.sources[0].shipped_ticks, view.ticks);
            assert_eq!((f.sources[0].ticks, f.exempt), (0, true));
            assert!(f.is_in() && !f.shipped_in());
        }
    }
}

/// What a fact stated once stands as at each probe, by where it was said
/// and who read it.
#[test]
fn a_fact_below_established_ages_as_the_shipped_decay_ages_it() {
    let first = |reply: &str| chat("a", "where", reply);
    let last = |reply: &str| {
        let mut out = asked("a", "t1", "hello there", "hello");
        out.extend(asked("a", "t2", "where", reply));
        out.push(end("a"));
        out
    };
    let unseen = |reply: &str| {
        vec![
            HookEvent::PromptSubmitted(turn("a", "t1", "where")),
            HookEvent::ReplyStopped(turn("a", "t1", reply)),
            end("a"),
        ]
    };
    let mid = |reply: &str| middle("a", reply);
    type Script<'a> = &'a dyn Fn(&str) -> Vec<HookEvent>;
    let cases: [(&str, Script<'_>, Proposer, Grade, &str); 5] = [
        // A model's proposal is at most Thin, whatever it rests on.
        (
            "a model's",
            &mid,
            Proposer::Model,
            Grade::Thin,
            "rolled-off",
        ),
        // A session's first turn is one link short, and its last has no
        // next prompt.
        (
            "first turn",
            &first,
            Proposer::Code,
            Grade::Thin,
            "rolled-off",
        ),
        (
            "last turn",
            &last,
            Proposer::Code,
            Grade::Thin,
            "rolled-off",
        ),
        (
            "first, a model's",
            &first,
            Proposer::Model,
            Grade::Thin,
            "rolled-off",
        ),
        // A reply never displayed has no witness.
        (
            "never displayed",
            &unseen,
            Proposer::Code,
            Grade::Collapsed,
            "collapsed",
        ),
    ];
    for (name, script, by, grade, state) in cases {
        let w = World::graded(script(BORN));
        let a = read(&w, BORN, by);
        assert_eq!(a.grade, grade, "{name}");
        // In the period of its write a Thin fact is in, under both.
        let now = aged(&w, &a, 0);
        assert_eq!(now.is_in(), grade == Grade::Thin, "{name}");
        assert_eq!(now.shipped_in(), now.is_in(), "{name}");
        for later in [1, 23, 92, 456] {
            let f = aged(&w, &a, later);
            // Marked by the list, and spared nothing: the policy lifts no
            // grade and holds back no roll-off.
            assert_eq!(f.marks, [Mark::Predicate], "{name}");
            assert_eq!((f.grade, f.exempt), (grade, false), "{name}");
            assert_eq!(states(&f), (vec![state], vec![state]), "{name} at {later}");
            assert_eq!(f.sources[0].ticks, f.sources[0].shipped_ticks, "{name}");
            assert!(!f.is_in() && !f.shipped_in(), "{name}");
        }
    }
    // The model's fact rests on an Established record, which the shipped
    // decay would keep for three ticks: the cap is what rolls it off.
    let w = World::graded(middle("a", BORN));
    let by_model = aged(&w, &read(&w, BORN, Proposer::Model), 1);
    let source = w.state.record(&w.reply(BORN)).unwrap();
    assert_eq!(source.graded.grade, Grade::Established);
    assert_eq!(by_model.sources[0].grade, Grade::Thin);
    // The person's copy of the record marks the fact and lifts nothing.
    let mut w = World::graded(first(BORN));
    w.act(&w.reply(BORN), ActKind::Copy).unwrap();
    let f = aged(&w, &read(&w, BORN, Proposer::Code), 23);
    assert_eq!(f.marks.len(), 2);
    assert_eq!((f.grade, f.exempt, f.is_in()), (Grade::Thin, false, false));
    // A paste nothing has matched is Collapsed and never in.
    let pasted = "Wren was born in Cove.";
    let mut w = World::graded(middle("a", BORN));
    w.events(vec![HookEvent::PasteReceived(Paste {
        session: session("a"),
        id: b"p1".to_vec(),
        bytes: pasted.as_bytes().to_vec(),
    })]);
    let f = aged(&w, &read(&w, pasted, Proposer::Code), 0);
    assert_eq!((f.grade, f.exempt), (Grade::Collapsed, false));
    assert_eq!(
        states(&f),
        (
            vec!["collapsed", "unmatched-paste"],
            vec!["collapsed", "unmatched-paste"]
        )
    );
}

#[test]
fn only_a_marked_fact_is_spared() {
    // `visits` is not in the list, so its fact fades as its record does.
    let mut w = World::graded(middle("a", VISITS));
    let record = w.reply(VISITS);
    let a = read(&w, VISITS, Proposer::Code);
    assert_eq!(a.grade, Grade::Established);
    for (later, ticks, state) in [
        (20, 2, vec![]),
        (23, 3, vec!["faded"]),
        (92, 13, vec!["faded"]),
        (456, 65, vec!["faded"]),
    ] {
        let f = aged(&w, &a, later);
        assert!(f.marks.is_empty() && !f.exempt);
        assert_eq!(
            (f.sources[0].shipped_ticks, f.sources[0].ticks),
            (ticks, ticks)
        );
        assert_eq!(states(&f), (state.clone(), state));
    }
    // The next prompt and the project's setting are counted for the record
    // already, and the person's opening of it is no mark either.
    w.act(&record, ActKind::Reuse).unwrap();
    let items = &w.state.record(&record).unwrap().items;
    for counted in [Counted::Setting, Counted::NextPrompt, Counted::Open] {
        assert!(items.iter().any(|(c, _)| *c == counted), "{counted:?}");
    }
    let f = aged(&w, &read(&w, VISITS, Proposer::Code), 23);
    assert!(f.marks.is_empty() && !f.exempt && !f.is_in());
}

#[test]
fn the_persons_copy_or_attach_marks_a_fact_as_lasting() {
    for (act, counted, marked) in [
        (ActKind::Copy, Counted::Copy, Act::Copy),
        (ActKind::Attach, Counted::Attach, Act::Attach),
    ] {
        let mut w = World::graded(middle("a", VISITS));
        let record = w.reply(VISITS);
        w.act(&record, act).unwrap();
        // The act is one the log holds and the fold counts: the mark names
        // the record and the seq of that logged act.
        let view = w.state.record(&record).unwrap();
        let seq = view.items.iter().find(|(c, _)| *c == counted).unwrap().1;
        assert_eq!(seq, last_act(&w));
        assert_eq!(view.graded.grade, Grade::Established);
        let a = read(&w, VISITS, Proposer::Code);
        for (_, later) in PROBES {
            let f = aged(&w, &a, later);
            let by_act = Mark::Act {
                record: record.clone(),
                act: marked,
                seq,
            };
            assert_eq!(f.marks, [by_act]);
            assert!(f.exempt && f.is_in() && !f.shipped_in());
            assert_eq!(f.sources[0].ticks, 0);
        }
        // A model's proposal of the same fact is marked and still Thin.
        let f = aged(&w, &read(&w, VISITS, Proposer::Model), 23);
        assert_eq!((f.marks.len(), f.grade, f.exempt), (1, Grade::Thin, false));
        assert_eq!(states(&f), (vec!["rolled-off"], vec!["rolled-off"]));
    }
    // Both marks are given, the list's first, and of several acts on one
    // record the first.
    let mut w = World::graded(middle("a", BORN));
    let record = w.reply(BORN);
    w.act(&record, ActKind::Attach).unwrap();
    let first = last_act(&w);
    w.wait(1);
    w.act(&record, ActKind::Copy).unwrap();
    assert!(last_act(&w) > first);
    let f = aged(&w, &read(&w, BORN, Proposer::Code), 23);
    let by_act = Mark::Act {
        record: record.clone(),
        act: Act::Attach,
        seq: first,
    };
    assert_eq!(f.marks, [Mark::Predicate, by_act]);
    assert_eq!(Act::Copy.name(), "copy");
    assert_eq!(Act::Attach.name(), "attach");
    assert_eq!(Act::of(Counted::Open), None);
    // The person's paste of the reply's own words is their copy of it, as
    // the fold counts it: the mark names the paste's seq.
    let mut w = World::graded(middle("a", VISITS));
    let record = w.reply(VISITS);
    let a = read(&w, VISITS, Proposer::Code);
    let paste = w.events(vec![HookEvent::PasteReceived(Paste {
        session: session("a"),
        id: b"p1".to_vec(),
        bytes: VISITS.as_bytes().to_vec(),
    })])[0]
        .clone();
    let pasted = w.state.record(&paste).unwrap();
    assert_eq!(pasted.matched, Some(true));
    let f = aged(&w, &a, 23);
    let by_paste = Mark::Act {
        record: record.clone(),
        act: Act::Copy,
        seq: pasted.seq,
    };
    assert_eq!(f.marks, [by_paste]);
    assert!(f.exempt && f.is_in());
}

#[test]
fn an_act_after_a_fact_has_faded_brings_it_back() {
    let mut w = World::graded(middle("a", VISITS));
    let record = w.reply(VISITS);
    let a = read(&w, VISITS, Proposer::Code);
    w.wait(30);
    w.events(middle("b", "nothing new"));
    assert_eq!(w.state.record(&record).unwrap().state, RecallState::Faded);
    let f = aged(&w, &a, 30);
    assert_eq!(states(&f), (vec!["faded"], vec!["faded"]));
    // The person copies the faded record. The policy reads the fold at one
    // position: a fact lasting there has no fade tick, whenever the act
    // came.
    w.act(&record, ActKind::Copy).unwrap();
    let view = w.state.record(&record).unwrap();
    assert_eq!((view.graded.grade, view.ticks), (Grade::Established, 4));
    let f = aged(&w, &a, 30);
    assert_eq!(f.marks.len(), 1);
    assert_eq!((f.sources[0].shipped_ticks, f.sources[0].ticks), (4, 0));
    assert!(f.exempt && f.is_in() && !f.shipped_in());
}

#[test]
fn a_superseded_lasting_fact_takes_fade_ticks_from_then_on() {
    let old = "Robin lives in Cove.";
    let new = "Robin lives in Elm.";
    let mut w = World::graded(middle("a", old));
    w.wait(30);
    w.events(middle("b", new));
    let (was, is) = (read(&w, old, Proposer::Code), read(&w, new, Proposer::Code));
    let moved = w.state.record(&w.reply(new)).unwrap();
    assert_eq!(moved.written, Period(START.0 + 30));
    // The stand-in says what E52-T03 would: the older value was superseded
    // in the period the newer one arrived, known from that record's seq.
    let newer = Newer::of(&was.fact, moved.seq, moved.written);
    let at = |a: &Accepted, later: i64| aged_with(&w.state, a, &newer, later).unwrap();
    // Asked of a period before that one, it is not superseded yet.
    let f = at(&was, 23);
    assert!(f.ends.is_empty() && f.exempt && f.is_in());
    // From that period it is no longer exempt. It keeps the four ticks it
    // was spared, and takes each that falls in a later period: at ages 35,
    // 42 and 49, when it fades.
    let superseded = [End::Superseded {
        since: Period(START.0 + 30),
    }];
    for (later, shipped, taken, state) in [
        (30, 4, 0, vec![]),
        (34, 4, 0, vec![]),
        (35, 5, 1, vec![]),
        (48, 6, 2, vec![]),
        (49, 7, 3, vec!["faded"]),
        (92, 13, 9, vec!["faded"]),
        (456, 65, 61, vec!["faded"]),
    ] {
        let f = at(&was, later);
        assert_eq!(f.marks, [Mark::Predicate], "{later}");
        assert_eq!(f.ends, superseded, "{later}");
        assert!(!f.exempt, "{later}");
        let s = &f.sources[0];
        assert_eq!((s.shipped_ticks, s.ticks), (shipped, taken), "{later}");
        assert_eq!(states(&f), (vec!["faded"], state), "{later}");
    }
    // The value that took its place lasts in its turn.
    for (_, later) in PROBES {
        let f = at(&is, 30 + later);
        assert!(f.exempt && f.is_in() && !f.shipped_in());
        assert_eq!(f.sources[0].age, later.unsigned_abs());
    }
    // A tick in the very period it was superseded in is spared, as the
    // shipped decay reads a grade as each period starts: superseded at age
    // 28, its first tick is at 35.
    let newer = Newer::of(&was.fact, Seq(0), Period(START.0 + 28));
    let f = aged_with(&w.state, &was, &newer, 34).unwrap();
    assert_eq!((f.sources[0].ticks, f.is_in()), (0, true));
    let f = aged_with(&w.state, &was, &newer, 49).unwrap();
    assert_eq!((f.sources[0].ticks, f.is_in()), (3, false));
    // Superseded while young, it fades when the shipped decay fades it.
    let newer = Newer::of(&was.fact, Seq(0), Period(START.0 + 2));
    let f = aged_with(&w.state, &was, &newer, 20).unwrap();
    assert_eq!((f.sources[0].ticks, f.is_in()), (2, true));
    let f = aged_with(&w.state, &was, &newer, 21).unwrap();
    assert_eq!((f.sources[0].ticks, f.is_in()), (3, false));
    // Superseded before its own write, it never lasted and takes every
    // tick.
    let newer = Newer::of(&was.fact, Seq(0), Period(START.0 - 1));
    let f = aged_with(&w.state, &was, &newer, 23).unwrap();
    assert_eq!((f.sources[0].ticks, f.exempt), (3, false));
    assert_eq!(states(&f), (vec!["faded"], vec!["faded"]));
}

#[test]
fn supersession_is_read_as_known_at_the_log_position() {
    let old = "Robin lives in Cove.";
    let mut w = World::graded(middle("a", old));
    let was = read(&w, old, Proposer::Code);
    let early = w.state.clone();
    w.wait(30);
    w.events(middle("b", "Robin lives in Elm."));
    let known = w.state.record(&w.reply("Robin lives in Elm.")).unwrap().seq;
    let newer = Newer::of(&was.fact, known, Period(START.0 + 30));
    // The fold as it was before the newer record does not know of it, and
    // the fold at the head does, asked of the same period.
    let before = aged_with(&early, &was, &newer, 60).unwrap();
    assert!(before.read < known);
    assert!(before.ends.is_empty() && before.exempt && before.is_in());
    let after = aged_with(&w.state, &was, &newer, 60).unwrap();
    assert!(after.read >= known);
    assert_eq!(after.ends.len(), 1);
    assert_eq!(
        (after.sources[0].ticks, after.exempt, after.is_in()),
        (4, false, false)
    );
    // A fact that is not lasting gains nothing from the period it was
    // superseded in: it takes the shipped ticks in full.
    let mut w = World::graded(middle("a", VISITS));
    let a = read(&w, VISITS, Proposer::Code);
    w.wait(30);
    w.events(middle("b", "nothing new"));
    let newer = Newer::of(&a.fact, Seq(0), Period(START.0 + 30));
    let f = aged_with(&w.state, &a, &newer, 34).unwrap();
    assert_eq!((f.sources[0].shipped_ticks, f.sources[0].ticks), (4, 4));
    assert_eq!(f.ends.len(), 1);
    assert!(!f.is_in());
}

fn flag(w: &mut World, chat: &str, record: &RecordId) {
    w.events(vec![HookEvent::TurnFlagged(Flag {
        session: session(chat),
        record: record.clone(),
    })]);
}

#[test]
fn a_withdrawn_erased_or_tainted_lasting_fact_is_out() {
    let mut w = World::graded(middle("a", BORN));
    let record = w.reply(BORN);
    let a = read(&w, BORN, Proposer::Code);
    assert!(aged(&w, &a, 23).is_in());
    // Withdrawn, it is no longer exempt and no longer in, at any age. The
    // fact was checked before the withdrawal: the policy reads the record
    // again at the position it is asked at.
    w.act(&record, ActKind::Withdraw).unwrap();
    let withdrawn = [End::Withdrawn {
        record: record.clone(),
    }];
    let f = aged(&w, &a, 0);
    assert_eq!((f.ends.as_slice(), f.exempt), (&withdrawn[..], false));
    assert_eq!(states(&f), (vec!["withdrawn"], vec!["withdrawn"]));
    let f = aged(&w, &a, 23);
    assert_eq!(f.marks, [Mark::Predicate]);
    assert_eq!((f.ends.as_slice(), f.exempt), (&withdrawn[..], false));
    assert_eq!(f.sources[0].ticks, 3);
    assert_eq!(
        states(&f),
        (vec!["faded", "withdrawn"], vec!["faded", "withdrawn"])
    );
    assert!(!f.is_in());
    // Superseded as well, it is still out, with the shipped ticks.
    let newer = Newer::of(&a.fact, Seq(0), Period(START.0 + 22));
    let f = aged_with(&w.state, &a, &newer, 23).unwrap();
    assert_eq!(f.ends.len(), 2);
    assert_eq!(f.sources[0].ticks, 3);
    // Restored, it lasts as before: a withdrawal changes no count, and the
    // fold keeps nothing of one that is no longer in force.
    w.act(&record, ActKind::Restore).unwrap();
    let f = aged(&w, &a, 23);
    assert!(f.ends.is_empty() && f.exempt && f.is_in());
    // Tainted, it supports nothing, under the policy or the shipped decay.
    flag(&mut w, "a", &record);
    let f = aged(&w, &a, 23);
    let tainted = [End::Tainted {
        record: record.clone(),
    }];
    assert_eq!((f.ends.as_slice(), f.exempt), (&tainted[..], false));
    assert_eq!(
        states(&f),
        (vec!["faded", "tainted"], vec!["faded", "tainted"])
    );
    assert!(!f.is_in() && !f.shipped_in());
    let f = aged(&w, &a, 0);
    assert_eq!(states(&f), (vec!["tainted"], vec!["tainted"]));
    // Erased, the same, and so again when the fold is rebuilt from the log
    // alone.
    let mut w = World::graded(middle("a", BORN));
    let record = w.reply(BORN);
    let a = read(&w, BORN, Proposer::Code);
    w.erase(&record);
    let erased = [End::Erased {
        record: record.clone(),
    }];
    for _ in 0..2 {
        let f = aged(&w, &a, 0);
        assert_eq!((f.ends.as_slice(), f.exempt), (&erased[..], false));
        assert_eq!(states(&f), (vec!["erased"], vec!["erased"]));
        let f = aged(&w, &a, 456);
        assert_eq!(
            states(&f),
            (vec!["faded", "erased"], vec!["faded", "erased"])
        );
        assert!(!f.is_in());
        replay(&mut w);
    }
}

#[test]
fn a_fact_lasts_only_as_its_weakest_source_does() {
    let again = "Robin was born in Élan. So it goes.";
    let mut w = World::graded(middle("a", BORN));
    w.wait(10);
    w.events(middle("b", again));
    let one = read(&w, BORN, Proposer::Code);
    let other = read(&w, again, Proposer::Code);
    let mut both = one.clone();
    both.fact.rests_on.push(other.fact.rests_on[0].clone());
    // Two Established records, the second ten periods younger: each is
    // spared, and each has its own age.
    let f = aged(&w, &both, 30);
    assert_eq!((f.grade, f.exempt), (Grade::Established, true));
    let seen: Vec<_> = f
        .sources
        .iter()
        .map(|s| (s.age, s.shipped_ticks, s.ticks, s.shipped.len()))
        .collect();
    assert_eq!(seen, [(30, 4, 0, 1), (20, 2, 0, 0)]);
    assert!(f.is_in() && !f.shipped_in());
    // Superseded, each takes ticks from then on, at its own ages.
    let newer = Newer::of(&both.fact, Seq(0), Period(START.0 + 30));
    let f = aged_with(&w.state, &both, &newer, 52).unwrap();
    let taken: Vec<_> = f.sources.iter().map(|s| (s.age, s.ticks)).collect();
    assert_eq!(taken, [(52, 3), (42, 4)]);
    assert!(!f.is_in());
    // One record still in does not keep the fact in: at 45 the older has
    // taken two ticks since and the younger three.
    let f = aged_with(&w.state, &both, &newer, 45).unwrap();
    let taken: Vec<_> = f
        .sources
        .iter()
        .map(|s| (s.ticks, s.states.len()))
        .collect();
    assert_eq!(taken, [(2, 0), (3, 1)]);
    assert!(!f.is_in() && !f.shipped_in());
    // With the second withdrawn the fact is ended, and the first fades as
    // the shipped decay fades it.
    let second = other.fact.rests_on[0].record.clone();
    w.act(&second, ActKind::Withdraw).unwrap();
    let f = aged(&w, &both, 30);
    assert_eq!(f.ends, [End::Withdrawn { record: second }]);
    assert_eq!((f.sources[0].ticks, f.exempt), (4, false));
    assert_eq!(f.sources[0].states, ["faded"]);
    assert_eq!(f.sources[1].states, ["withdrawn"]);
    // Resting on an Established record and a Thin one, the fact is Thin:
    // not spared, with the first fading and the second rolled off.
    let said_first = "Robin was born in Élan. That is all.";
    let mut w = World::graded(middle("a", BORN));
    w.events(chat("b", "where again", said_first));
    let mut both = read(&w, BORN, Proposer::Code);
    let thin = read(&w, said_first, Proposer::Code);
    assert_eq!(thin.grade, Grade::Thin);
    both.fact.rests_on.push(thin.fact.rests_on[0].clone());
    let f = aged(&w, &both, 23);
    assert_eq!((f.grade, f.exempt), (Grade::Thin, false));
    assert_eq!(f.sources[0].states, ["faded"]);
    assert_eq!(f.sources[1].states, ["rolled-off"]);
    // The person's act on either record marks the fact.
    let record = thin.fact.rests_on[0].record.clone();
    w.act(&record, ActKind::Copy).unwrap();
    let f = aged(&w, &both, 23);
    assert!(matches!(&f.marks[1], Mark::Act { record: r, .. } if *r == record));
}

#[test]
fn durable_holds_disputed_expires_and_the_windows_are_the_callers() {
    // A record Established for ten periods and Durable since: the shipped
    // decay counted one tick while it was Established, and Durable holds.
    let (records, a) = stated(
        vec![(0, Grade::Established), (10, Grade::Durable)],
        "born-in",
    );
    let f = aged_with(&records, &a, &NoneSuperseded, 456).unwrap();
    assert_eq!((f.grade, f.exempt), (Grade::Durable, true));
    assert_eq!((f.sources[0].shipped_ticks, f.sources[0].ticks), (1, 0));
    assert!(f.is_in() && f.shipped_in());
    assert_eq!(f.read, Seq(100));
    // Durable for twenty-two periods, then Established: the two ticks it
    // has taken since leave it in under both.
    let (records, a) = stated(
        vec![(0, Grade::Durable), (22, Grade::Established)],
        "born-in",
    );
    let f = aged_with(&records, &a, &NoneSuperseded, 40).unwrap();
    assert_eq!((f.sources[0].shipped_ticks, f.sources[0].ticks), (2, 0));
    assert!(f.is_in() && f.shipped_in());
    let f = aged_with(&records, &a, &NoneSuperseded, 42).unwrap();
    assert!(f.is_in() && !f.shipped_in());
    // A lasting fact whose record a standing supersession demoted is
    // Disputed there: below Established, so not spared, and expired at two
    // periods old.
    let (records, a) = stated(
        vec![(0, Grade::Established), (3, Grade::Disputed)],
        "born-in",
    );
    for (later, state) in [(3, vec!["expired"]), (456, vec!["expired"])] {
        let f = aged_with(&records, &a, &NoneSuperseded, later).unwrap();
        assert_eq!((f.grade, f.exempt), (Grade::Disputed, false));
        assert_eq!(states(&f), (state.clone(), state));
    }
    // A model's proposal on a Durable record is Thin.
    let (records, mut a) = stated(vec![(0, Grade::Durable)], "born-in");
    a.by = Proposer::Model;
    let f = aged_with(&records, &a, &NoneSuperseded, 1).unwrap();
    assert_eq!(
        (f.grade, f.sources[0].grade, f.exempt),
        (Grade::Thin, Grade::Thin, false)
    );
    assert_eq!(states(&f), (vec!["rolled-off"], vec!["rolled-off"]));
    // The windows are the caller's: with no fade tick at all, the shipped
    // side holds too.
    let (records, a) = stated(vec![(0, Grade::Established)], "visits");
    let none = Windows {
        fade_every: 0,
        ..*windows()
    };
    let rules = Rules {
        windows: &none,
        ..rules()
    };
    let from = Reads {
        records: &records,
        superseded: &NoneSuperseded,
    };
    let f = fade(&a, &rules, &from, Period(START.0 + 456)).unwrap();
    assert_eq!(f.sources[0].shipped_ticks, 0);
    assert!(f.marks.is_empty() && f.is_in() && f.shipped_in());
    // With a tick every fifth period and fading at the second, an unmarked
    // fact is faded at ten periods old.
    let fast = Windows {
        fade_every: 5,
        fade_out: 2,
        ..*windows()
    };
    let rules = Rules {
        windows: &fast,
        ..rules
    };
    let f = fade(&a, &rules, &from, Period(START.0 + 10)).unwrap();
    assert_eq!(f.sources[0].ticks, 2);
    assert_eq!(states(&f), (vec!["faded"], vec!["faded"]));
    // And a lasting one superseded at six periods old was spared the tick
    // at five, and takes those at ten and fifteen.
    let (records, a) = stated(vec![(0, Grade::Established)], "born-in");
    let newer = Newer::of(&a.fact, Seq(0), Period(START.0 + 6));
    let from = Reads {
        records: &records,
        superseded: &newer,
    };
    let f = fade(&a, &rules, &from, Period(START.0 + 9)).unwrap();
    assert_eq!((f.sources[0].shipped_ticks, f.sources[0].ticks), (1, 0));
    assert_eq!(states(&f), (vec![], vec![]));
    let f = fade(&a, &rules, &from, Period(START.0 + 15)).unwrap();
    assert_eq!((f.sources[0].shipped_ticks, f.sources[0].ticks), (3, 2));
    assert_eq!(states(&f), (vec!["faded"], vec!["faded"]));
}

#[test]
fn the_list_is_closed_and_versioned() {
    assert_eq!(LASTING.version, "lasting-facts-lasting/0");
    assert_eq!(LASTING.over, PREDICATES.version);
    assert_eq!(
        LASTING.names,
        ["allergic-to", "born-in", "lives-in", "works-at"]
    );
    assert!(LASTING.well_formed(&PREDICATES));
    for e in PREDICATES.entries {
        let lasting = !["leaves", "visits"].contains(&e.name);
        assert_eq!(LASTING.holds(e.name), lasting, "{}", e.name);
    }
    assert!(!LASTING.holds("owns"));
    let w = World::graded(middle("a", BORN));
    let a = read(&w, BORN, Proposer::Code);
    let under = |lasting: &Lasting, predicates: &Predicates, a: &Accepted| {
        let rules = Rules {
            lasting,
            predicates,
            windows: windows(),
        };
        let from = Reads {
            records: &w.state,
            superseded: &NoneSuperseded,
        };
        fade(a, &rules, &from, START)
    };
    let f = under(&LASTING, &PREDICATES, &a).unwrap();
    assert_eq!(f.list, "lasting-facts-lasting/0");
    // A list that cannot be used answers nothing: no version, written
    // against another version of the predicates, a name twice, or a name
    // the predicates do not hold.
    let bad = [
        Lasting {
            version: "",
            ..LASTING
        },
        Lasting {
            over: "lasting-facts-predicates/1",
            ..LASTING
        },
        Lasting {
            names: &["born-in", "born-in"],
            ..LASTING
        },
        Lasting {
            names: &["born-in", "owns"],
            ..LASTING
        },
    ];
    for (n, list) in bad.iter().enumerate() {
        assert!(!list.well_formed(&PREDICATES), "{n}");
        let why = codes(under(list, &PREDICATES, &a));
        assert!(why.contains(&(None, "bad-list")), "{n}: {why:?}");
    }
    // The second names a list version the fact was not made under.
    assert_eq!(
        codes(under(&bad[1], &PREDICATES, &a)),
        [(None, "bad-list"), (None, "unknown-list")]
    );
    // So does a newer version of the predicates, given with a lasting list
    // written against it.
    let next = Predicates {
        version: "lasting-facts-predicates/1",
        ..PREDICATES
    };
    let over_next = Lasting {
        version: "lasting-facts-lasting/1",
        over: next.version,
        ..LASTING
    };
    assert!(over_next.well_formed(&next));
    assert_eq!(
        codes(under(&over_next, &next, &a)),
        [(None, "unknown-list")]
    );
    // A fact made under another list is refused, and so is a predicate the
    // list does not hold, whatever else would mark it.
    let mut other = a.clone();
    other.fact.predicates = "lasting-facts-predicates/1".to_string();
    assert_eq!(
        codes(under(&LASTING, &PREDICATES, &other)),
        [(None, "unknown-list")]
    );
    let mut owns = a.clone();
    owns.fact.predicate = "owns".to_string();
    assert_eq!(
        codes(under(&LASTING, &PREDICATES, &owns)),
        [(None, "unknown-predicate")]
    );
    const FEWER: Predicates = Predicates {
        version: PREDICATES.version,
        entries: &[Entry {
            name: "lives-in",
            wordings: &["{subject} lives in {value}."],
        }],
    };
    let fewer = Lasting {
        names: &["lives-in"],
        ..LASTING
    };
    assert!(fewer.well_formed(&FEWER));
    assert_eq!(
        codes(under(&fewer, &FEWER, &a)),
        [(None, "unknown-predicate")]
    );
    // A shorter lasting list is a list too: under it the fact is not
    // marked, and fades.
    let rules = Rules {
        lasting: &fewer,
        ..rules()
    };
    let from = Reads {
        records: &w.state,
        superseded: &NoneSuperseded,
    };
    let f = fade(&a, &rules, &from, Period(START.0 + 23)).unwrap();
    assert!(f.marks.is_empty() && !f.exempt && !f.is_in());
}

#[test]
fn a_fact_the_fold_cannot_age_is_refused() {
    let mut w = World::graded(middle("a", BORN));
    let a = read(&w, BORN, Proposer::Code);
    let record = a.fact.rests_on[0].record.clone();
    // A period before the record's write has no age, and is not read as
    // age 0.
    let before = aged_with(&w.state, &a, &NoneSuperseded, -1);
    assert_eq!(codes(before), [(Some(0), "no-age")]);
    assert!(aged_with(&w.state, &a, &NoneSuperseded, 0).is_ok());
    // Nor one too far from the write to count.
    let (records, far) = stated_at(Period(-10), vec![(0, Grade::Established)], "born-in");
    let from = Reads {
        records: &records,
        superseded: &NoneSuperseded,
    };
    let why = fade(&far, &rules(), &from, Period(i64::MAX));
    assert_eq!(codes(why), [(Some(0), "no-age")]);
    assert!(fade(&far, &rules(), &from, Period(i64::MAX - 10)).is_ok());
    // A fold that has not reached the record does not hold it, and one
    // that has not reached the check's position cannot speak for it.
    let seq = w.state.record(&record).unwrap().seq;
    let shipped = pneuma_decide::shipped().unwrap();
    let early = State::as_of(w.vault().facts(), Seq(seq.0 - 1), shipped).unwrap();
    assert_eq!(
        codes(aged_with(&early, &a, &NoneSuperseded, 0)),
        [(None, "checked-later"), (Some(0), "unknown-record")]
    );
    let at = State::as_of(w.vault().facts(), seq, shipped).unwrap();
    assert!(at.record(&record).is_some());
    assert_eq!(
        codes(aged_with(&at, &a, &NoneSuperseded, 0)),
        [(None, "checked-later")]
    );
    // A fact checked earlier than the position read is aged there.
    w.events(middle("b", "nothing new"));
    assert!(a.read < w.state.head());
    assert_eq!(aged(&w, &a, 23).read, w.state.head());
    // A fact needs a record to rest on, and each one it names.
    let mut none = a.clone();
    none.fact.rests_on.clear();
    assert_eq!(
        codes(aged_with(&w.state, &none, &NoneSuperseded, 0)),
        [(None, "no-source")]
    );
    let mut two = a.clone();
    let mut unknown = two.fact.rests_on[0].clone();
    unknown.record = w.prompt("tell me a");
    two.fact.rests_on.push(unknown);
    assert_eq!(
        codes(aged_with(&w.state, &two, &NoneSuperseded, 0)),
        [(Some(1), "unknown-record")]
    );
}

#[test]
fn the_same_log_gives_the_same_bytes() {
    let old = "Robin lives in Cove.";
    let mut w = World::graded(middle("a", old));
    let record = w.reply(old);
    w.act(&record, ActKind::Copy).unwrap();
    let copied = last_act(&w);
    w.wait(30);
    w.events(middle("b", "Robin lives in Elm."));
    let a = read(&w, old, Proposer::Code);
    let newer = Newer::of(&a.fact, Seq(0), Period(START.0 + 30));
    let all = |w: &World| -> Vec<String> {
        let mut out = Vec::new();
        for (_, later) in PROBES {
            out.push(
                aged_with(&w.state, &a, &NoneSuperseded, later)
                    .unwrap()
                    .text(),
            );
            out.push(aged_with(&w.state, &a, &newer, later).unwrap().text());
        }
        out
    };
    let first = all(&w);
    // The text is the whole answer, each number a decimal.
    let head = w.state.head();
    let id = a.fact.id();
    assert_eq!(
        first[0],
        format!(
            "{SHAPE}\nlist lasting-facts-lasting/0\nfact {id}\nread {head}\nnow 5221\n\
             grade established\nexempt 1\nmark predicate\nmark copy {record} {copied}\n\
             source {record} established 23 3 0 faded in\n"
        )
    );
    assert_eq!(
        first[5],
        format!(
            "{SHAPE}\nlist lasting-facts-lasting/0\nfact {id}\nread {head}\nnow 5654\n\
             grade established\nexempt 0\nmark predicate\nmark copy {record} {copied}\n\
             end superseded 5228\nsource {record} established 456 65 61 faded faded\n"
        )
    );
    assert_eq!(SHAPE, "lasting-fade/0");
    // Asked again, the same bytes; and again from a fold rebuilt from the
    // log alone, and from one folded straight from the log.
    assert_eq!(all(&w), first);
    replay(&mut w);
    assert_eq!(all(&w), first);
    let shipped = pneuma_decide::shipped().unwrap();
    let folded = State::as_of(w.vault().facts(), Seq(u64::MAX), shipped).unwrap();
    let again = aged_with(&folded, &a, &NoneSuperseded, 23).unwrap();
    assert_eq!(again.text(), first[0]);
    // The ends are written too.
    w.act(&record, ActKind::Withdraw).unwrap();
    let text = aged(&w, &a, 23).text();
    assert!(text.contains(&format!("exempt 0\nmark predicate\nmark copy {record} {copied}\nend withdrawn {record}\nsource {record} established 23 3 3 faded,withdrawn faded,withdrawn\n")));
    flag(&mut w, "a", &record);
    assert!(aged(&w, &a, 23)
        .text()
        .contains(&format!("end tainted {record}\n")));
    w.erase(&record);
    assert!(aged(&w, &a, 23)
        .text()
        .contains(&format!("end erased {record}\n")));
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
fn ageing_a_fact_changes_no_stored_byte() {
    let old = "Robin lives in Cove.";
    let mut w = World::graded(middle("a", old));
    w.events(middle("b", BORN));
    w.events(middle("c", VISITS));
    w.events(middle("d", "Wren works at Elm."));
    w.act(&w.reply(VISITS), ActKind::Copy).unwrap();
    let all: Vec<Accepted> = [old, BORN, VISITS, "Wren works at Elm."]
        .into_iter()
        .flat_map(|words| [Proposer::Code, Proposer::Model].map(|by| read(&w, words, by)))
        .collect();
    w.act(&w.reply(BORN), ActKind::Withdraw).unwrap();
    w.erase(&w.reply("Wren works at Elm."));
    let stored = |w: &World| {
        let mut held = BTreeMap::new();
        files(w.folder(), &mut held);
        (held, w.vault().facts().upto(Seq(u64::MAX)).to_vec())
    };
    let before = stored(&w);
    assert!(before.0.len() > 1 && before.1.len() > 10);
    let head = w.state.head();
    // Every fact, lasting or not, ended or not, by each proposer, at every
    // probe, superseded and not; and one refused.
    let newer = Newer::of(&all[0].fact, Seq(0), START);
    let (mut inside, mut out) = (0, 0);
    for a in &all {
        for later in [0, 23, 92, 456] {
            for superseded in [&newer as &dyn Superseding, &NoneSuperseded] {
                let f = aged_with(&w.state, a, superseded, later).unwrap();
                let _ = f.text();
                if f.is_in() {
                    inside += 1;
                } else {
                    out += 1;
                }
            }
        }
    }
    assert_eq!((inside, out), (17, 47));
    assert!(aged_with(&w.state, &all[0], &NoneSuperseded, -1).is_err());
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
fn the_policy_counts_whole_numbers_only() {
    // The crate denies float arithmetic, and this module names no float
    // type and writes no number with a point.
    let source = include_str!("../src/lasting.rs");
    assert!(source.contains("pub fn fade("));
    for float in ["f32", "f64"] {
        assert!(!source.contains(float), "{float}");
    }
    let bytes = source.as_bytes();
    let pointed = bytes
        .windows(3)
        .any(|w| w[0].is_ascii_digit() && w[1] == b'.' && w[2].is_ascii_digit());
    assert!(!pointed);
    // What it counts is whole periods and whole ticks, and the probes are
    // whole periods.
    let w = World::graded(middle("a", BORN));
    let f = aged(&w, &read(&w, BORN, Proposer::Code), 456);
    let s = &f.sources[0];
    let counted: [u64; 3] = [s.age, s.shipped_ticks, s.ticks];
    assert_eq!(counted, [456, 65, 0]);
    let periods: [i64; 3] = PROBES.map(|(_, periods)| periods);
    assert_eq!(periods, [23, 92, 456]);
}
