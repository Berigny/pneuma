//! The properties of contract section 7, with `proptest`.

use pneuma_similar::{hundredths, Entry, Hundredths, SimilarIndex, SimilarityModel, TestModel};
use proptest::prelude::*;

/// Section 2's words taken literally: the largest h from 100 down with
/// h² · |a|² · |b|² ≤ 10,000 · (a · b)², and 0 when either has no words.
fn literal(a: &[u32], b: &[u32]) -> u8 {
    let n = a.len().max(b.len());
    let at = |v: &[u32], i: usize| u128::from(v.get(i).copied().unwrap_or(0));
    let dot: u128 = (0..n).map(|i| at(a, i) * at(b, i)).sum();
    let aa: u128 = (0..n).map(|i| at(a, i) * at(a, i)).sum();
    let bb: u128 = (0..n).map(|i| at(b, i) * at(b, i)).sum();
    if aa == 0 || bb == 0 {
        return 0;
    }
    (0..=100u8)
        .rev()
        .find(|&h| u128::from(h) * u128::from(h) * aa * bb <= 10_000 * dot * dot)
        .unwrap_or(0)
}

fn counts() -> impl Strategy<Value = Vec<u32>> {
    prop::collection::vec(prop_oneof![3 => 0u32..4, 1 => 0u32..50_000], 0..64)
}

fn words() -> impl Strategy<Value = String> {
    prop::collection::vec(
        prop_oneof![
            Just("cat"),
            Just("dog"),
            Just("the"),
            Just("sat"),
            Just("ran"),
            Just("3.14"),
            Just("can't"),
            Just("\u{6f22}"),
        ],
        0..12,
    )
    .prop_map(|w| w.join(" "))
}

proptest! {
    // Few shrink steps: a failing case is reported fast, so a mutant that
    // breaks a property fails the run rather than timing it out.
    #![proptest_config(ProptestConfig { cases: 256, max_shrink_iters: 64, ..ProptestConfig::default() })]

    #[test]
    fn hundredths_are_the_contracts_words(a in counts(), b in counts()) {
        let (ea, eb) = (Entry::new(a.clone()).unwrap(), Entry::new(b.clone()).unwrap());
        let h = hundredths(&ea, &eb);
        prop_assert_eq!(h, hundredths(&eb, &ea));
        prop_assert!(h <= Hundredths::FULL);
        prop_assert_eq!(h.get(), literal(&a, &b));
    }

    #[test]
    fn hundredths_of_an_entry_and_its_multiple(a in counts(), k in 1u32..4) {
        let ea = Entry::new(a.clone()).unwrap();
        let scaled = Entry::new(a.iter().map(|c| c * k).collect()).unwrap();
        let want = if a.iter().all(|&c| c == 0) { Hundredths::ZERO } else { Hundredths::FULL };
        prop_assert_eq!(hundredths(&ea, &ea), want);
        prop_assert_eq!(hundredths(&ea, &scaled), want);
    }

    #[test]
    fn search_never_depends_on_item_order(
        texts in prop::collection::vec(words(), 0..12),
        query in words(),
        floor in 0u8..=100,
        limit in 0u8..8,
        seed in any::<u64>(),
    ) {
        let items: Vec<(String, String)> = texts
            .iter()
            .enumerate()
            .map(|(i, t)| (format!("r{i}"), t.clone()))
            .collect();
        let mut shuffled = items.clone();
        // A fixed permutation from the seed.
        let n = shuffled.len();
        for i in (1..n).rev() {
            let j = (seed.rotate_left(i as u32) as usize) % (i + 1);
            shuffled.swap(i, j);
        }
        let m = TestModel::new();
        let (a, _) = SimilarIndex::build(&m, &mut items.into_iter()).unwrap();
        let (b, _) = SimilarIndex::build(&m, &mut shuffled.into_iter()).unwrap();
        prop_assert_eq!(a.to_bytes(), b.to_bytes());
        let floor = Hundredths::new(floor).unwrap();
        let first = a.query(&m, &query, floor, limit);
        prop_assert_eq!(&first, &b.query(&m, &query, floor, limit));
        // Two runs give the same list.
        prop_assert_eq!(&first, &a.query(&m, &query, floor, limit));
        prop_assert!(first.hits.len() <= usize::from(limit));
        prop_assert!(first.hits.iter().all(|(_, h)| *h >= floor));
        prop_assert!(first
            .hits
            .windows(2)
            .all(|w| w[0].1 > w[1].1 || (w[0].1 == w[1].1 && w[0].0 < w[1].0)));
        let q = m.vector(&query).unwrap();
        prop_assert_eq!(first.hits, a.search(&q, floor, limit));
    }

    #[test]
    fn an_index_file_reads_back(texts in prop::collection::vec(words(), 0..12)) {
        let items: Vec<(String, String)> = texts
            .iter()
            .enumerate()
            .map(|(i, t)| (format!("id-{i}"), t.clone()))
            .collect();
        let (index, _) = SimilarIndex::build(&TestModel::new(), &mut items.into_iter()).unwrap();
        let bytes = index.to_bytes();
        prop_assert_eq!(SimilarIndex::from_bytes(&bytes), Ok(index));
    }
}
