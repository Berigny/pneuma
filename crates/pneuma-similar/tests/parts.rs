//! Each refusal of the index file and the pointer, the folder names,
//! `drop_lines`, the version, the errors and the float adapter (contract
//! sections 1.4, 5 and 6).

mod common;

use common::items;
use pneuma_similar::{
    drop_lines, hundredths_of_score, next_generation, valid_id, Entry, Folder, Hundredths,
    ModelVersion, SimilarError, SimilarIndex, SimilarityModel, TestModel, INDEX_HEADER, MAX_WORDS,
};

const HASH: &str = "11b6d88161f172db390c32753fd1ffe377d08e9c727b0723cc2f144302abd9b7";

fn index_text(entries: &str) -> String {
    format!("{INDEX_HEADER}\nv1 x\n{entries}")
}

#[test]
fn an_index_file_round_trips() {
    let text = index_text("a 1 0 2\nb\nc 0\n");
    let index = SimilarIndex::from_bytes(text.as_bytes()).unwrap();
    assert_eq!(index.version().as_str(), "v1 x");
    assert_eq!(index.ids().collect::<Vec<_>>(), ["a", "b", "c"]);
    assert_eq!(index.get("a").unwrap().counts(), [1, 0, 2]);
    assert_eq!(index.get("b").unwrap().counts(), [0u32; 0]);
    assert!(!index.is_empty());
    assert_eq!(index.len(), 3);
    assert_eq!(index.to_bytes(), text.as_bytes());
    let empty = index_text("");
    let index = SimilarIndex::from_bytes(empty.as_bytes()).unwrap();
    assert!(index.is_empty());
    assert_eq!(index.len(), 0);
}

#[test]
fn an_index_file_refuses_every_other_shape() {
    let refused = [
        index_text("a 1\n").trim_end().to_owned(),   // no final LF
        "pneuma-similar-index/2\nv1\n".to_owned(),   // another header
        format!("{INDEX_HEADER}\n"),                 // no version
        format!("{INDEX_HEADER}\n\n"),               // an empty version
        format!("{INDEX_HEADER}\nv\u{1}\n"),         // a version not printable
        index_text("\n"),                            // an empty line
        index_text("b 1\na 1\n"),                    // out of order
        index_text("a 1\na 1\n"),                    // repeated
        index_text("a 01\n"),                        // a leading zero
        index_text("a 00\n"),                        // a leading zero
        index_text("a +1\n"),                        // a sign
        index_text("a 1x\n"),                        // not a digit
        index_text("a  1\n"),                        // an empty count
        index_text("a 4294967296\n"),                // above 32 bits
        index_text(&format!("a {} 1\n", MAX_WORDS)), // too many words
        index_text("\u{e9} 1\n"),                    // not a record id
    ];
    for text in refused {
        assert_eq!(
            SimilarIndex::from_bytes(text.as_bytes()),
            Err(SimilarError::BadIndex),
            "{text:?}"
        );
    }
    assert_eq!(
        SimilarIndex::from_bytes(&[0xff, b'\n']),
        Err(SimilarError::BadIndex)
    );
    // The largest that fits, and a lone zero.
    let ok = index_text(&format!("a {MAX_WORDS} 0\n"));
    assert!(SimilarIndex::from_bytes(ok.as_bytes()).is_ok());
}

#[test]
fn drop_lines_takes_out_the_record_only() {
    let text = index_text("a 1\nab 2\nb\nb 3\n");
    let (kept, n) = drop_lines(text.as_bytes(), "b").unwrap();
    assert_eq!(n, 2);
    assert_eq!(kept, index_text("a 1\nab 2\n").into_bytes());
    let (kept, n) = drop_lines(text.as_bytes(), "a").unwrap();
    assert_eq!(n, 1);
    assert_eq!(kept, index_text("ab 2\nb\nb 3\n").into_bytes());
    assert_eq!(drop_lines(text.as_bytes(), "c"), None);
    // The header and the version always stay.
    assert_eq!(drop_lines(text.as_bytes(), INDEX_HEADER), None);
    assert_eq!(drop_lines(text.as_bytes(), "v1"), None);
    // A file cut short in its last line.
    let cut = index_text("a 1\nb 2");
    assert_eq!(
        drop_lines(cut.as_bytes(), "b"),
        Some((index_text("a 1\n").into_bytes(), 1))
    );
    let cut = index_text("a 1\nb");
    assert_eq!(
        drop_lines(cut.as_bytes(), "b"),
        Some((index_text("a 1\n").into_bytes(), 1))
    );
    // Bytes that are not UTF-8 are kept.
    let mut odd = index_text("a 1\n").into_bytes();
    odd.extend_from_slice(b"\xff 2\nz\n");
    let (kept, n) = drop_lines(&odd, "z").unwrap();
    assert_eq!(n, 1);
    assert!(kept.ends_with(b"\xff 2\n"));
}

#[test]
fn the_pointer_and_folder_names() {
    let f = Folder::new(HASH, 12).unwrap();
    assert_eq!(f.path(), format!("{HASH}/12"));
    assert_eq!(f.pointer_bytes(), format!("{HASH}/12\n").into_bytes());
    assert_eq!(Folder::parse_pointer(&f.pointer_bytes()), Ok(f.clone()));
    assert_eq!(f.model(), HASH);
    assert_eq!(f.generation(), 12);
    assert_eq!(Folder::new(HASH, 0), None);
    assert_eq!(Folder::new(&HASH[1..], 1), None);
    assert_eq!(Folder::new(&format!("{HASH}0"), 1), None);
    assert_eq!(Folder::new(&HASH.to_uppercase(), 1), None);
    assert_eq!(Folder::new(&format!("{}g", &HASH[1..]), 1), None);
    let max = Folder::new(HASH, u32::MAX).unwrap();
    assert_eq!(Folder::parse_pointer(&max.pointer_bytes()), Ok(max));
    for bad in [
        format!("{HASH}/12"),
        format!("{HASH}/12\n\n"),
        format!("{HASH}/012\n"),
        format!("{HASH}/0\n"),
        format!("{HASH}/\n"),
        format!("{HASH}/1x\n"),
        format!("{HASH}/4294967296\n"),
        format!("{HASH}\n"),
        format!("{HASH}/1/2\n"),
        format!("../{HASH}/1\n"),
        "x/1\n".to_owned(),
    ] {
        assert_eq!(
            Folder::parse_pointer(bad.as_bytes()),
            Err(SimilarError::BadPointer),
            "{bad:?}"
        );
    }
    assert_eq!(
        Folder::parse_pointer(b"\xff/1\n"),
        Err(SimilarError::BadPointer)
    );
}

#[test]
fn the_next_generation() {
    assert_eq!(next_generation([]), Some(1));
    assert_eq!(next_generation(["1"]), Some(2));
    assert_eq!(next_generation(["2", "10", "9"]), Some(11));
    assert_eq!(next_generation(["x", "0", "01", "", "-1", "+2"]), Some(1));
    assert_eq!(next_generation(["4294967294"]), Some(u32::MAX));
    assert_eq!(next_generation(["4294967295"]), None);
    assert_eq!(next_generation(["4294967296"]), Some(1));
}

#[test]
fn record_ids_versions_and_entries() {
    assert!(valid_id("a"));
    assert!(valid_id("!~"));
    assert!(!valid_id(""));
    assert!(!valid_id("a b"));
    assert!(!valid_id("a\u{7f}"));
    assert!(!valid_id("\u{e9}"));
    assert_eq!(
        ModelVersion::new("v 1").map(|v| v.as_str().to_owned()),
        Some("v 1".to_owned())
    );
    assert_eq!(ModelVersion::new(" ~"), ModelVersion::new(" ~"));
    assert!(ModelVersion::new(" ~").is_some());
    assert_eq!(ModelVersion::new(""), None);
    assert_eq!(ModelVersion::new("v\n"), None);
    assert_eq!(ModelVersion::new("v\u{7f}"), None);
    assert_eq!(ModelVersion::new("v\u{1f}"), None);
    // The hash of `abc` is the one SHA-256 publishes for it.
    assert_eq!(
        ModelVersion::new("abc").unwrap().hash(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(TestModel::new().version().hash(), HASH);
    assert!(Entry::new(vec![MAX_WORDS]).is_some());
    assert!(Entry::new(vec![MAX_WORDS, 1]).is_none());
    assert!(Entry::new(vec![u32::MAX, u32::MAX]).is_none());
    assert!(Entry::new(vec![]).is_some());
}

#[test]
fn hundredths_bounds() {
    assert_eq!(Hundredths::new(0), Some(Hundredths::ZERO));
    assert_eq!(Hundredths::new(100), Some(Hundredths::FULL));
    assert_eq!(Hundredths::new(101), None);
    assert_eq!(Hundredths::new(37).map(Hundredths::get), Some(37));
    assert!(Hundredths::ZERO < Hundredths::FULL);
}

#[test]
fn errors_name_their_kind_only() {
    let all = [
        (SimilarError::BadId, "bad-id"),
        (SimilarError::RepeatedId, "repeated-id"),
        (SimilarError::BadIndex, "bad-index"),
        (SimilarError::BadPointer, "bad-pointer"),
        (SimilarError::NoGenerationLeft, "no-generation-left"),
        (SimilarError::Io(std::io::ErrorKind::NotFound), "io"),
    ];
    for (e, code) in all {
        assert_eq!(e.code(), code);
    }
    assert_eq!(SimilarError::BadIndex.to_string(), "bad-index");
    assert_eq!(
        SimilarError::Io(std::io::ErrorKind::NotFound).to_string(),
        format!("io: {}", std::io::ErrorKind::NotFound)
    );
}

// The float adapter takes a float score: the one float in the crate's API.
#[allow(clippy::disallowed_types)]
#[test]
fn the_float_adapter_rounds_down() {
    let cases: [(f32, u8); 13] = [
        (0.0, 0),
        (0.5, 50),
        (0.29, 29),
        (0.53, 52),
        (0.999, 99),
        (0.0099, 0),
        (0.01, 1),
        (1.0, 100),
        (1.5, 100),
        (3.0, 100),
        (-0.5, 0),
        (f32::NAN, 0),
        (f32::INFINITY, 100),
    ];
    for (score, want) in cases {
        assert_eq!(hundredths_of_score(score).get(), want, "{score}");
    }
}

#[test]
fn the_search_order_and_bounds() {
    let mut it = items(&[("b", "x y"), ("a", "x y"), ("c", "x"), ("d", "z")]).into_iter();
    let (index, _) = SimilarIndex::build(&TestModel::new(), &mut it).unwrap();
    let q = TestModel::new().vector("x y").unwrap();
    let got: Vec<(String, u8)> = index
        .search(&q, Hundredths::ZERO, 10)
        .into_iter()
        .map(|(id, h)| (id, h.get()))
        .collect();
    assert_eq!(
        got,
        [
            ("a".to_owned(), 100),
            ("b".to_owned(), 100),
            ("c".to_owned(), 70),
            ("d".to_owned(), 0)
        ]
    );
    assert_eq!(index.search(&q, Hundredths::new(70).unwrap(), 10).len(), 3);
    assert_eq!(index.search(&q, Hundredths::new(71).unwrap(), 10).len(), 2);
    assert_eq!(index.search(&q, Hundredths::ZERO, 3).len(), 3);
}
