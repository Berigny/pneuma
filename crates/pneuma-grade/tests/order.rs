//! T18 of the codes-and-walks spike (`docs/spikes/codes-and-walks.md`,
//! section 4.3; contract section 2.1): an exact product is compared only
//! as a fraction of whole numbers.
//!
//! The wrong use reduces a product n/d to one whole number below a power
//! of 29: the x with d·x − n divisible by that power. The 11 products keep
//! 11 different numbers, but not their order: under 29^4 it reverses 26 of
//! their 55 pairs, and the full product comes out below 1/27.

// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

use std::cmp::Ordering;
use std::collections::BTreeSet;

use pneuma_grade::{counted_grade, product, Grade, Level, Levels, Product};

/// 29^4.
const POWER: u64 = 29 * 29 * 29 * 29;

/// Every triple of levels, 64 of them.
fn triples() -> Vec<Levels> {
    let mut out = Vec::new();
    for intact in Level::ALL {
        for linked in Level::ALL {
            for constraint_and_adaptation in Level::ALL {
                out.push(Levels {
                    intact,
                    linked,
                    constraint_and_adaptation,
                });
            }
        }
    }
    out
}

/// Two products as fractions: n1/d1 against n2/d2 is n1·d2 against n2·d1.
fn as_fractions(p: Product, q: Product) -> Ordering {
    let left = u64::from(p.numerator()) * u64::from(q.denominator());
    let right = u64::from(q.numerator()) * u64::from(p.denominator());
    left.cmp(&right)
}

/// The distinct products, lowest first as fractions.
fn products() -> Vec<Product> {
    let mut out: Vec<Product> = Vec::new();
    for p in triples().iter().map(product) {
        if !out.contains(&p) {
            out.push(p);
        }
    }
    out.sort_by(|&p, &q| as_fractions(p, q));
    out
}

/// The product n/d reduced by `power`: the one whole number x below it for
/// which d·x − n is a multiple of `power`. Found by search, and checked.
fn reduced(p: Product, power: u64) -> u64 {
    let (n, d) = (u64::from(p.numerator()), u64::from(p.denominator()));
    let found: Vec<u64> = (0..power)
        .filter(|x| (d * x) % power == n % power)
        .collect();
    assert_eq!(found.len(), 1, "{p}");
    found[0]
}

/// The pairs of products whose order as fractions and order after reducing
/// by `power` are opposite, the lower fraction first.
fn reversed(power: u64) -> Vec<(Product, Product)> {
    let all = products();
    let numbers: Vec<u64> = all.iter().map(|&p| reduced(p, power)).collect();
    let mut out = Vec::new();
    for i in 0..all.len() {
        for j in i + 1..all.len() {
            assert_eq!(as_fractions(all[i], all[j]), Ordering::Less);
            match numbers[i].cmp(&numbers[j]) {
                Ordering::Less => {}
                Ordering::Greater => out.push((all[i], all[j])),
                Ordering::Equal => panic!("{} and {} reduce to one number", all[i], all[j]),
            }
        }
    }
    out
}

#[test]
fn t18_the_eleven_products_in_order_as_fractions() {
    let all = products();
    let written: Vec<String> = all.iter().map(ToString::to_string).collect();
    assert_eq!(
        written,
        ["0/1", "1/27", "2/27", "1/9", "4/27", "2/9", "8/27", "1/3", "4/9", "2/3", "1/1"]
    );
    // The same order as the three levels multiplied, which is 27 times the
    // product.
    let by_levels: BTreeSet<u8> = triples()
        .iter()
        .map(|l| l.triple().iter().map(|level| level.value()).product())
        .collect();
    let times_27: Vec<u8> = all
        .iter()
        .map(|p| p.numerator() * (27 / p.denominator()))
        .collect();
    assert_eq!(times_27, [0, 1, 2, 3, 4, 6, 8, 9, 12, 18, 27]);
    assert_eq!(times_27, by_levels.into_iter().collect::<Vec<u8>>());
}

#[test]
fn t18_reducing_by_29_to_the_4th_reverses_26_of_55_pairs() {
    assert_eq!(POWER, 707_281);
    let all = products();
    let numbers: Vec<u64> = all.iter().map(|&p| reduced(p, POWER)).collect();
    assert_eq!(
        numbers,
        [0, 130_978, 261_956, 392_934, 523_912, 78_587, 340_543, 471_521, 157_174, 235_761, 1]
    );
    // Each is the product's own: its denominator times it, less its
    // numerator, is a multiple of 29^4.
    for (p, x) in all.iter().zip(&numbers) {
        let (n, d) = (u64::from(p.numerator()), u64::from(p.denominator()));
        assert_eq!((d * x) % POWER, n, "{p}");
    }

    let pairs = all.len() * (all.len() - 1) / 2;
    let wrong = reversed(POWER);
    assert_eq!((wrong.len(), pairs), (26, 55));
    // The full product, 1/1, reduces to 1: below every product but 0/1.
    let full = all[10];
    assert_eq!(full.to_string(), "1/1");
    for &p in &all[1..10] {
        assert!(wrong.contains(&(p, full)), "{p}");
    }
    // 1/27 comes out above 2/9, six times its size.
    assert!(wrong.contains(&(all[1], all[5])));
}

#[test]
fn t18_no_power_of_29_keeps_the_order() {
    let reversals: Vec<usize> = [29, 29 * 29, 29 * 29 * 29, POWER]
        .into_iter()
        .map(|power| reversed(power).len())
        .collect();
    assert_eq!(reversals, [32, 28, 24, 26]);
}

#[test]
fn t18_the_wrong_use_puts_a_thin_record_above_a_durable_one() {
    let at = |n: usize| Levels {
        intact: Level::ALL[n],
        linked: Level::ALL[n],
        constraint_and_adaptation: Level::ALL[n],
    };
    let (thin, durable) = (at(1), at(3));
    assert_eq!(counted_grade(&thin), Grade::Thin);
    assert_eq!(counted_grade(&durable), Grade::Durable);
    assert!(counted_grade(&thin) < counted_grade(&durable));
    let (low, high) = (product(&thin), product(&durable));
    assert_eq!(
        (low.to_string(), high.to_string()),
        ("1/27".into(), "1/1".into())
    );
    // As fractions, the durable record's product is the higher.
    assert_eq!(as_fractions(low, high), Ordering::Less);
    // Reduced, it is the lower: 1 against 130,978.
    assert_eq!((reduced(low, POWER), reduced(high, POWER)), (130_978, 1));
}
