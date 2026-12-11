//! Property tests: encode, decode and divides round trips through
//! `evidence-coordinate`, the code type's syntax and serde form, exact
//! multiplication, records' codes, and factor rows against division.

// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::BTreeMap;

use evidence_coordinate::{Dictionary, Error};
use pneuma_codes::{decode, divides, encode, Code, FactorIndex, Record};
use pneuma_lattice::{Category, DictionaryName, Place, SLOTS};
use pneuma_walks::derive_walk;
use proptest::prelude::*;

/// A pneuma dictionary: the lattice, or the kinds of some block or slot.
fn dictionary() -> impl Strategy<Value = DictionaryName> {
    prop_oneof![
        Just(DictionaryName::Lattice),
        (1u8..=26).prop_map(|b| DictionaryName::Kinds(Category::block(b).unwrap())),
        (1u8..=26, 1u8..=SLOTS)
            .prop_map(|(b, s)| DictionaryName::Kinds(Category::block(b).unwrap().kind(s).unwrap())),
    ]
}

/// A multiset of facets as (facet index, count), small enough that its
/// code stays below 2^1024: at most 20 facets of at most 11 bits, each at
/// most 4 times, so at most 880 bits. The sum of two such multisets can
/// reach about 1,720 bits and pass 2^1024; a test that adds two checks for
/// that case.
fn multiset(facets: usize) -> impl Strategy<Value = BTreeMap<usize, u32>> {
    proptest::collection::btree_map(0..facets, 1u32..=4, 0..=20)
}

fn ids(d: &Dictionary, m: &BTreeMap<usize, u32>) -> Vec<String> {
    m.iter()
        .flat_map(|(&i, &n)| (0..n).map(move |_| d.facets()[i].id().to_string()))
        .collect()
}

fn place() -> impl Strategy<Value = Place> {
    (1u8..=26, 0u8..=SLOTS, 0u8..=SLOTS).prop_map(|(b, s, t)| {
        let mut c = Category::block(b).unwrap();
        if s > 0 {
            c = c.kind(s).unwrap();
            if t > 0 {
                c = c.kind(t).unwrap();
            }
        }
        Place::new(c).unwrap()
    })
}

proptest! {
    #[test]
    fn encode_then_decode_gives_the_facets_back(name in dictionary(), m in multiset(260), seed in any::<u64>()) {
        let d = common::dictionaries().get(name).unwrap();
        let mut list = ids(d, &m);
        let code = encode(d, &list).unwrap();
        // The order of the list does not matter.
        let n = list.len();
        if n > 1 {
            list.rotate_left((seed % n as u64) as usize);
            list.swap(0, n - 1);
        }
        prop_assert_eq!(&encode(d, &list).unwrap(), &code);
        // Decode gives each facet with its count, in ascending prime order.
        let back: BTreeMap<String, u32> = decode(d, &code).unwrap().into_iter().map(|f| (f.id, f.exponent)).collect();
        let want: BTreeMap<String, u32> = m.iter().map(|(&i, &c)| (d.facets()[i].id().to_string(), c)).collect();
        prop_assert_eq!(&back, &want);
        // Re-encoding the decoded facets gives the same string, and the
        // string is a valid code.
        let again: Vec<String> = back.iter().flat_map(|(id, &e)| (0..e).map(move |_| id.clone())).collect();
        prop_assert_eq!(&encode(d, &again).unwrap(), &code);
        prop_assert_eq!(&Code::parse(code.as_str()).unwrap(), &code);
        prop_assert_eq!(d.check(&list, code.as_str()), Ok(()));
    }

    #[test]
    fn divides_is_multiset_inclusion(name in dictionary(), a in multiset(260), b in multiset(260)) {
        let d = common::dictionaries().get(name).unwrap();
        let (ca, cb) = (encode(d, ids(d, &a)).unwrap(), encode(d, ids(d, &b)).unwrap());
        let included = a.iter().all(|(i, n)| b.get(i).is_some_and(|m| m >= n));
        prop_assert_eq!(divides(d, &ca, &cb).unwrap(), included);
        prop_assert!(divides(d, &Code::one(), &ca).unwrap());
        // A code divides any code that holds all its facets and more. The
        // sum of the two can pass 2^1024: the product a × b, multiplied out
        // exactly without encode, says which case this is, and encode must
        // agree, giving the product or P_COORDINATE_RANGE.
        let mut sum = a.clone();
        for (i, n) in &b {
            *sum.entry(*i).or_default() += n;
        }
        let product = b
            .iter()
            .flat_map(|(&i, &n)| std::iter::repeat_n(d.facets()[i].prime(), n as usize))
            .try_fold(ca.clone(), |code, prime| code.times(prime));
        match product {
            Ok(product) => {
                let cs = encode(d, ids(d, &sum)).unwrap();
                prop_assert_eq!(&cs, &product);
                prop_assert!(divides(d, &ca, &cs).unwrap());
                prop_assert!(divides(d, &cb, &cs).unwrap());
            }
            Err(e) => {
                prop_assert_eq!(e, Error::Range);
                prop_assert_eq!(encode(d, ids(d, &sum)), Err(Error::Range));
            }
        }
    }

    #[test]
    fn exact_multiplication_agrees_with_encode(name in dictionary(), m in multiset(260), extra in 0usize..260) {
        let d = common::dictionaries().get(name).unwrap();
        let code = encode(d, ids(d, &m)).unwrap();
        let mut more = m.clone();
        *more.entry(extra).or_default() += 1;
        let product = code.times(d.facets()[extra].prime()).unwrap();
        prop_assert_eq!(product, encode(d, ids(d, &more)).unwrap());
    }

    #[test]
    fn a_code_is_its_canonical_string_and_nothing_else(digits in "[1-9][0-9]{0,330}") {
        let parsed = Code::parse(&digits);
        let in_range = digits.len() < 309 || (digits.len() == 309 && digits.as_str() < "179769313486231590772930519078902473361797697894230657273430081157732675805500963132708477322407536021120113879871393357658789768814416622492847430639474124377767893424865485276302219601246094119453082952085005768838150682342462881473913110540827237163350510684586298239947245938479716304835356329624224137216");
        if in_range {
            let code = parsed.unwrap();
            prop_assert!(code.bits() <= 1024);
            // Through serde_json as a string, and back.
            let text = serde_json::to_string(&code).unwrap();
            prop_assert_eq!(&text, &format!("\"{digits}\""));
            prop_assert_eq!(&serde_json::from_str::<Code>(&text).unwrap(), &code);
            prop_assert!(serde_json::to_value(&code).unwrap().is_string());
            // As a JSON number it is refused, however it would fit.
            prop_assert!(serde_json::from_str::<Code>(&digits).is_err());
        } else {
            prop_assert_eq!(parsed, Err(Error::Range));
        }
        let zero = format!("0{digits}");
        prop_assert_eq!(Code::parse(&zero), Err(Error::Syntax));
        let space = format!("{digits} ");
        prop_assert_eq!(Code::parse(&space), Err(Error::Syntax));
    }

    #[test]
    fn a_records_codes_decode_back_to_its_walk(p in place(), k in 0u32..=24, constraint in any::<bool>(), adaptation in any::<bool>()) {
        let d = common::dictionaries();
        let record = Record { place: p, citations: k, constraint, adaptation, also: vec![] };
        let codes = record.codes(d).unwrap();
        let path = DictionaryName::on_path(p.category());
        prop_assert_eq!(codes.len(), path.len());
        let walk = derive_walk(p, k, constraint, adaptation);
        for (c, n) in codes.iter().zip(&path) {
            prop_assert_eq!(&c.profile, &n.profile());
            let mut want: BTreeMap<String, u32> = BTreeMap::new();
            for s in walk.iter().filter(|s| DictionaryName::holding(s.category) == *n) {
                *want.entry(s.facet()).or_default() += 1;
            }
            let dict = d.get(*n).unwrap();
            let back: BTreeMap<String, u32> = decode(dict, &c.coordinate).unwrap().into_iter().map(|f| (f.id, f.exponent)).collect();
            prop_assert_eq!(back, want);
            prop_assert!(c.coordinate.bits() <= 194);
        }
        // Each further verified citation, up to 16, multiplies the lattice
        // code by 462; past 16 it changes nothing.
        let next = Record { citations: k + 1, ..record.clone() };
        let next = next.codes(d).unwrap();
        let factor = if constraint && adaptation && k < 16 { 462 } else { 1 };
        prop_assert_eq!(codes[0].coordinate.times(factor).unwrap(), next[0].coordinate.clone());
    }

    #[test]
    fn factor_rows_answer_as_division_does(
        records in proptest::collection::vec((place(), 0u32..=17, any::<bool>()), 1..12),
        query in multiset(270),
    ) {
        let d = common::dictionaries();
        let mut index = FactorIndex::new();
        for (i, (p, k, adaptation)) in records.iter().enumerate() {
            let r = Record { place: *p, citations: *k, constraint: true, adaptation: *adaptation, also: vec![] };
            index.insert(d, i, &r.codes(d).unwrap()).unwrap();
        }
        let lattice = d.lattice();
        let q = encode(lattice, ids(lattice, &query)).unwrap();
        let rows = index.query(d, lattice.profile(), "place", q.as_str()).unwrap();
        let division = index.query_by_division(d, lattice.profile(), "place", q.as_str()).unwrap();
        prop_assert_eq!(rows, division);
    }
}
