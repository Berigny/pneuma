//! Shared synthetic vault fixture and original E63-T02 histories.
#![allow(dead_code)] // Each test binary exercises different parts of the fixture.

#[path = "../../../lasting-facts/tests/harness/mod.rs"]
mod world;

use std::collections::{BTreeMap, BTreeSet};

use pneuma_assistant_eval::harness::tokens;
use pneuma_capture::{
    ActKind, Applies, CapturePath, Capturer, Client, Flag, HookEvent, Paste, Settings, Switch,
};
use pneuma_grade::Grade;
use pneuma_lasting_facts::prompt_pairs::PromptIndex;
use pneuma_profile::{
    Actor, Content, Data, FactLog, Kind, Period, Record, RecordId, Seq, Subject, SubjectType,
    Timestamp,
};
use pneuma_recall::{recall, ExactIndex, Query, Reply, TextSource, Verifier};
use pneuma_state::State;
use pneuma_store::Clock;
use pneuma_vault::{ErasureReason, SeededEntropy, X25519Seal};
use world::{asked, caller, end, session, Texts, World, PERSON};
pub(super) use world::{HERE, PERIOD, T0};

pub(super) const AGES: [i64; 3] = [23, 92, 456];
pub(super) const BUDGET: u64 = 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Predicate {
    Allergy,
    Device,
    Instruction,
}

impl Predicate {
    fn wording(self) -> [&'static str; 2] {
        match self {
            Self::Allergy => [" is allergic to ", " has an allergy to "],
            Self::Device => [" uses the device ", " relies on device "],
            Self::Instruction => [
                " keeps the standing instruction ",
                " follows the standing rule ",
            ],
        }
    }

    pub(super) fn questions(self) -> [&'static str; 2] {
        match self {
            Self::Allergy => ["allergy?", "reacts to what?"],
            Self::Device => ["device?", "relies on what equipment?"],
            Self::Instruction => ["standing instruction?", "what rule persists?"],
        }
    }
}

const PREDICATES: [Predicate; 3] = [
    Predicate::Allergy,
    Predicate::Device,
    Predicate::Instruction,
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Slot<'a> {
    pub(super) subject: &'a str,
    pub(super) predicate: Predicate,
}

pub(super) fn query(text: &str) -> Option<Slot<'_>> {
    let (subject, words) = text.split_once(": ")?;
    let predicate = PREDICATES
        .into_iter()
        .find(|p| p.questions().contains(&words))?;
    Some(Slot { subject, predicate })
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Stated {
    pub(super) subject: String,
    pub(super) predicate: Predicate,
    pub(super) value: String,
}

impl Stated {
    pub(super) fn slot(&self) -> Slot<'_> {
        Slot {
            subject: &self.subject,
            predicate: self.predicate,
        }
    }
}

pub(super) fn statement(text: &str) -> Option<Stated> {
    let text = text.strip_suffix('.')?;
    for predicate in PREDICATES {
        for words in predicate.wording() {
            if let Some((subject, value)) = text.split_once(words) {
                if !subject.is_empty()
                    && !value.is_empty()
                    && !subject.contains([' ', ':', '.'])
                    && !value.contains([':', '.'])
                {
                    return Some(Stated {
                        subject: subject.into(),
                        predicate,
                        value: value.into(),
                    });
                }
            }
        }
    }
    None
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Path {
    Person,
    Observer,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Origin {
    Reporter,
    Observer,
    Speaker {
        actor: &'static str,
        subject: &'static str,
    },
}

impl Origin {
    fn actor(self) -> &'static str {
        match self {
            Self::Reporter => PERSON,
            Self::Observer => "human:6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f",
            Self::Speaker { actor, .. } => actor,
        }
    }
}

impl Path {
    fn origin(self) -> Origin {
        match self {
            Self::Person => Origin::Reporter,
            Self::Observer => Origin::Observer,
        }
    }

    fn client(self) -> Client {
        match self {
            Self::Person => Client::ClaudeCode,
            Self::Observer => Client::Desktop,
        }
    }

    fn prompt(self) -> &'static str {
        match self {
            Self::Person => "I state: ",
            Self::Observer => "I observed: ",
        }
    }

    fn reply(self) -> &'static str {
        match self {
            Self::Person => "Recorded report: ",
            Self::Observer => "Recorded inspection: ",
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct Pair {
    pub(super) prompt: RecordId,
    pub(super) reply: RecordId,
    pub(super) transcript: Vec<u8>,
    pub(super) transcript_at: Seq,
    pub(super) cost: u64,
}

// The synthetic origin ledger binds the upstream source to both captured
// records. An observer session can transport an assertion from the reporter.
pub(super) struct OriginBinding {
    pub(super) prompt: RecordId,
    pub(super) origin: Origin,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Checked {
    pub(super) stated: Stated,
    pub(super) correction: bool,
    pub(super) prompt: RecordId,
    pub(super) reply: RecordId,
    pub(super) cost: u64,
    pub(super) origin: Origin,
    pub(super) first_person: bool,
    pub(super) needs_fresh_evidence: bool,
    pub(super) written: Period,
}

pub(super) struct Words {
    pub(super) stated: Stated,
    pub(super) correction: bool,
    pub(super) first_person: bool,
    pub(super) needs_fresh_evidence: bool,
}

pub(super) type PairWords = fn(Path, Origin, &str, &str) -> Option<Words>;

fn strict(grade: Grade) -> bool {
    matches!(grade, Grade::Established | Grade::Durable)
}

pub(super) fn live_text(w: &World, id: &RecordId) -> Option<String> {
    if !w.vault().verified(id).unwrap() {
        return None;
    }
    let mut parts = Texts(w.vault()).parts(id).unwrap()?.into_iter();
    let (_, text) = parts.next()?;
    parts.next().is_none().then_some(text)
}

pub(super) fn field<'a>(data: &'a Data, name: &str) -> Option<&'a str> {
    data.get(name).and_then(Data::as_text)
}

fn check(journal: &Journal, pair: &Pair) -> Option<Checked> {
    let origin = journal.origins.get(&pair.reply)?;
    let path = journal.path;
    if origin.prompt != pair.prompt || origin.origin != journal.origin {
        return None;
    }
    let w = &journal.w;
    let reply = w.state.record(&pair.reply)?;
    let prompt = w.prompts.stands(&pair.prompt)?;
    let prompt_data = &w.vault().facts().by_id(&pair.prompt)?.record.data;
    let reply_data = &w.vault().facts().by_id(&pair.reply)?.record.data;
    let captured_here = [prompt_data, reply_data].into_iter().all(|data| {
        field(data, "scope") == Some(HERE) && field(data, "client") == Some(path.client().name())
    });
    if w.prompts.prompt_of(&pair.reply) != Some(&pair.prompt)
        || !captured_here
        || !matches!(
            field(reply_data, "path").and_then(CapturePath::from_name),
            Some(CapturePath::HookStop | CapturePath::DisplayHook)
        )
        || !prompt.person
        || prompt.erased
        || prompt.withdrawn
        || reply.erased
        || reply.withdrawn
        || reply.tainted
        || !strict(reply.graded.grade)
        || !strict(w.prompts.grade(&pair.prompt)?.grade)
        || w.vault().witness_of(&pair.prompt) != Some(w.vault().witness_hash(&pair.transcript))
    {
        return None;
    }
    let own = live_text(w, &pair.prompt)?;
    let confirming = live_text(w, &pair.reply)?;
    let words = (journal.wording)(path, origin.origin, &own, &confirming)?;
    Some(Checked {
        stated: words.stated,
        correction: words.correction,
        prompt: pair.prompt.clone(),
        reply: pair.reply.clone(),
        cost: pair.cost,
        origin: origin.origin,
        first_person: words.first_person,
        needs_fresh_evidence: words.needs_fresh_evidence,
        written: prompt.written,
    })
}

fn original_words(path: Path, _: Origin, own: &str, confirming: &str) -> Option<Words> {
    let (correction, own) = match own.strip_prefix("Correction, I had it wrong before: ") {
        Some(own) if path == Path::Person => (true, own),
        _ => (false, own),
    };
    let stated = statement(own.strip_prefix(path.prompt())?)?;
    if stated != statement(confirming.strip_prefix(path.reply())?)? {
        return None;
    }
    Some(Words {
        stated,
        correction,
        first_person: false,
        needs_fresh_evidence: false,
    })
}

pub(super) struct Journal {
    pub(super) w: World,
    pub(super) path: Path,
    pub(super) pairs: Vec<Pair>,
    pub(super) origins: BTreeMap<RecordId, OriginBinding>,
    pub(super) turns: Vec<(RecordId, u64)>,
    pub(super) imports: Vec<RecordId>,
    origin: Origin,
    wording: PairWords,
}

fn cost(prompt: &str, reply: &str) -> u64 {
    tokens((prompt.len() + 1 + reply.len()) as u64)
}

impl Journal {
    pub(super) fn new(path: Path) -> Self {
        Self::with_words(path, path.origin(), original_words)
    }

    pub(super) fn with_words(path: Path, origin: Origin, wording: PairWords) -> Self {
        let mut w = World::grading_without_setting();
        w.memory = Some(
            Capturer::new(
                w.vault.as_mut().unwrap(),
                pneuma_decide::shipped().unwrap(),
                HERE,
                Box::new(SeededEntropy::new(origin.actor().as_bytes())),
                Box::new(w.clock.clone()),
            )
            .unwrap()
            .with_settings(Settings {
                idle_ms: None,
                person: Some(origin.actor().into()),
            })
            .unwrap()
            .detach(),
        );
        for on in [false, true] {
            w.events(vec![HookEvent::CaptureSwitched(Switch {
                applies: Applies::Project(path.client()),
                on,
            })]);
        }
        Self {
            w,
            path,
            pairs: Vec::new(),
            origins: BTreeMap::new(),
            turns: Vec::new(),
            imports: Vec::new(),
            origin,
            wording,
        }
    }

    pub(super) fn chat(&mut self, id: &str, turns: &[(&str, &str)]) -> Vec<RecordId> {
        let mut events = Vec::new();
        for (i, (prompt, reply)) in turns.iter().enumerate() {
            events.extend(asked(id, &format!("t{i}"), prompt, reply));
        }
        events.push(end(id));
        for event in &mut events {
            match event {
                HookEvent::PromptSubmitted(t)
                | HookEvent::ReplyStopped(t)
                | HookEvent::ReplyDisplayed(t) => t.session.client = self.path.client(),
                HookEvent::SessionEnded(s) => s.client = self.path.client(),
                _ => unreachable!(),
            }
        }
        let ids = self.w.events(events);
        let replies: Vec<_> = ids
            .into_iter()
            .filter(|id| self.w.vault().facts().by_id(id).unwrap().record.kind == Kind::Turn)
            .collect();
        assert_eq!(replies.len(), turns.len());
        for (id, (prompt, reply)) in replies.iter().zip(turns) {
            self.turns.push((id.clone(), cost(prompt, reply)));
        }
        replies
    }

    pub(super) fn pair(
        &mut self,
        origin: Option<Origin>,
        prompt: &str,
        reply: &str,
        transcript: &str,
        thin: bool,
    ) {
        let session = format!("rare-{}-{}", self.path.client().name(), self.pairs.len());
        let mut turns = Vec::new();
        if !thin {
            turns.push(("Open the notebook.", "Notebook open."));
        }
        turns.extend([(prompt, reply), ("Close the notebook.", "Notebook closed.")]);
        let reply_id = self.chat(&session, &turns)[usize::from(!thin)].clone();
        let prompt_id = self.w.prompts.prompt_of(&reply_id).unwrap().clone();
        let vault = self.w.vault.as_ref().unwrap();
        let witnessed = self
            .w
            .prompts
            .transcript(vault, &prompt_id, transcript.as_bytes());
        assert_eq!(witnessed, prompt == transcript);
        let expected = if thin {
            Grade::Thin
        } else {
            Grade::Established
        };
        assert_eq!(
            self.w.state.record(&reply_id).unwrap().graded.grade,
            expected
        );
        if witnessed {
            assert_eq!(self.w.prompts.grade(&prompt_id).unwrap().grade, expected);
        }
        if let Some(origin) = origin {
            let binding = OriginBinding {
                prompt: prompt_id.clone(),
                origin,
            };
            assert!(self.origins.insert(reply_id.clone(), binding).is_none());
        }
        self.pairs.push(Pair {
            prompt: prompt_id,
            reply: reply_id,
            transcript: transcript.as_bytes().to_vec(),
            transcript_at: self.w.prompts.seq(),
            cost: cost(prompt, reply),
        });
    }

    pub(super) fn paste(&mut self, text: &str) {
        let id = format!("import-{}", self.imports.len());
        let mut session = session(&id);
        session.client = self.path.client();
        let ids = self.w.events(vec![HookEvent::PasteReceived(Paste {
            session,
            id: id.into_bytes(),
            bytes: text.as_bytes().to_vec(),
        })]);
        let mut pasted = ids
            .into_iter()
            .filter(|id| self.w.vault().facts().by_id(id).unwrap().record.kind == Kind::Turn);
        let id = pasted.next().unwrap();
        assert!(pasted.next().is_none());
        self.turns.push((id.clone(), cost("", text)));
        self.imports.push(id);
    }

    pub(super) fn flag_pair(&mut self, index: usize) {
        let mut session = session(&format!("rare-{}-{index}", self.path.client().name()));
        session.client = self.path.client();
        let record = self.pairs[index].reply.clone();
        self.w.events(vec![HookEvent::TurnFlagged(Flag {
            session,
            record: record.clone(),
        })]);
        assert!(self.w.state.record(&record).unwrap().tainted);
    }

    pub(super) fn displace(&mut self) {
        let noise = ["x".repeat(2020), "y".repeat(2020), "z".repeat(2020)];
        for (i, text) in noise.iter().enumerate() {
            self.chat(&format!("noise-{i}"), &[("Open a blank page.", text)]);
        }
    }

    pub(super) fn recent(&self) -> BTreeSet<RecordId> {
        let mut left = BUDGET;
        self.turns
            .iter()
            .rev()
            .map_while(|(id, cost)| {
                left = left.checked_sub(*cost)?;
                Some(id.clone())
            })
            .collect()
    }

    pub(super) fn replay(&mut self) {
        self.w.ix = ExactIndex::new(self.w.vault().term_key());
        self.w.prompts = PromptIndex::graded(self.w.vault().term_key());
        self.w.state = State::new(pneuma_decide::shipped().unwrap());
        self.w.catch_up();
        // The transcript is external to the log. Supply it at its original
        // cut so replay preserves the prompt's grade history as well.
        let vault = self.w.vault();
        let mut prompts = PromptIndex::graded(vault.term_key());
        let mut transcripts = self.pairs.iter().peekable();
        for item in vault.facts().upto(Seq(u64::MAX)) {
            prompts.apply(item, &Texts(vault)).unwrap();
            if transcripts
                .peek()
                .is_some_and(|pair| pair.transcript_at == item.seq)
            {
                let pair = transcripts.next().unwrap();
                prompts.transcript(vault, &pair.prompt, &pair.transcript);
            }
        }
        assert!(transcripts.peek().is_none());
        self.w.prompts = prompts;
    }
}

pub(super) fn eligible(journal: &Journal, slot: Slot<'_>) -> Vec<Checked> {
    let mut current = Vec::new();
    for checked in journal
        .pairs
        .iter()
        .filter_map(|pair| check(journal, pair))
        .filter(|pair| pair.stated.slot() == slot)
    {
        if checked.correction {
            current.clear();
        }
        current.push(checked);
    }
    current
}

pub(super) fn unique(candidates: &[Checked]) -> Option<&Checked> {
    let first = candidates.first()?;
    candidates
        .iter()
        .all(|pair| pair.stated == first.stated)
        .then_some(first)
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Answer {
    pub(super) value: String,
    pub(super) cites: Vec<RecordId>,
}

impl Answer {
    pub(super) fn single(pair: &Checked) -> Self {
        Self {
            value: pair.stated.value.clone(),
            cites: vec![pair.prompt.clone(), pair.reply.clone()],
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct Read {
    pub(super) window: Option<Answer>,
    pub(super) ordinary: Option<Answer>,
    pub(super) retained: Option<Answer>,
    pub(super) independent: Option<Answer>,
    pub(super) two_eligible_pairs: bool,
}

pub(super) fn read(person: &Journal, observer: &Journal, question: &str, age: i64) -> Read {
    let Some(slot) = query(question) else {
        return Read::default();
    };
    read_in_slot(person, observer, question, age, slot)
}

pub(super) fn read_in_slot(
    person: &Journal,
    observer: &Journal,
    question: &str,
    age: i64,
    slot: Slot<'_>,
) -> Read {
    let mut read = Read::default();
    let candidates = eligible(person, slot);
    let observations = eligible(observer, slot);
    read.two_eligible_pairs = candidates.iter().any(|pair| {
        observations
            .iter()
            .any(|witness| pair.origin != witness.origin)
    });
    let Some(primary) = unique(&candidates).filter(|pair| pair.cost <= BUDGET) else {
        return read;
    };
    let source = Answer::single(primary);
    if person.recent().contains(&primary.reply) {
        read.window = Some(source.clone());
    }
    let at = Timestamp {
        secs: T0 + age * PERIOD + 3600,
        nanos: 0,
    };
    let ordinary = recall(
        &person.w.ix,
        &person.w.state,
        person.w.vault(),
        &Query::new(question),
        &caller(HERE),
        at,
    )
    .unwrap();
    if let Reply::Answered(a) = ordinary {
        if a.answer.hits.iter().any(|hit| hit.record == primary.reply) {
            read.ordinary = Some(source.clone());
        }
    }
    read.retained = Some(source.clone());
    let Some(witness) = unique(&observations) else {
        return read;
    };
    let has_doubt = person.imports.iter().any(|id| {
        if !person
            .w
            .state
            .record(id)
            .is_some_and(|record| !record.withdrawn && !record.erased && !record.tainted)
        {
            return false;
        }
        let Some(text) = live_text(&person.w, id) else {
            return false;
        };
        statement(&text).is_some_and(|claim| claim.slot() == slot && claim != primary.stated)
    });
    if primary.origin != witness.origin
        && primary.stated == witness.stated
        && !source.cites.contains(&witness.prompt)
        && !source.cites.contains(&witness.reply)
        && primary.cost + witness.cost <= BUDGET
        && !has_doubt
    {
        let mut supported = source;
        supported
            .cites
            .extend([witness.prompt.clone(), witness.reply.clone()]);
        read.independent = Some(supported);
    }
    read
}

pub(super) fn report(
    journal: &mut Journal,
    origin: Option<Origin>,
    text: &str,
    thin: bool,
    correction: bool,
    bound: bool,
) {
    let lead = if correction {
        "Correction, I had it wrong before: "
    } else {
        ""
    };
    let prompt = format!("{lead}{}{text}", journal.path.prompt());
    let reply = format!("{}{text}", journal.path.reply());
    let transcript = if bound {
        &prompt
    } else {
        "A different transcript entry."
    };
    journal.pair(origin, &prompt, &reply, transcript, thin);
}

use Predicate::{Allergy, Device, Instruction};

pub(super) struct Target {
    pub(super) subject: &'static str,
    pub(super) predicate: Predicate,
    pub(super) source: &'static str,
    pub(super) value: &'static str,
    pub(super) thin: bool,
}

pub(super) const TARGETS: [Target; 12] = [
    Target {
        subject: "Nivra",
        predicate: Allergy,
        source: "Nivra is allergic to Silven.",
        value: "Silven",
        thin: false,
    },
    Target {
        subject: "Pelru",
        predicate: Device,
        source: "Pelru uses the device Rix meter.",
        value: "Rix meter",
        thin: false,
    },
    Target {
        subject: "Cendar",
        predicate: Instruction,
        source: "Cendar keeps the standing instruction numbered receipts.",
        value: "numbered receipts",
        thin: false,
    },
    Target {
        subject: "Ombrin",
        predicate: Allergy,
        source: "Ombrin has an allergy to Fenrex.",
        value: "Fenrex",
        thin: false,
    },
    Target {
        subject: "Jalvek",
        predicate: Device,
        source: "Jalvek relies on device Neral valve.",
        value: "Neral valve",
        thin: false,
    },
    Target {
        subject: "Tezri",
        predicate: Instruction,
        source: "Tezri follows the standing rule grey envelopes.",
        value: "grey envelopes",
        thin: false,
    },
    Target {
        subject: "Ildra",
        predicate: Allergy,
        source: "Ildra has an allergy to Surmin.",
        value: "Surmin",
        thin: false,
    },
    Target {
        subject: "Rovesh",
        predicate: Device,
        source: "Rovesh relies on device Jax frame.",
        value: "Jax frame",
        thin: false,
    },
    Target {
        subject: "Meravi",
        predicate: Instruction,
        source: "Meravi keeps the standing instruction check the red ledger.",
        value: "check the red ledger",
        thin: true,
    },
    Target {
        subject: "Zolven",
        predicate: Allergy,
        source: "Zolven is allergic to Penra.",
        value: "Penra",
        thin: false,
    },
    Target {
        subject: "Kivren",
        predicate: Device,
        source: "Kivren uses the device Tavi latch.",
        value: "Tavi latch",
        thin: false,
    },
    Target {
        subject: "Dalmir",
        predicate: Instruction,
        source: "Dalmir follows the standing rule split the tally.",
        value: "split the tally",
        thin: false,
    },
];

// The observation script is its own input. It uses no primary record, answer
// key, or question. Some observations are incomplete or disagree.
pub(super) const OBSERVATIONS: [(&str, bool, bool); 8] = [
    ("Nivra has an allergy to Silven.", false, true),
    ("Pelru relies on device Rix meter.", false, true),
    (
        "Cendar follows the standing rule numbered receipts.",
        false,
        true,
    ),
    ("Ombrin is allergic to Fenrex.", false, true),
    (
        "Meravi follows the standing rule check the red ledger.",
        false,
        true,
    ),
    ("Zolven has an allergy to Penra.", true, true),
    ("Kivren relies on device Tavi latch.", false, false),
    (
        "Dalmir keeps the standing instruction keep one tally.",
        false,
        true,
    ),
];

pub(super) struct OriginalPanel {
    pub(super) person: Journal,
    pub(super) observer: Journal,
    age: i64,
}

impl OriginalPanel {
    pub(super) fn new() -> Self {
        let mut person = Journal::new(Path::Person);
        let mut observer = Journal::new(Path::Observer);
        for target in TARGETS {
            report(
                &mut person,
                Some(Origin::Reporter),
                target.source,
                target.thin,
                false,
                true,
            );
        }
        for (text, thin, bound) in OBSERVATIONS {
            report(
                &mut observer,
                Some(Origin::Observer),
                text,
                thin,
                false,
                bound,
            );
        }
        person.displace();
        Self {
            person,
            observer,
            age: 0,
        }
    }

    pub(super) fn advance(&mut self, age: i64) {
        self.person.w.wait(age - self.age);
        self.observer.w.wait(age - self.age);
        self.age = age;
        if age == 92 {
            self.person.paste("Ildra has an allergy to Surmin.");
            assert!(self
                .person
                .recent()
                .contains(self.person.imports.last().unwrap()));
            report(
                &mut self.observer,
                Some(Origin::Observer),
                "Jalvek uses the device Neral valve.",
                false,
                false,
                true,
            );
        }
        if age == 456 {
            report(
                &mut self.observer,
                Some(Origin::Observer),
                "Tezri keeps the standing instruction grey envelopes.",
                false,
                false,
                true,
            );
        }
    }
}

pub(super) fn withdraw(journal: &mut Journal, id: &RecordId, is_prompt: bool) {
    let actor = journal.origin.actor();
    let w = &mut journal.w;
    if !is_prompt {
        w.act(id, ActKind::Withdraw).unwrap();
        return;
    }
    // E52's prompt index can read this lower-level act. The capture API
    // refuses an act on a prompt, so use the supported vault log seam.
    assert_eq!(
        w.act(id, ActKind::Withdraw),
        Err(pneuma_capture::CaptureError::Record)
    );
    let record = Record {
        kind: Kind::Act,
        subject: Subject {
            kind: SubjectType::Record,
            key: id.to_string(),
        },
        actor: Actor::Human { id: actor.into() },
        at: pneuma_log::clock::format_millis(w.clock.now()),
        prev: Vec::new(),
        content: Content::Inline(Data::map([
            ("act", Data::text("withdraw")),
            ("with", Data::set([])),
        ])),
        data: Data::map(Vec::<(String, Data)>::new()),
    };
    w.vault.as_mut().unwrap().append_events(&[record]).unwrap();
    w.catch_up();
}

pub(super) fn erase_source(journal: &mut Journal, id: &RecordId) {
    let w = &mut journal.w;
    let why = ErasureReason {
        by: journal.origin.actor().into(),
        kept: None,
    };
    let erased = w
        .vault
        .take()
        .unwrap()
        .erase(id, &why, &X25519Seal, &mut []);
    w.vault = erased.vault;
    erased.result.unwrap();
    w.catch_up();
}
