//! Prompt pairs (E52-T08, RULE-52-08): a candidate index beside the shipped
//! exact index that also holds the person's own prompts, and an answer that
//! returns a prompt with its reply.
//!
//! [`PromptIndex`] holds each `prompt` record's terms under the prompt's own
//! id, and the link each turn already carries in its `prompt` field, read
//! the other way round. [`pair_recall`] looks a query up in both indexes,
//! groups what it reaches by prompt, and gives one [`Pair`] for each group:
//! the reply that leads, the prompt attached, and the reply's other versions
//! as siblings. The shipped recall set still decides which replies are hits
//! and why a query abstains; this module chooses only which version stands
//! for its group.
//!
//! The fold gives a prompt no grade. An index made by [`PromptIndex::new`]
//! leaves it so; one made by [`PromptIndex::graded`] grades each prompt on
//! the reply's scale from the prompt's own evidence (the owner's decision,
//! 2026-12-23), and recall's skip states then hold for it. Either way a
//! prompt takes neither its reply's grade nor its taint label. README.md
//! lists the readings taken here and what the product would need.

use std::collections::{BTreeMap, BTreeSet};

use pneuma_decide::{skip_states, AbstainReason, Shipped};
use pneuma_grade::{
    counted_grade, display, intact_count, levels, ticks, tier, Counts, Grade, History, IntactChecks,
};
use pneuma_match::Form;
use pneuma_profile::{
    period_of, Actor, Content, Data, Kind, LogItem, Period, RecordId, Seq, Timestamp,
};
use pneuma_recall::{
    answer, record_terms, terms, Caller, Candidate, ExactIndex, Query, RecallError, Refusal, Scope,
    Search, TermId, TextSource, Verifier, CLIENTS, SKIPS,
};
use pneuma_state::{Counted, State};
use pneuma_vault::{Key, Ledger, Vault};

/// What the index keeps of a prompt.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Prompt {
    scope: Scope,
    /// Its session's key and its turn's: how a reply that names no prompt
    /// is still known to answer this one.
    turn: (String, String),
    /// The period of its `received_at`.
    written: Period,
    /// Whether the client gave it as the person's, not as automated.
    person: bool,
    erased: bool,
    withdrawn: bool,
    /// Whether its labels hold all five the client's own data gives.
    provenance: bool,
    /// The items it counts, each with the period of the fact that gives it.
    items: BTreeMap<Item, Period>,
}

/// An item a prompt counts, each at most once: the reply's own items
/// (state contract, section 4.2), read for a prompt. A person's act on a
/// prompt, a quote of one and a link to one are not here, since the fold
/// refuses each (README.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Item {
    /// Linked: the client's turn id, which no other prompt shares.
    TurnId,
    /// Linked: a captured reply names it, as a reply names its prompt.
    Reply,
    /// Linked: the turn before, as its reply names it.
    PreviousTurn,
    /// Constraint: the client's transcript holds the same bytes.
    TranscriptWitness,
    /// Adaptation: the project's capture was on when it was written.
    Setting,
    /// Adaptation: the person's next prompt closed its turn.
    NextPrompt,
}

/// A prompt's grade as of the index's head.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PromptGrade {
    /// Its counts.
    pub counts: Counts,
    /// Its grade.
    pub grade: Grade,
    /// Its score.
    pub score: u16,
    /// Its grade as each period starts.
    pub history: History,
}

/// How a prompt stands as of the index's head: what a reader needs before
/// it rests anything on the prompt (E59-T10).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stands {
    /// The period of its `received_at`.
    pub written: Period,
    /// Whether the client gave it as the person's, not as automated.
    pub person: bool,
    /// An erasure names it.
    pub erased: bool,
    /// The person's latest withdrawal or restore of it is a withdrawal.
    pub withdrawn: bool,
}

/// The five labels of the provenance item.
const PROVENANCE: [&str; 5] = ["actor", "client", "model", "prompt-origin", "turn-id"];

/// The candidate index: the person's prompts by the terms they hold, under
/// the prompts' own ids, and each prompt's replies. Rebuilt from the log,
/// one item at a time, in step with the exact index.
#[derive(Clone)]
pub struct PromptIndex {
    key: Key,
    seq: Seq,
    /// The last seq the fold can have reached: an act on a prompt is one
    /// the fold refuses (README.md, "What the product would need").
    folds: Seq,
    prompts: BTreeMap<RecordId, Prompt>,
    postings: BTreeMap<Scope, BTreeMap<TermId, BTreeSet<RecordId>>>,
    /// Each prompt's replies, in the order written: the turns whose
    /// `prompt` field names it, whatever became of them since.
    replies: BTreeMap<RecordId, Vec<RecordId>>,
    /// Each turn's prompt, from the same field.
    prompt_of: BTreeMap<RecordId, RecordId>,
    /// The turns a captured reply answered, by session and turn key. A card
    /// and a paste have a turn key of their own, so they answer no prompt.
    answered: BTreeSet<(String, String)>,
    /// Whether prompts are graded.
    grading: bool,
    /// The period of the last item applied.
    period: Period,
    /// Whether each scope's latest project setting has capture on.
    capturing: BTreeMap<String, bool>,
    /// How many prompts name each client, session and turn.
    keyed: BTreeMap<(String, String, String), usize>,
}

impl std::fmt::Debug for PromptIndex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PromptIndex")
            .field("seq", &self.seq)
            .field("prompts", &self.prompts.len())
            .finish_non_exhaustive()
    }
}

impl PromptIndex {
    /// An empty index that grades each prompt.
    pub fn graded(key: &Key) -> PromptIndex {
        PromptIndex {
            grading: true,
            ..PromptIndex::new(key)
        }
    }

    /// An empty index under the vault's term key, before seq 1, that grades
    /// no prompt.
    pub fn new(key: &Key) -> PromptIndex {
        PromptIndex {
            grading: false,
            period: Period(0),
            capturing: BTreeMap::new(),
            keyed: BTreeMap::new(),
            key: key.clone(),
            seq: Seq(0),
            folds: Seq(0),
            prompts: BTreeMap::new(),
            postings: BTreeMap::new(),
            replies: BTreeMap::new(),
            prompt_of: BTreeMap::new(),
            answered: BTreeSet::new(),
        }
    }

    /// The last seq applied, 0 before the first.
    pub fn seq(&self) -> Seq {
        self.seq
    }

    /// Apply the next log item. A prompt the client gave as the person's is
    /// held under its own id with its distinct terms; an automated one is
    /// held with none, so it is attached to its reply and never found. A
    /// turn adds its link and no text: the exact index holds its words. An
    /// erasure takes a prompt's terms out, and the person's withdrawal or
    /// restore marks it. `seq-order`, with nothing changed, for an item at
    /// or before the last one applied.
    pub fn apply(&mut self, item: &LogItem, texts: &dyn TextSource) -> Result<(), RecallError> {
        if item.seq <= self.seq {
            return Err(RecallError::SeqOrder);
        }
        let r = &item.record;
        self.period = period_of(item.received_at);
        let mut folds = true;
        match r.kind {
            Kind::Prompt => self.prompt(item, texts)?,
            Kind::Turn => self.turn(item),
            Kind::Erasure => {
                if let Some(id) = RecordId::parse(&r.subject.key) {
                    self.erase(&id);
                }
            }
            Kind::Setting => {
                if let Content::Inline(set) = &r.content {
                    if text_of(set, "applies-to") == Some("project") {
                        let on = text_of(set, "capture") == Some("on");
                        self.capturing.insert(r.subject.key.clone(), on);
                    }
                }
            }
            Kind::NextPrompt => self.next_prompt(item),
            Kind::Act => {
                let named = RecordId::parse(&r.subject.key);
                if let Some(p) = named.and_then(|id| self.prompts.get_mut(&id)) {
                    folds = false;
                    if let (Actor::Human { .. }, Content::Inline(act)) = (&r.actor, &r.content) {
                        match text_of(act, "act") {
                            Some("withdraw") => p.withdrawn = true,
                            Some("restore") => p.withdrawn = false,
                            _ => {}
                        }
                    }
                }
            }
            _ => {}
        }
        self.seq = item.seq;
        if folds {
            self.folds = item.seq;
        }
        Ok(())
    }

    fn prompt(&mut self, item: &LogItem, texts: &dyn TextSource) -> Result<(), RecallError> {
        let d = &item.record.data;
        let (Some(scope), Some(turn)) = (scope_of(d), turn_of(d)) else {
            return Ok(());
        };
        // The profile lets only the service write a prompt, and capture
        // only from a client's prompt event, so no card, paste or model can
        // give one; the origin then tells the person's from the automated.
        let person = item.record.actor == Actor::Service && text_of(d, "origin") == Some("person");
        if person {
            let parts = texts.parts(&item.id)?.unwrap_or_default();
            let borrowed: Vec<(Form, &str)> = parts.iter().map(|(f, t)| (*f, t.as_str())).collect();
            let distinct: BTreeSet<String> = record_terms(&borrowed).into_iter().collect();
            if !distinct.is_empty() {
                let rows = self.postings.entry(scope.clone()).or_default();
                for t in distinct {
                    rows.entry(TermId::of(&self.key, &t))
                        .or_default()
                        .insert(item.id.clone());
                }
            }
        }
        let labels: Vec<&str> = d
            .get("labels")
            .and_then(Data::as_list)
            .into_iter()
            .flatten()
            .filter_map(Data::as_text)
            .collect();
        let mut items = BTreeMap::new();
        if labels.contains(&"turn-id") {
            items.insert(Item::TurnId, self.period);
        }
        if self.capturing.get(&scope.scope) == Some(&true) {
            items.insert(Item::Setting, self.period);
        }
        *self.keyed.entry(keyed(&scope, &turn)).or_default() += 1;
        self.prompts.insert(
            item.id.clone(),
            Prompt {
                provenance: PROVENANCE.iter().all(|l| labels.contains(l)),
                items,
                scope,
                turn,
                written: period_of(item.received_at),
                person,
                erased: false,
                withdrawn: false,
            },
        );
        Ok(())
    }

    fn turn(&mut self, item: &LogItem) {
        let d = &item.record.data;
        if let Some(turn) = turn_of(d) {
            self.answered.insert(turn);
        }
        let named = d
            .get("prompt")
            .and_then(Data::as_list)
            .and_then(|l| l.first())
            .and_then(Data::as_text)
            .and_then(RecordId::parse);
        // A link holds inside one read scope: a turn naming a prompt of
        // another is a turn with no prompt here.
        let Some(p) = named.filter(|p| {
            self.prompts
                .get(p)
                .is_some_and(|held| scope_of(d).as_ref() == Some(&held.scope))
        }) else {
            return;
        };
        let follows = d
            .get("previous")
            .and_then(Data::as_list)
            .is_some_and(|l| !l.is_empty());
        self.count(&p, Item::Reply);
        if follows {
            self.count(&p, Item::PreviousTurn);
        }
        self.replies
            .entry(p.clone())
            .or_default()
            .push(item.id.clone());
        self.prompt_of.insert(item.id.clone(), p);
    }

    /// Count an item from the last item applied, unless it is counted.
    fn count(&mut self, id: &RecordId, item: Item) -> bool {
        let period = self.period;
        self.prompts.get_mut(id).is_some_and(|p| {
            let new = !p.items.contains_key(&item);
            p.items.entry(item).or_insert(period);
            new
        })
    }

    /// The person's next prompt, on the prompt of the turn it closed. An
    /// automated one counts for neither.
    fn next_prompt(&mut self, item: &LogItem) {
        let r = &item.record;
        let Content::Inline(inline) = &r.content else {
            return;
        };
        let by_person = text_of(inline, "prompt")
            .and_then(RecordId::parse)
            .and_then(|p| self.prompts.get(&p))
            .is_some_and(|p| p.person);
        let closed = RecordId::parse(&r.subject.key).and_then(|t| self.prompt_of.get(&t));
        if let (true, Some(p)) = (by_person, closed.cloned()) {
            self.count(&p, Item::NextPrompt);
        }
    }

    /// Take the transcript's copy of a prompt: its witness when the vault's
    /// keyed hash of the prompt's bytes, before the screen, is the copy's.
    /// Gives whether it is a new witness. The product would log a witness
    /// event here; the prototype writes nothing, so a rebuild needs the
    /// copies given again at the same points of the log.
    pub fn transcript<L: Ledger>(&mut self, vault: &Vault<L>, id: &RecordId, copy: &[u8]) -> bool {
        vault.witness_of(id) == Some(vault.witness_hash(copy))
            && self.count(id, Item::TranscriptWitness)
    }

    /// A prompt's grade from its own evidence, on the reply's bands.
    pub fn grade(&self, id: &RecordId) -> Option<PromptGrade> {
        let p = self.prompts.get(id)?;
        let shared = self.keyed.get(&keyed(&p.scope, &p.turn)).copied() > Some(1);
        let counts = |upto: Period| {
            let has = |i: Item| {
                let held = p.items.get(&i).is_some_and(|at| *at <= upto);
                u32::from(held && !(shared && i == Item::TurnId))
            };
            Counts {
                // An open vault has checked the object, its hash and its
                // schema, and each prompt served is opened again. Only a
                // client's prompt hook writes one, so its kind names its
                // capture path.
                intact: intact_count(&IntactChecks {
                    object: true,
                    hash: true,
                    decrypts: true,
                    schema: true,
                    provenance: p.provenance,
                    capture_path: true,
                }),
                linked: has(Item::TurnId) + has(Item::Reply) + has(Item::PreviousTurn),
                constraint: has(Item::TranscriptWitness),
                adaptation: has(Item::Setting) + has(Item::NextPrompt),
            }
        };
        let at = |upto: Period| counted_grade(&levels(&counts(upto)));
        // A period's last grade holds from the start of the next, as the
        // fold's history has it. At its own seq a prompt has no witness.
        let mut spans = vec![(0, Grade::Collapsed)];
        for period in p.items.values().copied().collect::<BTreeSet<_>>() {
            let grade = at(period);
            let age = u64::try_from(period.0 - p.written.0 + 1).ok()?;
            if spans.last().is_some_and(|(_, was)| *was != grade) {
                spans.push((age, grade));
            }
        }
        let counts = counts(self.period);
        let l = levels(&counts);
        Some(PromptGrade {
            counts,
            grade: counted_grade(&l),
            score: display::score(&l),
            history: History::new(p.written.0, spans).ok()?,
        })
    }

    /// The prompt a turn names, when the index holds it in the turn's own
    /// read scope. A card and a paste name none.
    pub fn prompt_of(&self, turn: &RecordId) -> Option<&RecordId> {
        self.prompt_of.get(turn)
    }

    /// How a prompt stands at the index's head, or none when it holds no
    /// prompt of that id.
    pub fn stands(&self, id: &RecordId) -> Option<Stands> {
        self.prompts.get(id).map(|p| Stands {
            written: p.written,
            person: p.person,
            erased: p.erased,
            withdrawn: p.withdrawn,
        })
    }

    fn erase(&mut self, id: &RecordId) {
        let Some(p) = self.prompts.get_mut(id) else {
            return;
        };
        p.erased = true;
        if let Some(rows) = self.postings.get_mut(&p.scope) {
            rows.retain(|_, ids| {
                ids.remove(id);
                !ids.is_empty()
            });
            if rows.is_empty() {
                self.postings.remove(&p.scope);
            }
        }
    }

    /// The prompts of `scope` holding the term, in id order, or none when
    /// no prompt of the scope does.
    fn lookup(&self, scope: &Scope, term: &TermId) -> Option<&BTreeSet<RecordId>> {
        self.postings.get(scope)?.get(term)
    }

    /// How many prompts are held under at least one term.
    pub fn indexed(&self) -> usize {
        self.postings
            .values()
            .flat_map(BTreeMap::values)
            .flatten()
            .collect::<BTreeSet<_>>()
            .len()
    }
}

fn text_of<'a>(data: &'a Data, field: &str) -> Option<&'a str> {
    data.get(field).and_then(Data::as_text)
}

fn scope_of(d: &Data) -> Option<Scope> {
    Some(Scope {
        client: text_of(d, "client")?.to_string(),
        scope: text_of(d, "scope")?.to_string(),
    })
}

fn keyed(scope: &Scope, turn: &(String, String)) -> (String, String, String) {
    (scope.client.clone(), turn.0.clone(), turn.1.clone())
}

fn turn_of(d: &Data) -> Option<(String, String)> {
    Some((
        text_of(d, "session")?.to_string(),
        text_of(d, "turn")?.to_string(),
    ))
}

/// One reply as the fold has it: its own grade, score and taint label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reply {
    /// The record.
    pub record: RecordId,
    /// Its capture path, for a turn.
    pub path: Option<String>,
    /// Its final grade.
    pub grade: Grade,
    /// Its score.
    pub score: u16,
    /// Whether its session's taint reaches it.
    pub tainted: bool,
    /// How many of the query's distinct terms its own text holds.
    pub terms: usize,
}

/// The prompt attached to an answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Attached {
    /// The reply names no prompt: a card, a paste, or a reply whose prompt
    /// never arrived.
    None,
    /// The reply's prompt.
    Prompt(PromptPart),
    /// The reply names a prompt that is not served, and why: `erased`,
    /// `withdrawn`, `unverified`, or, for a graded prompt, the state its
    /// grade gives. Its id is not given.
    Held(&'static str),
}

/// A served prompt. It has no taint label: the words are the person's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PromptPart {
    /// Its own grade and score, when the index grades prompts.
    pub graded: Option<(Grade, u16)>,
    /// The prompt's own record.
    pub record: RecordId,
    /// Whether it is the person's, not one the client marked automated.
    pub person: bool,
    /// How many of the query's distinct terms its own text holds.
    pub terms: usize,
}

/// Why a prompt comes with no reply.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Alone {
    /// No reply was captured.
    NoReply,
    /// A reply of the prompt's turn was captured and names no prompt, as
    /// when the prompt was delivered after it.
    Unlinked,
    /// Every reply that names it is erased or withdrawn.
    ReplyRemoved,
    /// A reply names it and recall serves none, for its grade or its age.
    /// Given only when prompts are graded: a prompt then stands by its own.
    ReplyNotServed,
}

impl Alone {
    /// The label.
    pub fn name(self) -> &'static str {
        match self {
            Alone::NoReply => "no-captured-reply",
            Alone::Unlinked => "reply-not-linked",
            Alone::ReplyRemoved => "reply-removed",
            Alone::ReplyNotServed => "reply-not-served",
        }
    }
}

/// One answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pair {
    /// A reply with its prompt.
    Reply {
        /// The version that leads.
        reply: Reply,
        /// Its prompt.
        prompt: Attached,
        /// The other versions served, in recall's order.
        siblings: Vec<Reply>,
        /// How many of the query's distinct terms the reply and its served
        /// prompt hold between them.
        terms: usize,
    },
    /// A prompt with no reply to serve, labelled with why.
    Prompt {
        /// The prompt.
        prompt: PromptPart,
        /// Why it is alone.
        why: Alone,
    },
}

/// What a query that ran gets back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pairs {
    /// The answers in recall's order, tier then id, a prompt that stands
    /// alone by its own. An ungraded prompt has no tier, so it comes last.
    /// At most the limit.
    pub pairs: Vec<Pair>,
    /// The recall set's reason, when there is no answer.
    pub abstain: Option<AbstainReason>,
    /// The abstain reasons when there is no answer, then the reasons the
    /// records reached were skipped, each once, in recall's order.
    pub why_not: Vec<&'static str>,
    /// How many of the query's distinct terms neither index knows.
    pub unknown: usize,
}

/// A group of replies to one prompt, or one reply that names none.
struct Group<'a> {
    prompt: Option<&'a RecordId>,
    /// The versions that may lead, best first, skipped ones last: each one
    /// the query reaches by its own words, or every version when it reaches
    /// their prompt. A version reached by neither rests on another
    /// version's words, so it is a sibling at most.
    leads: Vec<Candidate>,
    /// Every version, in the same order.
    versions: Vec<Candidate>,
}

/// What the call reads, held together so each step takes one argument.
struct Call<'a> {
    ix: &'a ExactIndex,
    prompts: &'a PromptIndex,
    state: &'a State,
    shipped: &'static Shipped,
    scope: Scope,
    now: Period,
    /// Each turn the query's terms reach, with the terms it holds.
    turns: BTreeMap<RecordId, BTreeSet<usize>>,
    /// Each prompt likewise.
    held: BTreeMap<RecordId, BTreeSet<usize>>,
}

/// Answer a query in the caller's scope with each reply's prompt attached.
///
/// It refuses, reads the caller and orders as [`pneuma_recall::recall`]
/// does. The two indexes and the fold must be in step, else `not-in-step`.
/// It writes nothing and returns no use fact.
pub fn pair_recall(
    ix: &ExactIndex,
    prompts: &PromptIndex,
    state: &State,
    verify: &dyn Verifier,
    q: &Query,
    caller: &Caller,
    now: Timestamp,
) -> Result<Result<Pairs, Vec<Refusal>>, RecallError> {
    let key = |k: &str| k.len() == 32 && k.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    if !CLIENTS.contains(&caller.client.as_str()) || !key(&caller.scope) || !key(&caller.session) {
        return Err(RecallError::BadCaller);
    }
    let refused = q.refusals();
    if !refused.is_empty() {
        return Ok(Err(refused));
    }
    if ix.seq() != prompts.seq || state.head() < prompts.folds || state.head() > prompts.seq {
        return Err(RecallError::NotInStep);
    }
    let mut distinct: Vec<String> = Vec::new();
    for t in terms(&q.text) {
        if !distinct.contains(&t) {
            distinct.push(t);
        }
    }
    let mut call = Call {
        ix,
        prompts,
        state,
        shipped: pneuma_decide::shipped()?,
        scope: caller.read_scope(),
        now: period_of(now),
        turns: BTreeMap::new(),
        held: BTreeMap::new(),
    };
    let mut unknown = 0;
    for (n, t) in distinct.iter().enumerate() {
        let id = ix.term_id(t);
        let turns = ix.lookup(&call.scope, &id);
        let asked = prompts.lookup(&call.scope, &id);
        unknown += usize::from(turns.is_none() && asked.is_none());
        for r in turns.into_iter().flatten() {
            call.turns.entry(r.clone()).or_default().insert(n);
        }
        for r in asked.into_iter().flatten() {
            call.held.entry(r.clone()).or_default().insert(n);
        }
    }
    let search = Search {
        read: state.head(),
        now: call.now,
        place: q.place.clone(),
        includes: q.includes.clone(),
        filter: q.filter(),
        limit: q.limit,
        of: distinct.len(),
        unknown,
    };
    call.answer(&search, verify).map(Ok)
}

impl<'a> Call<'a> {
    /// A turn as recall reads it, when both the index and the fold hold it.
    fn candidate(&self, id: &RecordId) -> Result<Option<Candidate>, RecallError> {
        let (Some(v), Some(doc)) = (self.state.record(id), self.ix.doc(id)) else {
            return Ok(None);
        };
        let w = &self.shipped.decay.windows;
        Ok(Some(Candidate {
            record: id.clone(),
            seq: v.seq,
            kind: v.kind,
            path: doc.path.clone(),
            matched: v.matched,
            written: v.written,
            grade: v.graded.grade,
            score: v.score,
            ticks: ticks(&v.history, self.now.0, w)
                .map_err(|e| RecallError::Batch(e.code().to_string()))?,
            erased: v.erased,
            withdrawn: v.withdrawn,
            place: v.place.as_ref().map(|p| p.place.clone()),
            also: v.place.as_ref().map(|p| p.also.clone()).unwrap_or_default(),
            citations: v
                .items
                .iter()
                .filter(|(c, _)| *c == Counted::Citation)
                .count() as u64,
            terms: self.turns.get(id).map_or(0, BTreeSet::len),
        }))
    }

    /// The states recall skips a candidate for.
    fn skips(&self, c: &Candidate) -> Vec<&'static str> {
        skip_states(
            c.grade,
            self.now.0 - c.written.0,
            c.ticks,
            c.matched,
            c.erased,
            c.withdrawn,
            &self.shipped.decay.windows,
        )
    }

    /// The states a prompt is skipped for: the removed ones, and, when
    /// prompts are graded, the one its grade and age give a reply.
    fn prompt_skips(&self, id: &RecordId) -> Vec<&'static str> {
        let Some(p) = self.prompts.prompts.get(id) else {
            return Vec::new();
        };
        let w = &self.shipped.decay.windows;
        let age = self.now.0 - p.written.0;
        let g = self.prompts.grade(id).filter(|_| self.prompts.grading);
        // Durable holds at any age, so it adds no state of its own.
        let (grade, faded) = g.map_or((Grade::Durable, 0), |g| {
            let faded = ticks(&g.history, self.now.0, w).unwrap_or(0);
            (g.grade, faded)
        });
        skip_states(grade, age, faded, None, p.erased, p.withdrawn, w)
    }

    /// Whether a prompt the query reached may be found by its words: no
    /// state skips it, and it was not written after the query's period.
    fn finds(&self, id: &RecordId) -> bool {
        let held = self.prompts.prompts.get(id);
        held.is_some_and(|p| p.written <= self.now) && self.prompt_skips(id).is_empty()
    }

    /// Recall's order: tier, highest first, then id.
    fn place(&self, p: &Pair) -> (std::cmp::Reverse<Option<u8>>, RecordId) {
        let (grade, id) = match p {
            Pair::Reply { reply, .. } => (Some(reply.grade), &reply.record),
            Pair::Prompt { prompt, .. } => (prompt.graded.map(|g| g.0), &prompt.record),
        };
        (std::cmp::Reverse(grade.and_then(tier)), id.clone())
    }

    /// The groups the query reaches: every version of a reply it reaches,
    /// directly or through the prompt they share.
    fn groups(&self) -> Result<Vec<Group<'a>>, RecallError> {
        let prompts: &'a PromptIndex = self.prompts;
        let mut paired: BTreeSet<&'a RecordId> = BTreeSet::new();
        let mut single: Vec<&RecordId> = Vec::new();
        for id in self.turns.keys() {
            match prompts.prompt_of.get(id) {
                Some(p) => {
                    paired.insert(p);
                }
                None => single.push(id),
            }
        }
        for id in self.held.keys().filter(|id| self.finds(id)) {
            paired.extend(prompts.prompts.get_key_value(id).map(|(k, _)| k));
        }
        let mut out = Vec::new();
        for id in single {
            let versions: Vec<Candidate> = self.candidate(id)?.into_iter().collect();
            out.push(Group {
                prompt: None,
                leads: versions.clone(),
                versions,
            });
        }
        for p in paired {
            let mut versions = Vec::new();
            for id in prompts.replies.get(p).into_iter().flatten() {
                versions.extend(self.candidate(id)?);
            }
            // One recall skips comes last, so it leads only when every one
            // that may is skipped. Then the version holding most of the
            // query's words, then recall's order.
            versions.sort_by(|a, b| {
                let key = |c: &Candidate| {
                    (
                        !self.skips(c).is_empty(),
                        std::cmp::Reverse(c.terms),
                        std::cmp::Reverse(tier(c.grade)),
                    )
                };
                key(a).cmp(&key(b)).then_with(|| a.record.cmp(&b.record))
            });
            let found = self.held.contains_key(p) && self.finds(p);
            out.push(Group {
                prompt: Some(p),
                leads: versions
                    .iter()
                    .filter(|c| found || c.terms > 0)
                    .cloned()
                    .collect(),
                versions,
            });
        }
        Ok(out)
    }

    fn answer(&self, search: &Search, verify: &dyn Verifier) -> Result<Pairs, RecallError> {
        let mut groups = self.groups()?;
        let mut checks: BTreeMap<RecordId, bool> = BTreeMap::new();
        // The recall set decides over one version of each group. A version
        // that fails its check gives way to the group's next, and the set
        // decides again.
        let (decided, leads) = loop {
            let mut leads: BTreeMap<RecordId, usize> = BTreeMap::new();
            let mut cands = Vec::new();
            for (n, g) in groups.iter().enumerate() {
                if let Some(c) = g.leads.first() {
                    let mut c = c.clone();
                    c.terms = self.together(&c.record, g.prompt).len();
                    leads.insert(c.record.clone(), n);
                    cands.push(c);
                }
            }
            let decided = answer(self.shipped, search, &cands, &mut |id| {
                let ok = check(&mut checks, verify, id)?;
                // A reply reached only by its prompt's words rests on the
                // prompt too.
                let by_prompt = !self.turns.contains_key(id);
                match self.prompts.prompt_of.get(id).filter(|_| ok && by_prompt) {
                    Some(p) => check(&mut checks, verify, p),
                    None => Ok(ok),
                }
            })?;
            let mut again = false;
            for id in &decided.checked {
                let Some(g) = leads.get(id).and_then(|n| groups.get_mut(*n)) else {
                    continue;
                };
                if checks.get(id) == Some(&false) && g.leads.len() > 1 {
                    g.leads.remove(0);
                    again = true;
                }
            }
            if !again {
                break (decided, leads);
            }
        };
        let mut pairs = Vec::new();
        for hit in &decided.hits {
            let Some(g) = leads.get(&hit.record).and_then(|n| groups.get(*n)) else {
                continue;
            };
            let Some(first) = g.leads.first() else {
                continue;
            };
            let prompt = match g.prompt {
                Some(p) => self.attach(p, &mut checks, verify)?,
                None => Attached::None,
            };
            let mut siblings = Vec::new();
            for c in g.versions.iter().filter(|c| c.record != first.record) {
                let later = c.written > self.now;
                if !later && self.skips(c).is_empty() && check(&mut checks, verify, &c.record)? {
                    siblings.push(self.reply(c));
                }
            }
            let served = match &prompt {
                Attached::Prompt(p) => Some(&p.record),
                _ => None,
            };
            pairs.push(Pair::Reply {
                terms: self.together(&first.record, served).len(),
                reply: self.reply(first),
                prompt,
                siblings,
            });
        }
        let limit = usize::try_from(search.limit).unwrap_or(usize::MAX);
        // A prompt has no place and no citations, so a query that filters
        // by either never finds one alone.
        if search.filter.matches(None, &[], 0) {
            let mut found: Vec<&RecordId> = self.held.keys().filter(|id| self.finds(id)).collect();
            found.sort_by_key(|id| {
                let graded = self.prompts.grade(id).filter(|_| self.prompts.grading);
                std::cmp::Reverse(graded.and_then(|g| tier(g.grade)))
            });
            let replies = pairs.len();
            for id in found {
                // Ungraded, one goes only where the replies leave room.
                let taken = if self.prompts.grading { replies } else { 0 };
                if pairs.len() - taken >= limit {
                    break;
                }
                let Some(why) = self.alone(id)? else { continue };
                if let Attached::Prompt(prompt) = self.attach(id, &mut checks, verify)? {
                    pairs.push(Pair::Prompt { prompt, why });
                }
            }
        }
        pairs.sort_by_key(|p| self.place(p));
        pairs.truncate(limit);
        let skipped: BTreeSet<&str> = self
            .held
            .keys()
            .flat_map(|id| self.prompt_skips(id))
            .collect();
        let mut why_not: Vec<&'static str> = Vec::new();
        if pairs.is_empty() {
            why_not.extend(decided.why_not.iter().filter(|r| !SKIPS.contains(r)));
        }
        why_not.extend(
            SKIPS
                .into_iter()
                .filter(|s| decided.why_not.contains(s) || skipped.contains(s)),
        );
        Ok(Pairs {
            abstain: decided.abstain.filter(|_| pairs.is_empty()),
            pairs,
            why_not,
            unknown: search.unknown,
        })
    }

    /// The query's terms a reply and a prompt hold between them. A prompt
    /// that may not be found by its words adds none.
    fn together(&self, reply: &RecordId, prompt: Option<&RecordId>) -> BTreeSet<usize> {
        let asked = prompt
            .filter(|p| self.finds(p))
            .and_then(|p| self.held.get(p));
        self.turns
            .get(reply)
            .into_iter()
            .chain(asked)
            .flatten()
            .copied()
            .collect()
    }

    fn reply(&self, c: &Candidate) -> Reply {
        Reply {
            record: c.record.clone(),
            path: c.path.clone(),
            grade: c.grade,
            score: c.score,
            tainted: self.state.record(&c.record).is_some_and(|v| v.tainted),
            terms: c.terms,
        }
    }

    /// A prompt as an answer shows it.
    fn attach(
        &self,
        id: &RecordId,
        checks: &mut BTreeMap<RecordId, bool>,
        verify: &dyn Verifier,
    ) -> Result<Attached, RecallError> {
        let Some(p) = self.prompts.prompts.get(id) else {
            return Ok(Attached::None);
        };
        // Removed first: what the person did comes before what age did.
        Ok(if p.erased {
            Attached::Held("erased")
        } else if p.withdrawn {
            Attached::Held("withdrawn")
        } else if let Some(why) = self.prompt_skips(id).first() {
            Attached::Held(why)
        } else if !check(checks, verify, id)? {
            Attached::Held("unverified")
        } else {
            Attached::Prompt(PromptPart {
                graded: self
                    .prompts
                    .grade(id)
                    .filter(|_| self.prompts.grading)
                    .map(|g| (g.grade, g.score)),
                record: id.clone(),
                person: p.person,
                terms: self.held.get(id).map_or(0, BTreeSet::len),
            })
        })
    }

    /// Why a found prompt stands alone, or none when a reply that names it
    /// is still held. An ungraded prompt goes with a reply recall skips for
    /// its grade or its age; a graded one stands by its own.
    fn alone(&self, id: &RecordId) -> Result<Option<Alone>, RecallError> {
        let Some(p) = self.prompts.prompts.get(id) else {
            return Ok(None);
        };
        let Some(replies) = self.prompts.replies.get(id) else {
            return Ok(Some(if self.prompts.answered.contains(&p.turn) {
                Alone::Unlinked
            } else {
                Alone::NoReply
            }));
        };
        let removed = |r: &RecordId| {
            let v = self.state.record(r);
            v.is_some_and(|v| v.erased || v.withdrawn)
        };
        if replies.iter().all(removed) {
            return Ok(Some(Alone::ReplyRemoved));
        }
        if !self.prompts.grading {
            return Ok(None);
        }
        for r in replies {
            if self
                .candidate(r)?
                .is_some_and(|c| self.skips(&c).is_empty())
            {
                return Ok(None);
            }
        }
        Ok(Some(Alone::ReplyNotServed))
    }
}

/// A record's check, made once a call.
fn check(
    checks: &mut BTreeMap<RecordId, bool>,
    verify: &dyn Verifier,
    id: &RecordId,
) -> Result<bool, RecallError> {
    if let Some(ok) = checks.get(id) {
        return Ok(*ok);
    }
    let ok = verify.verified(id)?;
    checks.insert(id.clone(), ok);
    Ok(ok)
}
