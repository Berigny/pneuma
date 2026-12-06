//! `pneuma-lattice/0` and the kinds dictionaries (spec sections 1.4 and 1.5).
//!
//! Each dictionary is built by rule as its canonical form (RFC 8785, as
//! coordinate/0's "Dictionary id" asks) and loaded with
//! `evidence_coordinate::Dictionary::parse`, unchanged. The dictionary id is
//! the SHA-256 of the canonical form, never of a file: [`sha256_id`] computes
//! it here, and the tests check that CER's loader gives the same id.

use std::collections::BTreeMap;
use std::fmt;

use evidence_coordinate::{Dictionary, Error};
use sha2::{Digest, Sha256};

use crate::{Category, Position, BLOCKS, POSITIONS, SLOTS};

/// The lattice's profile id.
pub const LATTICE_PROFILE: &str = "pneuma-lattice/0";

/// Which pneuma dictionary: the lattice, or the kinds of one category.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DictionaryName {
    /// `pneuma-lattice/0`: the 27 blocks.
    Lattice,
    /// `pneuma-kinds-<address>/0`: the 26 kind slots of a block 1 to 26, or
    /// of a kind one slot below one.
    Kinds(Category),
}

impl DictionaryName {
    /// The kinds dictionary of `parent`, if `parent` can have kinds: a block
    /// 1 to 26 or a kind one slot below one. The core has none, and paths
    /// stop at depth 3.
    pub fn kinds(parent: Category) -> Option<DictionaryName> {
        (!parent.is_core() && parent.depth() < crate::MAX_DEPTH)
            .then_some(DictionaryName::Kinds(parent))
    }

    /// The dictionary that holds a category's primes: the lattice for the
    /// core and the blocks, its parent's kinds dictionary for a kind.
    pub fn holding(category: Category) -> DictionaryName {
        match category.parent() {
            None => DictionaryName::Lattice,
            Some(parent) => DictionaryName::Kinds(parent),
        }
    }

    /// The dictionaries on a place's path, in path order: the lattice, then
    /// the kinds dictionary of each ancestor that has a kind below it.
    pub fn on_path(place: Category) -> Vec<DictionaryName> {
        place.lineage().map(DictionaryName::holding).collect()
    }

    /// The profile id, such as `pneuma-kinds-b12-s3/0`.
    pub fn profile(self) -> String {
        match self {
            DictionaryName::Lattice => LATTICE_PROFILE.to_string(),
            DictionaryName::Kinds(parent) => format!("pneuma-kinds-{parent}/0"),
        }
    }

    /// Reads a profile id.
    pub fn from_profile(profile: &str) -> Option<DictionaryName> {
        if profile == LATTICE_PROFILE {
            return Some(DictionaryName::Lattice);
        }
        let address = profile.strip_prefix("pneuma-kinds-")?.strip_suffix("/0")?;
        DictionaryName::kinds(Category::parse(address)?)
    }

    /// Every pneuma dictionary, 703 in all: the lattice, the kinds of blocks
    /// 1 to 26, then the kinds of each block's 26 slots, in the order of
    /// `spikes/vectors/lattice.json`.
    pub fn all() -> Vec<DictionaryName> {
        let blocks = || (1..BLOCKS).filter_map(Category::block);
        let mut out = vec![DictionaryName::Lattice];
        out.extend(blocks().map(DictionaryName::Kinds));
        out.extend(
            blocks()
                .flat_map(|b| (1..=SLOTS).filter_map(move |s| b.kind(s)))
                .map(DictionaryName::Kinds),
        );
        out
    }

    /// The dictionary's canonical form, built by rule.
    ///
    /// Families are `b0` to `b26` in the lattice and `s1` to `s26` in a
    /// kinds dictionary, each `multiset`, sorted by name in code point order
    /// (`b0, b1, b10, …`), as coordinate/0's loader requires. Facets are
    /// `bN.p<i>` at P[10N + i], or `sM.p<i>` at P[10M + i], in ascending
    /// prime order. Members are sorted and there is no whitespace; every
    /// string is plain ASCII that needs no escaping.
    pub fn canonical(self) -> String {
        let (letter, slots) = match self {
            DictionaryName::Lattice => ('b', 0..BLOCKS),
            DictionaryName::Kinds(_) => ('s', 1..SLOTS + 1),
        };
        let mut families: Vec<String> = slots.clone().map(|s| format!("{letter}{s}")).collect();
        families.sort();
        let facets: Vec<String> = slots
            .flat_map(|s| {
                (0..POSITIONS).map(move |i| {
                    let prime = crate::PRIMES[10 * usize::from(s) + usize::from(i)];
                    format!(r#"{{"id":"{letter}{s}.p{i}","prime":{prime}}}"#)
                })
            })
            .collect();
        let families: Vec<String> = families
            .iter()
            .map(|name| format!(r#"{{"name":"{name}","values":"multiset"}}"#))
            .collect();
        format!(
            r#"{{"facets":[{}],"families":[{}],"profile":"{}","v":"coordinate-dictionary/0"}}"#,
            facets.join(","),
            families.join(","),
            self.profile()
        )
    }

    /// The facet id of a category's position in this dictionary, if this
    /// dictionary holds that category.
    pub fn facet(self, category: Category, position: Position) -> Option<String> {
        (DictionaryName::holding(category) == self).then(|| category.facet(position))
    }
}

impl fmt::Display for DictionaryName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.profile())
    }
}

/// `"sha256:"` and the lowercase hex SHA-256 of `bytes`.
pub fn sha256_id(bytes: &[u8]) -> String {
    let hash = Sha256::digest(bytes);
    let mut out = String::with_capacity(7 + 64);
    out.push_str("sha256:");
    for b in hash.iter() {
        out.push(char::from(b"0123456789abcdef"[usize::from(b >> 4)]));
        out.push(char::from(b"0123456789abcdef"[usize::from(b & 15)]));
    }
    out
}

/// Every pneuma dictionary, loaded through CER's loader.
#[derive(Debug, Clone)]
pub struct Dictionaries {
    loaded: BTreeMap<DictionaryName, Dictionary>,
    by_id: BTreeMap<String, DictionaryName>,
}

impl Dictionaries {
    /// Builds all 703 dictionaries by rule and loads each with
    /// `Dictionary::parse`. A failure is CER's loader error.
    pub fn load() -> Result<Dictionaries, Error> {
        let mut loaded = BTreeMap::new();
        let mut by_id = BTreeMap::new();
        for name in DictionaryName::all() {
            let d = Dictionary::parse(name.canonical().as_bytes())?;
            by_id.insert(d.id().to_string(), name);
            loaded.insert(name, d);
        }
        Ok(Dictionaries { loaded, by_id })
    }

    /// `pneuma-lattice/0`.
    pub fn lattice(&self) -> &Dictionary {
        &self.loaded[&DictionaryName::Lattice]
    }

    /// The named dictionary. Every name that [`DictionaryName::kinds`] can
    /// make is loaded.
    pub fn get(&self, name: DictionaryName) -> Option<&Dictionary> {
        self.loaded.get(&name)
    }

    /// The dictionary with this profile id.
    pub fn by_profile(&self, profile: &str) -> Option<&Dictionary> {
        self.get(DictionaryName::from_profile(profile)?)
    }

    /// The dictionary with this id, and its name.
    pub fn by_id(&self, id: &str) -> Option<(DictionaryName, &Dictionary)> {
        let name = *self.by_id.get(id)?;
        Some((name, &self.loaded[&name]))
    }

    /// The dictionary that holds a category's primes.
    pub fn holding(&self, category: Category) -> &Dictionary {
        // Every category's holder is one of the loaded dictionaries.
        &self.loaded[&DictionaryName::holding(category)]
    }

    /// How many dictionaries are loaded: 703.
    pub fn len(&self) -> usize {
        self.loaded.len()
    }

    pub fn is_empty(&self) -> bool {
        self.loaded.is_empty()
    }
}
