//! The log as the fold holds it, its write batches, and the checks an item
//! passes before it is folded (contract, sections 1 and 3.1).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use pneuma_profile::{seal, Actor, Content, Data, Kind, LogItem, Record, RunStamp, Timestamp};

use crate::error::{Refusal, StateError};

/// The kinds of record that carry a grade (section 4.1): a captured turn
/// and the three a model writes.
pub(crate) const GRADED: [Kind; 4] = [Kind::Turn, Kind::Note, Kind::Decision, Kind::Supersession];

/// The kinds an erasure may name (reading 56): a graded record, or a
/// prompt, whose text the person may erase as well.
pub(crate) const ERASABLE: [Kind; 5] = [
    Kind::Turn,
    Kind::Note,
    Kind::Decision,
    Kind::Supersession,
    Kind::Prompt,
];

/// The kinds a model writes.
pub(crate) const MODEL: [Kind; 3] = [Kind::Note, Kind::Decision, Kind::Supersession];

/// The check events that record a use, by the evidence set's `how`
/// (reading 8).
pub(crate) const USES: [(&str, &str); 2] = [("quote-match", "quote"), ("id-match", "id")];

/// The prefix of an agent's actor id; the rest is its session (reading 6).
pub(crate) const AGENT: &str = "agent:";

const NANOS_PER_SEC: u32 = 1_000_000_000;

/// The first instant the fold takes, 1970-01-01T00:00:00Z: a time before it
/// has a period below 0, which no profile datum holds (reading 53).
const FIRST: (i64, u32) = (0, 0);

/// The last instant a CER time can name, 9999-12-31T23:59:59.999999999Z
/// (reading 53).
const LAST: (i64, u32) = (253_402_300_799, 999_999_999);

/// A field of a record that names logged records (section 3.1).
#[derive(Clone, Copy)]
enum Field {
    /// The record a record-subject kind names.
    Subject,
    /// The two records a pair subject names.
    Pair,
    /// A member of the inline content: one id or a list of them.
    Inline(&'static str),
    /// A member of the profile data.
    Data(&'static str),
}

impl Field {
    fn name(self) -> String {
        match self {
            Field::Subject => "subject".to_string(),
            Field::Pair => "pair".to_string(),
            Field::Inline(m) => format!("inline.{m}"),
            Field::Data(m) => format!("data.{m}"),
        }
    }

    /// The ids the field names.
    fn ids(self, rec: &Record) -> Vec<&str> {
        match self {
            Field::Subject => vec![rec.subject.key.as_str()],
            Field::Pair => rec.subject.key.split(',').collect(),
            Field::Inline(m) => texts(inline(rec), m),
            Field::Data(m) => texts(&rec.data, m),
        }
    }
}

/// The fields of each kind that name earlier records, with the kinds each
/// may name (section 3.1's table).
fn references(kind: Kind) -> &'static [(Field, &'static [Kind])] {
    match kind {
        Kind::NextPrompt => &[
            (Field::Subject, &GRADED),
            (Field::Inline("prompt"), &[Kind::Prompt]),
        ],
        Kind::Witness => &[
            (Field::Subject, &[Kind::Turn]),
            (Field::Inline("copy"), &[Kind::Turn]),
        ],
        Kind::Check => &[
            (Field::Subject, &GRADED),
            (Field::Inline("record"), &GRADED),
        ],
        Kind::Act => &[(Field::Subject, &GRADED), (Field::Inline("with"), &GRADED)],
        Kind::PlaceClaim | Kind::Grade => &[(Field::Subject, &GRADED)],
        Kind::Erasure => &[(Field::Subject, &ERASABLE)],
        Kind::ErasureReapplied => &[(Field::Subject, &[Kind::Erasure])],
        Kind::Retraction => &[(
            Field::Subject,
            &[Kind::PlaceClaim, Kind::Supersession, Kind::Contradiction],
        )],
        Kind::Contradiction => &[
            (Field::Subject, &GRADED),
            (Field::Inline("note"), &[Kind::Note]),
        ],
        Kind::Supersession => &[(Field::Data("target"), &GRADED)],
        Kind::Link => &[(Field::Pair, &GRADED)],
        Kind::Fold => &[
            (Field::Subject, &GRADED),
            (Field::Inline("versions"), &GRADED),
            (Field::Inline("carried"), &GRADED),
        ],
        Kind::Taint => &[(Field::Inline("record"), &GRADED)],
        _ => &[],
    }
}

/// A record's inline content, or an empty object for a kind with none.
pub(crate) fn inline(rec: &Record) -> &Data {
    static EMPTY: OnceLock<Data> = OnceLock::new();
    match &rec.content {
        Content::Inline(d) => d,
        _ => EMPTY.get_or_init(|| Data::Map(BTreeMap::new())),
    }
}

/// A member's text, when it is one.
pub(crate) fn text<'d>(d: &'d Data, member: &str) -> Option<&'d str> {
    d.get(member)?.as_text()
}

/// A member's texts: a list's, or a text as a list of one, or none.
pub(crate) fn texts<'d>(d: &'d Data, member: &str) -> Vec<&'d str> {
    match d.get(member) {
        Some(Data::Text(s)) => vec![s.as_str()],
        Some(Data::List(items)) => items.iter().filter_map(Data::as_text).collect(),
        _ => Vec::new(),
    }
}

/// The session an agent's actor id names, if the actor is an agent.
pub(crate) fn agent_session(actor: &Actor) -> Option<&str> {
    match actor {
        Actor::Agent { id, .. } => id.strip_prefix(AGENT),
        _ => None,
    }
}

/// The instant a time adds up to, carrying whole seconds out of `nanos` as
/// the profile's periods do, so that two times compare as instants.
pub(crate) fn instant(t: Timestamp) -> (i64, u32) {
    (
        t.secs.saturating_add(i64::from(t.nanos / NANOS_PER_SEC)),
        t.nanos % NANOS_PER_SEC,
    )
}

/// A folded item: its seq, its `received_at`, its id, its record and the
/// index of its write batch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Entry {
    pub seq: u64,
    pub time: Timestamp,
    pub id: String,
    pub record: Record,
    pub batch: usize,
}

impl Entry {
    pub fn kind(&self) -> Kind {
        self.record.kind
    }

    pub fn subject(&self) -> &str {
        &self.record.subject.key
    }

    pub fn inline(&self) -> &Data {
        inline(&self.record)
    }
}

/// A write batch: a run of consecutive items with one `received_at`
/// (reading 1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Batch {
    pub first: u64,
    pub last: u64,
    pub received: Timestamp,
}

/// A pair of records, the lower id first, as a link event names them.
pub(crate) type Pair = (String, String);

/// A pair's latest link event: its seq, state, id and `at` (section 4.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Linked {
    pub seq: u64,
    pub state: String,
    pub id: String,
    pub at: String,
}

/// The fields a turn id is unique among (reading 16): a turn's client,
/// session and turn.
pub(crate) type TurnKey = (Option<String>, Option<String>, Option<String>);

/// The turns of one [`TurnKey`], by position, and how many of them name
/// each prompt.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Keyed {
    pub turns: Vec<usize>,
    pub prompts: BTreeMap<Vec<String>, usize>,
}

/// The copy groups the witness events join as of the head: each turn a
/// witness of two turns names, with its group's key, the group's turn
/// with the lowest seq, and each group's turns in log order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Groups {
    of: BTreeMap<String, String>,
    members: BTreeMap<String, Vec<String>>,
}

/// What one item's push changed beside the lists it was added to, so that
/// [`Log::pop`] takes it back: a pair's link event before it, the session
/// a chat setting named first, and the turns a witness joined.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Undo {
    link: Option<(Pair, Option<Linked>)>,
    chat: Option<String>,
    joined: Option<Joined>,
}

/// A witness's join: the turns it put in a group of their own first, and
/// the group it moved into another, by key, with its turns.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Joined {
    created: Vec<String>,
    merged: Option<(String, String, Vec<String>)>,
}

/// The items folded so far, in seq order, with their write batches, and
/// each kind's items, and each kind's items of one subject, by position,
/// so that a run over one record or one batch reads only its own items.
/// Beside them, what the fold reads of one record without reading the
/// whole log: each record's acts, the turns of each turn key, the session
/// each chat setting first resolves, each pair's latest link event and the
/// pairs each record is in, the proposed pairs, and the copy groups.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Log {
    pub entries: Vec<Entry>,
    pub by_id: BTreeMap<String, usize>,
    pub batches: Vec<Batch>,
    by_kind: BTreeMap<Kind, Vec<usize>>,
    by_subject: BTreeMap<(Kind, String), Vec<usize>>,
    acts: BTreeMap<String, Vec<usize>>,
    keyed: BTreeMap<TurnKey, Keyed>,
    chat: BTreeMap<String, u64>,
    pub links: BTreeMap<Pair, Linked>,
    pairs: BTreeMap<String, BTreeSet<Pair>>,
    pub proposed: BTreeSet<Pair>,
    groups: Groups,
    aged: BTreeMap<(String, i64), Vec<usize>>,
    undo: Vec<Undo>,
}

/// The grade events that time gives (section 7.2).
pub(crate) const AGE: [&str; 4] = ["fade-tick", "rolled-off", "expired", "faded"];

/// An age event's record and the period its stamp reads in: the key an
/// age event holds back another by (reading 25).
fn aged_key(e: &Entry) -> Option<(String, i64)> {
    if e.kind() != Kind::Grade || !AGE.contains(&text(e.inline(), "event").unwrap_or_default()) {
        return None;
    }
    let stamp = RunStamp::from_data(&e.record.data)?;
    Some((e.subject().to_string(), stamp.period.0))
}

/// The session a chat setting with capture on names, which resolves its
/// cards (reading 15).
pub(crate) fn chat_session(e: &Entry) -> Option<&str> {
    let i = e.inline();
    if e.kind() != Kind::Setting {
        return None;
    }
    if text(i, "applies-to") == Some("chat") && text(i, "capture") == Some("on") {
        return texts(i, "session").first().copied();
    }
    None
}

/// The records an act names, its subject and `with`, each once.
fn act_names(e: &Entry) -> Vec<&str> {
    let mut out: Vec<&str> = Vec::new();
    for r in std::iter::once(e.subject()).chain(texts(e.inline(), "with")) {
        if !out.contains(&r) {
            out.push(r);
        }
    }
    out
}

/// A turn's key and prompt (reading 16).
fn turn_key(e: &Entry) -> (TurnKey, Vec<String>) {
    let data = &e.record.data;
    let owned = |m: &str| text(data, m).map(str::to_string);
    let prompt = texts(data, "prompt")
        .into_iter()
        .map(str::to_string)
        .collect();
    ((owned("client"), owned("session"), owned("turn")), prompt)
}

impl Log {
    /// The seq of the last item, or 0 before the first.
    pub fn head(&self) -> u64 {
        self.entries.last().map_or(0, |e| e.seq)
    }

    /// The item of an id.
    pub fn get(&self, id: &str) -> Option<&Entry> {
        self.by_id.get(id).map(|&i| &self.entries[i])
    }

    /// The items of one kind, in log order.
    pub fn of(&self, kind: Kind) -> impl Iterator<Item = &Entry> + '_ {
        self.by_kind
            .get(&kind)
            .into_iter()
            .flatten()
            .map(|&i| &self.entries[i])
    }

    /// The items of one kind whose subject is `key`, in log order.
    pub fn of_subject<'a>(
        &'a self,
        kind: Kind,
        key: &str,
    ) -> impl DoubleEndedIterator<Item = &'a Entry> + 'a {
        self.by_subject
            .get(&(kind, key.to_string()))
            .into_iter()
            .flatten()
            .map(|&i| &self.entries[i])
    }

    /// The items of write batch `b`, in log order. Seqs may skip the
    /// lines of CER's own objects (reading 54), so a batch's items are
    /// found by their seqs, not counted from 1.
    pub fn batch(&self, b: usize) -> &[Entry] {
        self.batches.get(b).map_or(&[], |w| {
            let first = self.entries.partition_point(|e| e.seq < w.first);
            let last = self.entries.partition_point(|e| e.seq <= w.last);
            self.entries.get(first..last).unwrap_or_default()
        })
    }

    /// The item at a seq, if the log holds one there.
    pub fn at(&self, seq: u64) -> Option<&Entry> {
        let i = self.entries.binary_search_by_key(&seq, |e| e.seq).ok()?;
        self.entries.get(i)
    }

    /// The acts that name a record, as subject or in `with`, in log
    /// order.
    pub fn acts_naming<'a>(&'a self, rid: &str) -> impl Iterator<Item = &'a Entry> + 'a {
        self.acts
            .get(rid)
            .into_iter()
            .flatten()
            .map(|&i| &self.entries[i])
    }

    /// The turns of a turn key, and how many name each prompt.
    pub fn keyed(&self, key: &TurnKey) -> Option<&Keyed> {
        self.keyed.get(key)
    }

    /// A record's age events whose stamp reads in `period`, in log order.
    pub fn aged<'a>(&'a self, rid: &str, period: i64) -> impl Iterator<Item = &'a Entry> + 'a {
        self.aged
            .get(&(rid.to_string(), period))
            .into_iter()
            .flatten()
            .map(|&i| &self.entries[i])
    }

    /// The seq of the first chat setting with capture on that names a
    /// session (reading 15).
    pub fn chat_on(&self, session: &str) -> Option<u64> {
        self.chat.get(session).copied()
    }

    /// The pairs a record is in, each with its latest link event.
    pub fn pairs_of<'a>(&'a self, rid: &str) -> impl Iterator<Item = (&'a Pair, &'a Linked)> + 'a {
        self.pairs
            .get(rid)
            .into_iter()
            .flatten()
            .filter_map(|p| self.links.get(p).map(|l| (p, l)))
    }

    /// A turn's copy group as of the head, in log order, or none when no
    /// witness joins it to another turn.
    pub fn copies(&self, rid: &str) -> &[String] {
        self.groups
            .of
            .get(rid)
            .and_then(|k| self.groups.members.get(k))
            .map_or(&[], Vec::as_slice)
    }

    fn seq_of(&self, id: &str) -> u64 {
        self.get(id).map_or(0, |e| e.seq)
    }

    /// Joins the two turns a witness names, unless it is a display
    /// witness, a turn's own.
    fn join(&mut self, a: &str, b: &str) -> Option<Joined> {
        if a == b {
            return None;
        }
        let mut joined = Joined::default();
        for x in [a, b] {
            if !self.groups.of.contains_key(x) {
                self.groups.of.insert(x.to_string(), x.to_string());
                self.groups
                    .members
                    .insert(x.to_string(), vec![x.to_string()]);
                joined.created.push(x.to_string());
            }
        }
        let ka = self.groups.of.get(a).cloned().unwrap_or_default();
        let kb = self.groups.of.get(b).cloned().unwrap_or_default();
        if ka != kb {
            // The copy's group moves into the subject's; a group's turns
            // are kept in log order, whichever group's key stays.
            let (kept, moved) = (ka, kb);
            let turns = self.groups.members.remove(&moved).unwrap_or_default();
            for t in &turns {
                self.groups.of.insert(t.clone(), kept.clone());
            }
            let mut all = self.groups.members.remove(&kept).unwrap_or_default();
            all.extend(turns.iter().cloned());
            all.sort_by_key(|t| self.seq_of(t));
            self.groups.members.insert(kept.clone(), all);
            joined.merged = Some((kept, moved, turns));
        }
        Some(joined)
    }

    /// Takes a witness's join back.
    fn unjoin(&mut self, joined: Joined) {
        if let Some((kept, moved, turns)) = joined.merged {
            if let Some(all) = self.groups.members.get_mut(&kept) {
                all.retain(|t| !turns.contains(t));
            }
            for t in &turns {
                self.groups.of.insert(t.clone(), moved.clone());
            }
            self.groups.members.insert(moved, turns);
        }
        for x in joined.created.iter().rev() {
            self.groups.of.remove(x);
            self.groups.members.remove(x);
        }
    }

    /// The item, checked in section 3.1's order, with whether it joins the
    /// write batch of the item before it, which it never does when `own`.
    /// Changes nothing.
    pub fn read(&self, item: &LogItem, own: bool) -> Result<(Entry, bool), Refusal> {
        let seq = item.seq.0;
        // Any seq after the head: a vault's log holds CER's own lines (its
        // genesis and checkpoints) between pneuma's, so its fact log skips
        // their seqs (reading 54).
        let head = self.head();
        if seq <= head {
            return Err(Refusal::at(
                StateError::SeqOrder,
                seq,
                format!("the seq is not after {head}"),
            ));
        }
        if !(FIRST..=LAST).contains(&instant(item.received_at)) {
            return Err(Refusal::at(
                StateError::BadRecord,
                seq,
                "received_at is no CER time, or is before 1970",
            ));
        }
        if let Some(last) = self.entries.last() {
            if instant(item.received_at) < instant(last.time) {
                return Err(Refusal::at(
                    StateError::SeqOrder,
                    seq,
                    "received before the item before it",
                ));
            }
        }
        let rec = &item.record;
        let rid = match seal(rec) {
            Ok((id, _)) => id,
            Err(e) => {
                return Err(Refusal::at(
                    StateError::BadRecord,
                    seq,
                    format!("not a pneuma/0 record: {}", e.code()),
                ))
            }
        };
        if rid != item.id || self.by_id.contains_key(rid.as_str()) {
            return Err(Refusal::at(
                StateError::BadRecord,
                seq,
                "the id is not the record's, or is logged already",
            ));
        }
        for (field, kinds) in references(rec.kind) {
            for named in field.ids(rec) {
                if !self.get(named).is_some_and(|e| kinds.contains(&e.kind())) {
                    return Err(Refusal::at(
                        StateError::UnknownRecord,
                        seq,
                        format!(
                            "{} names {named}, no logged record of its kinds",
                            field.name()
                        ),
                    ));
                }
            }
        }
        // A claim by the person or a model is checked by the place set
        // beside its record's stored default, so it follows the default.
        if rec.kind == Kind::PlaceClaim
            && !matches!(rec.actor, Actor::Service)
            && !self
                .of_subject(Kind::PlaceClaim, &rec.subject.key)
                .any(|e| matches!(e.record.actor, Actor::Service))
        {
            return Err(Refusal::at(
                StateError::UnknownRecord,
                seq,
                format!(
                    "subject names {}, whose stored default is not logged",
                    rec.subject.key
                ),
            ));
        }
        let joins = !own
            && self
                .batches
                .last()
                .is_some_and(|b| instant(b.received) == instant(item.received_at));
        let batch = if joins {
            self.batches.len() - 1
        } else {
            self.batches.len()
        };
        let of_batch = |id: &str| self.get(id).is_some_and(|e| e.batch == batch);
        let content = inline(rec);
        if rec.kind == Kind::Check
            && text(content, "check").is_some_and(|c| USES.iter().any(|(u, _)| *u == c))
        {
            if texts(content, "record").is_empty() {
                return Err(Refusal::at(
                    StateError::UnknownRecord,
                    seq,
                    "a use names no used record",
                ));
            }
            if !of_batch(&rec.subject.key) {
                return Err(Refusal::at(
                    StateError::OutsideBatch,
                    seq,
                    "a use's reply is no record of the use's write batch",
                ));
            }
        }
        if rec.kind == Kind::Witness {
            if let Some(copy) = text(content, "copy") {
                let reply = rec.subject.key.as_str();
                if reply != copy && !of_batch(reply) && !of_batch(copy) {
                    return Err(Refusal::at(
                        StateError::OutsideBatch,
                        seq,
                        "neither turn a witness joins is of its write batch",
                    ));
                }
            }
        }
        Ok((
            Entry {
                seq,
                time: item.received_at,
                id: rid.as_str().to_string(),
                record: rec.clone(),
                batch,
            },
            joins,
        ))
    }

    /// Folds a checked item in.
    pub fn push(&mut self, e: Entry, joins: bool) {
        match self.batches.last_mut() {
            Some(b) if joins => b.last = e.seq,
            _ => self.batches.push(Batch {
                first: e.seq,
                last: e.seq,
                received: e.time,
            }),
        }
        let at = self.entries.len();
        self.by_id.insert(e.id.clone(), at);
        self.by_kind.entry(e.kind()).or_default().push(at);
        self.by_subject
            .entry((e.kind(), e.subject().to_string()))
            .or_default()
            .push(at);
        let mut undo = Undo::default();
        match e.kind() {
            Kind::Act => {
                for r in act_names(&e) {
                    self.acts.entry(r.to_string()).or_default().push(at);
                }
            }
            Kind::Turn => {
                let (key, prompt) = turn_key(&e);
                let k = self.keyed.entry(key).or_default();
                k.turns.push(at);
                *k.prompts.entry(prompt).or_default() += 1;
            }
            Kind::Setting => {
                if let Some(session) = chat_session(&e) {
                    if !self.chat.contains_key(session) {
                        self.chat.insert(session.to_string(), e.seq);
                        undo.chat = Some(session.to_string());
                    }
                }
            }
            Kind::Link => {
                if let Some((a, b)) = e.subject().split_once(',') {
                    let pair = (a.to_string(), b.to_string());
                    let state = text(e.inline(), "state").unwrap_or_default().to_string();
                    if state == "proposed" {
                        self.proposed.insert(pair.clone());
                    } else {
                        self.proposed.remove(&pair);
                    }
                    let was = self.links.insert(
                        pair.clone(),
                        Linked {
                            seq: e.seq,
                            state,
                            id: e.id.clone(),
                            at: e.record.at.clone(),
                        },
                    );
                    for r in [a, b] {
                        self.pairs
                            .entry(r.to_string())
                            .or_default()
                            .insert(pair.clone());
                    }
                    undo.link = Some((pair, was));
                }
            }
            Kind::Witness => {
                if let Some(copy) = text(e.inline(), "copy") {
                    let (a, b) = (e.subject().to_string(), copy.to_string());
                    undo.joined = self.join(&a, &b);
                }
            }
            Kind::Grade => {
                if let Some(key) = aged_key(&e) {
                    self.aged.entry(key).or_default().push(at);
                }
            }
            _ => {}
        }
        self.undo.push(undo);
        self.entries.push(e);
    }

    /// Takes the last item out again, as [`Log::push`] put it in.
    pub fn pop(&mut self, joins: bool) {
        let Some(e) = self.entries.pop() else {
            return;
        };
        let undo = self.undo.pop().unwrap_or_default();
        match e.kind() {
            Kind::Act => {
                for r in act_names(&e) {
                    pop_from(&mut self.acts, r);
                }
            }
            Kind::Turn => {
                let (key, prompt) = turn_key(&e);
                if let Some(k) = self.keyed.get_mut(&key) {
                    k.turns.pop();
                    if let Some(n) = k.prompts.get_mut(&prompt) {
                        *n -= 1;
                        if *n == 0 {
                            k.prompts.remove(&prompt);
                        }
                    }
                    if k.turns.is_empty() {
                        self.keyed.remove(&key);
                    }
                }
            }
            Kind::Grade => {
                if let Some(key) = aged_key(&e) {
                    if let Some(list) = self.aged.get_mut(&key) {
                        list.pop();
                        if list.is_empty() {
                            self.aged.remove(&key);
                        }
                    }
                }
            }
            _ => {}
        }
        if let Some(session) = undo.chat {
            self.chat.remove(&session);
        }
        if let Some((pair, was)) = undo.link {
            self.proposed.remove(&pair);
            match was {
                Some(l) => {
                    if l.state == "proposed" {
                        self.proposed.insert(pair.clone());
                    }
                    self.links.insert(pair, l);
                }
                None => {
                    self.links.remove(&pair);
                    for r in [&pair.0, &pair.1] {
                        if let Some(set) = self.pairs.get_mut(r.as_str()) {
                            set.remove(&pair);
                            if set.is_empty() {
                                self.pairs.remove(r.as_str());
                            }
                        }
                    }
                }
            }
        }
        if let Some(joined) = undo.joined {
            self.unjoin(joined);
        }
        self.by_id.remove(&e.id);
        // An index left empty goes too, so the log is the one before.
        if let Some(list) = self.by_kind.get_mut(&e.kind()) {
            list.pop();
            if list.is_empty() {
                self.by_kind.remove(&e.kind());
            }
        }
        let key = (e.kind(), e.subject().to_string());
        if let Some(list) = self.by_subject.get_mut(&key) {
            list.pop();
            if list.is_empty() {
                self.by_subject.remove(&key);
            }
        }
        match self.batches.last_mut() {
            Some(b) if joins => b.last = self.entries.last().map_or(0, |x| x.seq),
            _ => {
                self.batches.pop();
            }
        }
    }
}

/// Takes the last position out of a record's list, and the list once
/// empty.
fn pop_from(lists: &mut BTreeMap<String, Vec<usize>>, key: &str) {
    if let Some(list) = lists.get_mut(key) {
        list.pop();
        if list.is_empty() {
            lists.remove(key);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pneuma_profile::{Period, RecordId, Seq, Subject, SubjectType};

    /// A field's name and the kinds it may name.
    type Row = (&'static str, &'static [&'static str]);

    /// Section 3.1's table, field by field: each kind, the fields that
    /// name logged records, and the kinds each may name.
    const TABLE: &[(&str, &[Row])] = &[
        (
            "next-prompt",
            &[("subject", &GRADED_NAMES), ("inline.prompt", &["prompt"])],
        ),
        (
            "witness",
            &[("subject", &["turn"]), ("inline.copy", &["turn"])],
        ),
        (
            "check",
            &[("subject", &GRADED_NAMES), ("inline.record", &GRADED_NAMES)],
        ),
        (
            "act",
            &[("subject", &GRADED_NAMES), ("inline.with", &GRADED_NAMES)],
        ),
        ("place-claim", &[("subject", &GRADED_NAMES)]),
        ("grade", &[("subject", &GRADED_NAMES)]),
        (
            "erasure",
            &[(
                "subject",
                &["turn", "note", "decision", "supersession", "prompt"],
            )],
        ),
        ("erasure-reapplied", &[("subject", &["erasure"])]),
        (
            "retraction",
            &[("subject", &["place-claim", "supersession", "contradiction"])],
        ),
        (
            "contradiction",
            &[("subject", &GRADED_NAMES), ("inline.note", &["note"])],
        ),
        ("supersession", &[("data.target", &GRADED_NAMES)]),
        ("link", &[("pair", &GRADED_NAMES)]),
        (
            "fold",
            &[
                ("subject", &GRADED_NAMES),
                ("inline.versions", &GRADED_NAMES),
                ("inline.carried", &GRADED_NAMES),
            ],
        ),
        ("taint", &[("inline.record", &GRADED_NAMES)]),
    ];

    const GRADED_NAMES: [&str; 4] = ["turn", "note", "decision", "supersession"];

    #[test]
    fn each_kind_checks_the_fields_of_section_3_1() {
        assert_eq!(GRADED.map(Kind::name), GRADED_NAMES);
        for kind in Kind::ALL {
            let got: Vec<(String, Vec<&str>)> = references(kind)
                .iter()
                .map(|(f, kinds)| (f.name(), kinds.iter().map(|k| k.name()).collect()))
                .collect();
            let want: Vec<(String, Vec<&str>)> = TABLE
                .iter()
                .find(|(k, _)| *k == kind.name())
                .map(|(_, fields)| {
                    fields
                        .iter()
                        .map(|(f, kinds)| ((*f).to_string(), kinds.to_vec()))
                        .collect()
                })
                .unwrap_or_default();
            assert_eq!(got, want, "{}", kind.name());
        }
        // The contract's rows name the same kinds, and each row the members
        // its fields read.
        let contract = include_str!("../../../docs/contracts/state.md");
        let rows: Vec<&str> = contract
            .split_once("| Kind | Fields that name logged records |")
            .expect("section 3.1's table")
            .1
            .lines()
            .skip(2)
            .take_while(|l| l.starts_with('|'))
            .collect();
        let mut kinds: Vec<&str> = Vec::new();
        for row in rows {
            let (first, rest) = row
                .trim_start_matches("| ")
                .split_once(" | ")
                .expect("two cells");
            for k in first.split(", ") {
                let k = k.trim_matches('`');
                kinds.push(k);
                let (_, fields) = TABLE.iter().find(|(n, _)| *n == k).expect(k);
                for (f, _) in *fields {
                    let member = f.rsplit('.').next().unwrap_or(f);
                    if f.contains('.') {
                        assert!(rest.contains(&format!("`{member}`")), "{k}: {member}");
                    }
                }
            }
        }
        let mut listed: Vec<&str> = TABLE.iter().map(|(k, _)| *k).collect();
        listed.sort_unstable();
        kinds.sort_unstable();
        assert_eq!(kinds, listed);
    }

    #[test]
    fn an_instant_carries_whole_seconds_out_of_nanos() {
        let t = |secs, nanos| Timestamp { secs, nanos };
        assert_eq!(instant(t(5, 7)), (5, 7));
        assert_eq!(instant(t(5, 2_500_000_000)), (7, 500_000_000));
        assert_eq!(instant(t(6, 1_000_000_000)), instant(t(7, 0)));
    }

    #[test]
    fn a_time_before_1970_or_past_9999_is_refused() {
        let read = |secs, nanos| {
            let item = LogItem {
                seq: pneuma_profile::Seq(1),
                received_at: Timestamp { secs, nanos },
                id: pneuma_profile::RecordId::parse(&format!("sha256:{}", "0a".repeat(32)))
                    .unwrap(),
                record: entry(1, 0).record,
            };
            let got = Log::default().read(&item, false).unwrap_err();
            assert_eq!(got.error, StateError::BadRecord, "{secs} {nanos}");
            got.detail
        };
        // At either end, and a time whose nanoseconds carry it to the end,
        // the time is taken and the record read next, which this one fails.
        for (secs, nanos) in [
            (0, 0),
            (-1, NANOS_PER_SEC),
            (253_402_300_799, NANOS_PER_SEC - 1),
            (253_402_300_798, 2 * NANOS_PER_SEC - 1),
        ] {
            assert!(
                read(secs, nanos).starts_with("not a pneuma/0 record"),
                "{secs} {nanos}"
            );
        }
        // A nanosecond before 1970, CER's first time, a nanosecond past
        // 9999, or nanoseconds that carry past it, are refused first.
        for (secs, nanos) in [
            (-1, NANOS_PER_SEC - 1),
            (-62_167_219_200, 0),
            (253_402_300_800, 0),
            (253_402_300_799, NANOS_PER_SEC),
            (i64::MAX, u32::MAX),
            (i64::MIN, 0),
        ] {
            assert_eq!(
                read(secs, nanos),
                "received_at is no CER time, or is before 1970",
                "{secs} {nanos}"
            );
        }
    }

    fn entry(seq: u64, batch: usize) -> Entry {
        Entry {
            seq,
            time: Timestamp {
                secs: i64::try_from(batch).unwrap(),
                nanos: 0,
            },
            id: format!("r{seq}"),
            record: Record {
                kind: Kind::Turn,
                subject: Subject {
                    kind: SubjectType::SelfKey,
                    key: format!("k{seq}"),
                },
                actor: Actor::Service,
                at: String::new(),
                prev: Vec::new(),
                content: Content::Inline(Data::Map(BTreeMap::new())),
                data: Data::Map(BTreeMap::new()),
            },
            batch,
        }
    }

    fn batches(log: &Log) -> Vec<(u64, u64)> {
        log.batches.iter().map(|b| (b.first, b.last)).collect()
    }

    #[test]
    fn pop_takes_back_what_push_put_in() {
        let mut log = Log::default();
        log.push(entry(1, 0), false);
        log.push(entry(2, 0), true);
        assert_eq!(batches(&log), [(1, 2)]);
        // An item that joins the last batch, and one that opens a batch.
        for (e, joins, during) in [
            (entry(3, 0), true, vec![(1, 3)]),
            (entry(3, 1), false, vec![(1, 2), (3, 3)]),
        ] {
            log.push(e, joins);
            assert_eq!(batches(&log), during);
            assert_eq!(log.at(3).map(|e| e.id.as_str()), Some("r3"));
            log.pop(joins);
            assert_eq!(batches(&log), [(1, 2)]);
            assert_eq!((log.head(), log.by_id.len()), (2, 2));
            assert!(log.get("r3").is_none());
        }
        assert_eq!(log.at(1).map(|e| e.seq), Some(1));
        assert_eq!(log.at(2).map(|e| e.seq), Some(2));
        assert!(log.at(0).is_none() && log.at(3).is_none());
    }

    /// A witness of turn `a` naming turn `b` as its copy.
    fn witness(seq: u64, a: &str, b: &str) -> Entry {
        let mut e = entry(seq, 0);
        e.record.kind = Kind::Witness;
        e.record.subject = Subject {
            kind: SubjectType::Record,
            key: a.to_string(),
        };
        let copy = BTreeMap::from([("copy".to_string(), Data::text(b))]);
        e.record.content = Content::Inline(Data::Map(copy));
        e
    }

    #[test]
    fn a_witness_taken_out_takes_its_join_back() {
        let mut log = Log::default();
        for seq in 1..=5 {
            log.push(entry(seq, 0), true);
        }
        log.push(witness(6, "r3", "r4"), true);
        log.push(witness(7, "r1", "r2"), true);
        assert_eq!(log.copies("r4"), ["r3", "r4"]);
        assert_eq!(log.copies("r1"), ["r1", "r2"]);
        let before = log.clone();
        // A join of two groups, and of a turn in none with a group, each
        // taken out again.
        for (a, b, during) in [
            ("r2", "r4", ["r1", "r2", "r3", "r4"].as_slice()),
            ("r5", "r3", &["r3", "r4", "r5"]),
        ] {
            log.push(witness(8, a, b), true);
            assert_eq!(log.copies(a), during);
            assert_eq!(log.copies(b), during);
            log.pop(true);
            assert_eq!(log, before);
        }
    }

    /// Entry `seq` as `kind`, of `subject`, with `inline` and `data`.
    fn made(seq: u64, kind: Kind, subject: &str, inline: &[(&str, Data)], data: Data) -> Entry {
        let mut e = entry(seq, 0);
        e.record.kind = kind;
        e.record.subject = Subject {
            kind: SubjectType::Record,
            key: subject.to_string(),
        };
        let map = inline.iter().map(|(k, v)| (k.to_string(), v.clone()));
        e.record.content = Content::Inline(Data::Map(map.collect()));
        e.record.data = data;
        e
    }

    #[test]
    fn an_act_a_turn_an_age_event_and_a_link_taken_out_leave_the_log_as_it_was() {
        let key = |prompt: &str| {
            let m = [
                ("client", Data::text("c")),
                ("session", Data::text("s")),
                ("turn", Data::text("t")),
                ("prompt", Data::List(vec![Data::text(prompt)])),
            ];
            Data::Map(m.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
        };
        let stamp = |period: i64| RunStamp {
            read: Seq(1),
            period: Period(period),
            rules: Vec::new(),
            engine: false,
            conclusions: Vec::new(),
            model: None,
        };
        let tick = |seq: u64| {
            let event = [("event", Data::text("fade-tick"))];
            made(seq, Kind::Grade, "r1", &event, stamp(9).to_data())
        };
        let with = [("with", Data::List(vec![Data::text("r2")]))];
        let none = || Data::Map(BTreeMap::new());
        let link = |seq: u64, pair: &str, state: &str| {
            made(
                seq,
                Kind::Link,
                pair,
                &[("state", Data::text(state))],
                none(),
            )
        };
        let mut log = Log::default();
        log.push(made(1, Kind::Turn, "k1", &[], key("p1")), false);
        log.push(entry(2, 0), true);
        log.push(made(3, Kind::Act, "r1", &with, none()), true);
        log.push(tick(4), true);
        log.push(link(5, "r1,r2", "proposed"), true);
        log.push(link(6, "r1,r3", "confirmed"), true);
        let before = log.clone();
        for e in [
            made(7, Kind::Act, "r1", &with, none()),
            made(7, Kind::Turn, "k7", &[], key("p1")),
            made(7, Kind::Turn, "k7", &[], key("p2")),
            tick(7),
            link(7, "r1,r2", "confirmed"),
            link(7, "r1,r3", "proposed"),
            link(7, "r2,r3", "proposed"),
        ] {
            log.push(e, true);
            assert_ne!(log, before);
            log.pop(true);
            assert_eq!(log, before);
        }
    }

    #[test]
    fn seqs_may_skip_the_lines_of_cer_s_own_objects() {
        // A vault's genesis at 1 and a checkpoint at 4: its fact log holds
        // 2, 3, 5 and 6 (reading 54).
        let mut log = Log::default();
        log.push(entry(2, 0), false);
        log.push(entry(3, 0), true);
        log.push(entry(5, 1), false);
        assert_eq!(batches(&log), [(2, 3), (5, 5)]);
        let seqs = |b: &[Entry]| b.iter().map(|e| e.seq).collect::<Vec<_>>();
        assert_eq!(seqs(log.batch(0)), [2, 3]);
        assert_eq!(seqs(log.batch(1)), [5]);
        assert_eq!(log.at(3).map(|e| e.seq), Some(3));
        assert_eq!(log.at(5).map(|e| e.seq), Some(5));
        assert!(log.at(1).is_none() && log.at(4).is_none() && log.at(6).is_none());
        // An item joining the batch past a gap, taken out again.
        log.push(entry(7, 1), true);
        assert_eq!(batches(&log), [(2, 3), (5, 7)]);
        assert_eq!(seqs(log.batch(1)), [5, 7]);
        log.pop(true);
        assert_eq!(batches(&log), [(2, 3), (5, 5)]);
        log.push(entry(7, 2), false);
        log.pop(false);
        assert_eq!(batches(&log), [(2, 3), (5, 5)]);
        // Read checks the seq: any after the head, none at or before it.
        let next = entry(9, 1);
        let item = |seq: u64| LogItem {
            seq: Seq(seq),
            received_at: Timestamp { secs: 1, nanos: 0 },
            id: RecordId::parse(&format!("sha256:{}", "0".repeat(64))).unwrap(),
            record: next.record.clone(),
        };
        for seq in [0, 3, 5] {
            let got = log.read(&item(seq), false).unwrap_err();
            assert_eq!((got.error, got.seq), (StateError::SeqOrder, Some(Seq(seq))));
        }
        // Past the seq check, the id is the next refusal.
        let got = log.read(&item(9), false).unwrap_err();
        assert_eq!(got.error, StateError::BadRecord);
    }

    #[test]
    fn the_indexes_follow_push_and_pop() {
        let seqs = |it: &mut dyn Iterator<Item = &Entry>| it.map(|e| e.seq).collect::<Vec<_>>();
        let mut log = Log::default();
        log.push(entry(1, 0), false);
        log.push(entry(2, 0), true);
        let before = log.clone();
        let mut grade = entry(3, 1);
        grade.record.kind = Kind::Grade;
        grade.record.subject.key = "k1".to_string();
        log.push(grade, false);
        assert_eq!(seqs(&mut log.of(Kind::Turn)), [1, 2]);
        assert_eq!(seqs(&mut log.of(Kind::Grade)), [3]);
        assert_eq!(seqs(&mut log.of_subject(Kind::Grade, "k1")), [3]);
        assert_eq!(seqs(&mut log.of_subject(Kind::Turn, "k1")), [1]);
        assert_eq!(
            seqs(&mut log.of_subject(Kind::Grade, "k2")),
            Vec::<u64>::new()
        );
        assert_eq!(seqs(&mut log.batch(0).iter()), [1, 2]);
        assert_eq!(seqs(&mut log.batch(1).iter()), [3]);
        assert!(log.batch(2).is_empty());
        // Taken out again, the log is the one before, its indexes too.
        log.pop(false);
        assert_eq!(log, before);
        assert_eq!(seqs(&mut log.of(Kind::Grade)), Vec::<u64>::new());
    }
}
