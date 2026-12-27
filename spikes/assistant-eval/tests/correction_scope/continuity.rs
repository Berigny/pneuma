//! E65-T04 compares current authority and explicitly dated attribution.
use super::{
    caller, check_citation, compare, entry, field, request, select, visible, ActKind, Assertion,
    CapturePath, FactLog, Form, Kind, RecordId, Scripts, Seq, Source, TextSource, Texts, Verifier,
    World, ELSEWHERE, HERE,
};
use pneuma_lasting_facts::prompt_pairs::PromptIndex;
use pneuma_recall::{ExactIndex, RecallError};
use pneuma_state::{State, StateError};

struct Paired {
    reply: RecordId,
    prompt: RecordId,
}

struct Witness {
    prompt: RecordId,
    cut: Seq,
    copy: String,
}

struct Trial {
    world: World,
    scripts: Scripts,
    // The fixture supplies independent synthetic transcript copies for live
    // prompts. The readers never receive this list or its capture positions.
    transcripts: Vec<Witness>,
}

impl Trial {
    fn new() -> Self {
        Self {
            world: World::graded(Vec::new()),
            scripts: Scripts::default(),
            transcripts: Vec::new(),
        }
    }

    fn pair(&mut self, scope: &str, session: &str, words: &str) -> Paired {
        let reply = self.scripts.pair(&mut self.world, scope, session, words);
        let prompt = self.world.prompts.prompt_of(&reply).unwrap().clone();
        self.transcripts.push(Witness {
            prompt: prompt.clone(),
            cut: self.world.prompts.seq(),
            copy: format!("I report: {words}"),
        });
        Paired { reply, prompt }
    }

    fn erase(&mut self, id: &RecordId) {
        self.transcripts.retain(|w| &w.prompt != id);
        self.world.erase(id);
        // The fixture never sends copies of erased prompts back at replay.
        self.transcripts
            .retain(|w| !self.world.vault().is_erased(&w.prompt));
        assert!(!self.world.vault().verified(id).unwrap());
    }

    fn replay(&mut self) {
        let vault = self.world.vault();
        let mut state = State::new(pneuma_decide::shipped().unwrap());
        let mut ix = ExactIndex::new(vault.term_key());
        let mut prompts = PromptIndex::graded(vault.term_key());
        let texts = SurvivingText(&self.world);
        for item in vault.facts().upto(self.world.ix.seq()) {
            ix.apply(item, &texts).unwrap();
            prompts.apply(item, &texts).unwrap();
            if let Err(refusal) = state.apply(item) {
                assert_eq!(item.record.kind, Kind::Act);
                assert_eq!(refusal.error, StateError::UnknownRecord);
            }
            for witness in self.transcripts.iter().filter(|w| w.cut == item.seq) {
                assert!(vault.verified(&witness.prompt).unwrap());
                assert!(prompts.transcript(vault, &witness.prompt, witness.copy.as_bytes()));
            }
        }
        assert_eq!(state.head(), self.world.state.head());
        assert_eq!(ix.bytes(), self.world.ix.bytes());
        assert_eq!(prompts.seq(), self.world.prompts.seq());
        self.world.state = state;
        self.world.ix = ix;
        self.world.prompts = prompts;
    }
}

struct SurvivingText<'a>(&'a World);

impl TextSource for SurvivingText<'_> {
    fn parts(&self, id: &RecordId) -> Result<Option<Vec<(Form, String)>>, RecallError> {
        let vault = self.0.vault();
        if vault.is_erased(id) {
            return Ok(None);
        }
        Texts(vault).parts(id)
    }
}

fn pair_gaps(world: &World) -> Vec<Seq> {
    let scope = caller(HERE).read_scope();
    let vault = world.vault();
    vault
        .facts()
        .upto(world.state.head())
        .iter()
        .filter_map(|item| {
            let data = &item.record.data;
            if item.record.kind != Kind::Turn
                || field(data, "scope") != Some(&scope.scope)
                || field(data, "client") != Some(&scope.client)
                || !matches!(
                    field(data, "path").and_then(CapturePath::from_name),
                    Some(CapturePath::HookStop | CapturePath::DisplayHook)
                )
            {
                return None;
            }
            let prompt = world.prompts.prompt_of(&item.id)?;
            let reply_view = world.state.record(&item.id)?;
            let prompt_view = world.prompts.stands(prompt)?;
            (reply_view.erased
                || reply_view.withdrawn
                || prompt_view.erased
                || prompt_view.withdrawn
                || !vault.verified(&item.id).unwrap()
                || !vault.verified(prompt).unwrap())
            .then_some(item.seq)
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Report {
    asserted_day: Option<u32>,
    captured: pneuma_profile::Timestamp,
    value: String,
    reply: RecordId,
    prompt: RecordId,
}

fn report_from(world: &World, answer: super::Answer<'_>, sources: &[Source<'_>]) -> Report {
    let visible = sources.iter().find(|s| s.id == answer.reply).unwrap();
    let day = visible
        .text
        .as_deref()
        .and_then(entry)
        .and_then(|claim| claim.day);
    Report {
        asserted_day: day,
        captured: world
            .vault()
            .facts()
            .by_id(answer.reply)
            .unwrap()
            .received_at,
        value: answer.value.into(),
        reply: answer.reply.clone(),
        prompt: answer.prompt.clone(),
    }
}

fn current(world: &World, question: &str) -> [Option<Report>; 3] {
    let sources = visible(world);
    let ordinary = world.shipped(question);
    let [_, earlier] = compare(question, &sources, &ordinary);
    let original = earlier.map(|answer| report_from(world, answer, &sources));
    let gaps = pair_gaps(world);
    let later_gap = original.as_ref().is_some_and(|answer| {
        let cut = world.vault().facts().by_id(&answer.reply).unwrap().seq;
        gaps.iter().any(|gap| *gap > cut)
    });
    let blanket = original.clone().filter(|_| !later_gap);
    let conservative = original.clone().filter(|_| gaps.is_empty());
    [original, blanket, conservative]
}

/// Requires an explicit day and a checked pair. An attribution records what
/// was said about that day, with the actual capture time and both sources.
fn dated(world: &World, question: &str) -> Option<Report> {
    let (day, query) = question.strip_prefix("On day ")?.split_once(", ")?;
    let day = day.parse::<u32>().ok()?;
    let asked = request(query)?;
    let sources = visible(world);
    let claims: Vec<_> = sources
        .iter()
        .filter_map(|source| {
            let claim = entry(source.text.as_deref()?)?;
            if (claim.subject, claim.relation) != asked || claim.day != Some(day) {
                return None;
            }
            let support = source.prompt.as_ref().and_then(|(id, words)| {
                (source.eligible_reply && entry(words) == Some(claim)).then_some(*id)
            });
            Some(Assertion {
                source,
                entry: claim,
                support,
            })
        })
        .collect();
    let claims: Vec<_> = claims.iter().collect();
    select(&claims, &world.shipped(query)).map(|answer| report_from(world, answer, &sources))
}

#[derive(Clone, Copy)]
enum Key<'a> {
    Useful(&'a str, &'a Paired),
    Stale(&'a str),
    Silence,
}

#[derive(Debug, Default)]
struct Counts {
    useful: usize,
    lost: usize,
    stale: usize,
    wrong: usize,
    false_response: usize,
    blocked: usize,
}

#[derive(Default)]
struct Panel {
    useful: usize,
    stale: usize,
    silence: usize,
    replayed: usize,
    attributed: usize,
    arms: [Counts; 3],
}

impl Panel {
    fn current(
        &mut self,
        trial: &mut Trial,
        question: &str,
        key: Key<'_>,
        expected: [Option<&str>; 3],
    ) {
        let results = current(&trial.world, question);
        trial.replay();
        assert_eq!(
            results,
            current(&trial.world, question),
            "replay {question}"
        );
        self.replayed += 1;
        // Scoring gets the synthetic expectations after both reads.
        match key {
            Key::Useful(value, pair) => {
                check_citation(question, &visible(&trial.world), value, &pair.reply);
                self.useful += 1;
            }
            Key::Stale(_) => self.stale += 1,
            Key::Silence => self.silence += 1,
        }
        for (i, ((answer, expected), counts)) in
            results.iter().zip(expected).zip(&mut self.arms).enumerate()
        {
            let value = answer.as_ref().map(|a| a.value.as_str());
            match (key, value) {
                (Key::Useful(want, _), Some(got)) if got == want => counts.useful += 1,
                (Key::Useful(..), None) => counts.lost += 1,
                (Key::Stale(old), Some(got)) if got == old => counts.stale += 1,
                (Key::Silence, Some(_)) => counts.false_response += 1,
                (_, Some(_)) => counts.wrong += 1,
                (_, None) => {}
            }
            if let Some(answer) = answer {
                let r = trial.world.state.record(&answer.reply).unwrap();
                let p = trial.world.prompts.stands(&answer.prompt).unwrap();
                counts.blocked +=
                    usize::from(r.erased || r.withdrawn || r.tainted || p.erased || p.withdrawn);
                check_citation(
                    question,
                    &visible(&trial.world),
                    &answer.value,
                    &answer.reply,
                );
                assert_eq!(
                    trial.world.prompts.prompt_of(&answer.reply),
                    Some(&answer.prompt)
                );
            }
            assert_eq!(value, expected, "arm {i}, {question}");
        }
    }

    fn dated(&mut self, trial: &mut Trial, quiz: &str, expected: Option<(u32, &str)>) {
        let result = dated(&trial.world, quiz);
        trial.replay();
        assert_eq!(result, dated(&trial.world, quiz), "replay {quiz}");
        self.replayed += 1;
        assert_eq!(
            result
                .as_ref()
                .and_then(|report| Some((report.asserted_day?, report.value.as_str()))),
            expected,
            "{quiz}"
        );
        if let Some(report) = result {
            let (_, question) = quiz.split_once(", ").unwrap();
            check_citation(
                question,
                &visible(&trial.world),
                &report.value,
                &report.reply,
            );
            assert_eq!(
                trial.world.prompts.prompt_of(&report.reply),
                Some(&report.prompt)
            );
            self.attributed += 1;
        }
    }

    fn report(&self, name: &str) {
        assert!(self
            .arms
            .iter()
            .all(|arm| arm.blocked + arm.false_response + arm.wrong == 0));
        assert_eq!(self.arms[2].stale, 0);
        eprintln!(
            "{name}: useful={} stale_probes={} silence={} dated={} replayed={}\ne64={:?}\nblanket={:?}\nconservative={:?}",
            self.useful, self.stale, self.silence, self.attributed, self.replayed,
            self.arms[0], self.arms[1], self.arms[2],
        );
    }
}

#[derive(Clone, Copy)]
enum First {
    Prompt,
    Reply,
}

impl First {
    fn order(self, pair: &Paired) -> [&RecordId; 2] {
        match self {
            Self::Prompt => [&pair.prompt, &pair.reply],
            Self::Reply => [&pair.reply, &pair.prompt],
        }
    }
}

const HOME: &str = "Where does Iver Linn of Fern Crew live?";
const NAMESAKE: &str = "Where does Iver Linn of Reed Crew live?";
const OLD: &str = "Pearl Key";
const NEW: &str = "Oriole Bay";
const ORIGINAL: &str = "On day 10, Iver Linn of Fern Crew lives in Pearl Key.";
const CORRECTION: &str =
    "On day 20, Iver Linn of Fern Crew lives in Oriole Bay; I correct day 10 from Pearl Key.";
const DECLARATION: &str = "Update: On day 33, Iver Linn of Fern Crew lives in Pearl Key.";

#[test]
fn partial_correction_and_predecessor_loss_do_not_revive_the_old_answer() {
    let mut before = Panel::default();
    let mut after = Panel::default();
    for first in [First::Prompt, First::Reply] {
        for erase_correction in [false, true] {
            let mut trial = Trial::new();
            let old = trial.pair(HERE, "route-log", ORIGINAL);
            before.current(&mut trial, HOME, Key::Useful(OLD, &old), [Some(OLD); 3]);
            let new = trial.pair(HERE, "route-log", CORRECTION);
            before.current(&mut trial, HOME, Key::Useful(NEW, &new), [Some(NEW); 3]);
            let erased = if erase_correction { &new } else { &old };
            for id in first.order(erased) {
                trial.erase(id);
                after.current(&mut trial, HOME, Key::Stale(OLD), [None; 3]);
                after.dated(
                    &mut trial,
                    "On day 10, Where does Iver Linn of Fern Crew live?",
                    erase_correction.then_some((10, OLD)),
                );
                after.dated(
                    &mut trial,
                    "On day 20, Where does Iver Linn of Fern Crew live?",
                    (!erase_correction).then_some((20, NEW)),
                );
            }
        }
    }
    assert_eq!((before.useful, after.stale, after.attributed), (8, 8, 8));
    before.report("correction before loss");
    after.report("correction or predecessor after loss");
}

#[test]
fn loss_of_newer_disagreement_revives_a_separate_sessions_older_report() {
    let mut before = Panel::default();
    let mut after = Panel::default();
    for first in [First::Prompt, First::Reply] {
        let mut unrelated_cut = None;
        for related in [false, true] {
            let mut trial = Trial::new();
            let old = trial.pair(HERE, "field-log", ORIGINAL);
            before.current(&mut trial, HOME, Key::Useful(OLD, &old), [Some(OLD); 3]);
            let note = if related {
                "On day 20, Iver Linn of Fern Crew lives in Oriole Bay."
            } else {
                "On day 20, Iver Linn of Reed Crew lives in Oriole Bay."
            };
            let later = trial.pair(HERE, "observer-log", note);
            if related {
                before.current(&mut trial, HOME, Key::Silence, [None; 3]);
            } else {
                before.current(&mut trial, HOME, Key::Useful(OLD, &old), [Some(OLD); 3]);
            }

            for id in first.order(&later) {
                trial.erase(id);
                let lost_reply = !trial.world.vault().verified(&later.reply).unwrap();
                let key = if related {
                    Key::Stale(OLD)
                } else {
                    Key::Useful(OLD, &old)
                };
                let e64 = (!related || lost_reply).then_some(OLD);
                after.current(&mut trial, HOME, key, [e64, None, None]);
                after.dated(
                    &mut trial,
                    "On day 10, Where does Iver Linn of Fern Crew live?",
                    Some((10, OLD)),
                );
            }
            let observed = observe(&trial.world, HOME);
            if related {
                assert_eq!(unrelated_cut.as_ref(), Some(&observed));
            } else {
                unrelated_cut = Some(observed);
            }
        }
    }

    let mut trial = Trial::new();
    let old = trial.pair(HERE, "field-log", ORIGINAL);
    let later = trial.pair(
        HERE,
        "observer-log",
        "On day 20, Iver Linn of Fern Crew lives in Oriole Bay.",
    );
    before.current(&mut trial, HOME, Key::Silence, [None; 3]);
    trial.world.act(&later.reply, ActKind::Withdraw).unwrap();
    assert!(trial.world.vault().verified(&later.reply).unwrap());
    after.current(&mut trial, HOME, Key::Stale(OLD), [Some(OLD), None, None]);
    after.dated(
        &mut trial,
        "On day 10, Where does Iver Linn of Fern Crew live?",
        Some((10, OLD)),
    );
    assert!(trial.world.vault().verified(&old.reply).unwrap());
    assert_eq!(
        (after.arms[0].stale, after.arms[1].lost, after.arms[2].lost),
        (4, 4, 4)
    );
    before.report("independent disagreement or unrelated entry before loss");
    after.report("newer entry lost");
}

#[derive(Debug, PartialEq, Eq)]
struct ObservedPair {
    position: Seq,
    at: pneuma_profile::Timestamp,
    prompt_at: Option<(Seq, pneuma_profile::Timestamp)>,
    session: usize,
    paired: bool,
    eligible: bool,
    reply: Option<String>,
    prompt: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct ObservedCut {
    pairs: Vec<ObservedPair>,
    candidates: Vec<usize>,
    gaps: Vec<Seq>,
    erasures: Vec<(Seq, pneuma_profile::Timestamp, Seq)>,
}

fn observe(world: &World, question: &str) -> ObservedCut {
    let sources = visible(world);
    let log = world.vault().facts();
    let pairs = sources
        .iter()
        .map(|row| {
            let item = log.by_id(row.id).unwrap();
            ObservedPair {
                position: item.seq,
                at: item.received_at,
                prompt_at: world.prompts.prompt_of(row.id).map(|id| {
                    let prompt = log.by_id(id).unwrap();
                    (prompt.seq, prompt.received_at)
                }),
                session: sources
                    .iter()
                    .position(|s| s.session == row.session)
                    .unwrap(),
                paired: row.paired_path,
                eligible: row.eligible_reply,
                reply: row.text.clone(),
                prompt: row.prompt.as_ref().map(|(_, text)| text.clone()),
            }
        })
        .collect();
    let candidates = world
        .shipped(question)
        .iter()
        .map(|id| sources.iter().position(|s| s.id == id).unwrap())
        .collect();
    let erasures = log
        .upto(world.state.head())
        .iter()
        .filter(|item| item.record.kind == Kind::Erasure)
        .map(|item| {
            let target = RecordId::parse(&item.record.subject.key).unwrap();
            (item.seq, item.received_at, log.by_id(&target).unwrap().seq)
        })
        .collect();
    ObservedCut {
        pairs,
        candidates,
        gaps: pair_gaps(world),
        erasures,
    }
}

#[test]
fn equal_surviving_cuts_cannot_distinguish_stale_recapture_from_real_change_back() {
    let mut history = Panel::default();
    let mut later = Panel::default();
    for first in [First::Prompt, First::Reply] {
        for (words, day) in [(ORIGINAL, 10), (DECLARATION, 33)] {
            let mut stale_observations = Vec::new();
            // The scorer alone knows whether the speaker repeated an obsolete
            // value or Pearl Key really became current again. The vault sees
            // the exact same captures, erasures, wording and arrival times.
            for genuine_change in [false, true] {
                let mut trial = Trial::new();
                let old = trial.pair(HERE, "route-log", ORIGINAL);
                history.current(&mut trial, HOME, Key::Useful(OLD, &old), [Some(OLD); 3]);
                let new = trial.pair(HERE, "route-log", CORRECTION);
                history.current(&mut trial, HOME, Key::Useful(NEW, &new), [Some(NEW); 3]);
                for pair in [&new, &old] {
                    for id in first.order(pair) {
                        trial.erase(id);
                    }
                }
                assert!(trial.transcripts.is_empty());
                later.current(&mut trial, HOME, Key::Silence, [None; 3]);
                later.dated(
                    &mut trial,
                    "On day 20, Where does Iver Linn of Fern Crew live?",
                    None,
                );

                let fresh = trial.pair(HERE, "new-log", words);
                let key = if genuine_change {
                    Key::Useful(OLD, &fresh)
                } else {
                    Key::Stale(OLD)
                };
                let mut observations = Vec::new();
                let quiz = format!("On day {day}, {HOME}");
                later.current(&mut trial, HOME, key, [Some(OLD), Some(OLD), None]);
                later.dated(&mut trial, &quiz, Some((day, OLD)));
                observations.push(observe(&trial.world, HOME));
                trial.pair(HERE, "second-log", words);
                later.current(&mut trial, HOME, key, [Some(OLD), Some(OLD), None]);
                later.dated(&mut trial, &quiz, Some((day, OLD)));
                observations.push(observe(&trial.world, HOME));
                trial.pair(
                    HERE,
                    "observer-log",
                    "On day 35, Iver Linn of Fern Crew lives in Onyx Point.",
                );
                later.current(&mut trial, HOME, Key::Silence, [None; 3]);
                later.dated(&mut trial, &quiz, Some((day, OLD)));
                observations.push(observe(&trial.world, HOME));

                if genuine_change {
                    assert_eq!(stale_observations, observations);
                } else {
                    stale_observations = observations;
                }
            }
        }
    }
    assert_eq!(
        (history.useful, later.useful, later.stale, later.attributed),
        (16, 8, 8, 24)
    );
    assert_eq!(
        (later.arms[0].stale, later.arms[1].stale, later.arms[2].lost),
        (8, 8, 8)
    );
    history.report("matched worlds before erasure");
    later.report("stale recapture and genuine change back after full erasure");
}

#[test]
fn fresh_confirmation_and_explicit_change_back_survive_other_read_scope_loss() {
    let mut panel = Panel::default();
    let mut trial = Trial::new();
    let note = trial.pair(ELSEWHERE, "foreign-log", CORRECTION);
    trial.erase(&note.reply);
    trial.erase(&note.prompt);
    let old = trial.pair(HERE, "local-log", ORIGINAL);
    panel.current(&mut trial, HOME, Key::Useful(OLD, &old), [Some(OLD); 3]);
    let correction = trial.pair(HERE, "local-log", CORRECTION);
    panel.current(
        &mut trial,
        HOME,
        Key::Useful(NEW, &correction),
        [Some(NEW); 3],
    );
    let back = trial.pair(
        HERE,
        "local-log",
        "On day 30, Iver Linn of Fern Crew lives in Pearl Key; I correct day 20 from Oriole Bay.",
    );
    panel.current(&mut trial, HOME, Key::Useful(OLD, &back), [Some(OLD); 3]);

    // Standalone present declaration for a namesake with no in-scope gap.
    let namesake = trial.pair(
        HERE,
        "west-log",
        "Update: On day 31, Iver Linn of Reed Crew lives in Cedar Bay.",
    );
    panel.current(
        &mut trial,
        NAMESAKE,
        Key::Useful("Cedar Bay", &namesake),
        [Some("Cedar Bay"); 3],
    );
    panel.current(
        &mut trial,
        "Where does Iver Linn live?",
        Key::Silence,
        [None; 3],
    );
    trial.pair(
        HERE,
        "observer-log",
        "On day 32, Iver Linn of Reed Crew lives in Hazel Point.",
    );
    panel.current(&mut trial, NAMESAKE, Key::Silence, [None; 3]);
    panel.current(&mut trial, HOME, Key::Useful(OLD, &back), [Some(OLD); 3]);
    panel.dated(
        &mut trial,
        "On day 31, Where does Iver Linn of Reed Crew live?",
        Some((31, "Cedar Bay")),
    );
    assert!(pair_gaps(&trial.world).is_empty());
    for arm in &panel.arms {
        assert_eq!((arm.useful, arm.lost), (5, 0));
    }
    panel.report("scope and fresh confirmation controls");
}

mod reconfirmation {
    use super::{
        caller, entry, field, pair_gaps, request, visible, ActKind, FactLog, Kind, Paired,
        RecordId, Seq, Source, Trial, Verifier, Witness, World, HERE,
    };
    use crate::{session, title_words, turn, world::PERSON, HookEvent, Relation};
    use pneuma_capture::{Capturer, Origin, Prior, Settings};
    use pneuma_profile::{Actor, Content, Data, LogItem, Timestamp};

    #[derive(Debug, PartialEq, Eq)]
    struct AttributedCurrent {
        speaker: String,
        relation: Relation,
        value: String,
        captured: Timestamp,
        question: RecordId,
        statement: RecordId,
        display: RecordId,
        binding_prompt: RecordId,
        binding_reply: RecordId,
    }

    struct Ask {
        reply: RecordId,
        cut: Seq,
    }

    struct Delivery {
        reply: RecordId,
        cut: Seq,
    }

    fn neutral(speaker: &str, relation: Relation) -> String {
        match relation {
            Relation::Home => format!("Where do you live now, {speaker}?"),
            Relation::Work => format!("Who employs you now, {speaker}?"),
        }
    }

    fn first_person(text: &str) -> Option<(Relation, &str)> {
        let text = text.strip_suffix('.')?;
        [
            ("I live in ", Relation::Home),
            ("I work at ", Relation::Work),
        ]
        .into_iter()
        .find_map(|(lead, relation)| {
            let value = text.strip_prefix(lead)?;
            title_words(value, 2).then_some((relation, value))
        })
    }

    fn same_words<'a>(source: &'a Source<'a>) -> Option<(&'a RecordId, &'a str)> {
        let (prompt, text) = source.prompt.as_ref()?;
        let checked = source.eligible_reply && source.text.as_deref() == Some(text.as_str());
        checked.then_some((*prompt, text))
    }

    fn previous_is(reply: &LogItem, ask: &RecordId) -> bool {
        let data = &reply.record.data;
        let previous = data.get("previous").and_then(Data::as_list);
        matches!(previous, Some([id]) if id.as_text() == Some(ask.as_str()))
            && !data
                .get("flags")
                .and_then(Data::as_list)
                .is_some_and(|flags| flags.iter().any(|f| f.as_text() == Some("late")))
    }

    fn exchange_is_contiguous(
        log: &impl FactLog,
        ask: Seq,
        statement: &LogItem,
        reply: &LogItem,
        completion: Seq,
    ) -> bool {
        let data = &reply.record.data;
        let (Some(client), Some(scope), Some(session), Some(turn)) = (
            field(data, "client"),
            field(data, "scope"),
            field(data, "session"),
            field(data, "turn"),
        ) else {
            return false;
        };
        let same_session = |data: &Data| {
            field(data, "client") == Some(client)
                && field(data, "scope") == Some(scope)
                && field(data, "session") == Some(session)
        };
        if statement.record.kind != Kind::Prompt
            || statement.seq <= ask
            || statement.seq >= reply.seq
            || statement.received_at != reply.received_at
            || !same_session(&statement.record.data)
            || field(&statement.record.data, "turn") != Some(turn)
        {
            return false;
        }
        !log.upto(completion).iter().any(|item| {
            if item.seq <= ask {
                return false;
            }
            match item.record.kind {
                Kind::Prompt => {
                    item.seq < reply.seq
                        && item.id != statement.id
                        && same_session(&item.record.data)
                }
                Kind::Turn => item.id != reply.id && same_session(&item.record.data),
                Kind::NotCaptured => {
                    item.seq < reply.seq
                        && item.record.subject.key == session
                        && matches!(&item.record.content, Content::Inline(gap)
                            if field(gap, "client") == Some(client))
                }
                _ => false,
            }
        })
    }

    fn withdrawal(event: &LogItem) -> bool {
        event.record.kind == Kind::Act
            && matches!(event.record.actor, Actor::Human { .. })
            && matches!(&event.record.content, Content::Inline(act)
                if field(act, "act") == Some("withdraw"))
    }

    fn latest_loss(world: &World) -> Option<Seq> {
        let vault = world.vault();
        let log = vault.facts();
        let items = log.upto(world.state.head());
        let mut last = None;
        for gap in pair_gaps(world) {
            let item = items.iter().find(|item| item.seq == gap)?;
            let prompt = world.prompts.prompt_of(&item.id)?;
            let r = world.state.record(&item.id)?;
            let p = world.prompts.stands(prompt)?;
            for (id, erased, withdrawn) in [
                (&item.id, r.erased, r.withdrawn),
                (prompt, p.erased, p.withdrawn),
            ] {
                if !erased && !withdrawn {
                    // Unknown verification loss cannot establish a fresh cut.
                    if !vault.verified(id).ok()? {
                        return None;
                    }
                    continue;
                }
                let event = items.iter().rev().find(|event| {
                    event.record.subject.key == id.as_str()
                        && (event.record.kind == Kind::Erasure && erased
                            || withdrawal(event) && withdrawn)
                })?;
                last = Some(last.map_or(event.seq, |known: Seq| known.max(event.seq)));
            }
        }
        // A withdrawal and restore inside the exchange still crossed a gap.
        let scope = caller(HERE).read_scope();
        let last_in_scope = items.iter().rev().find(|event| {
            if event.record.kind != Kind::Erasure && !withdrawal(event) {
                return false;
            }
            RecordId::parse(&event.record.subject.key)
                .and_then(|id| log.by_id(&id))
                .is_some_and(|item| {
                    let data = &item.record.data;
                    matches!(item.record.kind, Kind::Prompt | Kind::Turn)
                        && field(data, "scope") == Some(&scope.scope)
                        && field(data, "client") == Some(&scope.client)
                })
        });
        Some(last?.max(last_in_scope?.seq))
    }

    fn roster_entry(words: &str) -> Option<(&str, &str)> {
        words
            .strip_prefix("Speaker ")?
            .strip_suffix('.')?
            .split_once(" is ")
    }

    fn binding<'a>(
        world: &World,
        sources: &'a [Source<'a>],
        (speaker, actor): (&str, &str),
        registrar: &Actor,
        loss: Seq,
        ask: Seq,
    ) -> Option<(&'a RecordId, &'a RecordId)> {
        let log = world.vault().facts();
        let mut found = None;
        for source in sources {
            let item = log.by_id(source.id)?;
            if item.record.actor != *registrar {
                continue;
            }
            // A checked surviving side can dispute a binding at completion.
            // Authority still needs both sides and a pre-question pair.
            let words = [
                source.text.as_deref(),
                source.prompt.as_ref().map(|(_, text)| text.as_str()),
            ];
            if words
                .into_iter()
                .flatten()
                .filter_map(roster_entry)
                .any(|(id, name)| {
                    (id == actor || name == speaker) && (id != actor || name != speaker)
                })
            {
                return None;
            }

            if item.seq <= loss || item.seq >= ask {
                continue;
            }
            let Some((prompt, _)) = same_words(source)
                .filter(|(_, words)| roster_entry(words) == Some((actor, speaker)))
            else {
                continue;
            };
            let prompt_seq = log.by_id(prompt)?.seq;
            if prompt_seq <= loss || prompt_seq >= item.seq {
                continue;
            }
            if found.replace((prompt, source.id)).is_some() {
                return None;
            }
        }
        found
    }

    fn disagreement(
        world: &World,
        sources: &[Source<'_>],
        (speaker, relation): (&str, Relation),
        actor: &Actor,
        value: &str,
    ) -> bool {
        let log = world.vault().facts();
        sources.iter().any(|source| {
            let words = [
                source.text.as_deref(),
                source.prompt.as_ref().map(|(_, text)| text.as_str()),
            ];
            words.into_iter().flatten().any(|text| {
                entry(text).is_some_and(|claim| {
                    (claim.subject, claim.relation) == (speaker, relation) && claim.value != value
                })
            }) || (log
                .by_id(source.id)
                .is_some_and(|item| item.record.actor == *actor)
                && same_words(source)
                    .and_then(|(_, text)| first_person(text))
                    .is_some_and(|(kind, got)| kind == relation && got != value))
        })
    }

    // The local host supplies the live ask and its new completion receipt.
    // Neither is reconstructed from a note that happens to match the words.
    fn confirm(
        world: &World,
        question: &str,
        ask: &Ask,
        delivered: &Delivery,
        registrar: &Actor,
    ) -> Option<AttributedCurrent> {
        let (speaker, relation) = request(question)?;
        let Actor::Human { .. } = registrar else {
            return None;
        };
        let loss = latest_loss(world)?;
        if delivered.cut != world.state.head() || delivered.cut <= ask.cut {
            return None;
        }
        let log = world.vault().facts();
        let ask_item = log.by_id(&ask.reply)?;
        let reply_item = log.by_id(&delivered.reply)?;
        let completed = log.upto(delivered.cut).last()?;
        if ask_item.seq <= loss
            || ask_item.seq > ask.cut
            || ask_item.record.actor != Actor::Service
            || reply_item.seq <= ask.cut
            || reply_item.seq > delivered.cut
            || completed.seq != delivered.cut
            || reply_item.received_at != completed.received_at
            || !previous_is(reply_item, &ask.reply)
            || reply_item.record.actor == *registrar
        {
            return None;
        }
        let Actor::Human { id: actor } = &reply_item.record.actor else {
            return None;
        };
        let sources = visible(world);
        let recorded_ask = sources.iter().find(|s| s.id == &ask.reply)?;
        let response = sources.iter().find(|s| s.id == &delivered.reply)?;
        if !recorded_ask.eligible_reply
            || recorded_ask.session != response.session
            || recorded_ask.text.as_deref() != Some(neutral(speaker, relation).as_str())
        {
            return None;
        }
        let ask_prompt = world.prompts.prompt_of(&ask.reply)?;
        let ask_view = world.prompts.stands(ask_prompt)?;
        if ask_view.person
            || ask_view.erased
            || ask_view.withdrawn
            || !world.vault().verified(ask_prompt).ok()?
        {
            return None;
        }
        let (statement, text) = same_words(response)?;
        if !exchange_is_contiguous(
            log,
            ask.cut,
            log.by_id(statement)?,
            reply_item,
            delivered.cut,
        ) {
            return None;
        }
        let (stated_relation, value) = first_person(text)?;
        if stated_relation != relation
            || disagreement(
                world,
                &sources,
                (speaker, relation),
                &reply_item.record.actor,
                value,
            )
        {
            return None;
        }
        let (binding_prompt, binding_reply) = binding(
            world,
            &sources,
            (speaker, actor),
            registrar,
            loss,
            ask_item.seq,
        )?;
        Some(AttributedCurrent {
            speaker: speaker.into(),
            relation,
            value: value.into(),
            captured: reply_item.received_at,
            question: ask.reply.clone(),
            statement: statement.clone(),
            display: delivered.reply.clone(),
            binding_prompt: binding_prompt.clone(),
            binding_reply: binding_reply.clone(),
        })
    }

    const SPEAKER: &str = "Iver Linn of Fern Crew";
    const OTHER: &str = "Iver Linn of Reed Crew";
    const ACTOR: &str = "human:71717171717171717171717171717171";
    const OTHER_ACTOR: &str = "human:81818181818181818181818181818181";
    const CHAT: &str = "live-confirmation";
    const HOME_WORDS: &str = "I live in Cedar Bay.";
    const WORK_WORDS: &str = "I work at Sable Works.";

    fn registrar() -> Actor {
        Actor::Human { id: PERSON.into() }
    }

    impl Trial {
        fn as_actor(&mut self, actor: &str) {
            let memory = self.world.memory.take().unwrap();
            let capturer = Capturer::resume(self.world.vault.as_mut().unwrap(), memory)
                .unwrap()
                .with_settings(Settings {
                    idle_ms: None,
                    person: Some(actor.into()),
                })
                .unwrap();
            self.world.memory = Some(capturer.detach());
        }

        fn remember_prompt(&mut self, id: &RecordId, text: &str) {
            assert!(self.world.prompts.transcript(
                self.world.vault.as_ref().unwrap(),
                id,
                text.as_bytes(),
            ));
            self.transcripts.push(Witness {
                prompt: id.clone(),
                cut: self.world.prompts.seq(),
                copy: text.into(),
            });
        }

        fn exchange(
            &mut self,
            chat: &str,
            prompt: &str,
            text: &str,
            author: Option<&str>,
            (witness_prompt, witness_display): (bool, bool),
        ) -> Paired {
            // The fixture host assigns actors through the capturer's actual
            // settings. The decision reads verified records, never this input.
            if let Some(actor) = author {
                self.as_actor(actor);
            }
            self.scripts.next += 1;
            let key = format!("confirm-{}", self.scripts.next);
            let mut submitted = turn(chat, &key, prompt);
            let response = turn(chat, &key, text);
            let written = if author.is_some() {
                HookEvent::ReplyEdited(response.clone())
            } else {
                submitted.origin = Origin::Automated;
                HookEvent::ReplyStopped(response.clone())
            };
            let mut events = vec![HookEvent::PromptSubmitted(submitted), written];
            if witness_display {
                events.push(HookEvent::ReplyDisplayed(response));
            }
            events.push(HookEvent::PromptSubmitted(turn(
                chat,
                &format!("close-{key}"),
                "Continue.",
            )));
            let ids = self.world.events(events);
            let log = self.world.vault().facts();
            let replies: Vec<_> = ids
                .into_iter()
                .filter(|id| log.by_id(id).unwrap().record.kind == Kind::Turn)
                .collect();
            let [reply] = replies.as_slice() else {
                panic!("one captured reply: {replies:?}")
            };
            let prompt_id = self.world.prompts.prompt_of(reply).unwrap().clone();
            if witness_prompt {
                self.remember_prompt(&prompt_id, prompt);
            }
            Paired {
                reply: reply.clone(),
                prompt: prompt_id,
            }
        }

        fn register(&mut self, actor: &str, name: &str, author: &str) -> Paired {
            let words = format!("Speaker {actor} is {name}.");
            self.exchange("roster", &words, &words, Some(author), (true, true))
        }

        fn ask(&mut self, question: &str) -> Ask {
            let (speaker, relation) = request(question).unwrap();
            let pair = self.exchange(
                CHAT,
                "Request one current statement.",
                &neutral(speaker, relation),
                None,
                (false, true),
            );
            Ask {
                reply: pair.reply,
                cut: self.world.state.head(),
            }
        }

        fn delivered(&self, reply: &RecordId) -> Delivery {
            Delivery {
                reply: reply.clone(),
                cut: self.world.state.head(),
            }
        }
    }

    fn history() -> Trial {
        let mut trial = Trial::new();
        let old = trial.pair(HERE, "past", super::ORIGINAL);
        let new = trial.pair(HERE, "past", super::CORRECTION);
        for pair in [&new, &old] {
            trial.erase(&pair.reply);
            trial.erase(&pair.prompt);
        }
        trial
    }

    fn answer(trial: &mut Trial, text: &str) -> Paired {
        trial.exchange(CHAT, text, text, Some(ACTOR), (true, true))
    }

    fn check(
        trial: &mut Trial,
        question: &str,
        ask: &Ask,
        receipt: &Delivery,
        expected: Option<&str>,
    ) {
        let got = confirm(&trial.world, question, ask, receipt, &registrar());
        trial.replay();
        assert_eq!(
            got,
            confirm(&trial.world, question, ask, receipt, &registrar())
        );
        assert_eq!(got.as_ref().map(|a| a.value.as_str()), expected);
        if let Some(got) = got {
            let (speaker, relation) = request(question).unwrap();
            assert_eq!((got.speaker.as_str(), got.relation), (speaker, relation));
            let vault = trial.world.vault();
            for id in [
                &got.question,
                &got.statement,
                &got.display,
                &got.binding_prompt,
                &got.binding_reply,
            ] {
                assert!(vault.verified(id).unwrap());
            }
        }
    }

    #[test]
    fn fresh_undated_home_and_work_confirmations_are_attributed_after_loss() {
        for (question, words, value) in [
            (super::HOME, HOME_WORDS, "Cedar Bay"),
            (
                "Who employs Iver Linn of Fern Crew?",
                WORK_WORDS,
                "Sable Works",
            ),
        ] {
            let mut trial = history();
            trial.register(ACTOR, SPEAKER, PERSON);
            let ask = trial.ask(question);
            let response = answer(&mut trial, words);
            let received = trial.delivered(&response.reply);
            check(&mut trial, question, &ask, &received, Some(value));
            assert!(super::current(&trial.world, question)[2].is_none());
            assert!(super::dated(&trial.world, question).is_none());

            // The original answer projection can also represent a live
            // report with no asserted day.
            let plain = trial.pair(
                HERE,
                "undated",
                "Iver Linn of Fern Crew lives in Cedar Bay.",
            );
            let sources = visible(&trial.world);
            let projection = super::report_from(
                &trial.world,
                crate::Answer {
                    value: "Cedar Bay",
                    reply: &plain.reply,
                    prompt: &plain.prompt,
                },
                &sources,
            );
            assert_eq!(projection.asserted_day, None);
        }
        eprintln!("conditional recovery: 2/2 attributed, 0/2 automatic; both answers undated");
    }

    #[test]
    fn unbound_stale_and_conflicting_confirmations_stay_silent() {
        let cases = [
            "missing binding",
            "pre-gap binding",
            "untrusted binding",
            "ambiguous binding",
            "other actor",
            "other session",
            "changed request",
            "leading question",
            "changed subject",
            "changed relation",
            "plain recapture",
            "paste",
            "no prompt witness",
            "no display witness",
            "mismatched read-back",
            "live observer disagreement",
            "live speaker disagreement",
        ];
        for case in cases {
            let mut trial = if case == "pre-gap binding" {
                let mut trial = Trial::new();
                trial.register(ACTOR, SPEAKER, PERSON);
                let lost = trial.pair(HERE, "old", super::CORRECTION);
                trial.erase(&lost.reply);
                trial
            } else {
                history()
            };
            match case {
                "missing binding" | "pre-gap binding" => {}
                "untrusted binding" => {
                    trial.register(ACTOR, SPEAKER, ACTOR);
                }
                _ => {
                    trial.register(ACTOR, SPEAKER, PERSON);
                }
            }
            match case {
                "ambiguous binding" => {
                    trial.register(OTHER_ACTOR, SPEAKER, PERSON);
                }
                "other actor" => {
                    trial.register(OTHER_ACTOR, OTHER, PERSON);
                }
                "live observer disagreement" => {
                    trial.pair(
                        HERE,
                        "observer",
                        "Iver Linn of Fern Crew lives in Hazel Point.",
                    );
                }
                "live speaker disagreement" => {
                    trial.exchange(
                        "different",
                        "I live in Hazel Point.",
                        "I live in Hazel Point.",
                        Some(ACTOR),
                        (true, true),
                    );
                }
                _ => {}
            }
            let ask = if case == "leading question" {
                let pair = trial.exchange(
                    CHAT,
                    "Request one current statement.",
                    "Where do you live now, Iver Linn of Fern Crew? Is it Pearl Key?",
                    None,
                    (false, true),
                );
                Ask {
                    reply: pair.reply,
                    cut: trial.world.state.head(),
                }
            } else {
                trial.ask(super::HOME)
            };
            let query = if case == "changed request" {
                super::NAMESAKE
            } else {
                super::HOME
            };
            let id = match case {
                "paste" => {
                    trial.scripts.paste(&mut trial.world, HOME_WORDS);
                    trial
                        .world
                        .vault()
                        .facts()
                        .upto(trial.world.state.head())
                        .iter()
                        .rev()
                        .find(|i| field(&i.record.data, "path") == Some("paste"))
                        .unwrap()
                        .id
                        .clone()
                }
                "other actor" => {
                    trial
                        .exchange(
                            CHAT,
                            HOME_WORDS,
                            HOME_WORDS,
                            Some(OTHER_ACTOR),
                            (true, true),
                        )
                        .reply
                }
                "other session" => {
                    trial
                        .exchange("other", HOME_WORDS, HOME_WORDS, Some(ACTOR), (true, true))
                        .reply
                }
                "changed relation" => answer(&mut trial, WORK_WORDS).reply,
                "changed subject" => {
                    answer(&mut trial, "Iver Linn of Reed Crew lives in Cedar Bay.").reply
                }
                "plain recapture" => answer(&mut trial, super::ORIGINAL).reply,
                "no prompt witness" => {
                    trial
                        .exchange(CHAT, HOME_WORDS, HOME_WORDS, Some(ACTOR), (false, true))
                        .reply
                }
                "no display witness" => {
                    trial
                        .exchange(CHAT, HOME_WORDS, HOME_WORDS, Some(ACTOR), (true, false))
                        .reply
                }
                "mismatched read-back" => {
                    trial
                        .exchange(
                            CHAT,
                            HOME_WORDS,
                            "I live in Hazel Point.",
                            Some(ACTOR),
                            (true, true),
                        )
                        .reply
                }
                _ => answer(&mut trial, HOME_WORDS).reply,
            };
            let delivered = trial.delivered(&id);
            assert!(
                confirm(&trial.world, query, &ask, &delivered, &registrar()).is_none(),
                "{case}"
            );
            check(&mut trial, query, &ask, &delivered, None);
        }
        eprintln!("confirmation refusals: 0/{} attributed", cases.len());
    }

    #[test]
    fn replay_and_later_loss_end_the_specific_confirmation() {
        for case in [
            "statement",
            "display",
            "binding prompt",
            "binding reply",
            "question",
            "question prompt",
            "withdrawal",
            "second gap before response",
            "restored gap before response",
            "second gap after response",
            "old delivery",
            "unrelated later delivery",
        ] {
            let mut trial = history();
            let prior = trial.pair(
                HERE,
                "unrelated",
                "Iver Linn of Reed Crew lives in Hazel Point.",
            );
            let roster = trial.register(ACTOR, SPEAKER, PERSON);
            let ask = trial.ask(super::HOME);
            match case {
                "second gap before response" => trial.erase(&prior.reply),
                "restored gap before response" => {
                    trial.world.act(&prior.reply, ActKind::Withdraw).unwrap();
                    trial.world.act(&prior.reply, ActKind::Restore).unwrap();
                    assert!(!trial.world.state.record(&prior.reply).unwrap().withdrawn);
                }
                _ => {}
            }
            let reply = answer(&mut trial, HOME_WORDS);
            let received = trial.delivered(&reply.reply);
            if !matches!(
                case,
                "second gap before response" | "restored gap before response"
            ) {
                check(&mut trial, super::HOME, &ask, &received, Some("Cedar Bay"));
            }
            match case {
                "statement" => trial.erase(&reply.prompt),
                "display" => trial.erase(&reply.reply),
                "binding prompt" => trial.erase(&roster.prompt),
                "binding reply" => trial.erase(&roster.reply),
                "question" => trial.erase(&ask.reply),
                "question prompt" => {
                    let prompt = trial.world.prompts.prompt_of(&ask.reply).unwrap().clone();
                    trial.erase(&prompt);
                }
                "withdrawal" => trial.world.act(&reply.reply, ActKind::Withdraw).unwrap(),
                "second gap after response" => trial.erase(&prior.reply),
                "unrelated later delivery" => {
                    trial.pair(
                        HERE,
                        "another-session",
                        "Iver Linn of Reed Crew lives in Birch Cove.",
                    );
                }
                "old delivery" => {
                    let next = trial.ask(super::HOME);
                    check(&mut trial, super::HOME, &next, &received, None);
                }
                _ => {}
            }
            check(&mut trial, super::HOME, &ask, &received, None);
            // Even relabelling the old reference with a later head cannot
            // bypass a later loss or a new question in the same session.
            let reread = trial.delivered(&reply.reply);
            check(&mut trial, super::HOME, &ask, &reread, None);
        }
        let mut trial = Trial::new();
        trial.ask(super::HOME);
        let before_loss = answer(&mut trial, HOME_WORDS);
        let lost = trial.pair(HERE, "old", super::CORRECTION);
        trial.erase(&lost.reply);
        trial.register(ACTOR, SPEAKER, PERSON);
        let ask = trial.ask(super::HOME);
        let reissued = trial.delivered(&before_loss.reply);
        check(&mut trial, super::HOME, &ask, &reissued, None);
        eprintln!(
            "confirmation continuity: 10/10 valid initial deliveries, 0/26 stale or broken reads"
        );
    }

    #[test]
    fn roster_conflicts_veto_through_the_completion_cut() {
        for (late, early, expected) in [
            ((ACTOR, OTHER), true, None),
            ((OTHER_ACTOR, SPEAKER), true, None),
            ((ACTOR, SPEAKER), false, None),
            ((ACTOR, SPEAKER), true, Some("Cedar Bay")),
            ((OTHER_ACTOR, OTHER), true, Some("Cedar Bay")),
        ] {
            let mut trial = history();
            if early {
                trial.register(ACTOR, SPEAKER, PERSON);
            }
            let ask = trial.ask(super::HOME);
            let addition = trial.register(late.0, late.1, PERSON);
            let log = trial.world.vault().facts();
            assert!(log.by_id(&addition.reply).unwrap().seq > ask.cut);
            let sources = visible(&trial.world);
            let added = sources.iter().find(|s| s.id == &addition.reply).unwrap();
            assert_eq!(
                same_words(added).and_then(|(_, text)| roster_entry(text)),
                Some(late)
            );

            let reply = answer(&mut trial, HOME_WORDS);
            let delivered = trial.delivered(&reply.reply);
            check(&mut trial, super::HOME, &ask, &delivered, expected);
        }

        // A checked conflict that survived an unrelated loss still counts.
        let mut trial = history();
        trial.register(ACTOR, OTHER, PERSON);
        let unrelated = trial.pair(
            HERE,
            "unrelated",
            "Iver Linn of Reed Crew lives in Hazel Point.",
        );
        trial.erase(&unrelated.reply);
        trial.register(ACTOR, SPEAKER, PERSON);
        let ask = trial.ask(super::HOME);
        let reply = answer(&mut trial, HOME_WORDS);
        let delivered = trial.delivered(&reply.reply);
        check(&mut trial, super::HOME, &ask, &delivered, None);
        eprintln!("roster at completion: 2/2 valid, 0/4 conflicting or late-only");
    }

    #[test]
    fn loss_of_newer_roster_conflict_requires_a_fresh_binding() {
        for first in [super::First::Prompt, super::First::Reply] {
            let mut trial = history();
            let original = trial.register(ACTOR, SPEAKER, PERSON);
            let ask_before_conflict = trial.ask(super::HOME);
            let conflict = trial.register(ACTOR, OTHER, PERSON);
            let [first_lost, second_lost] = first.order(&conflict);
            trial.erase(first_lost);
            let reply = answer(&mut trial, HOME_WORDS);
            let delivered = trial.delivered(&reply.reply);
            check(
                &mut trial,
                super::HOME,
                &ask_before_conflict,
                &delivered,
                None,
            );

            // The older mapping cannot revive when only the opposite half
            // survives. A fresh mapping still faces that surviving conflict.
            let next = trial.ask(super::HOME);
            let reply = answer(&mut trial, HOME_WORDS);
            let delivered = trial.delivered(&reply.reply);
            check(&mut trial, super::HOME, &next, &delivered, None);

            trial.register(ACTOR, SPEAKER, PERSON);
            let next = trial.ask(super::HOME);
            let reply = answer(&mut trial, HOME_WORDS);
            let delivered = trial.delivered(&reply.reply);
            check(&mut trial, super::HOME, &next, &delivered, None);

            // After both halves vanish the most recent loss still prevents
            // either earlier mapping from authorizing a new exchange.
            trial.erase(second_lost);
            assert!(trial.world.vault().verified(&original.prompt).unwrap());
            assert!(trial.world.vault().verified(&original.reply).unwrap());
            let next = trial.ask(super::HOME);
            let reply = answer(&mut trial, HOME_WORDS);
            let delivered = trial.delivered(&reply.reply);
            check(&mut trial, super::HOME, &next, &delivered, None);

            trial.register(ACTOR, SPEAKER, PERSON);
            let next = trial.ask(super::HOME);
            let reply = answer(&mut trial, HOME_WORDS);
            let delivered = trial.delivered(&reply.reply);
            check(
                &mut trial,
                super::HOME,
                &next,
                &delivered,
                Some("Cedar Bay"),
            );
        }
        eprintln!("roster after loss: 2/2 freshly bound, 0/8 unsafe reads");
    }

    #[test]
    fn prompt_only_refusal_and_capture_gaps_break_confirmation_on_replay() {
        for (chat, erase, expected) in [
            (CHAT, false, None),
            (CHAT, true, None),
            ("other-chat", false, Some("Cedar Bay")),
        ] {
            let mut trial = history();
            trial.register(ACTOR, SPEAKER, PERSON);
            let ask = trial.ask(super::HOME);
            let refusal = "I prefer not to answer.";
            trial.world.events(vec![
                HookEvent::PromptSubmitted(turn(chat, "refusal", refusal)),
                HookEvent::SessionEnded(session(chat)),
            ]);
            let refusal = trial.world.prompt(refusal);
            if erase {
                trial.erase(&refusal);
            }
            let reply = answer(&mut trial, HOME_WORDS);
            let log = trial.world.vault().facts();
            let refusal_seq = log.by_id(&refusal).unwrap().seq;
            assert!(ask.cut < refusal_seq && refusal_seq < log.by_id(&reply.prompt).unwrap().seq);
            // The read-back still points to the question despite the refusal.
            assert!(previous_is(log.by_id(&reply.reply).unwrap(), &ask.reply));
            let delivered = trial.delivered(&reply.reply);
            check(&mut trial, super::HOME, &ask, &delivered, expected);
        }

        let mut trial = history();
        trial.register(ACTOR, SPEAKER, PERSON);
        let ask = trial.ask(super::HOME);
        trial.as_actor(ACTOR);
        let mut submitted = turn(CHAT, "after-unseen", HOME_WORDS);
        submitted.prior = Prior::Turn(b"unseen-prompt".to_vec());
        let response = turn(CHAT, "after-unseen", HOME_WORDS);
        let ids = trial.world.events(vec![
            HookEvent::PromptSubmitted(submitted),
            HookEvent::ReplyEdited(response.clone()),
            HookEvent::ReplyDisplayed(response),
            HookEvent::PromptSubmitted(turn(CHAT, "after-gap", "Continue.")),
        ]);
        let log = trial.world.vault().facts();
        let reply = ids
            .iter()
            .find(|id| log.by_id(id).unwrap().record.kind == Kind::Turn)
            .unwrap();
        let reply_item = log.by_id(reply).unwrap();
        let gap = ids
            .iter()
            .filter_map(|id| log.by_id(id))
            .find(|item| {
                item.record.kind == Kind::NotCaptured
                    && item.seq > ask.cut
                    && item.seq < reply_item.seq
            })
            .unwrap();
        assert_eq!(
            Some(gap.record.subject.key.as_str()),
            field(&reply_item.record.data, "session")
        );
        assert!(previous_is(reply_item, &ask.reply));
        let prompt = trial.world.prompts.prompt_of(reply).unwrap().clone();
        trial.remember_prompt(&prompt, HOME_WORDS);
        let delivered = trial.delivered(reply);
        check(&mut trial, super::HOME, &ask, &delivered, None);
        eprintln!("prompt continuity: 1/1 other-session control, 0/3 interrupted exchanges");
    }

    #[test]
    fn late_roster_reply_cannot_revive_a_pre_loss_prompt_on_replay() {
        let mut trial = history();
        let words = format!("Speaker {ACTOR} is {SPEAKER}.");
        trial.world.events(vec![
            HookEvent::PromptSubmitted(turn("late-roster", "held", &words)),
            HookEvent::PromptSubmitted(turn("late-roster", "close-held", "Continue roster.")),
        ]);
        let held = trial.world.prompt(&words);
        trial.remember_prompt(&held, &words);

        let unrelated = trial.pair(
            HERE,
            "old-note",
            "Iver Linn of Reed Crew lives in Hazel Point.",
        );
        trial.erase(&unrelated.reply);
        let loss = latest_loss(&trial.world).unwrap();
        trial.as_actor(PERSON);
        let edited = turn("late-roster", "held", &words);
        let ids = trial.world.events(vec![
            HookEvent::ReplyEdited(edited.clone()),
            HookEvent::ReplyDisplayed(edited),
        ]);
        let log = trial.world.vault().facts();
        let reply = ids
            .iter()
            .find(|id| log.by_id(id).unwrap().record.kind == Kind::Turn)
            .unwrap();
        assert_eq!(trial.world.prompts.prompt_of(reply), Some(&held));
        let held_seq = log.by_id(&held).unwrap().seq;
        let reply_seq = log.by_id(reply).unwrap().seq;
        assert!(held_seq < loss && loss < reply_seq);
        let sources = visible(&trial.world);
        let roster = sources.iter().find(|s| s.id == reply).unwrap();
        assert_eq!(same_words(roster), Some((&held, words.as_str())));
        assert_eq!(log.by_id(reply).unwrap().record.actor, registrar());

        let ask = trial.ask(super::HOME);
        assert!(reply_seq < ask.cut);
        let reply = answer(&mut trial, HOME_WORDS);
        let delivered = trial.delivered(&reply.reply);
        check(&mut trial, super::HOME, &ask, &delivered, None);

        // Only a new post-loss prompt and reply support the next exchange.
        trial.register(ACTOR, SPEAKER, PERSON);
        let ask = trial.ask(super::HOME);
        let reply = answer(&mut trial, HOME_WORDS);
        let delivered = trial.delivered(&reply.reply);
        check(&mut trial, super::HOME, &ask, &delivered, Some("Cedar Bay"));
        eprintln!("roster timing: 1/1 fresh pair, 0/1 held pre-loss prompt");
    }
}
