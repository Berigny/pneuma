//! Section 5's properties (docs/contracts/match.md) with `proptest`:
//!
//! - both normalisations are idempotent;
//! - the compare form holds no CR and no two U+0020 together, the witness
//!   form starts and ends with neither U+0020 nor LF and is the compare
//!   form trimmed, and neither is longer than the text;
//! - witness equality is symmetric, and is equality of the witness forms;
//! - word counts add across a boundary split, word for word;
//! - the boundaries increase from 0 to the text's length, and every word
//!   lies between two neighbouring ones;
//! - the text view of text parts is their join by LF, and of a JSON array
//!   of strings, however written, its strings joined by LF;
//! - citations are lowercase ids, each once, in the order of first
//!   citation, and a reply of 100,000 distinct citations reads in under
//!   ten seconds.

// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

use std::fmt::Write as _;
use std::time::Duration;

use pneuma_match::{
    citations, normalise, text_view, witness_equal, witness_normalise, word_breaks, words, Form,
    Word, CITATION_PREFIX,
};
use proptest::prelude::*;

/// Characters the normalisations treat apart: the three they name, and
/// others that look like them.
const NORM_ALPHABET: [&str; 11] = [
    "a", "b", " ", " ", "\r", "\n", "\t", "\u{a0}", "\u{3000}", "\u{e9}", "e\u{301}",
];

/// Characters UAX #29's rules treat apart: letters of several scripts,
/// digits, the middle letters and numbers, extenders, joiners, emoji and
/// flags, spaces and line ends.
const WORD_ALPHABET: [&str; 34] = [
    "a",
    "Z",
    "0",
    "7",
    ".",
    ",",
    "'",
    ":",
    ";",
    "_",
    "-",
    "@",
    "\"",
    " ",
    "\r",
    "\n",
    "\t",
    "\u{301}",
    "\u{200d}",
    "\u{ad}",
    "\u{a0}",
    "\u{2003}",
    "\u{1f600}",
    "\u{1f1e6}",
    "\u{1f1ec}",
    "\u{30ab}",
    "\u{30fc}",
    "\u{3072}",
    "\u{6f22}",
    "\u{5d0}",
    "\u{e2a}",
    "\u{ff76}",
    "\u{3002}",
    "\u{2163}",
];

/// Strings a JSON array holds: quotes, backslashes, control characters,
/// characters beyond ASCII and beyond the Basic Multilingual Plane.
const VALUE_ALPHABET: [&str; 12] = [
    "a",
    "word",
    " ",
    "\"",
    "\\",
    "/",
    "\n",
    "\u{0}",
    "\u{1f}",
    "\u{e9}",
    "\u{6f22}",
    "\u{1f600}",
];

fn text_from(alphabet: &'static [&'static str], max: usize) -> impl Strategy<Value = String> {
    prop::collection::vec(prop::sample::select(alphabet), 0..max).prop_map(|v| v.concat())
}

/// A JSON string token for `s`, each character written raw or escaped as
/// `choices` says, with `\u` escapes in either case and astral characters
/// as surrogate pairs.
fn json_string(s: &str, choices: &mut impl Iterator<Item = u8>) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        let pick = choices.next().unwrap_or(0);
        let short = match c {
            '"' => Some("\\\""),
            '\\' => Some("\\\\"),
            '/' => Some("\\/"),
            '\n' => Some("\\n"),
            _ => None,
        };
        let must = c == '"' || c == '\\' || u32::from(c) < 0x20;
        match (pick % 3, short) {
            (0, _) if !must => out.push(c),
            (1, Some(e)) => out.push_str(e),
            _ => {
                let mut units = [0u16; 2];
                for unit in c.encode_utf16(&mut units) {
                    if pick.is_multiple_of(2) {
                        write!(out, "\\u{unit:04x}").unwrap();
                    } else {
                        write!(out, "\\u{unit:04X}").unwrap();
                    }
                }
            }
        }
    }
    out.push('"');
    out
}

/// A JSON array of the strings, with whitespace between the tokens.
fn json_array(strings: &[String], choices: &[u8]) -> String {
    let space = [" ", "\t", "\n", "\r", ""];
    let mut picks = choices.iter().copied().cycle();
    let mut ws = choices.iter().copied().rev().cycle();
    let mut gap = || space[usize::from(ws.next().unwrap_or(0)) % space.len()];
    let mut out = format!("{}[", gap());
    for (i, s) in strings.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(gap());
        out.push_str(&json_string(s, &mut picks));
        out.push_str(gap());
    }
    out.push(']');
    out.push_str(gap());
    out
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut s, b| {
        write!(s, "{b:02x}").unwrap();
        s
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn the_normalisations_are_idempotent(text in text_from(&NORM_ALPHABET, 40)) {
        let c = normalise(&text);
        let w = witness_normalise(&text);
        prop_assert_eq!(normalise(&c), c.clone());
        prop_assert_eq!(witness_normalise(&w), w.clone());
        prop_assert!(!c.contains('\r') && !c.contains("  "));
        prop_assert!(!w.starts_with([' ', '\n']) && !w.ends_with([' ', '\n']));
        prop_assert_eq!(w.as_str(), c.trim_matches([' ', '\n']));
        prop_assert!(c.len() <= text.len());
    }

    #[test]
    fn witness_equality_is_equality_of_the_forms(
        a in text_from(&NORM_ALPHABET, 12),
        b in text_from(&NORM_ALPHABET, 12),
    ) {
        let eq = witness_equal(&a, &b);
        prop_assert_eq!(eq, witness_equal(&b, &a));
        prop_assert_eq!(eq, witness_normalise(&a) == witness_normalise(&b));
        let padded = format!(" \r\n{a}\n ");
        prop_assert!(witness_equal(&a, &padded));
    }

    #[test]
    fn word_counts_add_across_a_boundary_split(
        text in text_from(&WORD_ALPHABET, 40),
        at in any::<prop::sample::Index>(),
    ) {
        let breaks: Vec<usize> = word_breaks(&text).collect();
        let b = breaks[at.index(breaks.len())];
        let whole: Vec<Word> = words(&text).collect();
        let mut parts: Vec<Word> = words(&text[..b]).collect();
        parts.extend(words(&text[b..]).map(|w| Word { start: w.start + b, end: w.end + b }));
        prop_assert_eq!(words(&text[..b]).count() + words(&text[b..]).count(), whole.len());
        prop_assert_eq!(parts, whole);
    }

    #[test]
    fn boundaries_increase_and_words_lie_between_them(text in text_from(&WORD_ALPHABET, 40)) {
        let breaks: Vec<usize> = word_breaks(&text).collect();
        prop_assert_eq!(breaks.first(), Some(&0));
        prop_assert_eq!(breaks.last(), Some(&text.len()));
        prop_assert!(breaks.windows(2).all(|w| w[0] < w[1]));
        for w in words(&text) {
            let at = breaks.iter().position(|&b| b == w.start);
            prop_assert!(at.is_some());
            prop_assert_eq!(breaks.get(at.unwrap() + 1), Some(&w.end));
        }
    }

    #[test]
    fn text_parts_are_joined_by_lf(texts in prop::collection::vec(text_from(&NORM_ALPHABET, 8), 0..5)) {
        let parts: Vec<(Form, &str)> = texts.iter().map(|t| (Form::Text, t.as_str())).collect();
        prop_assert_eq!(text_view(&parts), texts.join("\n"));
    }

    #[test]
    fn a_json_array_of_strings_gives_them_back(
        strings in prop::collection::vec(text_from(&VALUE_ALPHABET, 6), 0..6),
        choices in prop::collection::vec(any::<u8>(), 1..64),
    ) {
        let doc = json_array(&strings, &choices);
        prop_assert_eq!(text_view(&[(Form::Json, doc.as_str())]), strings.join("\n"), "{}", doc);
        let plain = serde_json::to_string(&strings).unwrap();
        prop_assert_eq!(text_view(&[(Form::Json, plain.as_str())]), strings.join("\n"));
    }

    #[test]
    fn citations_are_ids_once_each_in_order(
        picks in prop::collection::vec((0usize..3, 0usize..5), 0..8),
        ids in prop::collection::vec(any::<[u8; 32]>(), 3),
    ) {
        let gaps = [" ", ", ", "\n", ") (", "; "];
        let mut reply = String::new();
        let mut want: Vec<String> = Vec::new();
        for (i, g) in picks {
            let id = format!("sha256:{}", hex(&ids[i]));
            reply.push_str(gaps[g]);
            reply.push_str(CITATION_PREFIX);
            reply.push_str(&id["sha256:".len()..]);
            if !want.contains(&id) {
                want.push(id);
            }
        }
        let got = citations(&reply);
        for id in &got {
            prop_assert_eq!(id.len(), "sha256:".len() + 64);
            prop_assert!(id[7..].bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')));
        }
        prop_assert_eq!(got, want);
    }
}

/// How long `f` takes by the wall clock. A test may read a clock; the
/// crate never does (section 9).
#[allow(clippy::disallowed_methods, clippy::disallowed_types)]
fn timed<T>(f: impl FnOnce() -> T) -> (T, Duration) {
    let start = std::time::Instant::now();
    let out = f();
    (out, start.elapsed())
}

/// The longest `citations` may take over the reply of
/// `many_distinct_citations_each_once`, in a test or a release build.
const MANY_IDS_BOUND: Duration = Duration::from_secs(10);

/// A reply holds 100,000 distinct citations, each written twice: each is
/// cited once, in order, and `citations` reads the reply in under
/// `MANY_IDS_BOUND`. It checks a repeat against an ordered set of the ids
/// found, which took about 0.3 seconds in a test build and 0.1 in a
/// release build where this was written; a search of the list found so far
/// took about 76 and 42, so the bound fails that in either build and leaves
/// a slow or busy machine room (section 3.2).
#[test]
fn many_distinct_citations_each_once() {
    const N: u64 = 100_000;
    // Multiplying by an odd number is one to one on u64, so the ids differ.
    let id = |i: u64| format!("{:064x}", i.wrapping_mul(0x9e37_79b9_7f4a_7c15));
    let mut reply = String::new();
    for _ in 0..2 {
        for i in 0..N {
            writeln!(reply, "see {CITATION_PREFIX}{}", id(i)).unwrap();
        }
    }
    let (got, took) = timed(|| citations(&reply));
    assert_eq!(got.len(), 100_000);
    for (i, cited) in (0..N).zip(&got) {
        assert_eq!(cited, &format!("sha256:{}", id(i)));
    }
    assert!(
        took < MANY_IDS_BOUND,
        "100,000 distinct citations took {took:?}, over {MANY_IDS_BOUND:?}"
    );
}
