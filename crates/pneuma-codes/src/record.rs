//! A record's walks and codes (spec section 2.2).

use evidence_coordinate::Error;
use pneuma_lattice::{Category, Dictionaries, DictionaryName, Place, Step};
use pneuma_walks::derive_walk;

use crate::code::{encode, Code};

/// The name of a record's place codes. Each "also" entry's codes are named
/// `also-<address>`, such as `also-b6` (spec section 7, item 12: proposed,
/// to settle with the export format).
pub const PLACE: &str = "place";

/// The inputs a record's walk is derived from, as in force at a log
/// position: its place, its "also" entries (a set: order and repeats do not
/// matter), its number of distinct verified citations, and whether it has at
/// least one constraint item and one adaptation item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub place: Place,
    pub citations: u32,
    pub constraint: bool,
    pub adaptation: bool,
    pub also: Vec<Place>,
}

/// One of a record's codes: its name, the dictionary's profile and id, and
/// the code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedCode {
    pub name: String,
    pub profile: String,
    pub dictionary: String,
    pub coordinate: Code,
}

impl Record {
    /// The record's walks by name: the place's walk, then one per "also"
    /// entry as if that entry were the place, core part included (spec
    /// section 7, item 10), in path order. The "also" entries are a set: a
    /// repeated entry counts once, so (name, profile) stays unique across
    /// the record's codes (spec section 2.2).
    pub fn walks(&self) -> Vec<(String, Place, Vec<Step>)> {
        let walk = |p: Place| derive_walk(p, self.citations, self.constraint, self.adaptation);
        let mut also = self.also.clone();
        also.sort();
        also.dedup();
        let mut out = vec![(PLACE.to_string(), self.place, walk(self.place))];
        out.extend(also.into_iter().map(|a| (format!("also-{a}"), a, walk(a))));
        out
    }

    /// The record's codes: for the place and then each "also" entry, one
    /// code per dictionary on its path, in path order. A stopped record
    /// carries the same set, its kinds codes `"1"`.
    pub fn codes(&self, dictionaries: &Dictionaries) -> Result<Vec<NamedCode>, Error> {
        let mut out = Vec::new();
        for (name, place, walk) in self.walks() {
            out.extend(codes_of_walk(dictionaries, &name, place, &walk)?);
        }
        Ok(out)
    }
}

/// The codes of a walk for a place: each step's facet goes into the code of
/// the dictionary that holds the step's category, one code per dictionary on
/// the place's path, in path order. A step in a dictionary off that path is
/// `P_COORDINATE_UNKNOWN_FACET` with the step's text.
pub fn codes_of_walk(
    dictionaries: &Dictionaries,
    name: &str,
    place: Place,
    walk: &[Step],
) -> Result<Vec<NamedCode>, Error> {
    let lineage: Vec<Category> = place.category().lineage().collect();
    let names: Vec<DictionaryName> = lineage
        .iter()
        .map(|&c| DictionaryName::holding(c))
        .collect();
    let mut facets: Vec<Vec<String>> = vec![Vec::new(); names.len()];
    for step in walk {
        let holder = DictionaryName::holding(step.category);
        let i = names
            .iter()
            .position(|&n| n == holder)
            .ok_or_else(|| Error::UnknownFacet {
                facet: step.to_string(),
            })?;
        facets[i].push(step.facet());
    }
    lineage
        .into_iter()
        .zip(names)
        .zip(facets)
        .map(|((c, n), f)| {
            let d = dictionaries.holding(c);
            Ok(NamedCode {
                name: name.to_string(),
                profile: n.profile(),
                dictionary: d.id().to_string(),
                coordinate: encode(d, &f)?,
            })
        })
        .collect()
}
