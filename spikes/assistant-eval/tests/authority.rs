//! E67-T03. A disposable trial of current authority over checked capture pairs.
#![allow(clippy::unwrap_used)]

#[path = "../../lasting-facts/tests/harness/mod.rs"]
mod harness;

use std::collections::{BTreeMap, BTreeSet};

use harness::{asked, caller, end, Texts, World, ELSEWHERE, HERE, PERSON};
use pneuma_capture::{ActKind, CapturePath, HookEvent, Prior};
use pneuma_grade::Grade;
use pneuma_lasting_facts::prompt_pairs::PromptIndex;
use pneuma_profile::{
    period_of, Actor, Content, Data, FactLog, Kind, LogItem, Period, Record, RecordId, Seq,
    Subject, SubjectType, Timestamp,
};
use pneuma_recall::{use_fact, Answer, ExactIndex, Hit, RecallError, TextSource, Verifier};
use pneuma_state::{State, StateError};
use pneuma_store::Clock;

const VERSION: &str = "current-authority/1";
const OFFER: &str = "If you wish, state the current answer in your own words. You can skip this.";
const BADGE: &str = "What is your station badge label?";
const WINDOW: &str = "What is your handoff window?";
const CONSENT: &str = " You may ask once.";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Slot {
    Badge,
    Window,
}

impl Slot {
    fn query(text: &str) -> Option<Self> {
        match text {
            BADGE => Some(Self::Badge),
            WINDOW => Some(Self::Window),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Form<'a> {
    Report,
    Correction(&'a str),
    Authority,
}

struct Statement<'a> {
    slot: Slot,
    form: Form<'a>,
    value: &'a str,
}

fn statement(text: &str) -> Option<Statement<'_>> {
    let text = text.strip_suffix('.')?;
    let (text, form, separator) = if let Some(text) = text.strip_prefix("I confirm my current ") {
        (text, Form::Authority, " is ")
    } else if let Some(text) = text.strip_prefix("I explicitly reinstate my ") {
        (text, Form::Authority, " as ")
    } else if let Some(text) = text.strip_prefix("I correct my ") {
        let (claim, old) = text.split_once(", replacing ")?;
        (claim, Form::Correction(old), " to ")
    } else {
        (text.strip_prefix("My ")?, Form::Report, " is ")
    };
    let (field, value) = text.split_once(separator)?;
    let slot = match field {
        "station badge label" => Slot::Badge,
        "handoff window" => Slot::Window,
        _ => return None,
    };
    let value_words = |s: &str| {
        !s.is_empty()
            && s.split(' ')
                .all(|w| !w.is_empty() && w.bytes().all(|b| b.is_ascii_lowercase()))
    };
    if !value_words(value) || matches!(form, Form::Correction(old) if !value_words(old)) {
        return None;
    }
    Some(Statement { slot, form, value })
}

fn field<'a>(data: &'a Data, name: &str) -> Option<&'a str> {
    data.get(name)?.as_text()
}

fn read_text(world: &World, id: &RecordId) -> Option<String> {
    let mut parts = Texts(world.vault()).parts(id).ok()??.into_iter();
    let (pneuma_match::Form::Text, text) = parts.next()? else {
        return None;
    };
    parts.next().is_none().then_some(text)
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Sources {
    prompt: RecordId,
    reply: RecordId,
}

struct Pair<'a> {
    prompt: &'a LogItem,
    reply: &'a LogItem,
}

fn scoped_pair<'a>(
    world: &'a World,
    reply: &'a LogItem,
    scope: &str,
    client: &str,
) -> Option<Pair<'a>> {
    let data = &reply.record.data;
    if reply.record.kind != Kind::Turn
        || field(data, "scope") != Some(scope)
        || field(data, "client") != Some(client)
        || !matches!(&reply.record.actor, Actor::Human { id } if id == PERSON)
        || field(data, "path").and_then(CapturePath::from_name) != Some(CapturePath::HookStop)
    {
        return None;
    }
    let prompt = world
        .vault()
        .facts()
        .by_id(world.prompts.prompt_of(&reply.id)?)?;
    (prompt.seq < reply.seq
        && prompt.record.kind == Kind::Prompt
        && field(&prompt.record.data, "origin") == Some("person")
        && ["scope", "client", "session", "turn"]
            .into_iter()
            .all(|key| field(&prompt.record.data, key) == field(data, key)))
    .then_some(Pair { prompt, reply })
}

fn loss_event(item: &LogItem) -> bool {
    item.record.kind == Kind::Erasure
        || (item.record.kind == Kind::Act
            && matches!(&item.record.actor, Actor::Human { id } if id == PERSON)
            && matches!(&item.record.content, Content::Inline(act)
                if field(act, "act") == Some("withdraw")))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Attribution {
    Current,
    Dated,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Report {
    value: String,
    speaker: &'static str,
    captured: Timestamp,
    citations: Sources,
    attribution: Attribution,
}

struct Checked {
    prompt_seq: Seq,
    text: String,
    captured: Timestamp,
    citations: Sources,
}

struct ReadView {
    latest_loss: Option<Seq>,
    checked: Vec<Checked>,
}

fn view(world: &World, scope: &str) -> ReadView {
    let vault = world.vault();
    // The prompt index can accept a prompt act that the reply fold refuses.
    let head = world.prompts.seq();
    let items = vault.facts().upto(head);
    let losses: BTreeMap<_, _> = items
        .iter()
        .filter(|item| loss_event(item))
        .map(|item| (item.record.subject.key.as_str(), item.seq))
        .collect();
    let client = caller(scope).client;
    let sessions: BTreeSet<_> = items
        .iter()
        .filter_map(|item| {
            let data = &item.record.data;
            if matches!(item.record.kind, Kind::Prompt | Kind::Turn)
                && field(data, "scope") == Some(scope)
                && field(data, "client") == Some(&client)
            {
                return field(data, "session");
            }
            None
        })
        .collect();
    let mut latest_loss = items
        .iter()
        .rev()
        .find(|item| {
            item.record.kind == Kind::NotCaptured
                && sessions.contains(item.record.subject.key.as_str())
                && matches!(&item.record.content, Content::Inline(gap)
                if field(gap, "client") == Some(&client))
        })
        .map(|item| item.seq);
    let mut checked = Vec::new();
    for pair in items
        .iter()
        .filter_map(|item| scoped_pair(world, item, scope, &client))
    {
        let p = &pair.prompt.id;
        let r = &pair.reply.id;
        let (Some(prompt_state), Some(reply_state)) =
            (world.prompts.stands(p), world.state.record(r))
        else {
            latest_loss = Some(head);
            continue;
        };
        for id in [p, r] {
            latest_loss = latest_loss.max(losses.get(id.as_str()).copied());
        }
        if prompt_state.erased
            || prompt_state.withdrawn
            || reply_state.erased
            || reply_state.withdrawn
        {
            // Every captured loss has a position. If its cause cannot be
            // located, withhold current authority at this read's head.
            if (prompt_state.erased || prompt_state.withdrawn) && !losses.contains_key(p.as_str())
                || (reply_state.erased || reply_state.withdrawn) && !losses.contains_key(r.as_str())
            {
                latest_loss = Some(head);
            }
            continue;
        }
        if !matches!(vault.verified(p), Ok(true))
            || !matches!(vault.verified(r), Ok(true))
            || reply_state.tainted
        {
            latest_loss = Some(head);
            continue;
        }
        let strict = |grade| matches!(grade, Grade::Established | Grade::Durable);
        if !prompt_state.person
            || !strict(reply_state.graded.grade)
            || !world.prompts.grade(p).is_some_and(|g| strict(g.grade))
            || !items.iter().any(|item| {
                item.record.kind == Kind::Witness
                    && item.record.subject.key == r.as_str()
                    && matches!(&item.record.content, Content::Inline(witness)
                    if field(witness, "copy") == Some(r.as_str()))
            })
        {
            continue;
        }
        let (Some(text), Some(read_back)) = (read_text(world, p), read_text(world, r)) else {
            continue;
        };
        if vault.witness_of(p) == Some(vault.witness_hash(text.as_bytes()))
            && read_back.strip_prefix("Read back: ") == Some(&text)
        {
            checked.push(Checked {
                prompt_seq: pair.prompt.seq,
                text,
                captured: pair.reply.received_at,
                citations: Sources {
                    prompt: p.clone(),
                    reply: r.clone(),
                },
            });
        }
    }
    ReadView {
        latest_loss,
        checked,
    }
}

impl Checked {
    fn report(&self, value: &str, attribution: Attribution) -> Report {
        Report {
            value: value.into(),
            speaker: PERSON,
            captured: self.captured,
            citations: self.citations.clone(),
            attribution,
        }
    }
}

impl ReadView {
    /// The live-pair comparison uses the same source checks and decision
    /// grammar, with no loss barrier.
    fn current(&self, slot: Slot, preserve_loss: bool) -> Option<Report> {
        let loss = self.latest_loss.filter(|_| preserve_loss);
        let mut active: Option<(&Checked, &str)> = None;
        let mut authorized = loss.is_none();
        for (pair, claim) in self
            .checked
            .iter()
            .filter_map(|pair| Some((pair, statement(&pair.text)?)))
        {
            if claim.slot != slot || loss.is_some_and(|seq| pair.prompt_seq <= seq) {
                continue;
            }
            let compatible = match (active, claim.form) {
                (None, Form::Correction(_)) => false,
                (Some((_, current)), Form::Correction(old)) => old == current,
                (Some((_, current)), _) => claim.value == current,
                (None, _) => true,
            };
            if !compatible {
                return None;
            }
            authorized |= claim.form == Form::Authority;
            // A repetition cannot replace the citation that authorized a
            // current answer after loss.
            if active.is_none() || loss.is_none() || claim.form != Form::Report {
                active = Some((pair, claim.value));
            }
        }
        let (pair, value) = active?;
        authorized.then(|| pair.report(value, Attribution::Current))
    }

    fn dated(&self, slot: Slot, period: Period) -> Option<Report> {
        let mut reports = self
            .checked
            .iter()
            .filter(|pair| period_of(pair.captured) == period)
            .filter_map(|pair| Some((pair, statement(&pair.text)?)))
            .filter(|(_, claim)| claim.slot == slot);
        let (pair, claim) = reports.next()?;
        reports
            .all(|(_, other)| other.value == claim.value)
            .then(|| pair.report(claim.value, Attribution::Dated))
    }
}

type Part = (pneuma_match::Form, String);

struct SurvivingText<'a>(&'a World);

impl TextSource for SurvivingText<'_> {
    fn parts(&self, id: &RecordId) -> Result<Option<Vec<Part>>, RecallError> {
        if self.0.vault().is_erased(id) {
            return Ok(None);
        }
        Texts(self.0.vault()).parts(id)
    }
}

struct Transcript {
    prompt: RecordId,
    cut: Seq,
    copy: String,
}

struct Trial {
    world: World,
    transcripts: Vec<Transcript>,
}

impl Trial {
    fn new() -> Self {
        Self {
            world: World::graded(Vec::new()),
            transcripts: Vec::new(),
        }
    }

    fn pair(&mut self, scope: &str, text: &str, read_back: &str, transcript: &str) -> Sources {
        let session = format!("authority-{}", self.world.prompts.seq().0);
        let mut events = asked(&session, "lead", "Open the sheet.", "Sheet open.");
        let [submitted, stopped, shown] = asked(
            &session,
            "statement",
            text,
            &format!("Read back: {read_back}"),
        )
        .try_into()
        .unwrap();
        let HookEvent::ReplyStopped(reply) = stopped else {
            unreachable!()
        };
        events.extend([submitted, HookEvent::ReplyEdited(reply), shown]);
        events.extend(asked(
            &session,
            "close",
            "Close the sheet.",
            "Sheet closed.",
        ));
        events.push(end(&session));
        let ids = if scope == HERE {
            self.world.events(events)
        } else {
            let memory = self.world.memory.take();
            let ids = self.world.events_in(scope, events);
            self.world.memory = memory;
            ids
        };
        let world = &mut self.world;
        let vault = world.vault.as_ref().unwrap();
        let reply = ids
            .into_iter()
            .find(|id| {
                let item = vault.facts().by_id(id).unwrap();
                item.record.kind == Kind::Turn && matches!(item.record.actor, Actor::Human { .. })
            })
            .unwrap();
        let prompt = world.prompts.prompt_of(&reply).unwrap().clone();
        let witnessed = world
            .prompts
            .transcript(vault, &prompt, transcript.as_bytes());
        assert_eq!(witnessed, transcript == text);
        if witnessed {
            self.transcripts.push(Transcript {
                prompt: prompt.clone(),
                cut: world.prompts.seq(),
                copy: transcript.into(),
            });
        }
        Sources { prompt, reply }
    }

    fn say(&mut self, scope: &str, words: &str) -> Sources {
        self.pair(scope, words, words, words)
    }

    fn erase(&mut self, id: &RecordId) {
        self.world.erase(id);
        self.transcripts
            .retain(|witness| !self.world.vault().is_erased(&witness.prompt));
        assert!(!self.world.vault().verified(id).unwrap());
    }

    fn withdraw(&mut self, id: &RecordId) {
        // Use the vault's act seam for both sides so the prompt-first
        // control can deliver its reply act after a prompt act.
        let record = Record {
            kind: Kind::Act,
            subject: Subject {
                kind: SubjectType::Record,
                key: id.to_string(),
            },
            actor: Actor::Human { id: PERSON.into() },
            at: pneuma_log::clock::format_millis(self.world.clock.now()),
            prev: Vec::new(),
            content: Content::Inline(Data::map([
                ("act", Data::text("withdraw")),
                ("with", Data::set([])),
            ])),
            data: Data::map(Vec::<(String, Data)>::new()),
        };
        self.world
            .vault
            .as_mut()
            .unwrap()
            .append_events(&[record])
            .unwrap();
        self.world.catch_up();
    }

    fn replay(&mut self) {
        let world = &mut self.world;
        let vault = world.vault();
        let mut state = State::new(pneuma_decide::shipped().unwrap());
        let mut ix = ExactIndex::new(vault.term_key());
        let mut prompts = PromptIndex::graded(vault.term_key());
        let texts = SurvivingText(world);
        for item in vault.facts().upto(world.prompts.seq()) {
            ix.apply(item, &texts).unwrap();
            prompts.apply(item, &texts).unwrap();
            if let Err(refusal) = state.apply(item) {
                assert_eq!(item.record.kind, Kind::Act);
                assert_eq!(refusal.error, StateError::UnknownRecord);
            }
            for witness in self.transcripts.iter().filter(|w| w.cut == item.seq) {
                assert!(prompts.transcript(vault, &witness.prompt, witness.copy.as_bytes()));
            }
        }
        assert_eq!(state.head(), world.state.head());
        assert_eq!(ix.seq(), world.ix.seq());
        assert_eq!(prompts.seq(), world.prompts.seq());
        world.state = state;
        world.ix = ix;
        world.prompts = prompts;
    }

    fn period(&self, pair: &Sources) -> Period {
        period_of(
            self.world
                .vault()
                .facts()
                .by_id(&pair.reply)
                .unwrap()
                .received_at,
        )
    }

    fn uses(&self) -> usize {
        self.world
            .vault()
            .facts()
            .upto(self.world.prompts.seq())
            .iter()
            .filter(|item| item.record.kind == Kind::Use)
            .count()
    }

    fn use_current(&mut self, slot: Slot, requested: &Sources) -> bool {
        let Some(report) = view(&self.world, HERE).current(slot, true) else {
            return false;
        };
        if &report.citations != requested {
            return false;
        }
        let checked = vec![report.citations.prompt, report.citations.reply];
        let answer = Answer {
            hits: checked
                .iter()
                .map(|id| Hit {
                    record: id.clone(),
                    why: Vec::new(),
                })
                .collect(),
            abstain: None,
            why_not: Vec::new(),
            unknown: 0,
            checked,
        };
        let grant = use_fact(&caller(HERE), self.world.clock.now(), &answer).unwrap();
        self.world
            .vault
            .as_mut()
            .unwrap()
            .append_events(&[grant.record])
            .unwrap();
        self.world.catch_up();
        true
    }
}

#[derive(Default)]
struct Consultation {
    offered: bool,
    awaiting: bool,
}

#[derive(Debug, Eq, PartialEq)]
enum Output {
    Quiet,
    Offer(&'static str),
    Answer(Report),
}

impl Consultation {
    fn ask(&mut self, world: &World, question: &str) -> Output {
        let consent = question.strip_suffix(CONSENT);
        let Some(slot) = Slot::query(consent.unwrap_or(question)) else {
            return Output::Quiet;
        };
        if let Some(report) = view(world, HERE).current(slot, true) {
            return Output::Answer(report);
        }
        if consent.is_some() && !self.offered {
            self.offered = true;
            self.awaiting = true;
            return Output::Offer(OFFER);
        }
        Output::Quiet
    }

    fn decline(&mut self) -> bool {
        std::mem::take(&mut self.awaiting)
    }
}

const OLD: &str = "My station badge label is silver dune.";
const NEW: &str = "I correct my station badge label to violet ridge, replacing silver dune.";
const UNRELATED: &str = "My handoff window is early evening.";
const REINSTATE: &str = "I explicitly reinstate my station badge label as silver dune.";
const CONFIRM: &str = "I confirm my current handoff window is early evening.";

fn reported(report: Option<Report>, value: &str, sources: &Sources, attribution: Attribution) {
    let report = report.unwrap();
    assert_eq!(report.value, value);
    assert_eq!(report.speaker, PERSON);
    assert_eq!(&report.citations, sources);
    assert_eq!(report.attribution, attribution);
}

fn initial() -> (Trial, Sources, Sources, Sources) {
    let mut trial = Trial::new();
    let old = trial.say(HERE, OLD);
    trial.world.wait(1);
    let correction = trial.say(HERE, NEW);
    trial.world.wait(1);
    let unrelated = trial.say(HERE, UNRELATED);
    (trial, old, correction, unrelated)
}

type Cut = ([Option<Report>; 4], [Option<Report>; 3]);

fn at_cut(trial: &Trial, sources: [&Sources; 3]) -> Cut {
    let view = view(&trial.world, HERE);
    (
        [
            view.current(Slot::Badge, false),
            view.current(Slot::Window, false),
            view.current(Slot::Badge, true),
            view.current(Slot::Window, true),
        ],
        [
            view.dated(Slot::Badge, trial.period(sources[0])),
            view.dated(Slot::Badge, trial.period(sources[1])),
            view.dated(Slot::Window, trial.period(sources[2])),
        ],
    )
}

#[test]
fn loss_of_either_half_or_whole_correction_blocks_authority_on_replay() {
    for erase in [false, true] {
        for sides in [&[true][..], &[false], &[true, false], &[false, true]] {
            let (mut trial, old, correction, unrelated) = initial();
            let sources = [&old, &correction, &unrelated];
            let (before_current, before_dated) = at_cut(&trial, sources);
            for index in [0, 2] {
                reported(
                    before_current[index].clone(),
                    "violet ridge",
                    &correction,
                    Attribution::Current,
                );
                reported(
                    before_current[index + 1].clone(),
                    "early evening",
                    &unrelated,
                    Attribution::Current,
                );
            }
            reported(
                before_dated[1].clone(),
                "violet ridge",
                &correction,
                Attribution::Dated,
            );
            for is_prompt in sides.iter().copied() {
                let target = if is_prompt {
                    &correction.prompt
                } else {
                    &correction.reply
                };
                if erase {
                    trial.erase(target)
                } else {
                    trial.withdraw(target)
                };
            }
            let live = at_cut(&trial, sources);
            assert_denied(&mut trial, &old, &correction, &unrelated);
            trial.replay();
            assert_eq!(at_cut(&trial, sources), live);
            let (
                [revived, collateral, current, unrelated_current],
                [as_reported, lost_report, window_history],
            ) = live;
            reported(revived, "silver dune", &old, Attribution::Current);
            reported(
                collateral,
                "early evening",
                &unrelated,
                Attribution::Current,
            );
            assert_eq!(current, None);
            assert_eq!(unrelated_current, None);
            reported(as_reported, "silver dune", &old, Attribution::Dated);
            assert_eq!(lost_report, None);
            reported(
                window_history,
                "early evening",
                &unrelated,
                Attribution::Dated,
            );
            assert_denied(&mut trial, &old, &correction, &unrelated);
        }
    }
    eprintln!("{VERSION}: 8/8 stale revivals blocked, 8/8 unrelated current answers withheld, 16/16 intact dated reports returned, 0/8 lost-pair dated reports, 0/24 denied uses written");
}

fn assert_denied(trial: &mut Trial, old: &Sources, correction: &Sources, unrelated: &Sources) {
    let uses = trial.uses();
    assert!(!trial.use_current(Slot::Badge, old));
    assert!(!trial.use_current(Slot::Badge, correction));
    assert!(!trial.use_current(Slot::Window, unrelated));
    assert_eq!(trial.uses(), uses);
}

#[test]
fn reinstatement_needs_new_checked_current_words_and_stays_attributed() {
    let (mut trial, old, correction, unrelated) = initial();
    trial.erase(&correction.prompt);
    trial.erase(&correction.reply);
    trial.world.wait(1);
    let copy = trial.say(HERE, OLD);
    assert_eq!(view(&trial.world, HERE).current(Slot::Badge, true), None);
    let mismatch = trial.pair(
        HERE,
        REINSTATE,
        "I explicitly reinstate my station badge label as pine bay.",
        REINSTATE,
    );
    let unchecked = trial.pair(HERE, REINSTATE, REINSTATE, "A different transcript.");
    assert_eq!(view(&trial.world, HERE).current(Slot::Badge, true), None);
    for attempted in [&old, &copy, &mismatch, &unchecked] {
        assert!(!trial.use_current(Slot::Badge, attempted));
    }
    assert_eq!(trial.uses(), 0);

    let direct = trial.say(HERE, REINSTATE);
    trial.say(HERE, OLD);
    let confirmation = trial.say(HERE, CONFIRM);
    for after_replay in [false, true] {
        if after_replay {
            trial.replay()
        };
        let view = view(&trial.world, HERE);
        reported(
            view.current(Slot::Badge, true),
            "silver dune",
            &direct,
            Attribution::Current,
        );
        reported(
            view.current(Slot::Window, true),
            "early evening",
            &confirmation,
            Attribution::Current,
        );
        reported(
            view.dated(Slot::Window, trial.period(&unrelated)),
            "early evening",
            &unrelated,
            Attribution::Dated,
        );
    }
    assert!(!trial.use_current(Slot::Badge, &copy));
    assert!(trial.use_current(Slot::Badge, &direct));
    assert_eq!(trial.uses(), 1);
    let fact = trial
        .world
        .vault()
        .facts()
        .upto(trial.world.prompts.seq())
        .iter()
        .find(|item| item.record.kind == Kind::Use)
        .unwrap();
    let Content::Inline(body) = &fact.record.content else {
        panic!("expected use")
    };
    let hits = body.get("hits").unwrap().as_list().unwrap();
    assert_eq!(hits.len(), 2);
    assert!(hits
        .iter()
        .any(|id| id.as_text() == Some(direct.prompt.as_str())));
    assert!(hits
        .iter()
        .any(|id| id.as_text() == Some(direct.reply.as_str())));

    let contrary = trial.say(HERE, "My station badge label is pine bay.");
    assert_eq!(view(&trial.world, HERE).current(Slot::Badge, true), None);
    trial.withdraw(&contrary.reply);
    trial.world.act(&contrary.reply, ActKind::Restore).unwrap();
    trial.replay();
    assert_eq!(view(&trial.world, HERE).current(Slot::Badge, true), None);
    assert_eq!(view(&trial.world, HERE).current(Slot::Window, true), None);
    assert!(!trial.use_current(Slot::Badge, &direct));
    assert!(!trial.use_current(Slot::Window, &confirmation));
    let replacement = trial.say(HERE, REINSTATE);
    trial.replay();
    reported(
        view(&trial.world, HERE).current(Slot::Badge, true),
        "silver dune",
        &replacement,
        Attribution::Current,
    );
}

#[test]
fn another_scope_loss_preserves_both_local_current_answers() {
    let (mut trial, _, local, unrelated) = initial();
    let lost = trial.say(ELSEWHERE, OLD);
    trial.erase(&lost.prompt);
    trial.erase(&lost.reply);
    trial.replay();
    let read = view(&trial.world, HERE);
    assert_eq!(read.latest_loss, None);
    reported(
        read.current(Slot::Badge, true),
        "violet ridge",
        &local,
        Attribution::Current,
    );
    reported(
        read.current(Slot::Window, true),
        "early evening",
        &unrelated,
        Attribution::Current,
    );
    assert_eq!(
        view(&trial.world, ELSEWHERE).current(Slot::Badge, true),
        None
    );
}

#[test]
fn a_logged_gap_requires_fresh_authority_without_assigning_a_subject() {
    let (mut trial, old, correction, unrelated) = initial();
    let session = "capture-gap";
    let mut events = asked(session, "visible", "Open the register.", "Register open.");
    let HookEvent::PromptSubmitted(prompt) = &mut events[0] else {
        unreachable!()
    };
    prompt.prior = Prior::Turn(b"unseen-turn".to_vec());
    events.push(end(session));
    let ids = trial.world.events(events);
    let facts = trial.world.vault().facts();
    let gap = ids
        .iter()
        .filter_map(|id| facts.by_id(id))
        .find(|item| item.record.kind == Kind::NotCaptured)
        .unwrap()
        .seq;
    let live = at_cut(&trial, [&old, &correction, &unrelated]);
    assert_eq!(view(&trial.world, HERE).latest_loss, Some(gap));
    assert!(live.0[..2].iter().all(Option::is_some));
    assert_eq!(live.0[2..], [None, None]);
    assert!(live.1.iter().all(Option::is_some));
    assert_denied(&mut trial, &old, &correction, &unrelated);
    trial.replay();
    assert_eq!(at_cut(&trial, [&old, &correction, &unrelated]), live);
    let fresh = trial.say(
        HERE,
        "I confirm my current station badge label is violet ridge.",
    );
    reported(
        view(&trial.world, HERE).current(Slot::Badge, true),
        "violet ridge",
        &fresh,
        Attribution::Current,
    );
    assert_eq!(view(&trial.world, HERE).current(Slot::Window, true), None);
}

#[test]
fn neutral_single_offer_and_refusal_reveal_no_erased_value() {
    for (erased_words, unaffected_slot) in [
        (NEW, Slot::Window),
        (
            "I correct my station badge label to green summit, replacing silver dune.",
            Slot::Window,
        ),
        (
            "I correct my handoff window to late morning, replacing early evening.",
            Slot::Badge,
        ),
    ] {
        let mut trial = Trial::new();
        trial.say(HERE, OLD);
        trial.say(HERE, UNRELATED);
        let lost = trial.say(HERE, erased_words);
        trial.erase(&lost.prompt);
        trial.erase(&lost.reply);
        trial.replay();
        let read = view(&trial.world, HERE);
        assert!(read.current(unaffected_slot, false).is_some());
        assert_eq!(read.current(unaffected_slot, true), None);
        let mut dialogue = Consultation::default();
        assert_eq!(dialogue.ask(&trial.world, BADGE), Output::Quiet);
        assert!(!dialogue.decline());
        let request = format!("{BADGE}{CONSENT}");
        assert_eq!(dialogue.ask(&trial.world, &request), Output::Offer(OFFER));
        assert!(dialogue.decline());
        assert!(!dialogue.decline());
        assert_eq!(dialogue.ask(&trial.world, &request), Output::Quiet);
        assert_eq!(
            dialogue.ask(&trial.world, &format!("{WINDOW}{CONSENT}")),
            Output::Quiet
        );
        assert_eq!(trial.uses(), 0);
        let new = trial.say(HERE, REINSTATE);
        let Output::Answer(answer) = dialogue.ask(&trial.world, BADGE) else {
            panic!("fresh voluntary statement is available after refusal");
        };
        reported(Some(answer), "silver dune", &new, Attribution::Current);
    }
}
