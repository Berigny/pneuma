//! The code type and coordinate/0's operations (spec section 2.3).

use std::fmt;

use evidence_coordinate::{is_canonical, Dictionary, Error, Factor, MAX_BITS, MAX_DIGITS};
use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A code: a coordinate/0 value, the canonical decimal string of an integer
/// below 2^1024 (`^[1-9][0-9]*$`, matched against the whole string).
///
/// It is held as the string, never as a fixed-width or floating-point
/// number. It serialises as a JSON string and deserialises only from one: a
/// JSON number in place of a code is an error, however small. Two codes are
/// equal exactly when their strings are.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Code(String);

impl Code {
    /// `"1"`, the code of no facets.
    pub fn one() -> Code {
        Code("1".to_string())
    }

    /// Reads a code with decode's first two checks: `P_COORDINATE_SYNTAX`
    /// unless the string is canonical, then `P_COORDINATE_RANGE` unless it
    /// is below 2^1024. Whether it decodes is a question for a dictionary.
    pub fn parse(text: &str) -> Result<Code, Error> {
        if !is_canonical(text) {
            return Err(Error::Syntax);
        }
        if text.len() > MAX_DIGITS || bit_length(text) > MAX_BITS {
            return Err(Error::Range);
        }
        Ok(Code(text.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn into_string(self) -> String {
        self.0
    }

    /// The number of bits of the integer: 1 for `"1"`, 194 for the largest
    /// derived code. Computed exactly from the digits.
    pub fn bits(&self) -> u64 {
        bit_length(&self.0)
    }

    /// The code multiplied by `factor`, exactly, in decimal. `P_COORDINATE_RANGE`
    /// if the product reaches 2^1024; `P_COORDINATE_SYNTAX` for a factor of 0.
    pub fn times(&self, factor: u32) -> Result<Code, Error> {
        let mut digits = Vec::with_capacity(self.0.len() + 10);
        let mut carry = 0u64;
        for d in self.0.bytes().rev() {
            let v = u64::from(d - b'0') * u64::from(factor) + carry;
            digits.push(b'0' + (v % 10) as u8);
            carry = v / 10;
        }
        while carry > 0 {
            digits.push(b'0' + (carry % 10) as u8);
            carry /= 10;
        }
        // A code's top digit is nonzero, so the product's is too unless the
        // factor is 0, whose string of zeros parse refuses as syntax.
        digits.reverse();
        Code::parse(std::str::from_utf8(&digits).map_err(|_| Error::Syntax)?)
    }
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl AsRef<str> for Code {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl Serialize for Code {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for Code {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Code, D::Error> {
        struct CodeVisitor;

        impl Visitor<'_> for CodeVisitor {
            type Value = Code;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(
                    "a coordinate/0 code: a JSON string holding a canonical decimal integer",
                )
            }

            fn visit_str<E: de::Error>(self, v: &str) -> Result<Code, E> {
                Code::parse(v).map_err(|e| E::custom(format_args!("{e} for code {v:?}")))
            }
        }

        d.deserialize_str(CodeVisitor)
    }
}

/// The number of bits of a decimal string of ASCII digits, exactly: the
/// digits are read into base 2^32 limbs, never into a fixed-width number.
fn bit_length(digits: &str) -> u64 {
    let mut limbs: Vec<u32> = Vec::with_capacity(digits.len() / 9 + 1);
    for d in digits.bytes() {
        let mut carry = u64::from(d - b'0');
        for limb in &mut limbs {
            let v = u64::from(*limb) * 10 + carry;
            *limb = v as u32;
            carry = v >> 32;
        }
        if carry > 0 {
            limbs.push(carry as u32);
        }
    }
    match limbs.iter().rposition(|&l| l != 0) {
        None => 0,
        Some(top) => 32 * top as u64 + u64::from(32 - limbs[top].leading_zeros()),
    }
}

/// coordinate/0's `encode`: the code of a list of facet ids, each counted as
/// often as it appears, in any order.
pub fn encode<I>(dictionary: &Dictionary, facets: I) -> Result<Code, Error>
where
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    // encode returns a canonical decimal string below 2^1024.
    dictionary.encode(facets).map(Code)
}

/// coordinate/0's `decode`: the facets of a code with their exponents, in
/// ascending prime order.
pub fn decode(dictionary: &Dictionary, code: &Code) -> Result<Vec<Factor>, Error> {
    dictionary.decode(code.as_str())
}

/// coordinate/0's `divides`: whether `query` divides `code`. The query is
/// decoded first; a query with a factor outside the dictionary is an error,
/// never `false`.
pub fn divides(dictionary: &Dictionary, query: &Code, code: &Code) -> Result<bool, Error> {
    dictionary.divides(query.as_str(), code.as_str())
}
