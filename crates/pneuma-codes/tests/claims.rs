//! T8 (spec section 2.6): the design's worked numbers, recomputed here from
//! the derived walk, not copied, and compared with `claims.json`.

// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

mod common;

use pneuma_codes::{Code, Record};
use pneuma_lattice::{Category, Place, PRIMES};
use pneuma_walks::MAX_CITATIONS;

fn lattice_code(place: &str, citations: u32) -> Code {
    let record = Record {
        place: Place::parse(place).unwrap(),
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

/// The first citation count whose lattice code has more than `bits` bits,
/// that is, passes 2^bits − 1.
fn first_past(place: &str, bits: u64) -> u32 {
    (0..=MAX_CITATIONS)
        .find(|&k| lattice_code(place, k).bits() > bits)
        .unwrap()
}

fn claimed(index: usize) -> String {
    let claims = common::read_json("claims.json");
    let c = &claims["claims"][index];
    assert_eq!(c["verdict"], "confirmed");
    c["value"].as_str().unwrap().to_string()
}

#[test]
fn t8_the_design_numbers_recomputed() {
    let claims = common::read_json("claims.json");
    assert_eq!(claims["claims"].as_array().unwrap().len(), 11);

    // An uncited turn in Text: 5·2·3·13·41·31·37 = 18,340,530.
    let text = lattice_code("b1", 0);
    assert_eq!(text.as_str(), "18340530");
    assert_eq!(text.as_str(), claimed(0));

    // One citation, in Text+Actions: 54,263,996,366,580.
    let ta = lattice_code("b12", 1);
    assert_eq!(ta.as_str(), "54263996366580");
    assert_eq!(ta.as_str(), claimed(1));

    // Each verified citation multiplies a code by 462 = 7·11·2·3, for every
    // block and every count from 0 to 15.
    assert_eq!(7 * 11 * 2 * 3, 462);
    assert_eq!(claimed(2), "462");
    for b in 1..=26 {
        let place = format!("b{b}");
        for k in 0..MAX_CITATIONS {
            assert_eq!(
                lattice_code(&place, k).times(462).unwrap(),
                lattice_code(&place, k + 1),
                "{place} {k}"
            );
        }
    }

    // Text+Actions passes 2^53 − 1 at its second citation.
    assert_eq!(first_past("b12", 53), 2);
    assert_eq!(lattice_code("b12", 1).bits(), 46);
    assert_eq!(lattice_code("b12", 2).as_str(), claimed(3));

    // Text passes 2^64 at five citations and 2^128 at twelve.
    assert_eq!((first_past("b1", 64), first_past("b1", 128)), (5, 12));
    assert_eq!(
        format!("{} / {}", lattice_code("b1", 5), lattice_code("b1", 12)),
        claimed(4)
    );
    let bits = [4, 5, 11, 12].map(|k| lattice_code("b1", k).bits());
    assert_eq!(bits, [60, 69, 122, 131]);

    // Trio 26 passes them at three and ten.
    assert_eq!((first_past("b26", 64), first_past("b26", 128)), (3, 10));
    assert_eq!(
        format!("{} / {}", lattice_code("b26", 3), lattice_code("b26", 10)),
        claimed(5)
    );
    let bits = [2, 3, 9, 10].map(|k| lattice_code("b26", k).bits());
    assert_eq!(bits, [59, 68, 121, 130]);

    // The largest, 16 citations in a kind of trio 26, has 194 bits and 59
    // digits, and no block or kind at 16 citations has a larger code.
    let max = lattice_code("b26-s26", 16);
    assert_eq!((max.bits(), max.as_str().len()), (194, 59));
    assert_eq!(max.as_str(), claimed(6));
    for b in 1..=26 {
        for place in [format!("b{b}"), format!("b{b}-s1")] {
            assert!(lattice_code(&place, 16).bits() <= 194, "{place}");
        }
    }
    assert_eq!(lattice_code("b26-s26-s26", 16), max);
    assert_eq!(lattice_code("b26-s26", 20), max);

    // Primes 2 to 1733 over 27 blocks; kinds use 31 to 1733.
    assert_eq!(format!("{}..{}", PRIMES[0], PRIMES[269]), claimed(7));
    assert_eq!(format!("{}..{}", PRIMES[10], PRIMES[269]), claimed(8));
    let kind = Category::parse("b1-s1").unwrap();
    assert_eq!(kind.prime(pneuma_lattice::Position::CONSTRAINT), 31);

    // 18,278 valid paths.
    assert_eq!(26 + 26 * 26 + 26 * 26 * 26, 18_278);
    assert_eq!(claimed(9), "18278");

    // Stopped codes are 5 or 10.
    let stopped = |constraint, adaptation| {
        let r = Record {
            place: Place::parse("b12-s3").unwrap(),
            citations: 4,
            constraint,
            adaptation,
            also: vec![],
        };
        r.codes(common::dictionaries()).unwrap()[0]
            .coordinate
            .to_string()
    };
    assert_eq!(
        format!("{} / {}", stopped(false, true), stopped(true, false)),
        claimed(10)
    );
}
