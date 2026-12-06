//! coordinate/0's tagged form, and a record's codes by name for exports and
//! query results (spec sections 2.2 and 5; section 7, items 12 and 14).

use std::fmt;

use evidence_coordinate::{Error, Factor};
use pneuma_lattice::Dictionaries;
use serde::de::{MapAccess, Visitor};
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::code::{decode, Code};
use crate::record::{NamedCode, PLACE};

/// A code with its profile and dictionary id, as an export or a query
/// result carries it: exactly these three members, all strings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tagged {
    pub profile: String,
    pub dictionary: String,
    pub coordinate: Code,
}

/// Why a tagged form is refused. coordinate/0 has no codes for the first
/// two yet (CER leaves them to its milestone M4b), so these are pneuma's own
/// reasons until it does (spec section 7, item 14).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TaggedError {
    /// The reader does not hold the dictionary the form names. It never
    /// decodes with another one.
    UnknownDictionary,
    /// The form's profile is not the named dictionary's profile.
    ProfileMismatch,
    /// The coordinate does not decode under the named dictionary.
    Decode(Error),
}

impl TaggedError {
    /// `unknown-dictionary`, `profile-mismatch`, or the decode error's code.
    pub fn reason(&self) -> &'static str {
        match self {
            TaggedError::UnknownDictionary => "unknown-dictionary",
            TaggedError::ProfileMismatch => "profile-mismatch",
            TaggedError::Decode(e) => e.code(),
        }
    }
}

impl fmt::Display for TaggedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TaggedError::Decode(e) => e.fmt(f),
            other => f.write_str(other.reason()),
        }
    }
}

impl std::error::Error for TaggedError {}

impl Tagged {
    pub fn of(code: &NamedCode) -> Tagged {
        Tagged {
            profile: code.profile.clone(),
            dictionary: code.dictionary.clone(),
            coordinate: code.coordinate.clone(),
        }
    }

    /// Reads the form: decodes the coordinate with the dictionary that
    /// `dictionary` names, and with no other, after checking that the
    /// reader holds it and that `profile` is its profile.
    pub fn read(&self, dictionaries: &Dictionaries) -> Result<Vec<Factor>, TaggedError> {
        let (name, d) = dictionaries
            .by_id(&self.dictionary)
            .ok_or(TaggedError::UnknownDictionary)?;
        if name.profile() != self.profile {
            return Err(TaggedError::ProfileMismatch);
        }
        decode(d, &self.coordinate).map_err(TaggedError::Decode)
    }
}

/// A record's codes by name: `place`, then each `also-<address>`, each
/// holding one tagged form per dictionary on its path, in path order. It is
/// written as a JSON object in that order, and read back in the order
/// written; a repeated name is an error.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CodeSet(pub Vec<(String, Vec<Tagged>)>);

impl CodeSet {
    /// Groups named codes, keeping their order.
    pub fn from_codes(codes: &[NamedCode]) -> CodeSet {
        let mut out: Vec<(String, Vec<Tagged>)> = Vec::new();
        for c in codes {
            match out.iter_mut().find(|(n, _)| *n == c.name) {
                Some((_, forms)) => forms.push(Tagged::of(c)),
                None => out.push((c.name.clone(), vec![Tagged::of(c)])),
            }
        }
        CodeSet(out)
    }

    /// The tagged forms under a name.
    pub fn get(&self, name: &str) -> Option<&[Tagged]> {
        self.0
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, f)| f.as_slice())
    }

    /// The place's tagged forms.
    pub fn place(&self) -> Option<&[Tagged]> {
        self.get(PLACE)
    }
}

impl Serialize for CodeSet {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut map = s.serialize_map(Some(self.0.len()))?;
        for (name, forms) in &self.0 {
            map.serialize_entry(name, forms)?;
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for CodeSet {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<CodeSet, D::Error> {
        struct SetVisitor;

        impl<'de> Visitor<'de> for SetVisitor {
            type Value = CodeSet;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("an object of code names, each a list of tagged forms")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<CodeSet, A::Error> {
                let mut out: Vec<(String, Vec<Tagged>)> = Vec::new();
                while let Some((name, forms)) = map.next_entry::<String, Vec<Tagged>>()? {
                    if out.iter().any(|(n, _)| *n == name) {
                        return Err(serde::de::Error::custom(format_args!(
                            "code name {name:?} appears twice"
                        )));
                    }
                    out.push((name, forms));
                }
                Ok(CodeSet(out))
            }
        }

        d.deserialize_map(SetVisitor)
    }
}
