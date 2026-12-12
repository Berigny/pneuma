//! The index: entries by record id, brute-force search, the query with its
//! notice, and the index file's bytes (contract sections 3, 4 and 5.2).

use std::collections::{BTreeMap, BTreeSet};

use crate::error::SimilarError;
use crate::hundredths::{hundredths, Hundredths};
use crate::model::{Entry, ModelError, ModelVersion, SimilarityModel};

/// The first line of an index file (section 5.2).
pub const INDEX_HEADER: &str = "pneuma-similar-index/1";

/// The limit of `inferred[]` that design 7 gives (section 3). The floor is
/// open; both are parameters of a search.
pub const LIMIT: u8 = 5;

/// Whether `id` is a record id the index holds: one or more bytes from `!`
/// to `~`, so it needs no quoting in an index line.
pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|b| (b'!'..=b'~').contains(&b))
}

/// Why a query gave an empty list (section 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    /// The model could not give the query an entry.
    ModelFailed(ModelError),
    /// The index was built by another model version, so its entries and
    /// the query's cannot be compared.
    ModelChanged,
}

impl Notice {
    /// The notice's code.
    pub fn code(&self) -> &'static str {
        match self {
            Notice::ModelFailed(_) => "model-failed",
            Notice::ModelChanged => "model-changed",
        }
    }

    /// The model's reason, when the model failed.
    pub fn why(&self) -> Option<ModelError> {
        match self {
            Notice::ModelFailed(e) => Some(*e),
            Notice::ModelChanged => None,
        }
    }
}

/// What the similarity half gives a query: record ids with their
/// hundredths, best first, and a notice when the list is empty because the
/// similarity half could not run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inferred {
    pub hits: Vec<(String, Hundredths)>,
    pub notice: Option<Notice>,
}

/// Entries by record id, all from one model version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimilarIndex {
    version: ModelVersion,
    entries: BTreeMap<String, Entry>,
}

impl SimilarIndex {
    /// An empty index of the model `version`.
    pub fn new(version: ModelVersion) -> SimilarIndex {
        SimilarIndex {
            version,
            entries: BTreeMap::new(),
        }
    }

    /// The index of `items`, each a record id and its text, through the
    /// model `m`; with the records the model gave no entry, each with its
    /// reason, in item order. A record id that is not [`valid_id`] or
    /// that two items name refuses the whole build.
    pub fn build(
        m: &dyn SimilarityModel,
        items: &mut dyn Iterator<Item = (String, String)>,
    ) -> Result<(SimilarIndex, Vec<(String, ModelError)>), SimilarError> {
        let mut index = SimilarIndex::new(m.version());
        let mut seen = BTreeSet::new();
        let mut skipped = Vec::new();
        for (id, text) in items {
            if !valid_id(&id) {
                return Err(SimilarError::BadId);
            }
            if !seen.insert(id.clone()) {
                return Err(SimilarError::RepeatedId);
            }
            match m.vector(&text) {
                Ok(entry) => {
                    index.entries.insert(id, entry);
                }
                Err(e) => skipped.push((id, e)),
            }
        }
        Ok((index, skipped))
    }

    /// The model version the entries come from.
    pub fn version(&self) -> &ModelVersion {
        &self.version
    }

    /// The number of entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the index holds no entry.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The entry of a record, if the index holds one.
    pub fn get(&self, id: &str) -> Option<&Entry> {
        self.entries.get(id)
    }

    /// The record ids, in order.
    pub fn ids(&self) -> impl Iterator<Item = &str> {
        self.entries.keys().map(String::as_str)
    }

    /// Every entry compared with `q`, with no approximate index
    /// (section 3): those with at least `floor` hundredths, by hundredths
    /// descending, then by record id ascending as bytes, at most `limit`.
    pub fn search(&self, q: &Entry, floor: Hundredths, limit: u8) -> Vec<(String, Hundredths)> {
        let mut scored: Vec<(Hundredths, &String)> = self
            .entries
            .iter()
            .map(|(id, e)| (hundredths(q, e), id))
            .filter(|(h, _)| *h >= floor)
            .collect();
        scored.sort_by(|x, y| y.0.cmp(&x.0).then_with(|| x.1.cmp(y.1)));
        scored
            .into_iter()
            .take(usize::from(limit))
            .map(|(h, id)| (id.clone(), h))
            .collect()
    }

    /// A query's text through the model `m`, then [`SimilarIndex::search`]
    /// (section 4). When `m` is not the index's model, or cannot give the
    /// text an entry, the list is empty and the notice says why.
    pub fn query(
        &self,
        m: &dyn SimilarityModel,
        text: &str,
        floor: Hundredths,
        limit: u8,
    ) -> Inferred {
        if m.version() != self.version {
            return Inferred {
                hits: Vec::new(),
                notice: Some(Notice::ModelChanged),
            };
        }
        match m.vector(text) {
            Ok(q) => Inferred {
                hits: self.search(&q, floor, limit),
                notice: None,
            },
            Err(e) => Inferred {
                hits: Vec::new(),
                notice: Some(Notice::ModelFailed(e)),
            },
        }
    }

    /// Take a record's entry out of this index, if it holds one; whether
    /// it did. The adapter's [`SimilarIndex::erase`] takes it out of every
    /// index folder.
    pub fn drop_record(&mut self, id: &str) -> bool {
        self.entries.remove(id).is_some()
    }

    /// The index file (section 5.2): [`INDEX_HEADER`], the version text,
    /// then one line per entry in record id order, the id and each count
    /// after a space; every line ends in LF.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = format!("{INDEX_HEADER}\n{}\n", self.version.as_str());
        for (id, entry) in &self.entries {
            out.push_str(id);
            for c in entry.counts() {
                out.push(' ');
                out.push_str(&c.to_string());
            }
            out.push('\n');
        }
        out.into_bytes()
    }

    /// The index an index file holds, refusing anything but the bytes
    /// [`SimilarIndex::to_bytes`] writes.
    pub fn from_bytes(bytes: &[u8]) -> Result<SimilarIndex, SimilarError> {
        let text = core::str::from_utf8(bytes).map_err(|_| SimilarError::BadIndex)?;
        let body = text.strip_suffix('\n').ok_or(SimilarError::BadIndex)?;
        let mut lines = body.split('\n');
        if lines.next() != Some(INDEX_HEADER) {
            return Err(SimilarError::BadIndex);
        }
        let version = lines
            .next()
            .and_then(ModelVersion::new)
            .ok_or(SimilarError::BadIndex)?;
        let mut index = SimilarIndex::new(version);
        let mut last: Option<&str> = None;
        for line in lines {
            let mut fields = line.split(' ');
            let id = fields.next().unwrap_or("");
            if !valid_id(id) || last.is_some_and(|l| l >= id) {
                return Err(SimilarError::BadIndex);
            }
            let counts = fields.map(count).collect::<Option<Vec<u32>>>();
            let entry = counts.and_then(Entry::new).ok_or(SimilarError::BadIndex)?;
            index.entries.insert(id.to_owned(), entry);
            last = Some(id);
        }
        Ok(index)
    }
}

/// A count as an index line writes it: decimal, with no leading zero, in 32
/// bits.
fn count(field: &str) -> Option<u32> {
    let digits = !field.is_empty() && field.bytes().all(|b| b.is_ascii_digit());
    if !digits || (field.len() > 1 && field.starts_with('0')) {
        return None;
    }
    field.parse().ok()
}

/// An index file's bytes without the lines of the record `id` (section
/// 5.3): every entry line, after the header and the version, whose first
/// field, up to a space or the line's end, is `id`, with how many there
/// were; `None` when there were none. It reads any bytes, a file cut short
/// by a crash too, and leaves every other byte as it was.
pub fn drop_lines(bytes: &[u8], id: &str) -> Option<(Vec<u8>, u32)> {
    let mut kept = Vec::with_capacity(bytes.len());
    let mut dropped = 0u32;
    for (i, line) in bytes.split_inclusive(|&b| b == b'\n').enumerate() {
        let first = line
            .split(|&b| b == b' ' || b == b'\n')
            .next()
            .unwrap_or(&[]);
        if i >= 2 && first == id.as_bytes() {
            dropped += 1;
        } else {
            kept.extend_from_slice(line);
        }
    }
    (dropped != 0).then_some((kept, dropped))
}
