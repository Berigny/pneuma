//! T18 (spec section 4.3): the difference of two record codes is no
//! distance.
//!
//! A record code is a product, and what it answers is whether one number
//! divides another. Subtracting two codes mixes every prime of both, so
//! neither the size of a difference nor how often a prime divides it says
//! how alike two records are. The cases here are real codes, derived by
//! this crate from the lattice: records placed at two different blocks, one
//! citation each, against one record at one and at two citations. The wrong
//! use ranks the two unrelated records ahead of the record and itself.
//!
//! The codes stay decimal strings here too. The differences and divisions
//! are worked on their digits, so no code is ever a fixed-width number.

// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

mod common;

use std::cmp::Ordering;

use pneuma_codes::{divides, Code, Record};
use pneuma_lattice::{Place, PRIMES};

/// The lattice code of a record placed at block `block`, 1 to 26, with a
/// constraint item, an adaptation item and `citations` verified citations.
fn lattice_code(block: u32, citations: u32) -> Code {
    let record = Record {
        place: Place::parse(&format!("b{block}")).unwrap(),
        citations,
        constraint: true,
        adaptation: true,
        also: vec![],
    };
    record
        .codes(common::dictionaries())
        .unwrap()
        .remove(0)
        .coordinate
}

/// Two canonical decimal strings as whole numbers: the longer is the
/// larger, and two of one length compare digit by digit.
fn compare(a: &str, b: &str) -> Ordering {
    a.len().cmp(&b.len()).then_with(|| a.cmp(b))
}

/// The larger of two different whole numbers less the smaller, in decimal.
fn difference(a: &str, b: &str) -> String {
    let (large, small) = match compare(a, b) {
        Ordering::Greater => (a, b),
        Ordering::Less => (b, a),
        Ordering::Equal => panic!("equal codes have no difference to divide"),
    };
    let mut digits = Vec::with_capacity(large.len());
    let mut lower = small.bytes().rev();
    let mut borrow = 0;
    for d in large.bytes().rev() {
        let top = d - b'0';
        let take = lower.next().map_or(0, |s| s - b'0') + borrow;
        borrow = u8::from(top < take);
        digits.push(b'0' + top + 10 * borrow - take);
    }
    while digits.len() > 1 && digits.last() == Some(&b'0') {
        digits.pop();
    }
    digits.reverse();
    String::from_utf8(digits).unwrap()
}

/// `n` divided by `p`, which is below 10,000: the quotient in decimal, and
/// the remainder.
fn divide(n: &str, p: u32) -> (String, u32) {
    let mut quotient = String::new();
    let mut rest = 0;
    for d in n.bytes() {
        let v = rest * 10 + u32::from(d - b'0');
        if !quotient.is_empty() || v >= p {
            quotient.push(char::from_digit(v / p, 10).unwrap());
        }
        rest = v % p;
    }
    if quotient.is_empty() {
        quotient.push('0');
    }
    (quotient, rest)
}

/// How many times `p` divides `n`, which is not 0.
fn times_divides(n: &str, p: u32) -> u32 {
    let mut n = n.to_string();
    let mut count = 0;
    loop {
        let (quotient, rest) = divide(&n, p);
        if rest != 0 {
            return count;
        }
        n = quotient;
        count += 1;
    }
}

/// The product of primes, each with the number of times it is taken, by the
/// crate's own exact multiplication.
fn product(factors: &[(u32, u32)]) -> String {
    let mut code = Code::one();
    for &(p, times) in factors {
        for _ in 0..times {
            code = code.times(p).unwrap();
        }
    }
    code.into_string()
}

#[test]
fn the_digit_arithmetic_is_exact() {
    assert_eq!(difference("1000", "1"), "999");
    assert_eq!(difference("1", "1000"), "999");
    assert_eq!(difference("86245138980", "8473324860"), "77771814120");
    assert_eq!(difference("100", "99"), "1");
    assert_eq!(compare("999", "1000"), Ordering::Less);
    assert_eq!(compare("86245138980", "8473324860"), Ordering::Greater);
    assert_eq!(divide("1000", 7), ("142".to_string(), 6));
    assert_eq!(divide("6", 7), ("0".to_string(), 6));
    assert_eq!(
        divide("54263996366580", 462),
        ("117454537590".to_string(), 0)
    );
    assert_eq!(times_divides("1", 2), 0);
    assert_eq!(times_divides("1024", 2), 10);
    assert_eq!(times_divides("841", 29), 2);
    // Against the crate's own exact multiplication, on a 55-digit code.
    let large = lattice_code(26, 16);
    assert_eq!(large.as_str().len(), 55);
    assert_eq!(times_divides(large.as_str(), 11), 16);
    assert_eq!(times_divides(large.as_str(), 2), 17);
    let more = large.times(1733).unwrap();
    assert_eq!(
        difference(more.as_str(), large.as_str()),
        large.times(1732).unwrap().as_str()
    );
}

/// The vector kept from the table: Text and Images, one citation each,
/// against Text at one and at two citations.
#[test]
fn t18_two_unrelated_records_look_nearer_than_a_record_and_itself() {
    let text = lattice_code(1, 1);
    let images = lattice_code(2, 1);
    let text_again = lattice_code(1, 2);
    assert_eq!(text.as_str(), "8473324860");
    assert_eq!(images.as_str(), "86245138980");
    assert_eq!(text_again.as_str(), "3914676085320");

    // Unrelated: two records that share no place and cite different things.
    let unrelated = difference(text.as_str(), images.as_str());
    assert_eq!(unrelated, "77771814120");
    assert_eq!(
        unrelated,
        product(&[
            (2, 3),
            (3, 3),
            (5, 1),
            (7, 2),
            (11, 1),
            (13, 1),
            (43, 1),
            (239, 1)
        ])
    );
    // Related: one record, before and after its second citation. A
    // citation multiplies a code by 462, so the two differ by 461 codes.
    let related = difference(text_again.as_str(), text.as_str());
    assert_eq!(related, "3906202760460");
    assert_eq!(related, text.times(461).unwrap().as_str());
    assert_eq!(
        related,
        product(&[
            (2, 2),
            (3, 2),
            (5, 1),
            (7, 1),
            (11, 1),
            (13, 1),
            (31, 1),
            (37, 1),
            (41, 1),
            (461, 1)
        ])
    );

    // The wrong use, by size: the unrelated pair's difference is the
    // smaller, by about fifty times.
    assert_eq!(compare(&unrelated, &related), Ordering::Less);
    // The wrong use, by how often a prime divides the difference: 2, 3 and
    // 7 each divide the unrelated pair's more often.
    let times = |p| (times_divides(&unrelated, p), times_divides(&related, p));
    assert_eq!(times(2), (3, 2));
    assert_eq!(times(3), (3, 2));
    assert_eq!(times(7), (2, 1));
    // No prime of the core divides the related pair's more often.
    for &p in &PRIMES[..10] {
        let (unrelated, related) = times(p);
        assert!(unrelated >= related, "{p}");
    }

    // What the codes do answer: the record's earlier code divides its
    // later one, and neither unrelated code divides the other.
    let lattice = common::dictionaries().lattice();
    assert_eq!(divides(lattice, &text, &text_again), Ok(true));
    assert_eq!(divides(lattice, &text, &images), Ok(false));
    assert_eq!(divides(lattice, &images, &text), Ok(false));
}

/// The table, recomputed: every pair of top-level blocks, one citation
/// each, against each block's own codes at one and at two citations.
#[test]
fn t18_the_table_over_every_pair_of_blocks() {
    let once: Vec<Code> = (1..=26).map(|b| lattice_code(b, 1)).collect();
    let twice: Vec<Code> = (1..=26).map(|b| lattice_code(b, 2)).collect();
    // A record against itself one citation later.
    let related: Vec<String> = once
        .iter()
        .zip(&twice)
        .map(|(a, b)| difference(b.as_str(), a.as_str()))
        .collect();
    for (code, own) in once.iter().zip(&related) {
        assert_eq!(own, code.times(461).unwrap().as_str());
    }

    let core = &PRIMES[..10];
    assert_eq!(core, [2, 3, 5, 7, 11, 13, 17, 19, 23, 29]);
    // How often each of the core's primes divides a record's own
    // difference: the same for every block.
    for own in &related {
        let times: Vec<u32> = core.iter().map(|&p| times_divides(own, p)).collect();
        assert_eq!(times, [2, 2, 1, 1, 1, 1, 0, 0, 0, 0]);
    }

    let mut pairs = 0;
    let mut more_often = [0u32; 10];
    let mut some_prime = 0;
    let mut smaller = 0;
    for a in 0..26 {
        for b in a + 1..26 {
            pairs += 1;
            let unrelated = difference(once[a].as_str(), once[b].as_str());
            let mut any = false;
            for (count, &p) in more_often.iter_mut().zip(core) {
                let times = times_divides(&unrelated, p);
                if times > times_divides(&related[a], p) && times > times_divides(&related[b], p) {
                    *count += 1;
                    any = true;
                }
            }
            some_prime += u32::from(any);
            let below = |own: &str| compare(&unrelated, own) == Ordering::Less;
            smaller += u32::from(below(&related[a]) && below(&related[b]));
        }
    }
    assert_eq!(pairs, 325);
    // For each of the core's primes, the pairs of blocks whose codes'
    // difference it divides more often than either block's own.
    assert_eq!(more_often, [325, 160, 81, 55, 26, 24, 25, 21, 12, 14]);
    // 2 does so for every pair: the places' primes are odd, so the
    // difference of two blocks' parts is even, on top of the core's 2 × 2.
    assert_eq!(some_prime, 325);
    // And by size: the pairs whose difference is below both blocks' own.
    assert_eq!(smaller, 274);
}
