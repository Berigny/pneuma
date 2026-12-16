//! Reading a batch (contract, sections 2.1 to 2.3): its values in their
//! forms, every problem as a code and a JSON pointer in reading order, and
//! log order between items.

use std::collections::BTreeSet;

use pneuma_evidence::json::Value;
use pneuma_place::Category;

use crate::error::{BuildError, Problem, Refused};

/// The largest seq, period or tick count: 2^53 - 1, as every number of the
/// profile (contract, section 2.1).
pub(crate) const SAFE_INT: u64 = (1 << 53) - 1;

/// The largest count of one factor: 2^32 - 1 (grades contract, section
/// 1.2).
pub(crate) const MAX_COUNT: u64 = (1 << 32) - 1;

/// The digits of 2^53 - 1: a longer run of digits is out of range before it
/// is read as a number, however many digits it has (reading 72).
const SAFE_DIGITS: usize = 16;

/// The pointer to member `name` of the value at `at` (RFC 6901).
pub(crate) fn pointer(at: &str, name: &str) -> String {
    format!("{at}/{}", name.replace('~', "~0").replace('/', "~1"))
}

/// The pointer to entry `i` of the list at `at`.
pub(crate) fn entry(at: &str, i: usize) -> String {
    format!("{at}/{i}")
}

/// Member `name` of an object and its pointer, when it has one.
pub(crate) fn member<'v>(v: &'v Value, name: &str, at: &str) -> Option<(&'v Value, String)> {
    v.get(name).map(|m| (m, pointer(at, name)))
}

/// A record id: `sha256:` and 64 lowercase hex.
pub(crate) fn is_record_id(s: &str) -> bool {
    s.strip_prefix("sha256:")
        .is_some_and(|h| h.len() == 64 && is_lower_hex(h))
}

/// A session key: 32 lowercase hex (profile contract, section 2.2).
pub(crate) fn is_session_key(s: &str) -> bool {
    s.len() == 32 && is_lower_hex(s)
}

fn is_lower_hex(s: &str) -> bool {
    s.bytes()
        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// A decimal without a leading zero: `0|[1-9][0-9]*`.
fn is_decimal(s: &str) -> bool {
    s == "0" || (!s.is_empty() && !s.starts_with('0') && s.bytes().all(|b| b.is_ascii_digit()))
}

/// A place: any category but the core (design 3).
pub(crate) fn place_of(s: &str) -> Option<Category> {
    Category::parse(s).filter(|c| !c.is_core())
}

/// Whether a place is open: the modes from install, anything else only
/// when the open set names it (design 3; place contract, section 7).
pub(crate) fn is_open(c: Category, open: &BTreeSet<Category>) -> bool {
    is_mode(c) || open.contains(&c)
}

/// A mode: one of blocks 1 to 6, with no kind.
pub(crate) fn is_mode(c: Category) -> bool {
    c.depth() == 1 && (1..=6).contains(&c.top_block())
}

/// Every pair (earlier, later) of the items, each a seq and an id, in which
/// the second comes later in the log: log order, seqs compared as numbers
/// (contract, section 2.2). The seqs of a batch are distinct.
pub(crate) fn later(items: &[(u64, String)]) -> Vec<(String, String)> {
    let mut ordered = items.to_vec();
    ordered.sort();
    let mut out = Vec::new();
    for (i, (_, e)) in ordered.iter().enumerate() {
        for (_, c) in &ordered[i + 1..] {
            out.push((e.clone(), c.clone()));
        }
    }
    out
}

/// A taint of a batch: its session, the seq it taints from, and whether it
/// taints a record at that seq too, as a model's flag of a turn does.
pub(crate) type TaintFrom = (String, u64, bool);

/// Whether a record's session is tainted at its seq: some taint event of
/// its session at an earlier seq, or a flag from its seq or before
/// (design 7, "Taint").
pub(crate) fn tainted(session: Option<&str>, seq: Option<u64>, taints: &[TaintFrom]) -> bool {
    match (session, seq) {
        (Some(s), Some(at)) => taints
            .iter()
            .any(|(t, from, own)| t == s && (*from < at || (*own && *from == at))),
        _ => false,
    }
}

/// The reader of one batch: the problems so far, the run's seq, and the
/// ids and seqs the batch has given.
#[derive(Default)]
pub(crate) struct Reader {
    problems: Vec<Problem>,
    read: Option<u64>,
    ids: BTreeSet<String>,
    seqs: BTreeSet<u64>,
}

impl Reader {
    /// The reader of a batch, which must be an object of these members, or
    /// its refusal at `""` when it is no object.
    pub(crate) fn batch(batch: &Value, members: &[&str]) -> Result<Reader, Refused> {
        let mut r = Reader::default();
        if r.members(batch, members, &[], "") {
            Ok(r)
        } else {
            Err(Refused {
                problems: r.problems,
            })
        }
    }

    /// Notes a problem.
    pub(crate) fn bad(&mut self, code: BuildError, at: &str) {
        self.problems.push(Problem {
            code,
            at: at.to_string(),
        });
    }

    /// Whether the value is an object; each member it has that is neither
    /// required nor optional, in its order, then each required member it
    /// lacks, in `required`'s order, is a problem at that member.
    pub(crate) fn members(
        &mut self,
        v: &Value,
        required: &[&str],
        optional: &[&str],
        at: &str,
    ) -> bool {
        let Some(members) = v.as_object() else {
            self.bad(BuildError::BadInput, at);
            return false;
        };
        for (name, _) in members {
            if !required.contains(&name.as_str()) && !optional.contains(&name.as_str()) {
                self.bad(BuildError::BadInput, &pointer(at, name));
            }
        }
        for name in required {
            if v.get(name).is_none() {
                self.bad(BuildError::BadInput, &pointer(at, name));
            }
        }
        true
    }

    /// The entries of a list. A missing member gives none, its problem
    /// already noted; a value that is no list is a problem.
    pub(crate) fn list<'v>(&mut self, v: Option<&'v Value>, at: &str) -> &'v [Value] {
        match v {
            None => &[],
            Some(Value::Array(items)) => items,
            Some(_) => {
                self.bad(BuildError::BadInput, at);
                &[]
            }
        }
    }

    /// A string that passes `ok`.
    pub(crate) fn text(
        &mut self,
        v: &Value,
        ok: impl Fn(&str) -> bool,
        at: &str,
    ) -> Option<String> {
        match v.as_str() {
            Some(s) if ok(s) => Some(s.to_string()),
            _ => {
                self.bad(BuildError::BadInput, at);
                None
            }
        }
    }

    /// A record id.
    pub(crate) fn record_id(&mut self, v: &Value, at: &str) -> Option<String> {
        self.text(v, is_record_id, at)
    }

    /// A session key.
    pub(crate) fn session_key(&mut self, v: &Value, at: &str) -> Option<String> {
        self.text(v, is_session_key, at)
    }

    /// One of `choices`.
    pub(crate) fn one_of(&mut self, v: &Value, choices: &[&str], at: &str) -> Option<String> {
        self.text(v, |s| choices.contains(&s), at)
    }

    /// A boolean.
    pub(crate) fn flag(&mut self, v: &Value, at: &str) -> Option<bool> {
        if let Value::Bool(b) = v {
            return Some(*b);
        }
        self.bad(BuildError::BadInput, at);
        None
    }

    /// A decimal string without a leading zero, of at most `most`, as a
    /// number. Its digits are counted before it is read, so a value of any
    /// length past the bound is refused like any other (reading 72).
    pub(crate) fn decimal(&mut self, v: &Value, at: &str, most: u64) -> Option<u64> {
        let text = self.text(v, is_decimal, at)?;
        let n = (text.len() <= SAFE_DIGITS)
            .then(|| text.parse::<u64>().ok())
            .flatten()
            .filter(|n| *n <= most);
        if n.is_none() {
            self.bad(BuildError::BadInput, at);
        }
        n
    }

    /// A place.
    pub(crate) fn place(&mut self, v: &Value, at: &str) -> Option<String> {
        self.text(v, |s| place_of(s).is_some(), at)
    }

    /// "also" entries: places, none repeated and none the address beside
    /// them; a repeat, or the address, is `bad-also` at that entry.
    pub(crate) fn entries(&mut self, v: &Value, address: Option<&str>, at: &str) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for (i, a) in self.list(Some(v), at).iter().enumerate() {
            let w = entry(at, i);
            let Some(got) = self.place(a, &w) else {
                continue;
            };
            if out.contains(&got) || Some(got.as_str()) == address {
                self.bad(BuildError::BadAlso, &w);
                continue;
            }
            out.push(got);
        }
        out
    }

    /// The pairs, trios and kinds open as of the run's seq. Modes are open
    /// from install and never listed (reading 6), so a mode, the core, a
    /// value that is no category, or a repeat, is a problem at that entry.
    pub(crate) fn open(&mut self, v: Option<&Value>, at: &str) -> BTreeSet<Category> {
        let mut out = BTreeSet::new();
        for (i, a) in self.list(v, at).iter().enumerate() {
            match a.as_str().and_then(Category::parse) {
                Some(c) if c.depth() > 1 || c.top_block() > 6 => {
                    if !out.insert(c) {
                        self.bad(BuildError::BadInput, &entry(at, i));
                    }
                }
                _ => self.bad(BuildError::BadInput, &entry(at, i)),
            }
        }
        out
    }

    /// The batch's `read_seq`, which every other seq is checked against.
    pub(crate) fn read_seq(&mut self, batch: &Value) -> Option<u64> {
        let (v, at) = member(batch, "read_seq", "")?;
        self.read = self.decimal(v, &at, SAFE_INT);
        self.read
    }

    /// A record or claim id no other item of the batch has.
    pub(crate) fn new_id(&mut self, v: &Value, at: &str) -> Option<String> {
        let id = self.record_id(v, at)?;
        if !self.ids.insert(id.clone()) {
            self.bad(BuildError::RepeatedId, at);
            return None;
        }
        Some(id)
    }

    /// A seq no other item of the batch has, at or before the run's.
    pub(crate) fn new_seq(&mut self, v: &Value, at: &str) -> Option<u64> {
        let s = self.decimal(v, at, SAFE_INT)?;
        if !self.seqs.insert(s) {
            self.bad(BuildError::RepeatedSeq, at);
        }
        if self.read.is_some_and(|read| s > read) {
            self.bad(BuildError::AfterRead, at);
        }
        Some(s)
    }

    /// The batch's taints, `{session, seq, source}` each, the source one
    /// of the evidence set's tool kinds, `received` or `flag`, and a
    /// flag's `from`, the seq of the turn it flagged, at or before its own
    /// (contract, sections 4.1, 5.1 and 7.1).
    pub(crate) fn taints(&mut self, batch: &Value, tools: &BTreeSet<String>) -> Vec<TaintFrom> {
        let mut out = Vec::new();
        for (i, t) in self.list(batch.get("taints"), "/taints").iter().enumerate() {
            let at = entry("/taints", i);
            if !self.members(t, &["session", "seq", "source"], &["from"], &at) {
                continue;
            }
            let s = member(t, "session", &at).and_then(|(v, w)| self.session_key(v, &w));
            let seq = member(t, "seq", &at).and_then(|(v, w)| self.new_seq(v, &w));
            let source = member(t, "source", &at).and_then(|(v, w)| {
                self.text(v, |k| k == RECEIVED || k == FLAG || tools.contains(k), &w)
            });
            let start = member(t, "from", &at).and_then(|(v, w)| self.decimal(v, &w, SAFE_INT));
            let flag = source.as_deref() == Some(FLAG);
            let has_from = t.get("from").is_some();
            if flag && !has_from {
                self.bad(BuildError::BadInput, &at);
                continue;
            }
            if source.is_some() && !flag && has_from {
                self.bad(BuildError::BadInput, &pointer(&at, "from"));
                continue;
            }
            if let (Some(start), Some(seq)) = (start, seq) {
                if start > seq {
                    self.bad(BuildError::BadInput, &pointer(&at, "from"));
                    continue;
                }
            }
            match (s, seq, flag, start) {
                (Some(s), Some(_), true, Some(start)) => out.push((s, start, true)),
                (Some(s), Some(seq), false, _) => out.push((s, seq, false)),
                _ => {}
            }
        }
        out
    }

    /// The batch, refused with every problem, or accepted.
    pub(crate) fn finish(self) -> Result<(), Refused> {
        if self.problems.is_empty() {
            Ok(())
        } else {
            Err(Refused {
                problems: self.problems,
            })
        }
    }
}

/// A taint's source beside the tool kinds: a tainted record received in
/// `hits[]` or from `get` (design 7, "Taint").
pub const RECEIVED: &str = "received";

/// A taint's source for a model's flag of a turn of its own session: the
/// session is tainted from the flagged turn on (design 6, "Write tools").
pub const FLAG: &str = "flag";
