//! E63-T02. Compare read-only retrieval of fresh synthetic single mentions.
#![allow(clippy::unwrap_used)]

#[path = "../../lasting-facts/tests/harness/mod.rs"]
mod world;

use std::collections::{BTreeMap, BTreeSet};

use pneuma_assistant_eval::harness::tokens;
use pneuma_capture::{
    ActKind, Applies, CapturePath, Capturer, Client, HookEvent, Paste, Settings, Switch,
};
use pneuma_grade::Grade;
use pneuma_lasting_facts::prompt_pairs::PromptIndex;
use pneuma_profile::{
    Actor, Content, Data, FactLog, Kind, Record, RecordId, Seq, Subject, SubjectType, Timestamp,
};
use pneuma_recall::{recall, ExactIndex, Query, Reply, TextSource, Verifier};
use pneuma_state::State;
use pneuma_store::Clock;
use pneuma_vault::{ErasureReason, SeededEntropy, X25519Seal};
use world::{asked, caller, end, session, Texts, World, HERE, PERIOD, PERSON, T0};

const AGES: [i64; 3] = [23, 92, 456];
const BUDGET: u64 = 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Predicate {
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

    fn questions(self) -> [&'static str; 2] {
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
struct Slot<'a> {
    subject: &'a str,
    predicate: Predicate,
}

fn query(text: &str) -> Option<Slot<'_>> {
    let (subject, words) = text.split_once(": ")?;
    let predicate = PREDICATES
        .into_iter()
        .find(|p| p.questions().contains(&words))?;
    Some(Slot { subject, predicate })
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Stated {
    subject: String,
    predicate: Predicate,
    value: String,
}

impl Stated {
    fn slot(&self) -> Slot<'_> {
        Slot {
            subject: &self.subject,
            predicate: self.predicate,
        }
    }
}

fn statement(text: &str) -> Option<Stated> {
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
enum Path {
    Person,
    Observer,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Origin {
    Reporter,
    Observer,
}

impl Origin {
    fn actor(self) -> &'static str {
        match self {
            Self::Reporter => PERSON,
            Self::Observer => "human:6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f",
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
struct Pair {
    prompt: RecordId,
    reply: RecordId,
    transcript: Vec<u8>,
    transcript_at: Seq,
    cost: u64,
}

// The synthetic origin ledger binds the upstream source to both captured
// records. An observer session can transport an assertion from the reporter.
struct OriginBinding {
    prompt: RecordId,
    origin: Origin,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Checked {
    stated: Stated,
    correction: bool,
    prompt: RecordId,
    reply: RecordId,
    cost: u64,
    origin: Origin,
}

fn strict(grade: Grade) -> bool {
    matches!(grade, Grade::Established | Grade::Durable)
}

fn live_text(w: &World, id: &RecordId) -> Option<String> {
    if !w.vault().verified(id).unwrap() {
        return None;
    }
    let mut parts = Texts(w.vault()).parts(id).unwrap()?.into_iter();
    let (_, text) = parts.next()?;
    parts.next().is_none().then_some(text)
}

fn field<'a>(data: &'a Data, name: &str) -> Option<&'a str> {
    data.get(name).and_then(Data::as_text)
}

fn check(journal: &Journal, pair: &Pair) -> Option<Checked> {
    let origin = journal.origins.get(&pair.reply)?;
    let path = journal.path;
    if origin.prompt != pair.prompt || origin.origin != path.origin() {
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
    let (correction, own) = match own.strip_prefix("Correction, I had it wrong before: ") {
        Some(own) if path == Path::Person => (true, own),
        _ => (false, own.as_str()),
    };
    let stated = statement(own.strip_prefix(path.prompt())?)?;
    if stated != statement(confirming.strip_prefix(path.reply())?)? {
        return None;
    }
    Some(Checked {
        stated,
        correction,
        prompt: pair.prompt.clone(),
        reply: pair.reply.clone(),
        cost: pair.cost,
        origin: origin.origin,
    })
}

struct Journal {
    w: World,
    path: Path,
    pairs: Vec<Pair>,
    origins: BTreeMap<RecordId, OriginBinding>,
    turns: Vec<(RecordId, u64)>,
    imports: Vec<RecordId>,
}

fn cost(prompt: &str, reply: &str) -> u64 {
    tokens((prompt.len() + 1 + reply.len()) as u64)
}

impl Journal {
    fn new(path: Path) -> Self {
        let mut w = World::grading_without_setting();
        w.memory = Some(
            Capturer::new(
                w.vault.as_mut().unwrap(),
                pneuma_decide::shipped().unwrap(),
                HERE,
                Box::new(SeededEntropy::new(path.origin().actor().as_bytes())),
                Box::new(w.clock.clone()),
            )
            .unwrap()
            .with_settings(Settings {
                idle_ms: None,
                person: Some(path.origin().actor().into()),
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
        }
    }

    fn chat(&mut self, id: &str, turns: &[(&str, &str)]) -> Vec<RecordId> {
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

    fn pair(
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

    fn paste(&mut self, text: &str) {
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

    fn displace(&mut self) {
        let noise = ["x".repeat(2020), "y".repeat(2020), "z".repeat(2020)];
        for (i, text) in noise.iter().enumerate() {
            self.chat(&format!("noise-{i}"), &[("Open a blank page.", text)]);
        }
    }

    fn recent(&self) -> BTreeSet<RecordId> {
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

    fn replay(&mut self) {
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

fn eligible(journal: &Journal, slot: Slot<'_>) -> Vec<Checked> {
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

fn unique(candidates: &[Checked]) -> Option<&Checked> {
    let first = candidates.first()?;
    candidates
        .iter()
        .all(|pair| pair.stated == first.stated)
        .then_some(first)
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Answer {
    value: String,
    cites: Vec<RecordId>,
}

impl Answer {
    fn single(pair: &Checked) -> Self {
        Self {
            value: pair.stated.value.clone(),
            cites: vec![pair.prompt.clone(), pair.reply.clone()],
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct Read {
    window: Option<Answer>,
    ordinary: Option<Answer>,
    retained: Option<Answer>,
    independent: Option<Answer>,
    two_eligible_pairs: bool,
}

fn read(person: &Journal, observer: &Journal, question: &str, age: i64) -> Read {
    let mut read = Read::default();
    let Some(slot) = query(question) else {
        return read;
    };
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

fn report(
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

struct Target {
    subject: &'static str,
    predicate: Predicate,
    source: &'static str,
    value: &'static str,
    thin: bool,
}

const TARGETS: [Target; 12] = [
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
const OBSERVATIONS: [(&str, bool, bool); 8] = [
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
    let mut last = 0;
    let mut supported = BTreeSet::from(["Nivra", "Pelru", "Cendar", "Ombrin"]);
    for (age, expected) in AGES.into_iter().zip([4, 5, 6]) {
        person.w.wait(age - last);
        observer.w.wait(age - last);
        last = age;
        if age == 92 {
            person.paste("Ildra has an allergy to Surmin.");
            assert!(person.recent().contains(person.imports.last().unwrap()));
            report(
                &mut observer,
                Some(Origin::Observer),
                "Jalvek uses the device Neral valve.",
                false,
                false,
                true,
            );
            supported.insert("Jalvek");
        }
        if age == 456 {
            report(
                &mut observer,
                Some(Origin::Observer),
                "Tezri keeps the standing instruction grey envelopes.",
                false,
                false,
                true,
            );
            supported.insert("Tezri");
        }
        let grades = person.w.state.records().to_vec();
        let observer_grades = observer.w.state.records().to_vec();
        let prompts = (prompt_grades(&person), prompt_grades(&observer));
        let heads = (head(&person), head(&observer));
        let counts = measure(&person, &observer, age);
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
        assert_eq!((head(&person), head(&observer)), heads);
        assert_eq!(person.w.state.records(), grades.as_slice());
        assert_eq!(observer.w.state.records(), observer_grades.as_slice());
        person.replay();
        observer.replay();
        assert_eq!(measure(&person, &observer, age), counts);
        assert_eq!((prompt_grades(&person), prompt_grades(&observer)), prompts);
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

fn withdraw(journal: &mut Journal, id: &RecordId, is_prompt: bool) {
    let actor = journal.path.origin().actor();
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

fn erase_source(journal: &mut Journal, id: &RecordId) {
    let w = &mut journal.w;
    let why = ErasureReason {
        by: journal.path.origin().actor().into(),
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
