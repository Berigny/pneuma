//! E60-T02. Four read-only comparisons at each cut of a scripted hook log.
//! The window and shipped recall report raw hits. Only the last two readers
//! make claims about a current value. None writes a use event while scoring.
mod harness;

use std::collections::{BTreeMap, BTreeSet};

use harness::*;
use pneuma_capture::{ActKind, Flag, HookEvent};
use pneuma_grade::Grade;
use pneuma_lasting_facts::derived::{derive, Fact, Sources, PREDICATES};
use pneuma_lasting_facts::lasting::{fade, End, Fade, Reads, Rules, Superseding, LASTING, PROBES};
use pneuma_lasting_facts::prompt_pairs::PromptIndex;
use pneuma_lasting_facts::valid_time::{candidate, resolve, Known, Question, Resolution, DATED};
use pneuma_profile::{period_of, FactLog, Kind, Period, RecordId, Seq, Timestamp};
use pneuma_recall::{recall, Answered, ExactIndex, Query, Reply};
use pneuma_rules::Compiled;
use pneuma_state::State;

const OLD: &str = "Mira is allergic to Neris.";
const SUBJECT: &str = "Mira";
const PREDICATE: &str = "allergic-to";

fn at(age: i64) -> Timestamp {
    Timestamp {
        secs: T0 + age * PERIOD + 3600,
        nanos: 0,
    }
}

struct History {
    w: World,
    // Kept apart from the vault as in the eval. No stored copy of the text
    // is needed to find whether a target turn fits the plain window.
    window: Vec<(RecordId, usize)>,
    old: RecordId,
}

impl History {
    fn start(thin: bool) -> Self {
        let mut w = World::graded(vec![]);
        let mut window = vec![];
        let replies = if thin {
            [OLD, "All clear.", "Done."]
        } else {
            ["All clear.", OLD, "Done."]
        };
        write(&mut w, &mut window, "a", &replies);
        let old = w.reply(OLD);
        let expected = if thin {
            Grade::Thin
        } else {
            Grade::Established
        };
        assert_eq!(w.state.record(&old).expect("source").graded.grade, expected);
        Self { w, window, old }
    }

    // Like the plain eval window, count the newest whole turns up to 1024
    // estimated tokens and stop at the first turn that does not fit.
    fn in_window(&self) -> bool {
        let mut left = 1024;
        for (id, cost) in self.window.iter().rev() {
            if *cost > left {
                break;
            }
            if *id == self.old {
                return true;
            }
            left -= cost;
        }
        false
    }

    fn displace(&mut self) {
        let (x, y) = ("x".repeat(2020), "y".repeat(2020));
        write(&mut self.w, &mut self.window, "b", &[&x]);
        assert!(self.in_window());
        write(&mut self.w, &mut self.window, "c", &[&y]);
        assert!(!self.in_window());
    }

    // A fixed part of the input history, before any comparison. Both
    // scripts log the same number of calls at the same times. Only one
    // cites the target. The no-hit query has no matching term.
    fn scripted_use(&mut self, cite: bool) {
        let reply = ask(&self.w, 0, if cite { SUBJECT } else { "Yarim" }, &[]);
        assert_eq!(reply.answer.hits.iter().any(|h| h.record == self.old), cite);
        self.w
            .vault
            .as_mut()
            .expect("vault")
            .append_events(&[reply.use_fact.record])
            .expect("use");
        self.w.catch_up();
    }

    fn rebuild(&mut self) {
        self.w.ix = ExactIndex::new(self.w.vault().term_key());
        self.w.prompts = PromptIndex::new(self.w.vault().term_key());
        self.w.state = State::new(pneuma_decide::shipped().expect("rules"));
        self.w.catch_up();
    }

    fn replay(&mut self, age: i64) -> Cut {
        let before = self.read(age, &[]);
        self.rebuild();
        assert_eq!(before, self.read(age, &[]));
        before
    }
}

fn write(w: &mut World, window: &mut Vec<(RecordId, usize)>, session: &str, replies: &[&str]) {
    let mut events = vec![];
    for (n, reply) in replies.iter().enumerate() {
        events.extend(asked(session, &format!("t{n}"), "Next", reply));
    }
    events.push(end(session));
    w.events(events);
    for reply in replies {
        window.push((w.reply(reply), ("Next\n".len() + reply.len()).div_ceil(4)));
    }
}

fn ask(w: &World, age: i64, words: &str, fails: &[&RecordId]) -> Box<Answered> {
    match recall(
        &w.ix,
        &w.state,
        &w.checks(fails),
        &Query::new(words),
        &caller(HERE),
        at(age),
    )
    .expect("ordinary recall")
    {
        Reply::Answered(reply) => reply,
        Reply::Refused(why) => panic!("refused {why:?}"),
    }
}

// Resolve at the whole log head. To date supersession, replay the relevant
// evidence prefixes in order, using the day being asked about. The fixtures
// have no backdated or future starts, and no subsequent retraction of a
// replacement. Read the period from the incoming record, never from the
// displayed hits or the age of the old claim.
struct Replacements<'a> {
    state: &'a State,
    known: &'a Known,
    answer: &'a Resolution,
    rules: &'a Compiled,
}

impl Superseding for Replacements<'_> {
    fn superseded(&self, fact: &Fact, read: Seq) -> Option<Period> {
        assert_eq!(read, self.known.read);
        if !self.answer.superseded(fact) {
            return None;
        }
        let mut claims: Vec<_> = self
            .known
            .claims
            .iter()
            .filter(|c| c.fact.subject == fact.subject && c.fact.predicate == fact.predicate)
            .collect();
        claims.sort_by_key(|c| c.known);
        for c in claims {
            let at = Question {
                day: self.answer.at.day,
                known: c.known,
            };
            let then = resolve(self.known, at, self.rules).expect("prefix resolution");
            if then.superseded(fact) {
                let record = self
                    .state
                    .record(&c.fact.rests_on[0].record)
                    .expect("current log source");
                assert_eq!(record.seq, c.known);
                return Some(record.written);
            }
        }
        panic!("missing replacement")
    }
}

type Lookup = BTreeMap<(String, String), BTreeSet<RecordId>>;

#[derive(Debug, PartialEq, Eq)]
struct Cut {
    head: Seq,
    window: bool,
    ordinary: bool,
    lasting: bool,
    derived: Lookup,
    age: Option<Fade>,
    grade: Grade,
}

impl Cut {
    fn contains(&self, id: &RecordId) -> bool {
        self.derived
            .get(&(SUBJECT.to_owned(), PREDICATE.to_owned()))
            .is_some_and(|records| records.contains(id))
    }
    fn readers(&self, old: &RecordId) -> [bool; 4] {
        [self.window, self.ordinary, self.lasting, self.contains(old)]
    }
}

impl History {
    fn read(&self, age: i64, fails: &[&RecordId]) -> Cut {
        let w = &self.w;
        let head = w.state.head();
        let grade = w.state.record(&self.old).expect("source").graded.grade;
        let exact = ask(w, age, SUBJECT, fails);
        let ordinary = exact.answer.hits.iter().any(|h| h.record == self.old);
        let log = w.vault().facts().upto(head);
        let ids: Vec<_> = log
            .iter()
            .filter(|i| {
                let text = |field| i.record.data.get(field).and_then(|v| v.as_text());
                i.record.kind == Kind::Turn
                    && text("path") == Some("hook-stop")
                    && text("scope") == Some(HERE)
                    && text("client") == Some("claude-code")
            })
            .map(|i| i.id.clone())
            .collect();
        let sources = Sources {
            standing: &w.state,
            texts: &Texts(w.vault()),
            verify: &w.checks(fails),
        };
        let known = Known::read(&ids, &DATED, &sources).expect("claims");
        let rules = candidate().expect("date rules");
        let at_day = Question {
            day: u64::try_from(age * 4).expect("non-negative"),
            known: head,
        };
        let answer = resolve(&known, at_day, &rules).expect("current value");
        let decay = Rules {
            lasting: &LASTING,
            predicates: &PREDICATES,
            windows: &pneuma_decide::shipped().expect("decay").decay.windows,
        };
        let reads = Reads {
            records: &w.state,
            superseded: &Replacements {
                state: &w.state,
                known: &known,
                answer: &answer,
                rules: &rules,
            },
        };

        // E52's policy for the original, undated statement. A fade
        // exemption alone cannot decide if the subject still has this value.
        let accepted = ids
            .iter()
            .flat_map(|id| derive(id, &PREDICATES, &sources).expect("derive"));
        let mut lasting = false;
        let mut aged = None;
        for a in accepted {
            if a.fact.subject != SUBJECT || a.fact.predicate != PREDICATE {
                continue;
            }
            let f = fade(&a, &decay, &reads, period_of(at(age))).expect("decay");
            if a.fact.rests_on[0].record != self.old {
                continue;
            }
            assert_eq!(a.grade, grade);
            assert_eq!(f.grade, grade);
            lasting = answer.is_current(&a.fact) && f.is_in();
            assert!(aged.replace(f).is_none());
        }
        // Separate, deliberately conservative candidate. Rebuild only
        // current Established or Durable facts of lasting predicates. It
        // never retrieves a Thin source, even at the period of the write.
        let mut derived = Lookup::new();
        for topic in &answer.topics {
            for judged in topic.claims.iter().filter(|j| j.current()) {
                let c = &judged.claim;
                if !LASTING.holds(&c.fact.predicate)
                    || !matches!(c.grade, Grade::Established | Grade::Durable)
                {
                    continue;
                }
                let key = (c.fact.subject.clone(), c.fact.predicate.clone());
                derived
                    .entry(key)
                    .or_default()
                    .extend(c.fact.rests_on.iter().map(|s| s.record.clone()));
            }
        }
        assert_eq!(w.state.head(), head);
        assert_eq!(w.vault().facts().upto(Seq(u64::MAX)).len(), log.len());
        assert_eq!(
            w.state.record(&self.old).expect("source").graded.grade,
            grade
        );
        Cut {
            head,
            window: self.in_window(),
            ordinary,
            lasting,
            derived,
            age: aged,
            grade,
        }
    }
}

#[test]
fn fade_and_roll_off_are_separate_from_window_loss_with_or_without_later_use() {
    for thin in [false, true] {
        let mut heads = vec![];
        for cite in [false, true] {
            let mut h = History::start(thin);
            h.scripted_use(cite);
            let before = h.replay(0);
            assert_eq!(before.readers(&h.old), [true, true, true, !thin]);
            h.displace();
            let after = h.replay(0);
            heads.push(after.head);
            assert_eq!(after.readers(&h.old), [false, true, true, !thin]);
            let loss = if thin { 1 } else { 21 };
            let last = h.replay(loss - 1);
            assert_eq!(last.readers(&h.old), after.readers(&h.old));
            let first = h.replay(loss);
            assert_eq!(first.readers(&h.old), [false, false, !thin, !thin]);
            let f = first.age.expect("still verified");
            assert_eq!(
                f.sources[0].shipped,
                [if thin { "rolled-off" } else { "faded" }]
            );
            for (_, age) in PROBES {
                let cut = h.replay(age);
                assert_eq!(cut.readers(&h.old), [false, false, !thin, !thin]);
                assert_eq!(cut.grade, before.grade);
            }
        }
        assert_eq!(heads[0], heads[1]);
    }
}

#[test]
fn the_replacement_period_comes_from_the_log_even_when_no_new_value_is_displayed() {
    let mut h = History::start(false);
    let last = h.replay(29);
    assert!(last.lasting && last.contains(&h.old));
    assert!(last.age.expect("old fact").ends.is_empty());
    h.w.wait(30);
    let just_before = h.replay(30);
    assert!(just_before.lasting && just_before.contains(&h.old));
    write(
        &mut h.w,
        &mut h.window,
        "b",
        &[
            "Moving.",
            "From day 120, Mira is allergic to Pim.",
            "After.",
        ],
    );
    let new = h.w.reply("From day 120, Mira is allergic to Pim.");
    let since = h.w.state.record(&new).expect("new record").written;
    assert_eq!(since, period_of(at(30)));
    for age in [30, 34, 35, 48, 49, 50, 51, 92, 456] {
        let cut = h.replay(age);
        assert!(!cut.lasting && !cut.contains(&h.old));
        assert!(cut.contains(&new));
        let f = cut.age.expect("original evidence still readable");
        assert_eq!(f.ends, [End::Superseded { since }]);
        assert_eq!(f.sources[0].ticks, (age / 7 - 30 / 7) as u64);
        assert_eq!(f.is_in(), age < 49);
        assert!(ask(&h.w, age, "Neris", &[])
            .answer
            .hits
            .iter()
            .all(|hit| hit.record != new));
        assert_eq!(
            ask(&h.w, age, SUBJECT, &[])
                .answer
                .hits
                .iter()
                .any(|hit| hit.record == new),
            age < 51
        );
    }
}

// A stale candidate list can never vouch for itself. Recheck the exact
// requested claim against the rebuilt current map, even at the same seq
// when only the verification outcome changed.
fn survives(old: &Cut, now: &Cut, record: &RecordId) -> bool {
    assert!(old.head <= now.head);
    old.contains(record) && now.contains(record)
}

#[test]
fn a_missing_posting_differs_from_a_failed_witness_and_an_unresolved_conflict() {
    let mut h = History::start(false);
    let old = h.old.clone();
    let good = h.replay(0);
    assert_eq!(good.readers(&old), [true; 4]);
    let mut damaged = ExactIndex::new(h.w.vault().term_key());
    for item in h.w.vault().facts().upto(h.w.state.head()) {
        if item.id != old {
            damaged
                .apply(item, &Texts(h.w.vault()))
                .expect("index update");
        }
    }
    assert_eq!(damaged.seq(), good.head);
    assert!(damaged.doc(&old).is_none());
    h.w.ix = damaged;
    assert_eq!(h.read(0, &[]).readers(&old), [true, false, true, true]);
    h.rebuild();
    assert_eq!(h.read(0, &[]), good);
    let failed = h.read(0, &[&old]);
    assert_eq!(failed.head, good.head);
    assert!(!failed.lasting && !survives(&good, &failed, &old));
    assert!(failed.age.is_none());
    let mut cross = History::start(false);
    cross.w.events_in(
        ELSEWHERE,
        chat("other", "Start", "Mira is allergic to Zil."),
    );
    let scoped = cross.replay(0);
    assert!(scoped.lasting);
    assert_eq!(scoped.derived, good.derived);
    write(
        &mut h.w,
        &mut h.window,
        "b",
        &["Before.", "Mira is allergic to Pim.", "After."],
    );
    let conflict = h.replay(0);
    assert!(!conflict.lasting && conflict.derived.is_empty());
    assert!(conflict.age.expect("both records valid").exempt);
}

#[test]
fn withdrawal_taint_and_erasure_block_old_candidates_on_rebuild() {
    for event in ["withdraw", "taint", "erase"] {
        let mut h = History::start(false);
        let old = h.old.clone();
        let prior = h.replay(23);
        assert!(prior.lasting && prior.contains(&old));
        h.w.wait(23);
        match event {
            "withdraw" => h.w.act(&old, ActKind::Withdraw).expect("withdrawal"),
            "taint" => {
                h.w.events(vec![HookEvent::TurnFlagged(Flag {
                    session: session("a"),
                    record: old.clone(),
                })]);
            }
            "erase" => h.w.erase(&old),
            _ => unreachable!(),
        }
        let blocked = h.replay(23);
        assert!(blocked.head > prior.head);
        assert!(blocked.age.is_none());
        assert!(!blocked.lasting && !survives(&prior, &blocked, &old));
        let later = h.replay(456);
        assert!(!later.lasting && !survives(&prior, &later, &old));
        if event == "withdraw" {
            h.w.act(&old, ActKind::Restore).expect("person restores");
            let restored = h.replay(456);
            assert!(restored.lasting && restored.contains(&old));
        }
    }
}

#[test]
fn an_independent_current_source_survives_but_cannot_reinstate_a_blocked_citation() {
    let mut h = History::start(false);
    let old = h.old.clone();
    let other = "Mira is allergic to Neris. Keep this in view.";
    write(&mut h.w, &mut h.window, "b", &["Before.", other, "After."]);
    let second = h.w.reply(other);
    let both = h.replay(23);
    assert!(both.contains(&old) && both.contains(&second));
    h.w.wait(23);
    h.w.act(&old, ActKind::Withdraw).expect("withdraw");
    let one = h.replay(23);
    assert!(!one.lasting && !survives(&both, &one, &old));
    assert!(survives(&both, &one, &second));
    h.w.erase(&second);
    let none = h.replay(23);
    assert!(none.derived.is_empty());
    assert!(!survives(&both, &none, &second));
}
