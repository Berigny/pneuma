//! Design section 3's queries, as divisibility tests on decimal strings
//! (spec section 2.4).

use evidence_coordinate::Error;
use pneuma_lattice::{modes_of, Category, Dictionaries, DictionaryName, Mode, Position, BLOCKS};

use crate::code::{divides, encode, Code};
use crate::record::{NamedCode, PLACE};

/// One of design section 3's queries. "Under" and "exactly at" read the
/// place's codes, never "also" codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Query {
    /// Under X, X and its kinds: X's adaptation divides the place's code in the
    /// dictionary that holds X.
    Under(Category),
    /// Exactly at X: X's node 0 divides that code and X's node 3 does not.
    /// Every category a walk leaves has its node 3 in the code.
    ExactlyAt(Category),
    /// Cites at least k verified: 11^k divides the place's lattice code.
    /// The walk holds at most 16 citations, so for k of 17 or more this is
    /// false for every record (spec section 7, item 6).
    CitesAtLeast(u32),
    /// Includes mode M: the adaptation of M, or of a pair or trio that holds M,
    /// divides the place's lattice code or an "also" entry's.
    Includes(Mode),
}

/// What a query tests, spelled out as codes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueryTest {
    /// The dictionary whose codes the query reads.
    pub dictionary: DictionaryName,
    /// Each of these divides the code.
    pub divides: Vec<Code>,
    /// None of these divides the code.
    pub does_not_divide: Vec<Code>,
    /// At least one of these divides at least one of the codes read.
    pub any_divides: Vec<Code>,
}

impl Query {
    /// The codes the query tests with, each the encoding of one facet (or,
    /// for "cites at least k", of `b0.p4` k times).
    pub fn test(&self, dictionaries: &Dictionaries) -> Result<QueryTest, Error> {
        let one = |c: Category, p: Position| encode(dictionaries.holding(c), [c.facet(p)]);
        let mut test = QueryTest {
            dictionary: DictionaryName::Lattice,
            divides: Vec::new(),
            does_not_divide: Vec::new(),
            any_divides: Vec::new(),
        };
        match *self {
            Query::Under(x) => {
                test.dictionary = DictionaryName::holding(x);
                test.divides.push(one(x, Position::ADAPTATION)?);
            }
            Query::ExactlyAt(x) => {
                test.dictionary = DictionaryName::holding(x);
                test.divides.push(one(x, Position::node(0))?);
                test.does_not_divide.push(one(x, Position::node(3))?);
            }
            Query::CitesAtLeast(k) => {
                let verified = Category::CORE.facet(Position::node(2));
                test.divides.push(encode(
                    dictionaries.lattice(),
                    (0..k).map(|_| verified.as_str()),
                )?);
            }
            Query::Includes(mode) => {
                for block in (1..BLOCKS).filter(|&b| modes_of(b).contains(&mode)) {
                    if let Some(c) = Category::block(block) {
                        test.any_divides.push(one(c, Position::ADAPTATION)?);
                    }
                }
            }
        }
        Ok(test)
    }

    /// Whether a record with these codes matches, computed only with
    /// coordinate/0's `divides` on decimal strings. A record with no code in
    /// the query's dictionary does not match.
    pub fn holds(&self, dictionaries: &Dictionaries, codes: &[NamedCode]) -> Result<bool, Error> {
        let test = self.test(dictionaries)?;
        let profile = test.dictionary.profile();
        let Some(d) = dictionaries.get(test.dictionary) else {
            return Ok(false);
        };
        let read: Vec<&Code> = codes
            .iter()
            .filter(|c| c.profile == profile)
            .filter(|c| matches!(self, Query::Includes(_)) || c.name == PLACE)
            .map(|c| &c.coordinate)
            .collect();
        if read.is_empty() {
            return Ok(false);
        }
        if !test.any_divides.is_empty() {
            for q in &test.any_divides {
                for c in &read {
                    if divides(d, q, c)? {
                        return Ok(true);
                    }
                }
            }
            return Ok(false);
        }
        for c in read {
            for q in &test.divides {
                if !divides(d, q, c)? {
                    return Ok(false);
                }
            }
            for q in &test.does_not_divide {
                if divides(d, q, c)? {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }
}
