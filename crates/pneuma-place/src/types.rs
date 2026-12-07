//! The type list (contract section 1.3): which declared parts give each
//! mode, from the place set's parameters.

use std::collections::BTreeMap;

use pneuma_lattice::Mode;

use crate::media::{is_entry_name, MediaType, Part, PartKind};

/// Why a type list's entry is refused (section 1.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
pub enum PlaceError {
    /// The entry is no part kind but `attachment`, no `<type>/*` and no
    /// `<type>/<subtype>` in lowercase.
    #[error("unknown-entry")]
    UnknownEntry,
    /// The same text came earlier, in its list or another.
    #[error("repeated-entry")]
    RepeatedEntry,
    /// An exact entry under a wildcard read earlier, or a wildcard over an
    /// exact entry read earlier.
    #[error("overlapping-entry")]
    OverlappingEntry,
}

impl PlaceError {
    /// The three, in the order of the contract's table.
    pub const ALL: [PlaceError; 3] = [
        PlaceError::UnknownEntry,
        PlaceError::RepeatedEntry,
        PlaceError::OverlappingEntry,
    ];

    /// The stable code.
    pub fn code(self) -> &'static str {
        match self {
            PlaceError::UnknownEntry => "unknown-entry",
            PlaceError::RepeatedEntry => "repeated-entry",
            PlaceError::OverlappingEntry => "overlapping-entry",
        }
    }
}

/// One refused entry: why, the mode whose list holds it, and its text.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BadEntry {
    pub error: PlaceError,
    pub mode: Mode,
    pub entry: String,
}

/// An entry, read.
enum Entry {
    Kind(PartKind),
    Wildcard(String),
    Exact(String, String),
}

fn read_entry(entry: &str) -> Option<Entry> {
    if let Some(kind) = PartKind::from_name(entry).filter(|&k| k != PartKind::Attachment) {
        return Some(Entry::Kind(kind));
    }
    let (type_name, subtype) = entry.split_once('/')?;
    if !is_entry_name(type_name) {
        return None;
    }
    if subtype == "*" {
        return Some(Entry::Wildcard(type_name.to_string()));
    }
    is_entry_name(subtype).then(|| Entry::Exact(type_name.to_string(), subtype.to_string()))
}

/// Which declared parts give each mode: the place set's lists, one per
/// mode (section 1.3).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TypeList {
    kinds: BTreeMap<PartKind, Mode>,
    wildcards: BTreeMap<String, Mode>,
    exact: BTreeMap<(String, String), Mode>,
}

impl TypeList {
    /// Reads each mode's entries, in block order of the modes, then in list
    /// order. Refused with every problem, in that order, each entry giving
    /// at most the first of `unknown-entry`, `repeated-entry` and
    /// `overlapping-entry` (reading 9).
    pub fn new<S: AsRef<str>>(lists: &BTreeMap<Mode, Vec<S>>) -> Result<TypeList, Vec<BadEntry>> {
        let mut out = TypeList::default();
        let mut seen: Vec<&str> = Vec::new();
        let mut bad = Vec::new();
        for (&mode, entries) in lists {
            for entry in entries {
                let text = entry.as_ref();
                let error = match read_entry(text) {
                    None => Some(PlaceError::UnknownEntry),
                    Some(_) if seen.contains(&text) => Some(PlaceError::RepeatedEntry),
                    Some(read) => out.add(read, mode).err(),
                };
                if let Some(error) = error {
                    bad.push(BadEntry {
                        error,
                        mode,
                        entry: text.to_string(),
                    });
                }
                seen.push(text);
            }
        }
        if bad.is_empty() {
            Ok(out)
        } else {
            Err(bad)
        }
    }

    fn add(&mut self, entry: Entry, mode: Mode) -> Result<(), PlaceError> {
        match entry {
            Entry::Kind(kind) => {
                self.kinds.insert(kind, mode);
            }
            Entry::Wildcard(t) => {
                if self.exact.keys().any(|(et, _)| *et == t) {
                    return Err(PlaceError::OverlappingEntry);
                }
                self.wildcards.insert(t, mode);
            }
            Entry::Exact(t, s) => {
                if self.wildcards.contains_key(&t) {
                    return Err(PlaceError::OverlappingEntry);
                }
                self.exact.insert((t, s), mode);
            }
        }
        Ok(())
    }

    /// The place set's parameter that lists a mode's entries:
    /// `text_parts` to `actions_parts`.
    pub fn list_name(mode: Mode) -> String {
        format!("{}_parts", mode.name().to_ascii_lowercase())
    }

    /// The mode whose list this parameter is.
    pub fn list_mode(name: &str) -> Option<Mode> {
        Mode::ALL
            .into_iter()
            .find(|&m| TypeList::list_name(m) == name)
    }

    /// The mode one part gives, or `None` (section 2.1).
    pub fn mode_of(&self, part: &Part) -> Option<Mode> {
        self.mode_with(part, |_| true)
    }

    /// The mode one part gives with only the type rules `on` keeps.
    pub(crate) fn mode_with(&self, part: &Part, on: impl Fn(Reading) -> bool) -> Option<Mode> {
        if part.kind != PartKind::Attachment && (on(Reading::ByKind) || part.media_type.is_none()) {
            return self.kinds.get(&part.kind).copied();
        }
        let media = MediaType::parse(part.media_type.as_deref()?)?;
        let exact = (media.type_name().to_string(), media.subtype().to_string());
        if let Some(&mode) = self.exact.get(&exact).filter(|_| on(Reading::Exact)) {
            return Some(mode);
        }
        self.wildcards
            .get(media.type_name())
            .copied()
            .filter(|_| on(Reading::Wildcard))
    }
}

/// The three ways a part is read, each a type rule the default place's
/// seam can leave out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reading {
    ByKind,
    Exact,
    Wildcard,
}
