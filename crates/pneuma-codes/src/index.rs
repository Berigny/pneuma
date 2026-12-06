//! Factor rows: divisibility answered from rows of primes and exponents, as
//! coordinate/0's "Indexing" advises (design section 3: "Indexes answer
//! divisibility from rows of primes and counts").
//!
//! An index never takes a remainder of a code with fixed-width or
//! floating-point arithmetic. It stores each code as its decimal string, and
//! each code's factorisation as rows (profile, name, object, prime,
//! exponent). Queries decode first, then read the rows; the same query by
//! exact division of every stored code is the reference, and the two must
//! agree.

use std::collections::{BTreeMap, BTreeSet};

use pneuma_lattice::{Dictionaries, DictionaryName};

use crate::code::{decode, Code};
use crate::record::NamedCode;
use crate::tagged::TaggedError;

/// One row per prime of a stored code.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct FactorRow<K> {
    pub profile: String,
    pub name: String,
    pub object: K,
    pub prime: u32,
    pub exponent: u32,
}

/// One row per stored code, `"1"` included: its per-object row is how the
/// query `"1"` finds an object with no factor rows.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ObjectRow<K> {
    pub profile: String,
    pub name: String,
    pub object: K,
    pub coordinate: Code,
}

type Key = (String, String);

/// An in-memory index of objects' codes, by (profile, name).
#[derive(Clone, Debug)]
pub struct FactorIndex<K> {
    objects: BTreeMap<Key, BTreeMap<K, Code>>,
    factors: BTreeMap<(String, String, u32), BTreeMap<K, u32>>,
}

impl<K> Default for FactorIndex<K> {
    fn default() -> Self {
        FactorIndex {
            objects: BTreeMap::new(),
            factors: BTreeMap::new(),
        }
    }
}

impl<K: Ord + Clone> FactorIndex<K> {
    pub fn new() -> FactorIndex<K> {
        FactorIndex::default()
    }

    /// Stores an object's codes. Every code must name a dictionary this
    /// reader holds, under its own profile, and decode under it; otherwise
    /// nothing of the object is stored and the first error is returned
    /// (valid rows only). Storing an object again replaces its rows.
    pub fn insert(
        &mut self,
        dictionaries: &Dictionaries,
        object: K,
        codes: &[NamedCode],
    ) -> Result<(), TaggedError> {
        let mut rows = Vec::with_capacity(codes.len());
        for c in codes {
            let (name, d) = dictionaries
                .by_id(&c.dictionary)
                .ok_or(TaggedError::UnknownDictionary)?;
            if name.profile() != c.profile {
                return Err(TaggedError::ProfileMismatch);
            }
            rows.push((c, decode(d, &c.coordinate).map_err(TaggedError::Decode)?));
        }
        self.remove(&object);
        for (c, factors) in rows {
            let key = (c.profile.clone(), c.name.clone());
            self.objects
                .entry(key)
                .or_default()
                .insert(object.clone(), c.coordinate.clone());
            for f in factors {
                self.factors
                    .entry((c.profile.clone(), c.name.clone(), f.prime))
                    .or_default()
                    .insert(object.clone(), f.exponent);
            }
        }
        Ok(())
    }

    /// Removes every row of an object.
    pub fn remove(&mut self, object: &K) {
        for m in self.objects.values_mut() {
            m.remove(object);
        }
        for m in self.factors.values_mut() {
            m.remove(object);
        }
    }

    /// The objects whose code of this profile and name the query divides,
    /// answered from the factor rows: an object matches when it has every
    /// prime of the query with at least the query's exponent. The query is
    /// decoded first, and one that does not decode is an error, never an
    /// empty result. The query `"1"` returns every object with such a code.
    pub fn query(
        &self,
        dictionaries: &Dictionaries,
        profile: &str,
        name: &str,
        query: &str,
    ) -> Result<BTreeSet<K>, TaggedError> {
        let (_, factors) = decode_query(dictionaries, profile, query)?;
        let key = (profile.to_string(), name.to_string());
        let mut found: Option<BTreeSet<K>> = None;
        for f in factors {
            let rows = self.factors.get(&(key.0.clone(), key.1.clone(), f.prime));
            let have: BTreeSet<K> = rows
                .into_iter()
                .flatten()
                .filter(|&(_, &e)| e >= f.exponent)
                .map(|(k, _)| k.clone())
                .collect();
            found = Some(match found {
                None => have,
                Some(prev) => prev.intersection(&have).cloned().collect(),
            });
        }
        Ok(match found {
            Some(set) => set,
            None => self
                .objects
                .get(&key)
                .into_iter()
                .flat_map(|m| m.keys().cloned())
                .collect(),
        })
    }

    /// The same query answered the reference way: exact division of every
    /// stored code of this profile and name. It reads every row, so it is a
    /// check on [`FactorIndex::query`], not a fast path.
    pub fn query_by_division(
        &self,
        dictionaries: &Dictionaries,
        profile: &str,
        name: &str,
        query: &str,
    ) -> Result<BTreeSet<K>, TaggedError> {
        let (d, _) = decode_query(dictionaries, profile, query)?;
        let key = (profile.to_string(), name.to_string());
        let mut out = BTreeSet::new();
        for (object, code) in self.objects.get(&key).into_iter().flatten() {
            if d.divides(query, code.as_str())
                .map_err(TaggedError::Decode)?
            {
                out.insert(object.clone());
            }
        }
        Ok(out)
    }

    /// The names stored under a profile.
    pub fn names(&self, profile: &str) -> BTreeSet<String> {
        self.objects
            .keys()
            .filter(|(p, _)| p == profile)
            .map(|(_, n)| n.clone())
            .collect()
    }

    /// Every factor row, ordered by profile, name, prime and object.
    pub fn factor_rows(&self) -> Vec<FactorRow<K>> {
        self.factors
            .iter()
            .flat_map(|((profile, name, prime), m)| {
                m.iter().map(move |(object, &exponent)| FactorRow {
                    profile: profile.clone(),
                    name: name.clone(),
                    object: object.clone(),
                    prime: *prime,
                    exponent,
                })
            })
            .collect()
    }

    /// Every per-object row, ordered by profile, name and object.
    pub fn object_rows(&self) -> Vec<ObjectRow<K>> {
        self.objects
            .iter()
            .flat_map(|((profile, name), m)| {
                m.iter().map(move |(object, coordinate)| ObjectRow {
                    profile: profile.clone(),
                    name: name.clone(),
                    object: object.clone(),
                    coordinate: coordinate.clone(),
                })
            })
            .collect()
    }
}

fn decode_query<'d>(
    dictionaries: &'d Dictionaries,
    profile: &str,
    query: &str,
) -> Result<
    (
        &'d evidence_coordinate::Dictionary,
        Vec<evidence_coordinate::Factor>,
    ),
    TaggedError,
> {
    let name = DictionaryName::from_profile(profile).ok_or(TaggedError::UnknownDictionary)?;
    let d = dictionaries
        .get(name)
        .ok_or(TaggedError::UnknownDictionary)?;
    let factors = d.decode(query).map_err(TaggedError::Decode)?;
    Ok((d, factors))
}
