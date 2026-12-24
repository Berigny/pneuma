//! Derived facts (E52-T02, RULE-52-02): a fact that names its subject, a
//! predicate from a closed, versioned list and a value, and cites the exact
//! bytes of the records it rests on.
//!
//! A [`Fact`] is a proposal until [`check`] accepts it. Each [`Citation`]
//! names one record, one part of its stored text and three [`Span`]s there:
//! the whole statement, and inside it the subject and the value. A span is
//! a byte range with the SHA-256 of its bytes. `check` reads the fold for
//! how each record stands, the vault's own check of it and its stored text,
//! and gives either the fact as [`Accepted`] or every [`Refused`] reason,
//! each naming the citation and the span it is about.
//!
//! Plain code reads a statement in one way only: as a wording its
//! predicate's entry in the list gives, filled with the cited subject and
//! value and nothing else. A sentence the list has no wording for supports
//! nothing here, whoever proposes it. So a denial, a quotation and a
//! conditional are not read as the fact they contain.
//!
//! A fact has no grade scale of its own. It stands as the lowest of the
//! records it rests on, and at most Thin when a model proposed it, as a
//! model's note is capped (design section 5). [`Fact::text`] is the text a
//! note would hold it in. The module writes nothing: no record, no file and
//! no event. README.md lists the readings taken here.

use std::collections::BTreeSet;
use std::ops::Range;

use pneuma_grade::Grade;
use pneuma_match::Form;
use pneuma_profile::{Period, RecordId, Seq};
use pneuma_recall::{RecallError, TextSource, Verifier};
use pneuma_state::State;
use pneuma_vault::content_hash;

/// The id of a fact's text form, its first line.
pub const SHAPE: &str = "derived-fact/0";

/// Where a wording takes the subject.
const SUBJECT: &str = "{subject}";
/// Where a wording takes the value.
const VALUE: &str = "{value}";

/// One predicate of a list: its name, and the wordings that state it.
///
/// A wording is a whole statement with `{subject}` and `{value}` each once
/// and fixed text between them, as `"{subject} visits {value}."`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The predicate's name, in lowercase with hyphens.
    pub name: &'static str,
    /// The statements that say it.
    pub wordings: &'static [&'static str],
}

/// A closed list of predicates under a version id. A fact names the list it
/// was made under, and a change to a list is a new version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Predicates {
    /// The list's version id.
    pub version: &'static str,
    /// Its predicates.
    pub entries: &'static [Entry],
}

/// The spike's list. Its wordings are plain statements in the third person
/// and the first; they are made for the spike's own scripted chats.
pub const PREDICATES: Predicates = Predicates {
    version: "lasting-facts-predicates/0",
    entries: &[
        Entry {
            name: "allergic-to",
            wordings: &[
                "{subject} is allergic to {value}.",
                "{subject} am allergic to {value}.",
            ],
        },
        Entry {
            name: "born-in",
            wordings: &["{subject} was born in {value}."],
        },
        Entry {
            name: "leaves",
            wordings: &["{subject} leaves {value}."],
        },
        Entry {
            name: "lives-in",
            wordings: &["{subject} lives in {value}.", "{subject} live in {value}."],
        },
        Entry {
            name: "visits",
            wordings: &["{subject} visits {value}."],
        },
        Entry {
            name: "works-at",
            wordings: &["{subject} works at {value}.", "{subject} work at {value}."],
        },
    ],
};

impl Predicates {
    /// The entry of this name.
    pub fn entry(&self, name: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.name == name)
    }

    /// Whether the list can be used: a version, each name once and written
    /// in lowercase letters, digits and hyphens, and each entry with at
    /// least one wording, every one of them a wording.
    pub fn well_formed(&self) -> bool {
        let named = |n: &str| {
            !n.is_empty()
                && n.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        };
        let names: BTreeSet<&str> = self.entries.iter().map(|e| e.name).collect();
        !self.version.is_empty()
            && names.len() == self.entries.len()
            && self.entries.iter().all(|e| {
                named(e.name)
                    && !e.wordings.is_empty()
                    && e.wordings.iter().all(|w| Wording::of(w).is_some())
            })
    }
}

/// A wording, cut at its two slots.
struct Wording<'a> {
    /// The text before the first slot.
    lead: &'a str,
    /// The text between the slots.
    between: &'a str,
    /// The text after the second slot.
    end: &'a str,
    /// Whether the subject's slot comes first.
    subject_first: bool,
}

impl<'a> Wording<'a> {
    /// The wording a text spells: each slot once, and between them fixed
    /// text that holds a word, or nothing says where one slot ends.
    fn of(text: &'a str) -> Option<Wording<'a>> {
        let once = |slot: &str| (text.matches(slot).count() == 1).then(|| text.find(slot))?;
        let (s, v) = (once(SUBJECT)?, once(VALUE)?);
        let subject_first = s < v;
        let (first, second) = if subject_first {
            (s..s + SUBJECT.len(), v..v + VALUE.len())
        } else {
            (v..v + VALUE.len(), s..s + SUBJECT.len())
        };
        let between = text.get(first.end..second.start)?;
        between
            .chars()
            .any(char::is_alphanumeric)
            .then_some(Wording {
                lead: &text[..first.start],
                between,
                end: &text[second.end..],
                subject_first,
            })
    }

    /// The word or words that state the predicate: the text between the
    /// slots, without the spaces around it.
    fn cue(&self) -> &'a str {
        self.between.trim()
    }

    /// Whether the statement is this wording with the subject and the value
    /// exactly at these places.
    fn fits(
        &self,
        text: &str,
        s: &Range<usize>,
        subject: &Range<usize>,
        value: &Range<usize>,
    ) -> bool {
        let (a, b) = if self.subject_first {
            (subject, value)
        } else {
            (value, subject)
        };
        s.start <= a.start
            && a.end <= b.start
            && b.end <= s.end
            && text.get(s.start..a.start) == Some(self.lead)
            && text.get(a.end..b.start) == Some(self.between)
            && text.get(b.end..s.end) == Some(self.end)
    }

    /// Where the statement holds the subject and the value, read as this
    /// wording: none when it is not this wording, or when the text between
    /// the slots comes more than once, so the cut is not the only one.
    fn slots(&self, text: &str, s: &Range<usize>) -> Option<(Range<usize>, Range<usize>)> {
        let inner = text
            .get(s.clone())?
            .strip_prefix(self.lead)?
            .strip_suffix(self.end)?;
        if inner.matches(self.between).count() != 1 {
            return None;
        }
        let from = s.start + self.lead.len();
        let cut = inner.find(self.between)?;
        let a = from..from + cut;
        let b = a.end + self.between.len()..from + inner.len();
        if a.is_empty() || b.is_empty() {
            return None;
        }
        Some(if self.subject_first { (a, b) } else { (b, a) })
    }
}

/// A byte range of a record's stored text, with the SHA-256 of its bytes.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Span {
    /// The first byte.
    pub start: usize,
    /// One past the last byte.
    pub end: usize,
    /// `sha256:` and 64 hex digits, of the bytes from `start` to `end`.
    pub hash: String,
}

impl Span {
    /// The span of a range of `text`, with its hash: none for an empty
    /// range, one past the text's end or one that cuts a character.
    pub fn of(text: &str, range: Range<usize>) -> Option<Span> {
        let held = text.get(range.clone()).filter(|s| !s.is_empty())?;
        Some(Span {
            start: range.start,
            end: range.end,
            hash: content_hash(held.as_bytes()),
        })
    }

    fn range(&self) -> Range<usize> {
        self.start..self.end
    }
}

/// One record a fact rests on, and where in it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Citation {
    /// The record: its id is the hash of its sealed object, which names the
    /// hash of its stored text.
    pub record: RecordId,
    /// Which part of the record's stored text, from 0.
    pub part: usize,
    /// The whole statement: one sentence of the part, from its first
    /// character to its full stop.
    pub statement: Span,
    /// The subject, inside the statement.
    pub subject: Span,
    /// The value, inside the statement.
    pub value: Span,
}

/// A derived fact, as proposed. [`check`] decides whether it stands.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Fact {
    /// The version id of the predicate list it was made under.
    pub predicates: String,
    /// Its subject, in the cited bytes: one word.
    pub subject: String,
    /// Its predicate's name in that list.
    pub predicate: String,
    /// Its value, in the cited bytes.
    pub value: String,
    /// The records it rests on, each once.
    pub rests_on: Vec<Citation>,
}

impl Fact {
    /// The fact as text, the same bytes for the same fact: the shape's id,
    /// the list, the predicate, the subject and the value, a line each,
    /// then a line for each citation, in order of record, part and place.
    /// Every number is a decimal. This is the body a model's note would
    /// hold it in; the spike writes none.
    pub fn text(&self) -> String {
        let mut out = format!(
            "{SHAPE}\npredicates {}\npredicate {}\nsubject {}\nvalue {}\n",
            self.predicates, self.predicate, self.subject, self.value
        );
        let mut cited: Vec<&Citation> = self.rests_on.iter().collect();
        cited.sort();
        for c in cited {
            out.push_str(&format!("source {} {}", c.record, c.part));
            for s in [&c.statement, &c.subject, &c.value] {
                out.push_str(&format!(" {} {} {}", s.start, s.end, s.hash));
            }
            out.push('\n');
        }
        out
    }

    /// The fact a text spells, when [`Fact::text`] gives that text back
    /// byte for byte.
    pub fn parse(text: &str) -> Option<Fact> {
        let mut lines = text.strip_suffix('\n')?.split('\n');
        if lines.next()? != SHAPE {
            return None;
        }
        let mut field = |name: &str| Some(lines.next()?.strip_prefix(name)?.to_string());
        let (predicates, predicate) = (field("predicates ")?, field("predicate ")?);
        let (subject, value) = (field("subject ")?, field("value ")?);
        let mut rests_on = Vec::new();
        for line in lines {
            let f: Vec<&str> = line.strip_prefix("source ")?.split(' ').collect();
            let [record, part, rest @ ..] = f.as_slice() else {
                return None;
            };
            let span = |at: usize| {
                Some(Span {
                    start: rest.get(at)?.parse().ok()?,
                    end: rest.get(at + 1)?.parse().ok()?,
                    hash: (*rest.get(at + 2)?).to_string(),
                })
            };
            if rest.len() != 9 {
                return None;
            }
            rests_on.push(Citation {
                record: RecordId::parse(record)?,
                part: part.parse().ok()?,
                statement: span(0)?,
                subject: span(3)?,
                value: span(6)?,
            });
        }
        let fact = Fact {
            predicates,
            subject,
            predicate,
            value,
            rests_on,
        };
        (fact.text() == text).then_some(fact)
    }

    /// The fact's id: the SHA-256 of its text.
    pub fn id(&self) -> String {
        content_hash(self.text().as_bytes())
    }
}

/// Who proposed a fact. The caller says so, as the actor of the record
/// that held the proposal would in the product; nothing in a fact's own
/// text does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Proposer {
    /// A model, or anything else that infers. The fact is at most Thin.
    Model,
    /// Plain code, reading the record by the list's wordings: what
    /// [`derive`] gives, and nothing a model or a similarity score chose.
    Code,
}

/// Which span of a citation a refusal is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Role {
    /// The statement.
    Statement,
    /// The subject.
    Subject,
    /// The value.
    Value,
}

impl Role {
    /// The role's name.
    pub fn name(self) -> &'static str {
        match self {
            Role::Statement => "statement",
            Role::Subject => "subject",
            Role::Value => "value",
        }
    }
}

/// Why a fact is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Why {
    /// The fact names a list other than the one in force.
    UnknownList,
    /// The list has no predicate of that name.
    UnknownPredicate,
    /// The subject is not one word that starts and ends with a letter or a
    /// digit.
    BadSubject,
    /// The value is empty, holds a line break or a control character, or
    /// does not start and end with a letter or a digit.
    BadValue,
    /// It rests on no record.
    NoSource,
    /// It cites one record twice.
    RepeatedSource,
    /// The fold holds no graded record of that id at the position read.
    UnknownRecord,
    /// The record is erased.
    Erased,
    /// The person withdrew the record.
    Withdrawn,
    /// The record is tainted.
    Tainted,
    /// The vault's check of the record fails: its entry, its object's bytes
    /// or its blob.
    Unverified,
    /// The record has no such part, or the part is not text.
    NoText,
    /// The span is empty or runs past the part's end.
    OutOfRange,
    /// The span cuts a character.
    OffBoundary,
    /// The bytes there do not hash to the span's hash.
    HashDiffers,
    /// The bytes of the subject's span are not the fact's subject.
    SubjectDiffers,
    /// The bytes of the value's span are not the fact's value.
    ValueDiffers,
    /// The statement's span is not exactly one whole statement of the part.
    NotOneStatement,
    /// The span lies outside the statement.
    OutsideStatement,
    /// The statement is no wording of the predicate with the subject and
    /// the value at these places.
    NotStated,
    /// Another statement of the same part names the subject with the
    /// predicate's words, so the record does not say it once.
    Restated,
}

impl Why {
    /// The refusal's code.
    pub fn name(self) -> &'static str {
        match self {
            Why::UnknownList => "unknown-list",
            Why::UnknownPredicate => "unknown-predicate",
            Why::BadSubject => "bad-subject",
            Why::BadValue => "bad-value",
            Why::NoSource => "no-source",
            Why::RepeatedSource => "repeated-source",
            Why::UnknownRecord => "unknown-record",
            Why::Erased => "erased",
            Why::Withdrawn => "withdrawn",
            Why::Tainted => "tainted",
            Why::Unverified => "unverified",
            Why::NoText => "no-text",
            Why::OutOfRange => "out-of-range",
            Why::OffBoundary => "off-boundary",
            Why::HashDiffers => "hash-differs",
            Why::SubjectDiffers => "subject-differs",
            Why::ValueDiffers => "value-differs",
            Why::NotOneStatement => "not-one-statement",
            Why::OutsideStatement => "outside-statement",
            Why::NotStated => "not-stated",
            Why::Restated => "restated",
        }
    }
}

/// One reason a fact is refused, and what it is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Refused {
    /// The citation, by its place in the fact's `rests_on`; none for the
    /// fact's own fields.
    pub source: Option<usize>,
    /// The span of that citation; none when the reason is about the whole
    /// record, so about each of its spans.
    pub span: Option<Role>,
    /// The reason.
    pub why: Why,
}

/// How a record stands at the log position a check reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Standing {
    /// The record's seq.
    pub seq: Seq,
    /// The period it was written in.
    pub written: Period,
    /// Its final grade.
    pub grade: Grade,
    /// An erasure names it.
    pub erased: bool,
    /// The person's latest withdrawal or restore of it is a withdrawal.
    pub withdrawn: bool,
    /// Its session's taint reaches it.
    pub tainted: bool,
}

/// Where a check reads how records stand: the log folded to one position.
pub trait Standings {
    /// The position read: the seq of the last item folded.
    fn head(&self) -> Seq;
    /// How the record stands there, or none when no graded record of that
    /// id is held.
    fn standing(&self, record: &RecordId) -> Option<Standing>;
}

/// The fold grades replies, notes, decisions and supersessions, so those
/// are the records a fact can rest on through it. It holds no view of a
/// prompt.
impl Standings for State {
    fn head(&self) -> Seq {
        State::head(self)
    }

    fn standing(&self, record: &RecordId) -> Option<Standing> {
        let v = self.record(record)?;
        Some(Standing {
            seq: v.seq,
            written: v.written,
            grade: v.graded.grade,
            erased: v.erased,
            withdrawn: v.withdrawn,
            tainted: v.tainted,
        })
    }
}

/// What a check reads. Nothing here can be written through.
#[derive(Clone, Copy)]
pub struct Sources<'a> {
    /// How each record stands.
    pub standing: &'a dyn Standings,
    /// Each record's stored text.
    pub texts: &'a dyn TextSource,
    /// The vault's check of a record.
    pub verify: &'a dyn Verifier,
}

/// A record an accepted fact rests on, as the check read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cited {
    /// The record.
    pub record: RecordId,
    /// Its seq.
    pub seq: Seq,
    /// The period it was written in.
    pub written: Period,
    /// Its final grade.
    pub grade: Grade,
}

/// A fact that passed every check, at one log position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Accepted {
    /// The fact.
    pub fact: Fact,
    /// Who proposed it.
    pub by: Proposer,
    /// The log position the check read.
    pub read: Seq,
    /// The records it rests on, in the fact's order.
    pub cited: Vec<Cited>,
    /// The lowest grade among them: a fact never stands above the weakest
    /// record it rests on.
    pub counted: Grade,
    /// Its grade: `counted`, and at most Thin when a model proposed it.
    pub grade: Grade,
}

/// At most Thin, as the grade contract's cap has it for a model's record:
/// Established and Durable become Thin, and the rest stay.
fn capped(grade: Grade) -> Grade {
    match grade {
        Grade::Established | Grade::Durable => Grade::Thin,
        other => other,
    }
}

/// Whether a subject is one word: no space in it, and a letter or a digit
/// first and last.
fn is_name(s: &str) -> bool {
    is_whole(s) && !s.chars().any(char::is_whitespace)
}

/// Whether a value is whole: a letter or a digit first and last, and no
/// line break or control character.
fn is_whole(s: &str) -> bool {
    let edge = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    edge(s.chars().next()) && edge(s.chars().next_back()) && !s.chars().any(char::is_control)
}

/// The statements of a text, each from its first character to its last: a
/// statement ends at a full stop, a question mark or an exclamation mark
/// that a space or the text's end follows, and at a line break.
fn statements(text: &str) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut push = |r: Range<usize>| {
        let piece = &text[r.clone()];
        let from = r.start + (piece.len() - piece.trim_start().len());
        let kept = piece.trim().len();
        if kept > 0 {
            out.push(from..from + kept);
        }
    };
    let mut start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let next = chars.peek().map(|(_, n)| *n);
        let end = match c {
            '\n' | '\r' => Some(at),
            '.' | '!' | '?' if next.is_none_or(char::is_whitespace) => Some(at + c.len_utf8()),
            _ => None,
        };
        if let Some(end) = end {
            push(start..end);
            start = end;
        }
    }
    push(start..text.len());
    out
}

/// Whether `text` holds `words` as whole words: no letter or digit right
/// before or right after.
fn has_words(text: &str, words: &str) -> bool {
    text.match_indices(words).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + words.len()..].chars().next();
        !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
    })
}

/// A span's bytes in a part's text, or why it has none.
fn held<'t>(text: &'t str, span: &Span) -> Result<&'t str, Why> {
    if span.start >= span.end || span.end > text.len() {
        return Err(Why::OutOfRange);
    }
    text.get(span.range()).ok_or(Why::OffBoundary)
}

/// Check a proposed fact against the log as folded, the stored text and the
/// vault's own check, and give it accepted or every reason it is refused,
/// in the fact's order: its own fields, then each citation, the record
/// before its spans.
///
/// A record that is erased, withdrawn or tainted supports nothing, nor one
/// the vault's check fails, and one clean citation does not make up for
/// another. The same fact against the same log, text and list gives the
/// same answer. It writes nothing.
pub fn check(
    fact: &Fact,
    by: Proposer,
    list: &Predicates,
    from: &Sources<'_>,
) -> Result<Result<Accepted, Vec<Refused>>, RecallError> {
    let mut out = Vec::new();
    let mut refuse = |source: Option<usize>, span: Option<Role>, why: Why| {
        out.push(Refused { source, span, why });
    };
    let known = fact.predicates == list.version;
    let entry = list.entry(&fact.predicate).filter(|_| known);
    if !known {
        refuse(None, None, Why::UnknownList);
    } else if entry.is_none() {
        refuse(None, None, Why::UnknownPredicate);
    }
    if !is_name(&fact.subject) {
        refuse(None, None, Why::BadSubject);
    }
    if !is_whole(&fact.value) {
        refuse(None, None, Why::BadValue);
    }
    if fact.rests_on.is_empty() {
        refuse(None, None, Why::NoSource);
    }
    let mut seen = BTreeSet::new();
    let mut cited = Vec::new();
    for (n, c) in fact.rests_on.iter().enumerate() {
        let at = Some(n);
        if !seen.insert(&c.record) {
            refuse(at, None, Why::RepeatedSource);
            continue;
        }
        let Some(stands) = from.standing.standing(&c.record) else {
            refuse(at, None, Why::UnknownRecord);
            continue;
        };
        // An erased record has no bytes left to read or to check.
        if stands.erased {
            refuse(at, None, Why::Erased);
            continue;
        }
        if stands.withdrawn {
            refuse(at, None, Why::Withdrawn);
        }
        if stands.tainted {
            refuse(at, None, Why::Tainted);
        }
        // Bytes the vault does not stand behind are not read as a source.
        if !from.verify.verified(&c.record)? {
            refuse(at, None, Why::Unverified);
            continue;
        }
        let parts = from.texts.parts(&c.record)?.unwrap_or_default();
        let Some((Form::Text, text)) = parts.get(c.part) else {
            refuse(at, None, Why::NoText);
            continue;
        };
        let mut matched = true;
        for (role, span) in [
            (Role::Statement, &c.statement),
            (Role::Subject, &c.subject),
            (Role::Value, &c.value),
        ] {
            let why = match held(text, span) {
                Ok(bytes) if content_hash(bytes.as_bytes()) == span.hash => continue,
                Ok(_) => Why::HashDiffers,
                Err(why) => why,
            };
            refuse(at, Some(role), why);
            matched = false;
        }
        if matched {
            for (span, why) in reading(fact, entry, c, text) {
                refuse(at, Some(span), why);
            }
        }
        cited.push(Cited {
            record: c.record.clone(),
            seq: stands.seq,
            written: stands.written,
            grade: stands.grade,
        });
    }
    let Some(counted) = cited
        .iter()
        .map(|r| r.grade)
        .min()
        .filter(|_| out.is_empty())
    else {
        return Ok(Err(out));
    };
    Ok(Ok(Accepted {
        fact: fact.clone(),
        by,
        read: from.standing.head(),
        cited,
        counted,
        grade: match by {
            Proposer::Model => capped(counted),
            Proposer::Code => counted,
        },
    }))
}

/// Why a citation whose spans hold their bytes does not state the fact.
fn reading(fact: &Fact, entry: Option<&Entry>, c: &Citation, text: &str) -> Vec<(Role, Why)> {
    let (s, subject, value) = (c.statement.range(), c.subject.range(), c.value.range());
    let mut out = Vec::new();
    if text.get(subject.clone()) != Some(fact.subject.as_str()) {
        out.push((Role::Subject, Why::SubjectDiffers));
    }
    if text.get(value.clone()) != Some(fact.value.as_str()) {
        out.push((Role::Value, Why::ValueDiffers));
    }
    let all = statements(text);
    if !all.contains(&s) {
        out.push((Role::Statement, Why::NotOneStatement));
    }
    for (role, span) in [(Role::Subject, &subject), (Role::Value, &value)] {
        if span.start < s.start || span.end > s.end {
            out.push((role, Why::OutsideStatement));
        }
    }
    // The wording is read only of a whole statement that holds both spans
    // and the fact's own subject and value.
    let Some(entry) = entry.filter(|_| out.is_empty()) else {
        return out;
    };
    let wordings: Vec<Wording<'_>> = entry
        .wordings
        .iter()
        .filter_map(|w| Wording::of(w))
        .collect();
    if !wordings.iter().any(|w| w.fits(text, &s, &subject, &value)) {
        out.push((Role::Statement, Why::NotStated));
        return out;
    }
    // A record that says it again elsewhere, as in a correction, does not
    // say it once: which statement holds is for the rules over time to
    // settle (E52-T03), not for the reader of one sentence.
    let again = all.iter().filter(|other| **other != s).any(|other| {
        let piece = &text[other.clone()];
        has_words(piece, &fact.subject) && wordings.iter().any(|w| has_words(piece, w.cue()))
    });
    if again {
        out.push((Role::Statement, Why::Restated));
    }
    out
}

/// The facts plain code reads in one record by the list's wordings, each
/// checked as [`check`] checks a proposal, in order of part, statement and
/// list. A record that is erased, withdrawn, tainted or fails the vault's
/// check gives none. The same log, text and list give the same facts.
pub fn derive(
    record: &RecordId,
    list: &Predicates,
    from: &Sources<'_>,
) -> Result<Vec<Accepted>, RecallError> {
    let mut out: Vec<Accepted> = Vec::new();
    let clean = from
        .standing
        .standing(record)
        .is_some_and(|s| !(s.erased || s.withdrawn || s.tainted));
    if !clean || !from.verify.verified(record)? {
        return Ok(out);
    }
    let parts = from.texts.parts(record)?.unwrap_or_default();
    for (part, (form, text)) in parts.iter().enumerate() {
        if *form != Form::Text {
            continue;
        }
        for s in statements(text) {
            for entry in list.entries {
                for w in entry.wordings.iter().filter_map(|w| Wording::of(w)) {
                    let Some((subject, value)) = w.slots(text, &s) else {
                        continue;
                    };
                    let spans = (
                        Span::of(text, s.clone()),
                        Span::of(text, subject.clone()),
                        Span::of(text, value.clone()),
                    );
                    let (Some(statement), Some(at), Some(holds)) = spans else {
                        continue;
                    };
                    let fact = Fact {
                        predicates: list.version.to_string(),
                        subject: text[subject].to_string(),
                        predicate: entry.name.to_string(),
                        value: text[value].to_string(),
                        rests_on: vec![Citation {
                            record: record.clone(),
                            part,
                            statement,
                            subject: at,
                            value: holds,
                        }],
                    };
                    if out.iter().any(|a| a.fact == fact) {
                        continue;
                    }
                    if let Ok(accepted) = check(&fact, Proposer::Code, list, from)? {
                        out.push(accepted);
                    }
                }
            }
        }
    }
    Ok(out)
}
