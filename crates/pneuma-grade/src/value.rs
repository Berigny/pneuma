//! The exact product (contract section 2.1; design 5): level L has the
//! exact value L/3, and a record stores the three values multiplied, in
//! lowest terms. No float is ever formed (foundation 1.2).

use std::fmt;

use crate::level::Levels;

/// The exact values' product, a fraction in lowest terms, written `"n/d"`:
/// `"0/1"` when any level is 0, `"1/27"` at levels (1, 1, 1), `"1/1"` at
/// (3, 3, 3). Over the 64 triples there are 11 distinct products.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Product {
    numerator: u8,
    denominator: u8,
}

impl Product {
    /// The numerator, in lowest terms.
    pub fn numerator(self) -> u8 {
        self.numerator
    }

    /// The denominator, in lowest terms: 1, 3, 9 or 27.
    pub fn denominator(self) -> u8 {
        self.denominator
    }
}

/// `"n/d"`, the form records and vectors store.
impl fmt::Display for Product {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.numerator, self.denominator)
    }
}

/// The stored product of a record's levels: l1·l2·l3/27 in lowest terms.
pub fn product(l: &Levels) -> Product {
    let n = l.intact.value() * l.linked.value() * l.constraint_and_adaptation.value();
    let g = gcd(n, 27);
    Product {
        numerator: n / g,
        denominator: 27 / g,
    }
}

/// Euclid's algorithm, as the profile crate writes it: a mutant that never
/// reaches zero overflows the stack at once rather than looping.
fn gcd(a: u8, b: u8) -> u8 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}
