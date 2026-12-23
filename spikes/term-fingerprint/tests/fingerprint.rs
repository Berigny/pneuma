//! The fingerprint itself: its vectors, what it must and must not be, and
//! the map of fingerprints by record id.
//!
//! `vectors.json` is written by `ref/fingerprint.py`, a second
//! implementation in another language with the standard library alone, so
//! a case that holds here holds in both.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use pneuma_assistant_eval::{Params, Rng};
use pneuma_recall::TermId;
use pneuma_term_fingerprint::figures::{broken_triples, eval_fingerprints, KEY, TRIPLES};
use pneuma_term_fingerprint::{head, term_ids, Fingerprint, Fingerprints, POSITIONS};
use pneuma_vault::Key;
use serde_json::Value;

fn spike() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn vectors() -> Value {
    let text = std::fs::read_to_string(spike().join("vectors.json")).expect("vectors.json");
    let v: Value = serde_json::from_str(&text).expect("vectors.json is JSON");
    assert_eq!(v["format"], "pneuma-term-fingerprint-vectors/0");
    v
}

fn key() -> Key {
    Key::new(&KEY).expect("32 bytes")
}

fn unhex(hex: &str) -> Vec<u8> {
    assert!(hex.len().is_multiple_of(2) && hex.is_ascii(), "{hex}");
    (0..hex.len() / 2)
        .map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).expect("hex"))
        .collect()
}

fn hexed(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn fingerprint(v: &Value) -> Option<Fingerprint> {
    v.as_str()
        .map(|hex| Fingerprint::from_hex(hex).expect("16 hex digits"))
}

fn text_case<'a>(v: &'a Value, name: &str) -> &'a Value {
    v["texts"]
        .as_array()
        .expect("texts")
        .iter()
        .find(|c| c["name"] == name)
        .unwrap_or_else(|| panic!("no text case {name}"))
}

#[test]
fn each_vote_vector_gives_its_fingerprint() {
    let v = vectors();
    let cases = v["votes"].as_array().expect("votes");
    assert_eq!(cases.len(), 8);
    for case in cases {
        let votes: Vec<u64> = case["votes"]
            .as_array()
            .expect("votes")
            .iter()
            .map(|h| u64::from_str_radix(h.as_str().expect("hex"), 16).expect("hex"))
            .collect();
        assert_eq!(
            Fingerprint::of_votes(votes),
            fingerprint(&case["fingerprint"]),
            "{}",
            case["name"]
        );
    }
}

#[test]
fn each_text_vector_gives_its_term_ids_and_its_fingerprint() {
    let v = vectors();
    let cases = v["texts"].as_array().expect("texts");
    assert_eq!(cases.len(), 11);
    for case in cases {
        let name = &case["name"];
        let key = Key::new(&unhex(case["key_hex"].as_str().expect("key"))).expect("32 bytes");
        let text = case["text"].as_str().expect("text");
        let ids = term_ids(&key, text);
        let got: Vec<String> = ids.iter().map(|id| hexed(id.as_bytes())).collect();
        let want: Vec<&str> = case["ids"]
            .as_array()
            .expect("ids")
            .iter()
            .map(|id| id.as_str().expect("hex"))
            .collect();
        assert_eq!(got, want, "{name}: the term ids, in order");
        let want = fingerprint(&case["fingerprint"]);
        assert_eq!(Fingerprint::of_ids(&ids), want, "{name}");
        assert_eq!(Fingerprint::of_text(&key, text), want, "{name}");
    }
}

#[test]
fn each_pair_of_vectors_differs_by_its_bits() {
    let v = vectors();
    let pairs = v["differing_bits"].as_array().expect("pairs");
    assert_eq!(pairs.len(), 5);
    for pair in pairs {
        let of = |side: &str| {
            let name = pair[side].as_str().expect("name");
            fingerprint(&text_case(&v, name)["fingerprint"]).expect("a fingerprint")
        };
        let bits = u32::try_from(pair["bits"].as_u64().expect("bits")).expect("small");
        assert_eq!(of("a").differing_bits(of("b")), bits, "{pair}");
    }
}

#[test]
fn a_fingerprint_reads_the_first_eight_bytes_of_an_id_and_no_others() {
    let key = key();
    let id = TermId::of(&key, "zorvex");
    let bytes = id.as_bytes();
    assert_eq!(head(&id).to_be_bytes(), bytes[..8]);
    // One id's fingerprint is its head: every position votes its own bit.
    let alone = Fingerprint::of_ids(&BTreeSet::from([id])).expect("one id");
    assert_eq!(alone.bits(), head(&id));
    assert_eq!(alone.to_bytes(), bytes[..8]);
    assert_eq!(alone.to_hex(), hexed(&bytes[..8]));
    assert_eq!(POSITIONS, 64);
}

#[test]
fn a_tie_leaves_a_bit_clear_and_a_majority_sets_it() {
    let f = |votes: &[u64]| Fingerprint::of_votes(votes.iter().copied()).map(Fingerprint::bits);
    assert_eq!(f(&[]), None);
    assert_eq!(
        f(&[1, 0]),
        Some(0),
        "one for and one against is not above 0"
    );
    assert_eq!(f(&[1, 1, 0]), Some(1));
    assert_eq!(f(&[1, 0, 0]), Some(0));
    assert_eq!(f(&[1 << 63, 1 << 63, 1]), Some(1 << 63));
    assert_eq!(f(&[u64::MAX]), Some(u64::MAX));
    assert_eq!(f(&[0]), Some(0), "a record with words has a fingerprint");
}

#[test]
fn words_repeated_reordered_or_recased_give_the_same_fingerprint() {
    let key = key();
    let f = |text: &str| Fingerprint::of_text(&key, text);
    let plain = f("the ferret sat on a crate");
    assert!(plain.is_some());
    assert_eq!(f("the ferret sat on a crate the the crate"), plain);
    assert_eq!(f("crate a on sat ferret the"), plain);
    assert_eq!(f("The Ferret SAT on a Crate"), plain);
    assert_eq!(f("the ferret, sat on: a crate!"), plain);
    assert_ne!(f("the ferret sat on a barrel"), plain);
    assert_eq!(f(""), None);
    assert_eq!(f(" .,;: \n"), None, "no words, no fingerprint");
}

#[test]
fn another_key_gives_other_ids_and_another_fingerprint() {
    let other = Key::new(&[7u8; 32]).expect("32 bytes");
    let text = "the ferret sat on a crate";
    let (a, b) = (term_ids(&key(), text), term_ids(&other, text));
    assert_eq!(a.len(), 6);
    assert!(a.is_disjoint(&b), "the ids are keyed");
    assert_ne!(Fingerprint::of_ids(&a), Fingerprint::of_ids(&b));
}

#[test]
fn a_fingerprint_holds_no_word_and_no_term_id() {
    let key = key();
    let text = "my sister dravmyx keeps a parrot called thalkesh in zorvex vale now";
    let ids = term_ids(&key, text);
    let f = Fingerprint::of_ids(&ids).expect("words");
    // Eight bytes for twelve ids of sixteen bytes each, and its formatted
    // forms are hex alone.
    assert_eq!(std::mem::size_of::<Fingerprint>(), 8);
    let shown = format!("{f:?} {}", f.to_hex());
    let digits = f.to_hex();
    assert!(digits
        .bytes()
        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
    for word in text.split(' ').filter(|w| w.len() > 1) {
        assert!(!digits.contains(word), "{digits} shows {word}");
    }
    for id in &ids {
        assert_ne!(f.bits(), head(id), "it is no single id's head");
        assert!(!shown.contains(&hexed(&id.as_bytes()[..8])));
    }
    assert_eq!(
        shown,
        format!("Fingerprint({0}) {0}", "101002163015676e"),
        "the vector twelve-words"
    );
}

#[test]
fn hex_goes_there_and_back_and_nothing_else_parses() {
    for bits in [0, 1, u64::MAX, 0x0123_4567_89ab_cdef, 1 << 63] {
        let f = Fingerprint::from_bits(bits);
        assert_eq!(f.bits(), bits);
        assert_eq!(f.to_hex().len(), 16);
        assert_eq!(Fingerprint::from_hex(&f.to_hex()), Some(f));
        assert_eq!(f.to_bytes(), bits.to_be_bytes());
    }
    for bad in [
        "",
        "0",
        "0123456789abcde",
        "0123456789abcdef0",
        "0123456789ABCDEF",
        "+123456789abcdef",
        "0123456789abcdeg",
        " 123456789abcdef",
    ] {
        assert_eq!(Fingerprint::from_hex(bad), None, "{bad:?}");
    }
}

/// Fingerprints drawn from a seeded stream.
fn drawn(seed: u64, count: usize) -> Vec<Fingerprint> {
    let mut rng = Rng::new(seed);
    (0..count)
        .map(|_| Fingerprint::from_bits(rng.next_u64()))
        .collect()
}

#[test]
fn differing_bits_is_a_count_of_bits_and_obeys_what_a_count_obeys() {
    let fs = drawn(11, 300);
    for (i, a) in fs.iter().enumerate() {
        assert_eq!(a.differing_bits(*a), 0);
        assert_eq!(
            a.differing_bits(Fingerprint::from_bits(!a.bits())),
            64,
            "every bit differs from its opposite"
        );
        for b in &fs[i + 1..] {
            let d = a.differing_bits(*b);
            assert_eq!(d, b.differing_bits(*a));
            assert_eq!(d, (a.bits() ^ b.bits()).count_ones());
            assert!((1..=64).contains(&d), "different fingerprints differ");
        }
    }
    // One bit apart is 1, at either end.
    let zero = Fingerprint::from_bits(0);
    assert_eq!(zero.differing_bits(Fingerprint::from_bits(1)), 1);
    assert_eq!(zero.differing_bits(Fingerprint::from_bits(1 << 63)), 1);
    // Going by way of a third fingerprint is never shorter.
    for t in fs.windows(3) {
        let (ab, bc, ac) = (
            t[0].differing_bits(t[1]),
            t[1].differing_bits(t[2]),
            t[0].differing_bits(t[2]),
        );
        assert!(ac <= ab + bc);
    }
}

// --- No tree -----------------------------------------------------------------

/// Whether three differences could be a tree's distances: the two largest
/// are equal.
fn a_tree_could_hold(mut sides: [u32; 3]) -> bool {
    sides.sort_unstable();
    sides[1] == sides[2]
}

#[test]
fn three_fingerprints_that_no_tree_holds() {
    let v = vectors();
    let fs: Vec<Fingerprint> = v["no_tree"]["fingerprints"]
        .as_array()
        .expect("three")
        .iter()
        .map(|f| fingerprint(f).expect("a fingerprint"))
        .collect();
    let sides = [
        fs[0].differing_bits(fs[1]),
        fs[1].differing_bits(fs[2]),
        fs[0].differing_bits(fs[2]),
    ];
    assert_eq!(sides, [1, 1, 2]);
    assert_eq!(v["no_tree"]["bits"], serde_json::json!([1, 1, 2]));
    // The first and third differ by more than either differs from the
    // second: in a tree they would differ by no more than the larger.
    assert!(sides[2] > sides[0].max(sides[1]));
    assert!(!a_tree_could_hold(sides));
    assert!(a_tree_could_hold([2, 5, 5]));
    assert!(a_tree_could_hold([3, 3, 3]));
    assert!(!a_tree_could_hold([5, 2, 6]));
}

/// The fingerprint never groups records: on triples sampled from the
/// eval's records the tree rule fails far more often than it holds, so no
/// record tree can be read off differing bits.
#[test]
fn the_tree_rule_fails_on_sampled_triples() {
    let fingerprints = eval_fingerprints(&Params::default());
    assert_eq!(fingerprints.len(), 552);
    let broken = broken_triples(&fingerprints, 1);
    // The figures name these two numbers; `tests/figures.rs` holds the
    // report to its file.
    assert_eq!(TRIPLES, 100_000);
    assert!(broken.as_drawn <= broken.in_some_order);
    assert!(
        broken.as_drawn * 4 > TRIPLES,
        "over a quarter break it as drawn: {broken:?}"
    );
    assert!(
        broken.in_some_order * 4 > TRIPLES * 3,
        "over three quarters break it on some side: {broken:?}"
    );
    // The same stream gives the same count, and another stream breaks it
    // as often.
    assert_eq!(broken_triples(&fingerprints, 1), broken);
    assert!(broken_triples(&fingerprints, 2).in_some_order * 4 > TRIPLES * 3);
    // Fingerprints drawn with no records behind them break it too: it is
    // the count of bits that is no tree, not these records.
    assert!(broken_triples(&drawn(5, 500), 3).in_some_order * 4 > TRIPLES * 3);
    // Fewer than three records have no triple.
    assert_eq!(broken_triples(&fingerprints[..2], 1).in_some_order, 0);
}

// --- The map of fingerprints by record id --------------------------------------------

const RECORDS: [(&str, &str); 5] = [
    ("r1", "the ferret sat on a crate"),
    ("r2", "crate a on sat ferret the"),
    ("r3", "the ferret sat on a barrel"),
    (
        "r4",
        "my sister dravmyx keeps a parrot called thalkesh in zorvex vale now",
    ),
    ("r5", " ... "),
];

#[test]
fn the_map_built_again_from_the_same_records_is_the_same_map() {
    let key = key();
    let built = Fingerprints::build(&key, RECORDS);
    assert_eq!(built.len(), 4, "a record with no words is left out");
    assert!(!built.is_empty());
    assert_eq!(built.bytes(), 32, "eight bytes a record");
    assert_eq!(built.get("r5"), None);
    assert_eq!(built.get("r1"), Fingerprint::of_text(&key, RECORDS[0].1));
    // In any order, and one record at a time, it is the same map.
    let mut reversed = RECORDS;
    reversed.reverse();
    assert_eq!(Fingerprints::build(&key, reversed), built);
    let mut by_hand = Fingerprints::new();
    assert!(by_hand.is_empty());
    for (id, text) in RECORDS {
        if let Some(f) = Fingerprint::of_text(&key, text) {
            by_hand.insert(id, f);
        }
    }
    assert_eq!(by_hand, built);
    // A later record of the same id replaces the earlier.
    let replaced = Fingerprints::build(&key, [("r1", "zorvex"), ("r1", RECORDS[0].1)]);
    assert_eq!(replaced.len(), 1);
    assert_eq!(replaced.get("r1"), built.get("r1"));
}

#[test]
fn an_erased_record_leaves_nothing_behind() {
    let key = key();
    let mut held = Fingerprints::build(&key, RECORDS);
    let query = held.get("r1").expect("held");
    assert!(held.near(query, 64, 10).iter().any(|(id, _)| id == "r3"));
    assert!(held.erase("r3"));
    assert!(!held.erase("r3"), "it is gone the first time");
    assert_eq!(held.get("r3"), None);
    assert_eq!(held.len(), 3);
    assert_eq!(held.bytes(), 24);
    assert!(held.near(query, 64, 10).iter().all(|(id, _)| id != "r3"));
    // What is left is what a build without the record gives: the erased
    // record changed no other fingerprint.
    let without: Vec<(&str, &str)> = RECORDS.iter().copied().filter(|r| r.0 != "r3").collect();
    assert_eq!(held, Fingerprints::build(&key, without));
    assert!(!format!("{held:?}").contains("r3"));
}

#[test]
fn near_orders_by_differing_bits_and_then_by_record_id() {
    let key = key();
    let held = Fingerprints::build(&key, RECORDS);
    let query = held.get("r1").expect("held");
    // r1 and r2 hold the same words, so both differ by 0 and the id
    // orders them; r3 differs by the vector's 11 bits; r4 by its 25.
    let all = held.near(query, 64, 10);
    assert_eq!(
        all,
        [("r1", 0), ("r2", 0), ("r3", 11), ("r4", 25)].map(|(id, bits)| (id.to_owned(), bits))
    );
    assert_eq!(held.near(query, 11, 10), all[..3]);
    assert_eq!(held.near(query, 10, 10), all[..2]);
    assert_eq!(held.near(query, 0, 10), all[..2]);
    assert_eq!(held.near(query, 64, 1), all[..1]);
    assert_eq!(held.near(query, 64, 0), []);
    assert_eq!(Fingerprints::new().near(query, 64, 10), []);
}
