//! The exact index (contract, section 2): each record's term ids under the
//! scope its record names, rebuilt from the log one item at a time, kept
//! in memory, and written as canonical bytes for a sealed snapshot.

use std::collections::{BTreeMap, BTreeSet};

use pneuma_match::{Form, TEXT_VIEW_VERSION};
use pneuma_profile::{Content, Data, FactLog, Kind, LogItem, RecordId, Seq};
use pneuma_vault::Key;

use crate::error::RecallError;
use crate::terms::{record_terms, TermId, NORMALISER};

mod snapshot;
pub use snapshot::OpenedIndex;

/// The first line of the index's bytes.
pub const INDEX_FORMAT: &str = "pneuma-exact-index/0";

/// The id of the form an index is saved in (contract section 2.3a): the
/// same index, with each record's id written once.
pub const SAVED_FORMAT: &str = "pneuma-exact-index/1";

/// The kinds the index holds: the graded records, each with a blob
/// (contract, section 2.1).
pub const INDEXED: [Kind; 4] = [Kind::Turn, Kind::Note, Kind::Decision, Kind::Supersession];

/// The read scope a record belongs to and a caller searches by default:
/// its client and its project scope key (design 7, step 1). It is the
/// first part of every index key, so a lookup never reaches another
/// scope's rows.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Scope {
    /// The client, as the profile names it.
    pub client: String,
    /// The project's scope key, 32 lowercase hex digits.
    pub scope: String,
}

/// Where the index reads a record's redacted text: its parts, each a text
/// or a JSON payload, in order. None when the record has no text to read.
pub trait TextSource {
    /// The record's parts.
    fn parts(&self, record: &RecordId) -> Result<Option<Vec<(Form, String)>>, RecallError>;
}

/// A text source in memory, for tests and scripted vaults.
#[derive(Clone, Debug, Default)]
pub struct MemTexts(BTreeMap<RecordId, Vec<(Form, String)>>);

impl MemTexts {
    /// An empty source.
    pub fn new() -> MemTexts {
        MemTexts::default()
    }

    /// Give `record` these parts.
    pub fn insert(&mut self, record: RecordId, parts: Vec<(Form, String)>) {
        self.0.insert(record, parts);
    }
}

impl TextSource for MemTexts {
    fn parts(&self, record: &RecordId) -> Result<Option<Vec<(Form, String)>>, RecallError> {
        Ok(self.0.get(record).cloned())
    }
}

/// What the index keeps of a record it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Doc {
    /// Its seq.
    pub seq: Seq,
    /// Its kind.
    pub kind: Kind,
    /// Its capture path, for a turn.
    pub path: Option<String>,
    /// Its read scope.
    pub scope: Scope,
}

/// A held record and the handle its postings name it by.
#[derive(Clone, Debug)]
struct Held {
    doc: Doc,
    handle: usize,
}

/// The exact index: every held record, and for each scope and term id the
/// records holding that term. Kept in memory and rebuilt from the log.
///
/// Each held record gets a handle, the next unused position in `ids`, so
/// its id is held once however many terms it has. A posting is the sorted
/// handles of the records holding its term. Handles follow the order
/// records were applied, not id order; [`ExactIndex::lookup`] and
/// [`ExactIndex::bytes`] give ids in id order.
#[derive(Clone)]
pub struct ExactIndex {
    key: Key,
    seq: Seq,
    docs: BTreeMap<RecordId, Held>,
    ids: Vec<Option<RecordId>>,
    postings: BTreeMap<Scope, BTreeMap<TermId, Vec<usize>>>,
}

impl PartialEq for ExactIndex {
    fn eq(&self, other: &ExactIndex) -> bool {
        self.bytes() == other.bytes()
    }
}

impl Eq for ExactIndex {}

impl std::fmt::Debug for ExactIndex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ExactIndex")
            .field("seq", &self.seq)
            .field("docs", &self.docs.len())
            .finish_non_exhaustive()
    }
}

impl ExactIndex {
    /// An empty index under the vault's term key, before seq 1.
    pub fn new(key: &Key) -> ExactIndex {
        ExactIndex {
            key: key.clone(),
            seq: Seq(0),
            docs: BTreeMap::new(),
            ids: Vec::new(),
            postings: BTreeMap::new(),
        }
    }

    /// The index of a log's items up to seq `at`, applied one at a time.
    pub fn rebuild(
        log: &dyn FactLog,
        at: Seq,
        texts: &dyn TextSource,
        key: &Key,
    ) -> Result<ExactIndex, RecallError> {
        let mut ix = ExactIndex::new(key);
        for item in log.upto(at) {
            ix.apply(item, texts)?;
        }
        ix.shrink();
        Ok(ix)
    }

    /// Give back the spare capacity postings grew while being built.
    fn shrink(&mut self) {
        for rows in self.postings.values_mut() {
            for handles in rows.values_mut() {
                handles.shrink_to_fit();
            }
        }
        self.ids.shrink_to_fit();
    }

    /// Hold `id`, or keep it, and give its handle.
    fn hold(&mut self, id: &RecordId, doc: Doc) -> usize {
        if let Some(held) = self.docs.get_mut(id) {
            held.doc = doc;
            return held.handle;
        }
        let handle = self.ids.len();
        self.ids.push(Some(id.clone()));
        self.docs.insert(id.clone(), Held { doc, handle });
        handle
    }

    /// Apply the next log item (section 2.2): a record of an indexed kind
    /// with a blob is held under its scope with its distinct terms, and an
    /// erasure takes its record's rows out. `seq-order` for an item at or
    /// before the last one applied, and nothing changes.
    pub fn apply(&mut self, item: &LogItem, texts: &dyn TextSource) -> Result<(), RecallError> {
        if item.seq <= self.seq {
            return Err(RecallError::SeqOrder);
        }
        let r = &item.record;
        if r.kind == Kind::Erasure {
            if let Some(id) = RecordId::parse(&r.subject.key) {
                self.drop_record(&id);
            }
        } else if let Some(doc) = document(item) {
            let parts = texts.parts(&item.id)?.unwrap_or_default();
            let borrowed: Vec<(Form, &str)> = parts.iter().map(|(f, t)| (*f, t.as_str())).collect();
            let terms: BTreeSet<String> = record_terms(&borrowed).into_iter().collect();
            self.insert_terms(&item.id, doc, terms);
        }
        self.seq = item.seq;
        Ok(())
    }

    fn insert_terms(&mut self, id: &RecordId, doc: Doc, terms: BTreeSet<String>) {
        let scope = doc.scope.clone();
        let handle = self.hold(id, doc);
        if !terms.is_empty() {
            let rows = self.postings.entry(scope).or_default();
            for term in terms {
                let handles = rows.entry(TermId::of(&self.key, &term)).or_default();
                if let Err(at) = handles.binary_search(&handle) {
                    handles.insert(at, handle);
                }
            }
        }
    }

    /// Take a record and its rows out.
    fn drop_record(&mut self, id: &RecordId) {
        let Some(Held { doc, handle }) = self.docs.remove(id) else {
            return;
        };
        if let Some(slot) = self.ids.get_mut(handle) {
            *slot = None;
        }
        if let Some(rows) = self.postings.get_mut(&doc.scope) {
            rows.retain(|_, handles| {
                if let Ok(at) = handles.binary_search(&handle) {
                    handles.remove(at);
                }
                !handles.is_empty()
            });
            if rows.is_empty() {
                self.postings.remove(&doc.scope);
            }
        }
    }

    /// The ids a posting's handles name, in id order.
    fn ids_of(&self, handles: &[usize]) -> Vec<&RecordId> {
        let mut ids: Vec<&RecordId> = handles
            .iter()
            .filter_map(|h| self.ids.get(*h)?.as_ref())
            .collect();
        ids.sort_unstable();
        ids
    }

    /// The last seq applied, 0 before the first.
    pub fn seq(&self) -> Seq {
        self.seq
    }

    /// A held record.
    pub fn doc(&self, id: &RecordId) -> Option<&Doc> {
        self.docs.get(id).map(|held| &held.doc)
    }

    /// A term's id under this index's key.
    pub fn term_id(&self, term: &str) -> TermId {
        TermId::of(&self.key, term)
    }

    /// The records of `scope` holding the term, in id order, or none when
    /// the scope holds no such term. Nothing is created by a lookup.
    pub fn lookup(&self, scope: &Scope, term: &TermId) -> Option<Vec<&RecordId>> {
        Some(self.ids_of(self.postings.get(scope)?.get(term)?))
    }

    /// The index as bytes (section 2.3): the format line, the normaliser
    /// and text view versions, the Unicode version of std's lowercasing
    /// (`char::UNICODE_VERSION`), the last seq, each held record in id order,
    /// and each scope's term ids in order with the records holding each.
    /// ASCII, every line ending in LF; no word appears, only term ids.
    pub fn bytes(&self) -> Vec<u8> {
        let mut out = header(INDEX_FORMAT, self.seq);
        for (id, Held { doc: d, .. }) in &self.docs {
            out.push_str(&doc_line(id, d));
        }
        for (scope, rows) in &self.postings {
            for (term, handles) in rows {
                out.push_str(&format!(
                    "term {} {} {}",
                    scope.client,
                    scope.scope,
                    term.to_hex()
                ));
                for id in self.ids_of(handles) {
                    out.push(' ');
                    out.push_str(id.as_str());
                }
                out.push('\n');
            }
        }
        out.into_bytes()
    }

    /// The index as it is saved (section 2.3a): the identity lines under
    /// [`SAVED_FORMAT`], each held record once, in id order, then each
    /// scope that has rows and its rows in term id order. A row names its
    /// records by their place among the record lines, counted from 0: the
    /// first one's place, then each later place less the one before it.
    /// ASCII, every line ending in LF; no word appears, only term ids.
    pub fn saved(&self) -> Vec<u8> {
        let mut out = header(SAVED_FORMAT, self.seq);
        // Each handle's place among the records in id order.
        let mut place = vec![0; self.ids.len()];
        for (at, (id, Held { doc: d, handle })) in self.docs.iter().enumerate() {
            if let Some(slot) = place.get_mut(*handle) {
                *slot = at;
            }
            out.push_str(&doc_line(id, d));
        }
        for (scope, rows) in &self.postings {
            out.push_str(&format!("scope {} {}\n", scope.client, scope.scope));
            for (term, handles) in rows {
                out.push_str("term ");
                out.push_str(&term.to_hex());
                let mut places: Vec<usize> = handles
                    .iter()
                    .filter_map(|h| place.get(*h).copied())
                    .collect();
                places.sort_unstable();
                let mut last = 0;
                for at in places {
                    out.push(' ');
                    out.push_str(&(at - last).to_string());
                    last = at;
                }
                out.push('\n');
            }
        }
        out.into_bytes()
    }
}

/// A held record's line, the same in both forms.
fn doc_line(id: &RecordId, d: &Doc) -> String {
    format!(
        "doc {} {} {} {} {} {}\n",
        id.as_str(),
        d.seq.0,
        d.kind.name(),
        d.path.as_deref().unwrap_or("-"),
        d.scope.client,
        d.scope.scope
    )
}

/// The identity lines of the index's bytes under a format id.
fn header(format: &str, seq: Seq) -> String {
    let (major, minor, update) = char::UNICODE_VERSION;
    format!(
        "{format}\nnormaliser {NORMALISER}\ntext-view {TEXT_VIEW_VERSION}\n\
         lowercase {major}.{minor}.{update}\nseq {}\n",
        seq.0
    )
}

fn document(item: &LogItem) -> Option<Doc> {
    let r = &item.record;
    if !INDEXED.contains(&r.kind) || !matches!(r.content, Content::Blob { .. }) {
        return None;
    }
    Some(Doc {
        seq: item.seq,
        kind: r.kind,
        path: text_of(&r.data, "path").map(str::to_string),
        scope: Scope {
            client: text_of(&r.data, "client")?.to_string(),
            scope: text_of(&r.data, "scope")?.to_string(),
        },
    })
}

/// A text member of profile data.
fn text_of<'a>(data: &'a Data, field: &str) -> Option<&'a str> {
    data.get(field).and_then(Data::as_text)
}

/// A transient projection of texts already admitted by a reader. It shares
/// compact postings with the exact index but cannot save a snapshot, create
/// a use fact or change the kinds admitted by log replay.
pub struct ReadIndex(ExactIndex);

impl ReadIndex {
    /// Start a new read projection with the vault term key.
    pub fn new(key: &Key) -> Self {
        Self(ExactIndex::new(key))
    }

    /// Index a unique record. A second spelling or scope is refused.
    pub fn insert(&mut self, id: &RecordId, doc: Doc, text: &str) -> bool {
        if self.0.doc(id).is_some() {
            return false;
        }
        self.0
            .insert_terms(id, doc, crate::terms(text).into_iter().collect());
        true
    }

    /// Original metadata for a projected record.
    pub fn doc(&self, id: &RecordId) -> Option<&Doc> {
        self.0.doc(id)
    }

    /// Count distinct matching terms within one scope. This proposes
    /// candidates only. The caller must recheck eligibility before use.
    pub fn matches(&self, scope: &Scope, query: &str) -> BTreeMap<&RecordId, usize> {
        let mut counts = BTreeMap::new();
        let Some(rows) = self.0.postings.get(scope) else {
            return counts;
        };
        for word in crate::terms(query).into_iter().collect::<BTreeSet<_>>() {
            if let Some(handles) = rows.get(&self.0.term_id(&word)) {
                for handle in handles {
                    if let Some(Some(id)) = self.0.ids.get(*handle) {
                        *counts.entry(id).or_default() += 1;
                    }
                }
            }
        }
        counts
    }

    /// Experimental traversal for development comparisons only. The
    /// ordinal belongs solely to this projection, in successful insertion
    /// order. Consumers must retain the original identity and recheck
    /// eligibility. The callback order carries no ranking information.
    #[cfg(feature = "trial-read-rows")]
    pub fn visit_matches(
        &self,
        scope: &Scope,
        query: &str,
        mut visit: impl FnMut(usize, &RecordId, usize),
    ) {
        let Some(rows) = self.0.postings.get(scope) else {
            return;
        };
        let terms: BTreeSet<_> = crate::terms(query).into_iter().collect();
        let postings: Vec<_> = terms
            .iter()
            .filter_map(|word| rows.get(&self.0.term_id(word)))
            .collect();
        let mut emit = |handle: usize, count| {
            if let Some(Some(id)) = self.0.ids.get(handle) {
                visit(handle, id, count);
            }
        };

        // No per-projection scratch for absent or single-term results.
        match postings.as_slice() {
            [] => return,
            [only] => {
                for &handle in *only {
                    emit(handle, 1);
                }
                return;
            }
            _ => {}
        }
        let total = postings
            .iter()
            .fold(0usize, |n, p| n.saturating_add(p.len()));
        // Keep sparse scratch below one word per 64 projected rows.
        // This is a memory budget, not a change in eligibility.
        if total <= self.0.ids.len() / 64 {
            let mut handles = Vec::with_capacity(total);
            for posting in postings {
                handles.extend_from_slice(posting);
            }
            handles.sort_unstable();
            for equal in handles.chunk_by(|a, b| a == b) {
                emit(equal[0], equal.len());
            }
            return;
        }
        let mut counts = vec![0usize; self.0.ids.len()];
        for posting in postings {
            for &handle in posting {
                counts[handle] += 1;
            }
        }
        for (handle, count) in counts.into_iter().enumerate() {
            if count > 0 {
                emit(handle, count);
            }
        }
    }
}
