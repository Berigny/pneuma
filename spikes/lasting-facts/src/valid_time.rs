//! What held on a day, as known at a log position (E52-T03, RULE-52-03).
//!
//! Two integers make a question: the day asked about, which a statement
//! names in its own words, and the log position the answer is read as of.
//! A candidate rule set, `rules/valid-time.toml`, answers it. The set is
//! loaded here and nowhere else: it is not under the repository's `rules/`,
//! no shipped decision runs it, and the rule engine is used as it is.
//!
//! - [`Dated`] is this module's list, a version of its own over E52-T02's
//!   predicates. It adds two leads to a statement E52-T02 reads: `From day
//!   N, ` gives the statement a day, and `Retracted: ` takes it back.
//! - [`Known::read`] reads the records it is given into [`Claim`]s against
//!   the log as it stands now. A statement with no lead is E52-T02's
//!   [`derive`], unchanged. A statement with a lead is the lead, read here,
//!   and then E52-T02's `derive` over the rest. A record that is erased,
//!   withdrawn, tainted or fails the vault's check gives no claim and is
//!   listed as left out.
//! - [`resolve`] turns the claims known at the position asked into the
//!   engine's facts, runs the set once and reads its conclusions back as a
//!   [`Resolution`]: for each subject and predicate the value held, the
//!   values left undecided or nothing, and for each claim what the rules
//!   did with it.
//!
//! Plain code writes only what the engine cannot work out, since it
//! compares no two values: which claims start after the day asked, which of
//! two dated claims starts later, and which claims a retraction names. No
//! fact says which claim was captured first, so the order of capture never
//! picks a value. The module writes nothing: no record, no file and no
//! event. README.md lists the readings taken here.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use pneuma_grade::Grade;
use pneuma_match::Form;
use pneuma_profile::{RecordId, Seq};
use pneuma_recall::{RecallError, TextSource};
use pneuma_rules::{compile, parse_toml, run, Atom, Compiled, FactError, Fate, RunError};
use pneuma_vault::content_hash;

use crate::derived::{
    derive, Accepted, Citation, Fact, Predicates, Proposer, Sources, Span, Why, PREDICATES,
};

/// The candidate rule set's text.
pub const RULES: &str = include_str!("../rules/valid-time.toml");

/// The candidate rule set's id.
pub const RULES_ID: &str = "pneuma-rules-valid-time-candidate/0";

/// The id of a claim's text form, its first line.
pub const SHAPE: &str = "dated-fact/0";

/// The id of a resolution's text form, its first line.
pub const ANSWER: &str = "valid-time/0";

/// The day to ask about for the newest value: every dated claim has started
/// by then.
pub const LAST_DAY: u64 = u64::MAX;

/// The set's overturn condition that refuses a replaced claim.
const REPLACED: &str = "replaced";
/// The set's conflict: one value for a subject and a predicate.
const ONE_VALUE: &str = "one-value";

/// This module's list: E52-T02's predicates and their wordings, with two
/// leads a statement may start with. A change to a lead, or to the list
/// under it, is a new version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dated {
    /// The list's version id.
    pub version: &'static str,
    /// The predicates, and the statements that say them with no lead.
    pub base: Predicates,
    /// The lead that names a day: the text before the day's digits and the
    /// text after them.
    pub from: (&'static str, &'static str),
    /// The lead that takes a statement back. It comes before the day's
    /// lead when a statement has both.
    pub takes_back: &'static str,
}

/// The spike's dated list, for its own scripted chats.
pub const DATED: Dated = Dated {
    version: "lasting-facts-dated/0",
    base: PREDICATES,
    from: ("From day ", ", "),
    takes_back: "Retracted: ",
};

impl Dated {
    /// Whether the list can be used: a version, a list under it that can be
    /// used, and leads that start with a letter and hold no digit and
    /// nothing that ends a statement.
    pub fn well_formed(&self) -> bool {
        let plain = |s: &str| !s.contains(['.', '!', '?', '\n', '\r']);
        let digitless = |s: &str| !s.chars().any(|c| c.is_ascii_digit());
        let starts = |s: &str| s.chars().next().is_some_and(char::is_alphabetic);
        let (before, after) = self.from;
        !self.version.is_empty()
            && self.base.well_formed()
            && starts(before)
            && starts(self.takes_back)
            && !after.is_empty()
            && [before, after, self.takes_back]
                .iter()
                .all(|s| plain(s) && digitless(s))
    }
}

/// What a claim does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Says {
    /// It says the subject has the value.
    Holds,
    /// It takes back the claims that say so with the same day.
    TakesBack,
}

impl Says {
    /// The name, as a claim's text writes it.
    pub fn name(self) -> &'static str {
        match self {
            Says::Holds => "holds",
            Says::TakesBack => "takes-back",
        }
    }
}

/// One statement as read: what it says, from which day, and the bytes it
/// rests on.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Claim {
    /// Whether it says the value holds or takes that back.
    pub says: Says,
    /// The day it names, or none when it names no day.
    pub from: Option<u64>,
    /// Where the day's digits are in the cited record's part.
    pub day: Option<Span>,
    /// The subject, the predicate, the value and the records it rests on.
    /// A statement with a lead is under this module's list and its
    /// statement span runs from the lead's first byte. One with no lead is
    /// E52-T02's fact as it is.
    pub fact: Fact,
    /// Who proposed it. Plain code reads every statement with a lead.
    pub by: Proposer,
    /// The highest seq among the records it rests on: it is known at that
    /// log position and every later one.
    pub known: Seq,
    /// Its grade, as E52-T02 gives it: the lowest of its records, and at
    /// most Thin when a model proposed it.
    pub grade: Grade,
}

impl Claim {
    /// E52-T02's accepted fact as a claim that names no day.
    pub fn of(accepted: &Accepted) -> Claim {
        Claim {
            says: Says::Holds,
            from: None,
            day: None,
            fact: accepted.fact.clone(),
            by: accepted.by,
            known: accepted.cited.iter().map(|c| c.seq).max().unwrap_or(Seq(0)),
            grade: accepted.grade,
        }
    }

    /// The claim as text, the same bytes for the same claim: the shape's
    /// id, what it does, its day and where the day is written, then the
    /// fact's own text. Every number is a decimal.
    pub fn text(&self) -> String {
        let day = match (self.from, &self.day) {
            (Some(day), Some(at)) => format!("{day} {} {} {}", at.start, at.end, at.hash),
            _ => "-".to_string(),
        };
        format!(
            "{SHAPE}\nsays {}\nfrom {day}\n{}",
            self.says.name(),
            self.fact.text()
        )
    }

    /// The claim's id: the SHA-256 of its text.
    pub fn id(&self) -> String {
        content_hash(self.text().as_bytes())
    }

    /// Whether this claim, a retraction, names that one: the same subject,
    /// predicate, value and day, byte for byte.
    fn names(&self, other: &Claim) -> bool {
        let (a, b) = (&self.fact, &other.fact);
        self.from == other.from
            && (&a.subject, &a.predicate, &a.value) == (&b.subject, &b.predicate, &b.value)
    }
}

/// A lead at the start of one statement.
struct Lead {
    /// Its first byte.
    start: usize,
    /// One past its last byte, where the rest of the statement starts.
    end: usize,
    /// Whether it takes the statement back.
    takes_back: bool,
    /// The day it names, and where its digits are.
    day: Option<(u64, Range<usize>)>,
}

/// Whether a statement starts at `at`, as E52-T02 cuts a text: at the
/// text's first character, or the first after a line break, or after a
/// full stop, a question mark or an exclamation mark that a space follows.
fn starts_statement(text: &str, at: usize) -> bool {
    let Some(before) = text.get(..at) else {
        return false;
    };
    let said = before.trim_end();
    let gap = &before[said.len()..];
    said.is_empty()
        || (!gap.is_empty() && (gap.contains(['\n', '\r']) || said.ends_with(['.', '!', '?'])))
}

/// The day a text names at its start, with the length of its digits and of
/// the whole lead: a decimal with no leading zero that fits 64 bits,
/// between the lead's two texts.
fn day_lead(rest: &str, (before, after): (&str, &str)) -> Option<(u64, usize, usize)> {
    let digits = rest.strip_prefix(before)?;
    let n = digits.bytes().take_while(u8::is_ascii_digit).count();
    let (number, tail) = digits.split_at(n);
    if number.is_empty() || (n > 1 && number.starts_with('0')) || !tail.starts_with(after) {
        return None;
    }
    Some((number.parse().ok()?, n, before.len() + n + after.len()))
}

/// The leads of a text: each at the start of a statement. Whether the rest
/// of the statement comes straight after one is [`led`]'s to say.
fn leads(text: &str, list: &Dated) -> Vec<Lead> {
    let mut out: Vec<Lead> = Vec::new();
    for (start, _) in text.char_indices() {
        let rest = &text[start..];
        let back = rest.strip_prefix(list.takes_back);
        let dated = day_lead(back.unwrap_or(rest), list.from);
        if back.is_none() && dated.is_none() {
            continue;
        }
        let shift = back.map_or(0, |_| list.takes_back.len());
        let (day, length) = match dated {
            Some((day, digits, length)) => {
                let at = start + shift + list.from.0.len();
                (Some((day, at..at + digits)), shift + length)
            }
            None => (None, shift),
        };
        // No lead starts inside another: a lead holds nothing that ends a
        // statement, so no statement starts inside one.
        if starts_statement(text, start) {
            out.push(Lead {
                start,
                end: start + length,
                takes_back: back.is_some(),
                day,
            });
        }
    }
    out
}

/// The text with each lead's bytes as spaces: every other byte is where it
/// was, and E52-T02's reading skips the spaces a statement starts with.
fn blanked(text: &str, leads: &[Lead]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    for lead in leads {
        out.push_str(&text[at..lead.start]);
        out.extend(std::iter::repeat_n(' ', lead.end - lead.start));
        at = lead.end;
    }
    out.push_str(&text[at..]);
    out
}

/// One record's parts with its leads as spaces, given to E52-T02's reading
/// in place of the stored text.
struct Blanked<'a> {
    record: &'a RecordId,
    parts: Vec<(Form, String)>,
}

impl TextSource for Blanked<'_> {
    fn parts(&self, record: &RecordId) -> Result<Option<Vec<(Form, String)>>, RecallError> {
        Ok((record == self.record).then(|| self.parts.clone()))
    }
}

/// A record's seq and why it gives no claim as the log stands, with no
/// reason when it may give one: none for a record the fold holds no graded
/// record of.
fn unfit(record: &RecordId, from: &Sources<'_>) -> Result<Option<(Seq, Vec<Why>)>, RecallError> {
    let Some(stands) = from.standing.standing(record) else {
        return Ok(None);
    };
    let mut why = Vec::new();
    // An erased record has no bytes left to check.
    if stands.erased {
        why.push(Why::Erased);
    } else {
        if stands.withdrawn {
            why.push(Why::Withdrawn);
        }
        if stands.tainted {
            why.push(Why::Tainted);
        }
        if !from.verify.verified(record)? {
            why.push(Why::Unverified);
        }
    }
    Ok(Some((stands.seq, why)))
}

/// The claims one record makes under the list, in order of their ids. A
/// record that is erased, withdrawn, tainted or fails the vault's check
/// gives none, and nor does one the fold holds no graded record of: its
/// stored text is not read at all. The same log, text and list give the
/// same claims.
///
/// A statement with no lead is exactly what E52-T02's [`derive`] gives. A
/// statement with a lead is read by `derive` too, over the same bytes at
/// the same places with the lead's bytes as spaces, so every rule of that
/// reading holds for the rest of the statement: its wordings, the one cut,
/// the whole subject and value, and that no other statement of the part
/// names the subject with the predicate's words.
pub fn read(
    record: &RecordId,
    list: &Dated,
    from: &Sources<'_>,
) -> Result<Vec<Claim>, RecallError> {
    match unfit(record, from)? {
        Some((_, why)) if why.is_empty() => stated(record, list, from),
        _ => Ok(Vec::new()),
    }
}

/// The claims of a record that may give some.
fn stated(record: &RecordId, list: &Dated, from: &Sources<'_>) -> Result<Vec<Claim>, RecallError> {
    let mut out: Vec<Claim> = derive(record, &list.base, from)?
        .iter()
        .map(Claim::of)
        .collect();
    let parts = from.texts.parts(record)?.unwrap_or_default();
    let found: Vec<Vec<Lead>> = parts
        .iter()
        .map(|(form, text)| match form {
            Form::Text if list.well_formed() => leads(text, list),
            _ => Vec::new(),
        })
        .collect();
    if found.iter().any(|l| !l.is_empty()) {
        let view = Blanked {
            record,
            parts: parts
                .iter()
                .zip(&found)
                .map(|((form, text), leads)| (*form, blanked(text, leads)))
                .collect(),
        };
        let through = Sources {
            standing: from.standing,
            texts: &view,
            verify: from.verify,
        };
        for accepted in derive(record, &list.base, &through)? {
            out.extend(led(&accepted, list, &parts, &found));
        }
    }
    out.sort_by_cached_key(Claim::id);
    Ok(out)
}

/// The claim of a statement that starts with a lead, from what E52-T02
/// read after the lead: none when the statement it read starts at no lead,
/// as when a space or a line break comes between them.
fn led(
    accepted: &Accepted,
    list: &Dated,
    parts: &[(Form, String)],
    found: &[Vec<Lead>],
) -> Option<Claim> {
    let [cited] = accepted.fact.rests_on.as_slice() else {
        return None;
    };
    let (_, text) = parts.get(cited.part)?;
    let lead = found
        .get(cited.part)?
        .iter()
        .find(|l| l.end == cited.statement.start)?;
    // The statement's span is taken from the stored text, from the lead's
    // first byte. The subject and the value come after the lead, where
    // E52-T02 read the stored bytes, so their spans stand as they are.
    let day = match &lead.day {
        Some((_, digits)) => Some(Span::of(text, digits.clone())?),
        None => None,
    };
    let mut claim = Claim::of(accepted);
    claim.says = match lead.takes_back {
        true => Says::TakesBack,
        false => Says::Holds,
    };
    claim.from = lead.day.as_ref().map(|(day, _)| *day);
    claim.day = day;
    claim.fact.predicates = list.version.to_string();
    claim.fact.rests_on = vec![Citation {
        record: cited.record.clone(),
        part: cited.part,
        statement: Span::of(text, lead.start..cited.statement.end)?,
        subject: cited.subject.clone(),
        value: cited.value.clone(),
    }];
    Some(claim)
}

/// A record that supports nothing as the log stands, and why.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LeftOut {
    /// The record.
    pub record: RecordId,
    /// Its seq.
    pub seq: Seq,
    /// Each reason: erased, withdrawn, tainted or unverified.
    pub why: Vec<Why>,
}

/// What the log says, read at one position: every claim of the records
/// given, and the records left out. An answer read from it is as good as
/// the position it was read at, so it is built from the newest fold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Known {
    /// The version id of the list the claims were read under.
    pub list: String,
    /// The log position the records' standing was read at.
    pub read: Seq,
    /// The claims, each once, in order of their ids.
    pub claims: Vec<Claim>,
    /// The records that support nothing, in order of their ids.
    pub left_out: Vec<LeftOut>,
}

impl Known {
    /// Read the records under the list against the log as it stands. The
    /// order the records are given in changes nothing.
    pub fn read(
        records: &[RecordId],
        list: &Dated,
        from: &Sources<'_>,
    ) -> Result<Known, RecallError> {
        let mut claims = BTreeMap::new();
        let mut left_out = Vec::new();
        for record in records.iter().collect::<BTreeSet<_>>() {
            let Some((seq, why)) = unfit(record, from)? else {
                continue;
            };
            if why.is_empty() {
                for claim in stated(record, list, from)? {
                    claims.insert(claim.id(), claim);
                }
            } else {
                left_out.push(LeftOut {
                    record: record.clone(),
                    seq,
                    why,
                });
            }
        }
        Ok(Known {
            list: list.version.to_string(),
            read: from.standing.head(),
            claims: claims.into_values().collect(),
            left_out,
        })
    }

    /// Add a fact E52-T02's check accepted, such as a model's proposal, as
    /// a claim that names no day. It is taken only when it was checked at
    /// the position this was read at, so nothing checked against an older
    /// log comes in. Gives whether it was taken.
    pub fn add(&mut self, accepted: &Accepted) -> bool {
        if accepted.read != self.read {
            return false;
        }
        let claim = Claim::of(accepted);
        let id = claim.id();
        match self.claims.binary_search_by_key(&id, Claim::id) {
            Ok(_) => {}
            Err(at) => self.claims.insert(at, claim),
        }
        true
    }
}

/// A question: a day, and the log position the answer is read as of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Question {
    /// The day asked about.
    pub day: u64,
    /// The log position: a claim counts when every record it rests on has
    /// a seq no higher.
    pub known: Seq,
}

/// What a subject and a predicate hold.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Outcome {
    /// No claim gives a value.
    Nothing,
    /// One value holds.
    Held(String),
    /// Two values or more, and nothing ranks them: each, in byte order.
    Undecided(Vec<String>),
}

/// One claim that says a value holds, and what the rules did with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Judged {
    /// The claim.
    pub claim: Claim,
    /// Its candidate's fate in the run.
    pub fate: Fate,
    /// The ids that decided the fate, as the run's trace gives them: the
    /// overturn conditions that matched, the rule that outranks it, or the
    /// rules of the values it stands undecided against. None when held.
    pub by: Vec<String>,
    /// The ids of the retractions that name it.
    pub taken_back_by: Vec<String>,
}

impl Judged {
    /// Whether the claim gives the value that holds.
    pub fn current(&self) -> bool {
        self.fate == Fate::Held
    }

    /// Whether a later claim in force replaced it, or a dated claim
    /// outranks it.
    pub fn superseded(&self) -> bool {
        match self.fate {
            Fate::Outranked => true,
            Fate::Overturned => self.by.iter().any(|id| id == REPLACED),
            _ => false,
        }
    }

    /// Whether a retraction known at the position asked names it.
    pub fn taken_back(&self) -> bool {
        !self.taken_back_by.is_empty()
    }
}

/// One subject and predicate, as answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Topic {
    /// The subject.
    pub subject: String,
    /// The predicate.
    pub predicate: String,
    /// What it holds on the day asked.
    pub outcome: Outcome,
    /// Each claim known that says a value, in order of its id.
    pub claims: Vec<Judged>,
    /// Each retraction known, in order of its id.
    pub retractions: Vec<Claim>,
}

/// The answer to one question, the same bytes for the same log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolution {
    /// The rule set's id.
    pub rules: String,
    /// The rule set's hash.
    pub rules_hash: String,
    /// The version id of the list the claims were read under.
    pub list: String,
    /// The question.
    pub at: Question,
    /// The log position the records' standing was read at.
    pub read: Seq,
    /// Each subject and predicate with a claim known, in order.
    pub topics: Vec<Topic>,
    /// The records known at the position asked that support nothing.
    pub left_out: Vec<LeftOut>,
    /// The facts the run was given.
    pub facts: usize,
    /// The candidates the run formed.
    pub candidates: usize,
}

impl Resolution {
    /// The topic of a subject and a predicate.
    pub fn topic(&self, subject: &str, predicate: &str) -> Option<&Topic> {
        self.topics
            .iter()
            .find(|t| t.subject == subject && t.predicate == predicate)
    }

    /// The value a subject and a predicate hold: none when no claim gives
    /// one and none when two stand undecided.
    pub fn current(&self, subject: &str, predicate: &str) -> Option<&str> {
        match &self.topic(subject, predicate)?.outcome {
            Outcome::Held(value) => Some(value),
            _ => None,
        }
    }

    /// The topics left undecided, in order.
    pub fn open_conflicts(&self) -> Vec<&Topic> {
        self.topics
            .iter()
            .filter(|t| matches!(t.outcome, Outcome::Undecided(_)))
            .collect()
    }

    /// What the rules did with the claim that has this fact: none when the
    /// fact is not a claim known at the position asked.
    pub fn judged(&self, fact: &Fact) -> Option<&Judged> {
        self.topics
            .iter()
            .flat_map(|t| &t.claims)
            .find(|j| j.claim.fact == *fact)
    }

    /// Whether the fact gives the value that holds.
    pub fn is_current(&self, fact: &Fact) -> bool {
        self.judged(fact).is_some_and(Judged::current)
    }

    /// Whether a later claim in force replaced the fact, or a dated claim
    /// outranks it.
    pub fn superseded(&self, fact: &Fact) -> bool {
        self.judged(fact).is_some_and(Judged::superseded)
    }

    /// Whether a retraction known at the position asked names the fact.
    pub fn taken_back(&self, fact: &Fact) -> bool {
        self.judged(fact).is_some_and(Judged::taken_back)
    }

    /// The answer as text, the same bytes for the same answer: its shape,
    /// the rule set, the list, the question and the position read, then
    /// each topic with its outcome, its claims and its retractions, then
    /// the records left out. Every number is a decimal, and a value ends
    /// its line.
    pub fn text(&self) -> String {
        let or_none = |ids: &[String]| match ids {
            [] => "-".to_string(),
            ids => ids.join(","),
        };
        let day = |from: Option<u64>| from.map_or("-".to_string(), |d| d.to_string());
        let mut out = format!(
            "{ANSWER}\nrules {} {}\nlist {}\nday {}\nknown {}\nread {}\nfacts {} candidates {}\n",
            self.rules,
            self.rules_hash,
            self.list,
            self.at.day,
            self.at.known,
            self.read,
            self.facts,
            self.candidates
        );
        for t in &self.topics {
            out.push_str(&format!("topic {} {}\n", t.predicate, t.subject));
            match &t.outcome {
                Outcome::Nothing => out.push_str("nothing\n"),
                Outcome::Held(value) => out.push_str(&format!("held {value}\n")),
                Outcome::Undecided(values) => {
                    out.push_str("undecided\n");
                    for value in values {
                        out.push_str(&format!("between {value}\n"));
                    }
                }
            }
            for j in &t.claims {
                let c = &j.claim;
                out.push_str(&format!(
                    "claim {} {} by {} back {} from {} known {} grade {} value {}\n",
                    c.id(),
                    j.fate.code(),
                    or_none(&j.by),
                    or_none(&j.taken_back_by),
                    day(c.from),
                    c.known,
                    c.grade.name(),
                    c.fact.value
                ));
            }
            for c in &t.retractions {
                out.push_str(&format!(
                    "retraction {} from {} known {} grade {} value {}\n",
                    c.id(),
                    day(c.from),
                    c.known,
                    c.grade.name(),
                    c.fact.value
                ));
            }
        }
        for l in &self.left_out {
            let why: Vec<&str> = l.why.iter().map(|w| w.name()).collect();
            out.push_str(&format!(
                "left-out {} {} {}\n",
                l.record,
                l.seq,
                why.join(",")
            ));
        }
        out
    }
}

/// Why a question has no answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failed {
    /// The rule set refused a fact: it is not this module's set.
    Fact(FactError),
    /// The run passed a limit of the set, and concluded nothing.
    Run(RunError),
    /// The run's conclusions are not ones this module's set gives.
    Unread(&'static str),
}

/// A rule set from its text, checked: or each load code, or each finding
/// of the checker as its lint and part.
pub fn load(text: &str) -> Result<Compiled, Vec<String>> {
    let set = parse_toml(text).map_err(|e| {
        e.codes()
            .iter()
            .map(|c| c.code().to_string())
            .collect::<Vec<_>>()
    })?;
    compile(set).map_err(|found| found.iter().map(ToString::to_string).collect())
}

/// The candidate rule set, loaded and checked.
pub fn candidate() -> Result<Compiled, Vec<String>> {
    load(RULES)
}

/// The name the rules know a subject and predicate by.
fn topic_id(fact: &Fact) -> String {
    content_hash(format!("{}\n{}", fact.predicate, fact.subject).as_bytes())
}

/// Answer one question from what is known: give the rule set the claims
/// known at the position asked, run it once and read its conclusions back.
///
/// The same claims, question and rule set give the same answer, whatever
/// order the claims are in. A position past the one read answers as the
/// one read. It writes nothing.
pub fn resolve(known: &Known, at: Question, rules: &Compiled) -> Result<Resolution, Failed> {
    let seen = |c: &&Claim| c.known <= at.known;
    let named = |says: Says| {
        let mut out: Vec<(String, &Claim)> = known
            .claims
            .iter()
            .filter(seen)
            .filter(|c| c.says == says)
            .map(|c| (c.id(), c))
            .collect();
        out.sort();
        out.dedup_by(|a, b| a.0 == b.0);
        out
    };
    let (holds, backs) = (named(Says::Holds), named(Says::TakesBack));
    let atom = |parts: &[&str]| Atom::new(parts.iter().copied());
    let mut facts = rules.facts();
    let mut give = |a: Atom| facts.insert(a).map_err(Failed::Fact);
    // The text of each value, by the name the rules know it by.
    let mut values: BTreeMap<String, &str> = BTreeMap::new();
    // Each topic's dated claims, with their days.
    let mut dated: BTreeMap<String, Vec<(u64, &str)>> = BTreeMap::new();
    let mut taken_back: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (id, claim) in &holds {
        let (topic, value) = (
            topic_id(&claim.fact),
            content_hash(claim.fact.value.as_bytes()),
        );
        match claim.from {
            Some(day) => {
                give(atom(&["dated", id, &topic, &value]))?;
                if day > at.day {
                    give(atom(&["starts_after", id]))?;
                }
                dated.entry(topic).or_default().push((day, id.as_str()));
            }
            None => give(atom(&["undated", id, &topic, &value]))?,
        }
        values.insert(value, &claim.fact.value);
        let by: Vec<String> = backs
            .iter()
            .filter(|(_, back)| back.names(claim))
            .map(|(id, _)| id.clone())
            .collect();
        if !by.is_empty() {
            give(atom(&["taken_back", id]))?;
            taken_back.insert(id.as_str(), by);
        }
    }
    for claims in dated.values() {
        for (first, earlier) in claims {
            for (second, later) in claims {
                if first < second {
                    give(atom(&["later", earlier, later]))?;
                }
            }
        }
    }
    let given = facts.len();
    let run = run(&facts).map_err(Failed::Run)?;

    // What the run did with each claim: the one candidate that reads it
    // for a value.
    let mut fates: BTreeMap<&str, (Fate, &[String])> = BTreeMap::new();
    let mut candidates = 0;
    for candidate in run.trace().stages.iter().flat_map(|s| &s.candidates) {
        candidates += 1;
        if candidate.head.predicate() != "value" {
            continue;
        }
        let read = candidate
            .body
            .iter()
            .find(|a| matches!(a.predicate(), "dated" | "undated"))
            .and_then(|a| a.args().first());
        let Some(id) = read else {
            return Err(Failed::Unread("a value from no claim"));
        };
        if fates
            .insert(id.as_str(), (candidate.fate, candidate.by.as_slice()))
            .is_some()
        {
            return Err(Failed::Unread("a claim read twice"));
        }
    }
    // What each topic holds or leaves undecided, by the rules' names.
    let said = |id: &String| values.get(id).map(|v| v.to_string());
    let mut outcomes: BTreeMap<String, Outcome> = BTreeMap::new();
    for held in run.held() {
        let ("value", [topic, value]) = (held.predicate(), held.args()) else {
            continue;
        };
        let value = said(value).ok_or(Failed::Unread("a value no claim gives"))?;
        if outcomes
            .insert(topic.clone(), Outcome::Held(value))
            .is_some()
        {
            return Err(Failed::Unread("two values held"));
        }
    }
    for open in run.undecided() {
        let (ONE_VALUE, [topic]) = (open.conflict.as_str(), open.key.as_slice()) else {
            return Err(Failed::Unread("another conflict"));
        };
        let between: Option<BTreeSet<String>> = open
            .heads
            .iter()
            .map(|h| h.args().get(1).and_then(said))
            .collect();
        let between = between.ok_or(Failed::Unread("a value no claim gives"))?;
        let both = Outcome::Undecided(between.into_iter().collect());
        if outcomes.insert(topic.clone(), both).is_some() {
            return Err(Failed::Unread("held and undecided"));
        }
    }

    let mut topics: BTreeMap<(&str, &str), Topic> = BTreeMap::new();
    let mut topic_of = |fact: &'_ Fact| -> Topic {
        Topic {
            subject: fact.subject.clone(),
            predicate: fact.predicate.clone(),
            outcome: outcomes.remove(&topic_id(fact)).unwrap_or(Outcome::Nothing),
            claims: Vec::new(),
            retractions: Vec::new(),
        }
    };
    for (id, claim) in &holds {
        let key = (claim.fact.subject.as_str(), claim.fact.predicate.as_str());
        let Some((fate, by)) = fates.get(id.as_str()) else {
            return Err(Failed::Unread("a claim with no candidate"));
        };
        let judged = Judged {
            claim: (*claim).clone(),
            fate: *fate,
            by: by.to_vec(),
            taken_back_by: taken_back.remove(id.as_str()).unwrap_or_default(),
        };
        topics
            .entry(key)
            .or_insert_with(|| topic_of(&claim.fact))
            .claims
            .push(judged);
    }
    for (_, claim) in &backs {
        let key = (claim.fact.subject.as_str(), claim.fact.predicate.as_str());
        topics
            .entry(key)
            .or_insert_with(|| topic_of(&claim.fact))
            .retractions
            .push((*claim).clone());
    }
    Ok(Resolution {
        rules: rules.id().to_string(),
        rules_hash: rules.hash().to_string(),
        list: known.list.clone(),
        at,
        read: known.read,
        topics: topics.into_values().collect(),
        left_out: known
            .left_out
            .iter()
            .filter(|l| l.seq <= at.known)
            .cloned()
            .collect(),
        facts: given,
        candidates,
    })
}
