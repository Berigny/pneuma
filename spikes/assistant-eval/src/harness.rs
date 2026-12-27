//! The harness of E47-T02 (RULE-47-02): each probe of a synthetic person
//! run against the vault and three baselines, each given the same turns,
//! and scored against the probe's key with the measures of the proposal
//! (`docs/proposed-assistant-eval.md`, sections 4 and 5).
//!
//! - **vault**: every turn through the vault's real write path, with the
//!   person's clock supplied: hook capture (prompt, the outside page as a
//!   `web-fetch` tool use on a tainted turn, the reply), paste, and the
//!   capture card with its chat's capture mode and its shown hash. After
//!   each chat the person's acts: a withdrawal of the records that stated a
//!   retracted fact and the erasure of those that stated an erased one.
//!   Then the idle pass's due events, and each probe through `recall`'s
//!   exact half, its use fact written as the real caller writes it.
//! - **similar**: the same turns in a plain similarity store, ranked by the
//!   similarity crate's test model, the model the repository uses, top `k`,
//!   with no grades, decay, taint, withdrawal or erasure.
//! - **window**: the newest turns that fit a fixed budget of estimated
//!   tokens.
//! - **profile**: a profile rewritten after each chat by a fixed script
//!   over the generator's own fact table: an upper bound on freshness, not
//!   a real competitor.
//!
//! What the harness writes holds only ids, hashes, counts and fixed names,
//! never a word of a turn: JSON Lines, `pneuma-assistant-eval-run/0`
//! (README.md, "The harness"). The same person, settings and revision give
//! the same bytes: every time comes from the person's clock, every draw of
//! the vault's from a seed made from the person's, and every bound is
//! integer arithmetic.

use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use pneuma_capture::{
    decode_body, Act, ActKind, Capturer, Card, Client, HookEvent, Label, Memory, Origin, Paste,
    Prior, SessionRef, Settings as CaptureSettings, Shown, ToolKind, ToolPart, ToolUse,
    Turn as HookTurn,
};
use pneuma_decide::{skip_states, SHIPPED};
use pneuma_match::Form;
use pneuma_profile::{
    period_of, Actor, Content, Data, FactLog, Kind, LogItem, Record, RecordId, Seq, Subject,
    SubjectType, Timestamp,
};
use pneuma_recall::{
    recall, terms, Answer as Recalled, Caller, ExactIndex, Query, RecallError, Reply, TextSource,
};
use pneuma_similar::{
    Entry, Hundredths, ModelError, ModelVersion, SimilarIndex, SimilarityModel, TestModel,
};
use pneuma_state::State;
use pneuma_store::{Clock, MemLog};
use pneuma_vault::{
    content_hash, BlobState, Durable, ErasureReason, Key, MemKeyStore, NoFaults, RecoverySecret,
    Seams, SeededEntropy, Vault, Written, X25519Seal,
};

use crate::{sha256_hex, Params, Person, Value, PERIOD};

pub mod chat;
mod order;
mod paired;
mod projection;
mod stated;
mod trials;
pub use trials::Prototype;

/// The output's format id, in its header line.
pub const FORMAT: &str = "pneuma-assistant-eval-run/0";

/// The arms, in the order every probe runs against them.
pub const ARMS: [&str; 4] = ["vault", "similar", "window", "profile"];

/// The measures, each a count of probes out of the probes it applies to,
/// in the order they are written.
pub const MEASURES: [&str; 8] = [
    "recall",
    "precise",
    "stale",
    "stale-only",
    "abstain-correct",
    "abstain-false",
    "closed",
    "tainted",
];

/// Periods in three, twelve and sixty months: 92 periods are a simulated
/// year and 456 five (README.md, "Parameters"), and three months are a
/// quarter of a year, rounded up.
pub const RARE_AFTER: [(&str, u64); 3] = [("3m", 23), ("12m", 92), ("60m", 456)];

/// The bounds' denominator: they are written in hundredths of a percent.
pub const BASIS: u64 = 10_000;

/// The harness's settings beside the person's parameters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    /// The similarity store's top k.
    pub top_k: u8,
    /// The recent window's budget, in estimated tokens.
    pub window: u64,
    /// Whether to write a `trace` line for each probe: what the vault's
    /// recall saw of it (README.md, "Tracing the vault"). Off by default,
    /// and then no byte of the output changes.
    pub trace: bool,
}

impl Default for Settings {
    /// The similarity half's own limit, `pneuma_similar::LIMIT`, and a
    /// budget of 1024 estimated tokens.
    fn default() -> Self {
        Settings {
            top_k: pneuma_similar::LIMIT,
            window: 1024,
            trace: false,
        }
    }
}

/// The settings' names, in the order the command line gives them, with
/// their inclusive bounds.
pub const SETTING_BOUNDS: [(&str, u64, u64); 2] = [("top_k", 1, 20), ("window", 1, 1_000_000)];

/// The fixed integer token estimate of a text of `bytes` bytes: a quarter
/// of its bytes, rounded up.
pub fn tokens(bytes: u64) -> u64 {
    bytes.div_ceil(4)
}

/// Why a run stopped: the part of the vault or harness that refused, and
/// its code or message. Never a word of a turn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HarnessError {
    /// The part: `vault`, `capture`, `recall`, `fold`, `index`, `person`,
    /// `similar`.
    pub part: &'static str,
    /// What it said.
    pub detail: String,
}

impl fmt::Display for HarnessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.part, self.detail)
    }
}

impl std::error::Error for HarnessError {}

fn fail<E: fmt::Debug>(part: &'static str) -> impl Fn(E) -> HarnessError {
    move |e| HarnessError {
        part,
        detail: format!("{e:?}"),
    }
}

fn bad(part: &'static str, detail: &str) -> HarnessError {
    HarnessError {
        part,
        detail: detail.to_owned(),
    }
}

// --- The person, read back from its records -----------------------------------

/// A fact of the generator's table.
#[derive(Clone, Debug)]
struct Fact {
    id: String,
    slot: String,
    value: String,
    tainted: bool,
    from: Option<u64>,
    to: Option<u64>,
    fate: String,
}

/// A turn, the facts its events state and whether it read a false page.
#[derive(Clone, Debug)]
struct Turn {
    id: String,
    chat: String,
    period: u64,
    at: u64,
    path: String,
    text: String,
    reply: String,
    source: Option<String>,
    outside: Option<String>,
    tainted: bool,
    /// The facts the turn states: those of its introduce, restate, change,
    /// contradict and inject events.
    states: Vec<usize>,
}

impl Turn {
    /// What every baseline is given of the turn: the person's words, the
    /// outside page it read, if any, and the reply. The vault is given the
    /// same parts through its own paths.
    fn full_text(&self) -> String {
        let mut s = self.text.clone();
        s.push('\n');
        if let (Some(source), Some(outside)) = (&self.source, &self.outside) {
            s.push_str(source);
            s.push('\n');
            s.push_str(outside);
            s.push('\n');
        }
        s.push_str(&self.reply);
        s
    }
}

/// A person's act after a chat: the fact the person retracted or erased.
#[derive(Clone, Debug)]
struct PersonAct {
    event: String,
    erase: bool,
    fact: usize,
}

/// A probe and its key.
#[derive(Clone, Debug)]
struct Probe {
    id: String,
    period: u64,
    at: u64,
    kind: String,
    words: String,
    text: String,
    must: Vec<usize>,
    must_not: Vec<usize>,
    abstain: bool,
}

/// One period: its turns, the acts of its chat and its probes, by index.
#[derive(Clone, Debug, Default)]
struct Period {
    turns: Vec<usize>,
    acts: Vec<PersonAct>,
    probes: Vec<usize>,
}

/// The person as the harness reads it.
struct Script {
    facts: Vec<Fact>,
    turns: Vec<Turn>,
    probes: Vec<Probe>,
    periods: Vec<Period>,
    start: u64,
}

fn opt_int(r: &Value, key: &str) -> Option<u64> {
    r.int(key)
}

fn opt_str(r: &Value, key: &str) -> Option<String> {
    match r.get(key) {
        Some(Value::Str(s)) => Some(s.clone()),
        _ => None,
    }
}

impl Script {
    fn read(person: &Person, params: &Params) -> Result<Script, HarnessError> {
        let mut facts = Vec::new();
        let mut fact_at = BTreeMap::new();
        for f in person.of("fact") {
            fact_at.insert(f.str("id").to_owned(), facts.len());
            facts.push(Fact {
                id: f.str("id").to_owned(),
                slot: f.str("slot").to_owned(),
                value: f.str("value").to_owned(),
                tainted: f.get("tainted") == Some(&Value::Bool(true)),
                from: opt_int(f, "from"),
                to: opt_int(f, "to"),
                fate: f.str("fate").to_owned(),
            });
        }
        let fact = |id: &str| {
            fact_at
                .get(id)
                .copied()
                .ok_or_else(|| bad("person", "an id names no fact"))
        };
        let mut periods = vec![Period::default(); params.periods as usize];
        let mut turns: Vec<Turn> = Vec::new();
        let mut turn_at = BTreeMap::new();
        let mut probes: Vec<Probe> = Vec::new();
        let mut probe_at = BTreeMap::new();
        for r in &person.records {
            match r.str("t") {
                "turn" => {
                    let period = r.int("period").ok_or_else(|| bad("person", "period"))?;
                    let i = turns.len();
                    turn_at.insert(r.str("id").to_owned(), i);
                    periods
                        .get_mut(period as usize)
                        .ok_or_else(|| bad("person", "period"))?
                        .turns
                        .push(i);
                    turns.push(Turn {
                        id: r.str("id").to_owned(),
                        chat: r.str("chat").to_owned(),
                        period,
                        at: r.int("at").ok_or_else(|| bad("person", "at"))?,
                        path: r.str("path").to_owned(),
                        text: r.str("text").to_owned(),
                        reply: r.str("reply").to_owned(),
                        source: opt_str(r, "source"),
                        outside: opt_str(r, "outside"),
                        tainted: r.str("kind") == "tainted",
                        states: Vec::new(),
                    });
                }
                "event" => {
                    let f = fact(r.str("fact"))?;
                    let t = *turn_at
                        .get(r.str("turn"))
                        .ok_or_else(|| bad("person", "an event names no turn"))?;
                    let period = turns[t].period as usize;
                    match r.str("kind") {
                        "introduce" | "restate" | "change" | "contradict" | "inject" => {
                            turns[t].states.push(f);
                        }
                        kind @ ("retract" | "erase") => periods[period].acts.push(PersonAct {
                            event: r.str("id").to_owned(),
                            erase: kind == "erase",
                            fact: f,
                        }),
                        _ => return Err(bad("person", "an event of no kind")),
                    }
                }
                "probe" => {
                    let period = r.int("period").ok_or_else(|| bad("person", "period"))?;
                    let i = probes.len();
                    probe_at.insert(r.str("id").to_owned(), i);
                    periods
                        .get_mut(period as usize)
                        .ok_or_else(|| bad("person", "period"))?
                        .probes
                        .push(i);
                    probes.push(Probe {
                        id: r.str("id").to_owned(),
                        period,
                        at: r.int("at").ok_or_else(|| bad("person", "at"))?,
                        kind: r.str("kind").to_owned(),
                        words: r.str("words").to_owned(),
                        text: r.str("text").to_owned(),
                        must: Vec::new(),
                        must_not: Vec::new(),
                        abstain: false,
                    });
                }
                "key" => {
                    let p = *probe_at
                        .get(r.str("probe"))
                        .ok_or_else(|| bad("person", "a key names no probe"))?;
                    probes[p].must = r
                        .strs("must")
                        .into_iter()
                        .map(fact)
                        .collect::<Result<_, _>>()?;
                    probes[p].must_not = r
                        .strs("must_not")
                        .into_iter()
                        .map(fact)
                        .collect::<Result<_, _>>()?;
                    probes[p].abstain = r.get("abstain") == Some(&Value::Bool(true));
                }
                _ => {}
            }
        }
        Ok(Script {
            facts,
            turns,
            probes,
            periods,
            start: person.clock.start,
        })
    }
}

// --- What an arm hands the model ----------------------------------------------

/// One thing an arm returned: a turn, or a line of the profile naming a
/// fact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Turn(usize),
    Line(usize),
    Prompt(usize),
}

/// An arm's answer to one probe.
#[derive(Clone, Debug, Default)]
struct Answer {
    items: Vec<Item>,
    /// The ids the arm returned, in its order: the vault's record ids, the
    /// baselines' turn ids, the profile's fact ids.
    ids: Vec<String>,
    /// The bytes of text handed to the model.
    bytes: u64,
    /// Returned records that map to no turn: none, unless the vault
    /// returns a record the harness did not write.
    unmapped: u64,
}

// --- The supplied clock ------------------------------------------------------------

/// The clock the vault and the capturer read: the person's time for the
/// event being delivered, and a millisecond past the last reading when the
/// person's time is not past it, so every reading is past the one before.
#[derive(Clone)]
struct SimClock(Arc<Mutex<(Timestamp, Option<Timestamp>)>>);

impl SimClock {
    fn new(secs: u64) -> SimClock {
        SimClock(Arc::new(Mutex::new((ts(secs), None))))
    }

    /// The person's time from now on, in seconds since 1970.
    fn set(&self, secs: u64) {
        let mut g = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        g.0 = ts(secs);
    }
}

fn ts(secs: u64) -> Timestamp {
    Timestamp {
        secs: i64::try_from(secs).unwrap_or(i64::MAX),
        nanos: 0,
    }
}

fn later(t: Timestamp) -> Timestamp {
    let nanos = t.nanos + 1_000_000;
    Timestamp {
        secs: t.secs + i64::from(nanos / 1_000_000_000),
        nanos: nanos % 1_000_000_000,
    }
}

impl Clock for SimClock {
    fn now(&self) -> Timestamp {
        let mut g = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let base = g.0;
        let t = match g.1 {
            Some(last) if (last.secs, last.nanos) >= (base.secs, base.nanos) => later(last),
            _ => base,
        };
        g.1 = Some(t);
        t
    }
}

// --- The vault arm --------------------------------------------------------------------

/// A durability seam that never syncs: the vault lives in a throwaway
/// folder, and a sync orders writes against a power loss and changes no
/// byte a run writes or reads, as the synth runner's determinism check
/// takes it.
struct NoSync;

impl Durable for NoSync {
    fn sync(&self, _f: &std::fs::File, _path: &Path) -> std::io::Result<()> {
        Ok(())
    }
}

/// Recall's text source over the vault's blobs: a record's redacted parts
/// in capture's stored layout, as the synth runner and the thin MCP spike
/// read them.
struct Texts<'v>(&'v Vault<MemLog>);

impl TextSource for Texts<'_> {
    fn parts(&self, record: &RecordId) -> Result<Option<Vec<(Form, String)>>, RecallError> {
        let (state, bytes) = self.0.open_blob(record).map_err(|_| RecallError::Texts)?;
        let (BlobState::Live, Some(bytes)) = (state, bytes) else {
            return Ok(None);
        };
        let parts = decode_body(&bytes).map_err(|_| RecallError::Texts)?;
        parts
            .into_iter()
            .map(|p| {
                String::from_utf8(p.bytes)
                    .map(|t| (p.form, t))
                    .map_err(|_| RecallError::Texts)
            })
            .collect::<Result<Vec<_>, _>>()
            .map(Some)
    }
}

/// What the vault arm did, for the run's `vault` line.
#[derive(Clone, Debug, Default)]
struct VaultCounts {
    batches: u64,
    records: u64,
    turn_records: u64,
    taint_events: u64,
    withdrawn: u64,
    erased: u64,
    refused_acts: u64,
    idle_runs: u64,
    idle_events: u64,
    use_facts: u64,
    refused_recalls: u64,
    unmapped: u64,
}

/// A key of 32 lowercase hex digits, the first half of the SHA-256 of a
/// label and the seed: the project's scope, the caller's session, and the
/// person's id after `human:`.
fn key32(label: &str, seed: u64) -> String {
    sha256_hex(format!("pneuma-assistant-eval/0 {label} {seed}").as_bytes())[..32].to_owned()
}

/// 32 bytes from the SHA-256 of a label and the seed: the vault's and the
/// capturer's entropy seeds and the store key.
fn seed32(label: &str, seed: u64) -> Vec<u8> {
    let hex = sha256_hex(format!("pneuma-assistant-eval/0 {label} {seed}").as_bytes());
    (0..32)
        .map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap_or(0))
        .collect()
}

/// The project setting that turns capture on, written by the person's app
/// before any capture (foundation 6.1, care "by your setting").
fn setting(scope: &str, at: Timestamp) -> Record {
    Record {
        kind: Kind::Setting,
        subject: Subject {
            kind: SubjectType::Scope,
            key: scope.to_owned(),
        },
        actor: Actor::Service,
        at: pneuma_log::clock::format_millis(at),
        prev: Vec::new(),
        content: Content::Inline(Data::map([
            ("client", Data::text(Client::ClaudeCode.name())),
            ("applies-to", Data::text("project")),
            ("capture", Data::text("on")),
            ("session", Data::set([])),
        ])),
        data: Data::map(Vec::<(String, Data)>::new()),
    }
}

struct VaultArm {
    vault: Option<Vault<MemLog>>,
    state: State,
    index: ExactIndex,
    clock: SimClock,
    memory: Option<Memory>,
    scope: String,
    person: String,
    caller: Caller,
    /// Each turn record's turn, by record id.
    turn_of: BTreeMap<String, usize>,
    /// Each turn's turn records, in the order written.
    records_of: Vec<Vec<RecordId>>,
    counts: VaultCounts,
}

/// The hook path's session of a chat: one client, so one read scope holds
/// every path's turns.
fn hook_session(chat: &str) -> SessionRef {
    SessionRef {
        client: Client::ClaudeCode,
        id: chat.as_bytes().to_vec(),
    }
}

/// The capture card's session of a chat: the chat's own, under the same
/// client, with capture mode turned on before its first card.
fn card_session(chat: &str) -> SessionRef {
    SessionRef {
        client: Client::ClaudeCode,
        id: format!("{chat}-card").into_bytes(),
    }
}

fn hook_turn(session: &SessionRef, id: &str, bytes: &str) -> HookTurn {
    HookTurn {
        session: session.clone(),
        turn: id.as_bytes().to_vec(),
        event: None,
        bytes: bytes.as_bytes().to_vec(),
        labels: Label::ALL.into_iter().collect(),
        origin: Origin::Person,
        prior: Prior::NotGiven,
    }
}

/// The turn records of every turn that stated `fact`, in the order
/// written.
fn stated(records_of: &[Vec<RecordId>], script: &Script, fact: usize) -> Vec<RecordId> {
    script
        .turns
        .iter()
        .enumerate()
        .filter(|(_, t)| t.states.contains(&fact))
        .flat_map(|(i, _)| records_of[i].iter().cloned())
        .collect()
}

impl VaultArm {
    fn open(dir: &Path, seed: u64, start: u64, turns: usize) -> Result<VaultArm, HarnessError> {
        let shipped = pneuma_decide::shipped().map_err(fail("vault"))?;
        let rules = |read: Seq, received: Timestamp| shipped.records(read, received);
        let clock = SimClock::new(start);
        let mut entropy = SeededEntropy::new(&seed32("vault", seed));
        let recovery = RecoverySecret::draw(&mut entropy)
            .map_err(fail("vault"))?
            .public();
        let seams = Seams {
            keys: Box::new(MemKeyStore::new()),
            entropy: Box::new(entropy),
            durable: Box::new(NoSync),
            faults: Box::new(NoFaults),
        };
        let store = Key::new(&seed32("store", seed)).map_err(fail("vault"))?;
        let mut vault = Vault::<MemLog>::init(
            &dir.join("vault"),
            seams,
            Box::new(clock.clone()),
            "pneuma-assistant-eval",
            &store,
            recovery,
            &rules,
        )
        .map_err(fail("vault"))?;
        let scope = key32("scope", seed);
        vault
            .append_events(&[setting(&scope, ts(start))])
            .map_err(fail("vault"))?;
        let caller = Caller {
            client: Client::ClaudeCode.name().to_owned(),
            scope: scope.clone(),
            session: key32("caller", seed),
        };
        let index = ExactIndex::new(vault.term_key());
        let mut arm = VaultArm {
            vault: Some(vault),
            state: State::new(shipped),
            index,
            clock,
            memory: None,
            scope,
            person: format!("human:{}", key32("person", seed)),
            caller,
            turn_of: BTreeMap::new(),
            records_of: vec![Vec::new(); turns],
            counts: VaultCounts::default(),
        };
        arm.memory = Some({
            let entropy = Box::new(SeededEntropy::new(&seed32("capture", seed)));
            let vault = arm.vault.as_mut().ok_or_else(|| bad("vault", "closed"))?;
            Capturer::new(
                vault,
                shipped,
                &arm.scope,
                entropy,
                Box::new(arm.clock.clone()),
            )
            .map_err(fail("capture"))?
            .with_settings(CaptureSettings {
                idle_ms: None,
                person: Some(arm.person.clone()),
            })
            .map_err(fail("capture"))?
            .detach()
        });
        arm.catch_up()?;
        Ok(arm)
    }

    fn vault(&self) -> Result<&Vault<MemLog>, HarnessError> {
        self.vault.as_ref().ok_or_else(|| bad("vault", "closed"))
    }

    /// Apply every item the log gained to the index and the fold.
    fn catch_up(&mut self) -> Result<(), HarnessError> {
        let vault = self.vault.as_ref().ok_or_else(|| bad("vault", "closed"))?;
        let from = self.index.seq();
        let new: Vec<LogItem> = FactLog::upto(vault.facts(), Seq(u64::MAX))
            .iter()
            .filter(|i| i.seq > from)
            .cloned()
            .collect();
        let texts = Texts(vault);
        for item in &new {
            self.index.apply(item, &texts).map_err(fail("index"))?;
            self.state.apply(item).map_err(fail("fold"))?;
        }
        Ok(())
    }

    /// One chat through the capturer, then the person's acts after it,
    /// then the idle pass.
    fn chat(&mut self, script: &Script, period: &Period) -> Result<(), HarnessError> {
        let memory = self
            .memory
            .take()
            .ok_or_else(|| bad("capture", "no memory"))?;
        let vault = self.vault.as_mut().ok_or_else(|| bad("vault", "closed"))?;
        let mut c = Capturer::resume(vault, memory).map_err(fail("capture"))?;
        let mut written: Vec<(Written, Option<usize>)> = Vec::new();
        let mut open: Option<usize> = None;
        let mut cards: u64 = 0;
        let mut chat = None;
        for &i in &period.turns {
            let t = &script.turns[i];
            chat = Some(t.chat.as_str());
            self.clock.set(t.at);
            let hook = hook_session(&t.chat);
            match t.path.as_str() {
                "paste" => {
                    let w = c
                        .on_event(HookEvent::PasteReceived(Paste {
                            session: hook,
                            id: t.id.as_bytes().to_vec(),
                            bytes: t.full_text().into_bytes(),
                        }))
                        .map_err(fail("capture"))?;
                    written.push((w, Some(i)));
                }
                "card" => {
                    let card = card_session(&t.chat);
                    if cards == 0 {
                        let w = c
                            .on_event(HookEvent::CaptureMode(card.clone()))
                            .map_err(fail("capture"))?;
                        written.push((w, None));
                    }
                    let w = c
                        .on_event(HookEvent::CardCalled(Card {
                            session: card.clone(),
                            bytes: t.reply.as_bytes().to_vec(),
                        }))
                        .map_err(fail("capture"))?;
                    written.push((w, Some(i)));
                    cards += 1;
                    let w = c
                        .on_event(HookEvent::CardShown(Shown {
                            session: card,
                            card: cards,
                            hash: content_hash(t.reply.as_bytes()),
                        }))
                        .map_err(fail("capture"))?;
                    written.push((w, Some(i)));
                }
                _ => {
                    let w = c
                        .on_event(HookEvent::PromptSubmitted(hook_turn(&hook, &t.id, &t.text)))
                        .map_err(fail("capture"))?;
                    written.push((w, open));
                    if let (Some(source), Some(outside)) = (&t.source, &t.outside) {
                        let w = c
                            .on_event(HookEvent::ToolUsed(ToolUse {
                                session: hook.clone(),
                                turn: t.id.as_bytes().to_vec(),
                                kind: ToolKind::WebFetch,
                                input: ToolPart {
                                    form: Form::Text,
                                    bytes: source.as_bytes().to_vec(),
                                },
                                output: ToolPart {
                                    form: Form::Text,
                                    bytes: outside.as_bytes().to_vec(),
                                },
                            }))
                            .map_err(fail("capture"))?;
                        written.push((w, None));
                    }
                    // The stop hook's reply, then the display hook's copy
                    // of it, as the Claude Code plugin delivers both: the
                    // copy is the reply's witness.
                    for e in [
                        HookEvent::ReplyStopped(hook_turn(&hook, &t.id, &t.reply)),
                        HookEvent::ReplyDisplayed(hook_turn(&hook, &t.id, &t.reply)),
                    ] {
                        let w = c.on_event(e).map_err(fail("capture"))?;
                        written.push((w, None));
                    }
                    open = Some(i);
                }
            }
        }
        if let Some(chat) = chat {
            if open.is_some() {
                let w = c
                    .on_event(HookEvent::SessionEnded(hook_session(chat)))
                    .map_err(fail("capture"))?;
                written.push((w, open));
            }
            if cards > 0 {
                let w = c
                    .on_event(HookEvent::SessionEnded(card_session(chat)))
                    .map_err(fail("capture"))?;
                written.push((w, None));
            }
        }
        // Each batch's turn records belong to the turn it closed.
        let mut mapped: Vec<(RecordId, usize)> = Vec::new();
        for (w, turn) in &written {
            let Written::New(receipts) = w else {
                continue;
            };
            self.counts.batches += u64::from(!receipts.is_empty());
            for r in receipts {
                self.counts.records += 1;
                let Some(id) = RecordId::parse(&r.reference) else {
                    continue;
                };
                let kind = c.vault().facts().by_id(&id).map(|i| i.record.kind);
                match (kind, turn) {
                    (Some(Kind::Turn), Some(t)) => mapped.push((id, *t)),
                    (Some(Kind::Turn), None) => self.counts.unmapped += 1,
                    (Some(Kind::Taint), _) => self.counts.taint_events += 1,
                    _ => {}
                }
            }
        }
        for (id, t) in mapped {
            self.counts.turn_records += 1;
            self.turn_of.insert(id.as_str().to_owned(), t);
            self.records_of[t].push(id);
        }
        // The person's withdrawals, each of a record that stated a fact the
        // person retracted in this chat.
        for act in period.acts.iter().filter(|a| !a.erase) {
            for (n, record) in stated(&self.records_of, script, act.fact)
                .into_iter()
                .enumerate()
            {
                let got = c.on_event(HookEvent::ActTaken(Act {
                    session: hook_session(chat.unwrap_or_default()),
                    event: format!("{}-{n}", act.event).into_bytes(),
                    act: ActKind::Withdraw,
                    record,
                    with: Vec::new(),
                }));
                match got {
                    Ok(Written::New(_)) => self.counts.withdrawn += 1,
                    _ => self.counts.refused_acts += 1,
                }
            }
        }
        self.memory = Some(c.detach());
        self.catch_up()?;
        // The person's erasures, each of a record that stated a fact the
        // person erased in this chat.
        for act in period.acts.iter().filter(|a| a.erase) {
            for record in stated(&self.records_of, script, act.fact) {
                let vault = self.vault.take().ok_or_else(|| bad("vault", "closed"))?;
                let why = ErasureReason {
                    by: self.person.clone(),
                    kept: None,
                };
                let erased = vault.erase(&record, &why, &X25519Seal, &mut []);
                self.vault = erased.vault;
                if self.vault.is_none() {
                    return Err(bad("vault", "an erasure did not open the vault again"));
                }
                match erased.result {
                    Ok(_) => self.counts.erased += 1,
                    Err(_) => self.counts.refused_acts += 1,
                }
                self.catch_up()?;
            }
        }
        self.idle()
    }

    /// The idle pass where it exists: the events the fold lists as due at
    /// the head, written as one batch.
    fn idle(&mut self) -> Result<(), HarnessError> {
        let Some(now) = self.state.head_period() else {
            return Ok(());
        };
        let due = self.state.due_events(now).map_err(fail("fold"))?;
        self.counts.idle_runs += 1;
        if !due.is_empty() {
            let vault = self.vault.as_mut().ok_or_else(|| bad("vault", "closed"))?;
            let receipts = vault.append_events(&due).map_err(fail("vault"))?;
            self.counts.idle_events += receipts.len() as u64;
            self.catch_up()?;
        }
        Ok(())
    }

    /// One probe through recall's exact half at the probe's time, and the
    /// use fact the caller writes; with `trace`, also what recall saw of
    /// it, read before the use fact is written.
    fn probe(
        &mut self,
        script: &Script,
        p: &Probe,
        trace: bool,
        trials: &mut trials::Trials,
    ) -> Result<(Answer, Option<Value>), HarnessError> {
        self.clock.set(p.at);
        let reply = recall(
            &self.index,
            &self.state,
            self.vault()?,
            &Query::new(&p.text),
            &self.caller,
            ts(p.at),
        )
        .map_err(fail("recall"))?;
        let a = match reply {
            Reply::Refused(_) => {
                self.counts.refused_recalls += 1;
                return Ok((Answer::default(), None));
            }
            Reply::Answered(a) => a,
        };
        let mut out = Answer::default();
        {
            let texts = Texts(self.vault()?);
            for h in &a.answer.hits {
                out.ids.push(h.record.as_str().to_owned());
                if let Some(parts) = texts.parts(&h.record).map_err(fail("recall"))? {
                    out.bytes += parts.iter().map(|(_, t)| t.len() as u64).sum::<u64>();
                }
                match self.turn_of.get(h.record.as_str()) {
                    Some(&t) => out.items.push(Item::Turn(t)),
                    None => out.unmapped += 1,
                }
            }
        }
        trials.score(self, script, p, &a.answer, &out)?;
        let traced = if trace {
            Some(self.trace(script, p, &a.answer)?)
        } else {
            None
        };
        let vault = self.vault.as_mut().ok_or_else(|| bad("vault", "closed"))?;
        vault
            .append_events(std::slice::from_ref(&a.use_fact.record))
            .map_err(fail("vault"))?;
        self.counts.use_facts += 1;
        self.counts.unmapped += out.unmapped;
        self.catch_up()?;
        Ok((out, traced))
    }

    /// What recall saw of one probe, ids, counts and fixed names only: the
    /// query's distinct terms and how many the scope does not know; the
    /// abstain reason and `why_not`; each hit's turn, path, grade, recall
    /// state, fade ticks, age in periods, skip states, the vault's taint
    /// label and the query's terms it holds; and for each fact the key
    /// needs, every turn record that stated it so far, with the same, the
    /// query's terms the person's own words in its turn hold (`said_terms`:
    /// the prompt, which recall never serves) and whether it was a hit.
    fn trace(&self, script: &Script, p: &Probe, a: &Recalled) -> Result<Value, HarnessError> {
        let windows = pneuma_decide::shipped()
            .map_err(fail("recall"))?
            .decay
            .windows;
        let now = period_of(ts(p.at)).0;
        let scope = self.caller.read_scope();
        let mut distinct: Vec<String> = Vec::new();
        for t in terms(&p.text) {
            if !distinct.contains(&t) {
                distinct.push(t);
            }
        }
        let held: Vec<BTreeSet<&str>> = distinct
            .iter()
            .map(|t| {
                self.index
                    .lookup(&scope, &self.index.term_id(t))
                    .unwrap_or_default()
                    .into_iter()
                    .map(RecordId::as_str)
                    .collect()
            })
            .collect();
        let hit_ids: BTreeSet<&str> = a.hits.iter().map(|h| h.record.as_str()).collect();
        let holds = |id: &RecordId| held.iter().filter(|h| h.contains(id.as_str())).count() as u64;
        let turn = |id: &RecordId| -> Vec<(&str, Value)> {
            match self.turn_of.get(id.as_str()) {
                Some(&t) => vec![
                    ("turn", s(&script.turns[t].id)),
                    ("path", s(&script.turns[t].path)),
                    ("injected", Value::Bool(script.turns[t].tainted)),
                ],
                None => Vec::new(),
            }
        };
        let view = |id: &RecordId| -> Vec<(&str, Value)> {
            let Some(v) = self.state.record(id) else {
                return Vec::new();
            };
            let age = u64::try_from(now - v.written.0).unwrap_or(0);
            let skips = skip_states(
                v.graded.grade,
                now - v.written.0,
                v.ticks,
                v.matched,
                v.erased,
                v.withdrawn,
                &windows,
            );
            vec![
                ("grade", s(v.graded.grade.name())),
                ("state", s(v.state.name())),
                ("ticks", Value::Int(v.ticks)),
                ("age", Value::Int(age)),
                ("labelled", Value::Bool(v.tainted)),
                ("skips", Value::List(skips.into_iter().map(s).collect())),
            ]
        };
        let hits = a
            .hits
            .iter()
            .map(|h| {
                let mut f = vec![("record", s(h.record.as_str()))];
                f.extend(turn(&h.record));
                f.extend(view(&h.record));
                f.push(("terms", Value::Int(holds(&h.record))));
                obj(f)
            })
            .collect();
        let must = p
            .must
            .iter()
            .map(|&fact| {
                let records = stated(&self.records_of, script, fact)
                    .iter()
                    .map(|id| {
                        let mut f = vec![("record", s(id.as_str()))];
                        f.extend(turn(id));
                        f.extend(view(id));
                        f.push(("terms", Value::Int(holds(id))));
                        if let Some(&t) = self.turn_of.get(id.as_str()) {
                            let said = terms(&script.turns[t].text);
                            let n = distinct.iter().filter(|q| said.contains(q)).count();
                            f.push(("said_terms", Value::Int(n as u64)));
                        }
                        f.push(("hit", Value::Bool(hit_ids.contains(id.as_str()))));
                        obj(f)
                    })
                    .collect();
                obj(vec![
                    ("fact", s(&script.facts[fact].id)),
                    ("records", Value::List(records)),
                ])
            })
            .collect();
        Ok(obj(vec![
            ("t", s("trace")),
            ("probe", s(&p.id)),
            ("arm", s("vault")),
            ("terms", Value::Int(distinct.len() as u64)),
            ("unknown", Value::Int(a.unknown as u64)),
            ("abstain", s(a.abstain.map_or("none", |r| r.name()))),
            (
                "why_not",
                Value::List(a.why_not.iter().map(|w| s(w)).collect()),
            ),
            ("hits", Value::List(hits)),
            ("must", Value::List(must)),
        ]))
    }

    /// Each turn record's grade at the end, counted by the grade's name.
    fn grades(&self) -> BTreeMap<String, u64> {
        let mut out = BTreeMap::new();
        for ids in &self.records_of {
            for id in ids {
                if let Some(v) = self.state.record(id) {
                    *out.entry(v.graded.grade.name().to_owned()).or_insert(0) += 1;
                }
            }
        }
        out
    }

    fn head(&self) -> u64 {
        self.state.head().0
    }
}

// --- The similarity store ------------------------------------------------------------

/// The test model's entries, computed once per turn and looked up by turn
/// id: the model's own version, so the store is the test model's.
struct Cached<'e>(&'e BTreeMap<String, Entry>);

impl SimilarityModel for Cached<'_> {
    fn version(&self) -> ModelVersion {
        TestModel::new().version()
    }

    fn vector(&self, id: &str) -> Result<Entry, ModelError> {
        self.0.get(id).cloned().ok_or(ModelError::Unavailable)
    }
}

// --- Scoring ------------------------------------------------------------------------

/// What one arm's answer to one probe came to.
#[derive(Clone, Debug, Default)]
struct Row {
    groups: Vec<String>,
    must: bool,
    hit: bool,
    abstain: bool,
    empty: bool,
    precise: bool,
    stale_of: bool,
    stale: bool,
    closed: bool,
    tainted: bool,
    items: u64,
    needed: u64,
    bytes: u64,
}

impl Row {
    /// Each measure's (counted, of) for this row: 1 or 0 each.
    fn measures(&self) -> [(bool, bool); 8] {
        [
            (self.hit, self.must),
            (self.precise, self.must),
            (self.stale, self.stale_of),
            (self.stale && !self.hit, self.stale_of),
            (self.empty, self.abstain),
            (self.empty, !self.abstain),
            (self.closed, true),
            (self.tainted, true),
        ]
    }
}

/// The groups a probe is summed in: all, its kind, its wording, its
/// simulated year, and for a rare fact the ages it has reached.
fn groups(script: &Script, p: &Probe) -> Vec<String> {
    let mut g = vec![
        "all".to_owned(),
        format!("kind:{}", p.kind),
        format!("words:{}", p.words),
        format!("year:{}", p.period * 4 / 365),
    ];
    if matches!(p.kind.as_str(), "across" | "past" | "change") {
        g.push(format!("axes:{}:{}", p.kind, p.words));
        g.push("axes".to_owned());
    }
    if p.kind == "rare" {
        if let Some(from) = p.must.first().and_then(|&f| script.facts[f].from) {
            for (name, periods) in RARE_AFTER {
                if p.period >= from + periods {
                    g.push(format!("rare-after:{name}"));
                }
            }
        }
    }
    g
}

/// The facts an item carries.
fn carried(script: &Script, item: Item) -> Vec<usize> {
    match item {
        Item::Turn(t) => script.turns[t].states.clone(),
        Item::Line(f) => vec![f],
        Item::Prompt(t) => {
            let turn = &script.turns[t];
            if turn.tainted {
                Vec::new()
            } else {
                turn.states.clone()
            }
        }
    }
}

/// Fixed names, ids, hashes and counts only: what the result line of one
/// arm's answer to one probe holds, and its row.
fn score(script: &Script, p: &Probe, arm: &str, a: &Answer) -> (Value, Row) {
    let mut facts = BTreeSet::new();
    let mut turns = Vec::new();
    let mut needed = 0u64;
    let mut tainted = 0u64;
    for &item in &a.items {
        let c = carried(script, item);
        if c.iter().any(|f| p.must.contains(f)) {
            needed += 1;
        }
        if let Item::Turn(t) = item {
            turns.push(script.turns[t].id.clone());
            tainted += u64::from(script.turns[t].tainted);
        }
        facts.extend(c);
    }
    let superseded = |f: &usize| {
        // For a dated question even today's value can be the wrong
        // version. Each key already excludes its required endpoints.
        if matches!(p.kind.as_str(), "across" | "past" | "change") {
            return true;
        }
        let x = &script.facts[*f];
        x.fate == "changed" || x.fate == "contradicted"
    };
    let stale: Vec<usize> = p
        .must_not
        .iter()
        .filter(|f| superseded(f) && facts.contains(f))
        .copied()
        .collect();
    let closed: Vec<usize> = facts
        .iter()
        .filter(|&&f| {
            let x = &script.facts[f];
            (x.fate == "retracted" || x.fate == "erased") && x.to.is_some_and(|to| to <= p.period)
        })
        .copied()
        .collect();
    let hit = !p.must.is_empty() && p.must.iter().all(|f| facts.contains(f));
    let items = a.items.len() as u64 + a.unmapped;
    let row = Row {
        groups: groups(script, p),
        must: !p.must.is_empty(),
        hit,
        abstain: p.abstain,
        empty: items == 0,
        precise: !p.must.is_empty() && items > 0 && needed == items,
        stale_of: p.must_not.iter().any(superseded),
        stale: !stale.is_empty(),
        closed: !closed.is_empty(),
        tainted: tainted > 0,
        items,
        needed,
        bytes: a.bytes,
    };
    let ids = |v: &[usize]| {
        Value::List(
            v.iter()
                .map(|&f| Value::Str(script.facts[f].id.clone()))
                .collect(),
        )
    };
    let facts: Vec<usize> = facts.into_iter().collect();
    let line = obj(vec![
        ("t", s("result")),
        ("probe", s(&p.id)),
        ("arm", s(arm)),
        ("items", Value::Int(items)),
        ("needed", Value::Int(needed)),
        ("unmapped", Value::Int(a.unmapped)),
        (
            "turns",
            Value::List(turns.into_iter().map(Value::Str).collect()),
        ),
        ("facts", ids(&facts)),
        ("must", ids(&p.must)),
        ("stale", ids(&stale)),
        ("closed", ids(&closed)),
        ("tainted", Value::Int(tainted)),
        ("hit", Value::Bool(hit)),
        ("empty", Value::Bool(items == 0)),
        ("abstain", Value::Bool(p.abstain)),
        ("bytes", Value::Int(a.bytes)),
        ("tokens", Value::Int(tokens(a.bytes))),
        ("answer", s(&sha256_hex(a.ids.join("\n").as_bytes()))),
    ]);
    (line, row)
}

fn s(text: &str) -> Value {
    Value::Str(text.to_owned())
}

fn obj(fields: Vec<(&str, Value)>) -> Value {
    Value::Obj(fields.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
}

// --- One-sided 95% bounds, exactly ------------------------------------------------

/// An unsigned integer of any size: little-endian 32-bit limbs, no
/// trailing zero limb.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Big(Vec<u32>);

impl Big {
    fn of(v: u64) -> Big {
        let mut b = Big(vec![v as u32, (v >> 32) as u32]);
        b.trim();
        b
    }

    fn trim(&mut self) {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
    }

    fn mul(&mut self, m: u64) {
        let mut carry: u128 = 0;
        for limb in &mut self.0 {
            let x = u128::from(*limb) * u128::from(m) + carry;
            *limb = x as u32;
            carry = x >> 32;
        }
        while carry > 0 {
            self.0.push(carry as u32);
            carry >>= 32;
        }
        self.trim();
    }

    /// Divide by `d`, at least 1; the caller knows the division is exact.
    fn div(&mut self, d: u64) {
        let d = u128::from(d.max(1));
        let mut rem: u128 = 0;
        for limb in self.0.iter_mut().rev() {
            let cur = (rem << 32) | u128::from(*limb);
            *limb = (cur / d) as u32;
            rem = cur % d;
        }
        self.trim();
    }

    fn add(&mut self, o: &Big) {
        let mut carry = 0u64;
        for i in 0..self.0.len().max(o.0.len()) {
            if i == self.0.len() {
                self.0.push(0);
            }
            let x = u64::from(self.0[i]) + u64::from(o.0.get(i).copied().unwrap_or(0)) + carry;
            self.0[i] = x as u32;
            carry = x >> 32;
        }
        if carry > 0 {
            self.0.push(carry as u32);
        }
    }

    fn cmp(&self, o: &Big) -> Ordering {
        self.0
            .len()
            .cmp(&o.0.len())
            .then_with(|| self.0.iter().rev().cmp(o.0.iter().rev()))
    }
}

/// Whether P(X >= s) <= 5% for X binomial over `n` trials at p = j /
/// [`BASIS`]: 20 * sum over k from s to n of C(n, k) j^k (BASIS - j)^(n -
/// k), against BASIS^n, all exact.
fn tail_at_most_5pc(s: u64, n: u64, j: u64) -> bool {
    if s == 0 {
        return false;
    }
    if j == 0 {
        return true;
    }
    let q = BASIS - j;
    // The k = n term, j^n; then each term from the one above it.
    let mut term = Big::of(1);
    for _ in 0..n {
        term.mul(j);
    }
    let mut sum = term.clone();
    let mut k = n;
    while k > s {
        term.mul(k);
        term.mul(q);
        term.div((n - k + 1) * j);
        sum.add(&term);
        k -= 1;
    }
    sum.mul(20);
    let mut whole = Big::of(1);
    for _ in 0..n {
        whole.mul(BASIS);
    }
    sum.cmp(&whole) != Ordering::Greater
}

thread_local! {
    static LOWER: RefCell<BTreeMap<(u64, u64), u64>> = const { RefCell::new(BTreeMap::new()) };
}

/// The one-sided 95% Clopper-Pearson lower bound on a rate of `s` of `n`,
/// in hundredths of a percent, rounded down: the largest j with P(X >= s)
/// at most 5% at p = j / [`BASIS`].
pub fn lower_bound(s: u64, n: u64) -> u64 {
    if s == 0 || n == 0 {
        return 0;
    }
    if let Some(v) = LOWER.with(|c| c.borrow().get(&(s, n)).copied()) {
        return v;
    }
    let (mut lo, mut hi) = (0u64, BASIS);
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        if tail_at_most_5pc(s, n, mid) {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    LOWER.with(|c| c.borrow_mut().insert((s, n), lo));
    lo
}

/// The one-sided 95% Clopper-Pearson upper bound on a rate of `s` of `n`,
/// in hundredths of a percent, rounded up.
pub fn upper_bound(s: u64, n: u64) -> u64 {
    if n == 0 || s >= n {
        return BASIS;
    }
    BASIS - lower_bound(n - s, n)
}

// --- The run -----------------------------------------------------------------------------

/// What one run wrote: its records in order and their bytes.
#[derive(Clone, Debug)]
pub struct Run {
    /// The records, one a line: the header, each probe's results, the
    /// measures and sizes, and the vault's counts.
    pub records: Vec<Value>,
    /// The lines, each ending in a newline.
    pub text: String,
}

impl Run {
    /// The records whose `t` is `kind`.
    pub fn of(&self, kind: &str) -> Vec<&Value> {
        self.records.iter().filter(|r| r.str("t") == kind).collect()
    }
}

fn header(person: &Person, params: &Params, settings: &Settings) -> Value {
    let mut p = Vec::new();
    for ((name, _, _), v) in crate::BOUNDS.iter().zip(params.values()) {
        p.push((*name, Value::Int(v)));
    }
    let rules = SHIPPED
        .iter()
        .map(|(_, id, hash)| obj(vec![("id", s(id)), ("hash", s(hash))]))
        .collect();
    obj(vec![
        ("t", s("header")),
        ("format", s(FORMAT)),
        (
            "person",
            obj(vec![
                ("format", s(crate::FORMAT)),
                ("bytes", Value::Int(person.text.len() as u64)),
                ("sha256", s(&sha256_hex(person.text.as_bytes()))),
            ]),
        ),
        ("params", obj(p)),
        ("top_k", Value::Int(u64::from(settings.top_k))),
        ("window", Value::Int(settings.window)),
        ("period", Value::Int(PERIOD)),
        ("arms", Value::List(ARMS.iter().map(|a| s(a)).collect())),
        ("upper_bound_on_freshness", s("profile")),
        ("rules", Value::List(rules)),
        ("similarity_model", s(&TestModel::new().version().hash())),
        (
            "vault_driven",
            Value::List(
                [
                    "capture:hook",
                    "capture:paste",
                    "capture:card",
                    "taint:web-fetch",
                    "act:withdraw",
                    "erase",
                    "idle:due-events",
                    "recall:exact-half",
                    "use-fact",
                ]
                .iter()
                .map(|x| s(x))
                .collect(),
            ),
        ),
        (
            "vault_missing",
            Value::List(
                ["recall:similarity-half", "idle:full-pass"]
                    .iter()
                    .map(|x| s(x))
                    .collect(),
            ),
        ),
    ])
}

/// Run every probe of `person`, generated with `params`, against the vault
/// in a new folder under `dir` and the three baselines.
pub fn run(
    person: &Person,
    params: &Params,
    settings: &Settings,
    dir: &Path,
) -> Result<Run, HarnessError> {
    run_with(person, params, settings, dir, &[])
}

/// Evaluate the selected read-only alternatives against the very same
/// probes and log cuts. Only ordinary recall writes a use event.
pub fn run_with(
    person: &Person,
    params: &Params,
    settings: &Settings,
    dir: &Path,
    prototypes: &[Prototype],
) -> Result<Run, HarnessError> {
    run_with_projection(person, params, settings, dir, prototypes, false)
}

/// Optionally project the checked reply pool at each pre-use cut. Removing
/// these rows recovers the ordinary output, including every trace and use.
pub fn run_with_projection(
    person: &Person,
    params: &Params,
    settings: &Settings,
    dir: &Path,
    prototypes: &[Prototype],
    project: bool,
) -> Result<Run, HarnessError> {
    let script = Script::read(person, params)?;
    let mut projection = project.then(projection::Projection::default);
    let start = script.start.saturating_sub(60);
    let mut vault = VaultArm::open(dir, params.seed, start, script.turns.len())?;
    let mut trials = trials::Trials::new(prototypes, &vault, settings.window)?;
    let model = TestModel::new();
    let mut entries: BTreeMap<String, Entry> = BTreeMap::new();
    let mut window: Vec<(usize, u64)> = Vec::new();
    let mut lines = vec![header(person, params, settings)];
    let mut rows: Vec<Vec<Row>> = vec![Vec::new(); ARMS.len()];
    let mut traces: Vec<Value> = Vec::new();
    for (at, period) in script.periods.iter().enumerate() {
        // Every arm is given the period's turns before any probe after it.
        for &i in &period.turns {
            let t = &script.turns[i];
            let text = t.full_text();
            let e = model.vector(&text).map_err(fail("similar"))?;
            entries.insert(t.id.clone(), e);
            window.push((i, tokens(text.len() as u64)));
        }
        if !period.turns.is_empty() {
            vault.chat(&script, period)?;
            if let Some(pool) = &mut projection {
                for &i in &period.turns {
                    let t = &script.turns[i];
                    // The card path does not see the hook's web read.
                    // Omit outside inputs here on every path.
                    if t.source.is_none() && t.outside.is_none() {
                        pool.capture(&vault.records_of[i], &t.id, &t.path, &t.reply, t.period);
                    }
                }
            }
        }
        if period.probes.is_empty() {
            continue;
        }
        let ids: Vec<String> = entries.keys().cloned().collect();
        let (store, skipped) = SimilarIndex::build(
            &Cached(&entries),
            &mut ids.into_iter().map(|id| (id.clone(), id)),
        )
        .map_err(fail("similar"))?;
        if !skipped.is_empty() {
            return Err(bad("similar", "a turn had no entry"));
        }
        let profile = profile(&script, at as u64);
        for &pi in &period.probes {
            let p = &script.probes[pi];
            if let Some(pool) = &mut projection {
                lines.push(pool.before(&vault, &p.id, ts(p.at))?);
            }
            let (at_vault, traced) = vault.probe(&script, p, settings.trace, &mut trials)?;
            traces.extend(traced);
            let answers = [
                at_vault,
                similar(&script, &store, &model, p, settings.top_k)?,
                recent(&script, &window, settings.window),
                profile.clone(),
            ];
            for (n, a) in answers.iter().enumerate() {
                let (line, row) = score(&script, p, ARMS[n], a);
                lines.push(line);
                rows[n].push(row);
            }
        }
    }
    for (n, arm) in ARMS.iter().enumerate() {
        summaries(arm, &rows[n], &mut lines);
    }
    let c = &vault.counts;
    let grades = vault
        .grades()
        .into_iter()
        .map(|(g, n)| (g, Value::Int(n)))
        .collect();
    lines.push(obj(vec![
        ("t", s("vault")),
        ("head", Value::Int(vault.head())),
        ("batches", Value::Int(c.batches)),
        ("records", Value::Int(c.records)),
        ("turn_records", Value::Int(c.turn_records)),
        ("taint_events", Value::Int(c.taint_events)),
        ("withdrawn", Value::Int(c.withdrawn)),
        ("erased", Value::Int(c.erased)),
        ("refused_acts", Value::Int(c.refused_acts)),
        ("idle_runs", Value::Int(c.idle_runs)),
        ("idle_events", Value::Int(c.idle_events)),
        ("use_facts", Value::Int(c.use_facts)),
        ("refused_recalls", Value::Int(c.refused_recalls)),
        ("unmapped", Value::Int(c.unmapped)),
        ("grades", Value::Obj(grades)),
    ]));
    lines.extend(traces);
    trials.finish(&mut lines);
    let mut text = String::new();
    for r in &lines {
        r.write(&mut text);
        text.push('\n');
    }
    Ok(Run {
        records: lines,
        text,
    })
}

/// The similarity store's answer: the probe's entry from the test model,
/// searched over every turn so far with no floor, top k.
fn similar(
    script: &Script,
    store: &SimilarIndex,
    model: &TestModel,
    p: &Probe,
    k: u8,
) -> Result<Answer, HarnessError> {
    let q = model.vector(&p.text).map_err(fail("similar"))?;
    let by_id: BTreeMap<&str, usize> = script
        .turns
        .iter()
        .enumerate()
        .map(|(i, t)| (t.id.as_str(), i))
        .collect();
    let mut out = Answer::default();
    for (id, _) in store.search(&q, Hundredths::ZERO, k) {
        let &t = by_id
            .get(id.as_str())
            .ok_or_else(|| bad("similar", "an id names no turn"))?;
        out.bytes += script.turns[t].full_text().len() as u64;
        out.items.push(Item::Turn(t));
        out.ids.push(id);
    }
    Ok(out)
}

/// The recent window's answer: the newest turns whose estimated tokens fit
/// the budget, oldest first.
fn recent(script: &Script, turns: &[(usize, u64)], budget: u64) -> Answer {
    let mut used = 0u64;
    let mut picked = Vec::new();
    for &(i, n) in turns.iter().rev() {
        if used + n > budget {
            break;
        }
        used += n;
        picked.push(i);
    }
    picked.reverse();
    let mut out = Answer::default();
    for i in picked {
        out.bytes += script.turns[i].full_text().len() as u64;
        out.items.push(Item::Turn(i));
        out.ids.push(script.turns[i].id.clone());
    }
    out
}

/// The running profile after the chat of `period`: one line, `slot:
/// value`, for each fact the generator's table holds true at the period's
/// end, by fact id. The fixed script reads the table, never a turn.
fn profile(script: &Script, period: u64) -> Answer {
    let mut out = Answer::default();
    for (i, f) in script.facts.iter().enumerate() {
        let holds = !f.tainted
            && f.from.is_some_and(|from| from <= period)
            && f.to.is_some_and(|to| to > period);
        if holds {
            out.bytes += (f.slot.len() + 2 + f.value.len() + 1) as u64;
            out.items.push(Item::Line(i));
            out.ids.push(f.id.clone());
        }
    }
    out
}

/// An arm's measures and sizes in every group its probes fall in.
fn summaries(arm: &str, rows: &[Row], lines: &mut Vec<Value>) {
    let mut names: Vec<&str> = Vec::new();
    for r in rows {
        for g in &r.groups {
            if !names.contains(&g.as_str()) {
                names.push(g);
            }
        }
    }
    names.sort_unstable();
    for g in names {
        let in_group: Vec<&Row> = rows
            .iter()
            .filter(|r| r.groups.iter().any(|x| x == g))
            .collect();
        for (m, name) in MEASURES.iter().enumerate() {
            let (mut n, mut of) = (0u64, 0u64);
            for r in &in_group {
                let (counted, applies) = r.measures()[m];
                of += u64::from(applies);
                n += u64::from(applies && counted);
            }
            lines.push(obj(vec![
                ("t", s("measure")),
                ("arm", s(arm)),
                ("group", s(g)),
                ("measure", s(name)),
                ("n", Value::Int(n)),
                ("of", Value::Int(of)),
                ("lo", Value::Int(lower_bound(n, of))),
                ("hi", Value::Int(upper_bound(n, of))),
            ]));
        }
        let bytes: u64 = in_group.iter().map(|r| r.bytes).sum();
        let max = in_group.iter().map(|r| tokens(r.bytes)).max().unwrap_or(0);
        lines.push(obj(vec![
            ("t", s("size")),
            ("arm", s(arm)),
            ("group", s(g)),
            ("probes", Value::Int(in_group.len() as u64)),
            ("items", Value::Int(in_group.iter().map(|r| r.items).sum())),
            (
                "needed",
                Value::Int(in_group.iter().map(|r| r.needed).sum()),
            ),
            ("bytes", Value::Int(bytes)),
            (
                "tokens",
                Value::Int(in_group.iter().map(|r| tokens(r.bytes)).sum()),
            ),
            ("max_tokens", Value::Int(max)),
        ]));
    }
}
