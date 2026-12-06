//! Foundation step F1.4 against `spikes/vectors/reason/random.json`
//! (`docs/contracts/reason.md`, R1 and section 8): the crate runs each of
//! the 2,000 seeded small rule sets the Python reference drew, on its facts,
//! and answers its why and why-not queries.
//!
//! - Each case's answer, its id, hash, lints, run or error, and why and why
//!   not, equals the file's, member for member and in order.
//! - The whole file, written again with the crate's answers in place of the
//!   reference's, in the vector files' layout, is the committed file byte
//!   for byte.
//! - The crate's answers hold the outcomes the contract counts.

// Reads the vector file from disk, which the library never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

use pneuma_rules::{check, compile, hash, parse_toml, run, Atom, Limits};
use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use serde::ser::{Serialize, SerializeMap, SerializeSeq, Serializer};

/// A JSON value that keeps an object's members in the order they are
/// written, as the reference's dictionaries do, so that a file read and
/// written again comes back byte for byte. It holds no floats: no vector
/// file does.
#[derive(Clone, Debug, PartialEq)]
enum J {
    Null,
    Bool(bool),
    Int(i128),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}

impl J {
    fn get(&self, key: &str) -> Option<&J> {
        match self {
            J::Obj(members) => members.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    fn at(&self, key: &str) -> &J {
        self.get(key).unwrap_or_else(|| panic!("no member {key}"))
    }

    fn str(&self) -> &str {
        match self {
            J::Str(s) => s,
            other => panic!("not a string: {other:?}"),
        }
    }

    fn items(&self) -> &[J] {
        match self {
            J::Arr(items) => items,
            other => panic!("not an array: {other:?}"),
        }
    }

    fn atom(&self) -> Atom {
        Atom::new(self.items().iter().map(|a| a.str().to_string()))
    }

    /// Any value the crate serialises, in the order it writes its members.
    fn of<T: Serialize>(value: &T) -> J {
        serde_json::from_str(&serde_json::to_string(value).unwrap()).unwrap()
    }
}

struct JVisitor;

impl<'de> Visitor<'de> for JVisitor {
    type Value = J;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a JSON value with no float")
    }

    fn visit_unit<E: de::Error>(self) -> Result<J, E> {
        Ok(J::Null)
    }

    fn visit_bool<E: de::Error>(self, v: bool) -> Result<J, E> {
        Ok(J::Bool(v))
    }

    fn visit_i64<E: de::Error>(self, v: i64) -> Result<J, E> {
        Ok(J::Int(i128::from(v)))
    }

    fn visit_u64<E: de::Error>(self, v: u64) -> Result<J, E> {
        Ok(J::Int(i128::from(v)))
    }

    fn visit_str<E: de::Error>(self, v: &str) -> Result<J, E> {
        Ok(J::Str(v.to_string()))
    }

    fn visit_string<E: de::Error>(self, v: String) -> Result<J, E> {
        Ok(J::Str(v))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<J, A::Error> {
        let mut items = Vec::new();
        while let Some(item) = seq.next_element()? {
            items.push(item);
        }
        Ok(J::Arr(items))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<J, A::Error> {
        let mut members: Vec<(String, J)> = Vec::new();
        while let Some((key, value)) = map.next_entry::<String, J>()? {
            if members.iter().any(|(k, _)| *k == key) {
                return Err(de::Error::custom(format!("member {key} twice")));
            }
            members.push((key, value));
        }
        Ok(J::Obj(members))
    }
}

impl<'de> Deserialize<'de> for J {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<J, D::Error> {
        d.deserialize_any(JVisitor)
    }
}

impl Serialize for J {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            J::Null => s.serialize_unit(),
            J::Bool(b) => s.serialize_bool(*b),
            J::Int(n) => s.serialize_i128(*n),
            J::Str(text) => s.serialize_str(text),
            J::Arr(items) => {
                let mut seq = s.serialize_seq(Some(items.len()))?;
                for item in items {
                    seq.serialize_element(item)?;
                }
                seq.end()
            }
            J::Obj(members) => {
                let mut map = s.serialize_map(Some(members.len()))?;
                for (k, v) in members {
                    map.serialize_entry(k, v)?;
                }
                map.end()
            }
        }
    }
}

/// The vector files' layout (`tools/ref/canon.py`, `layout`): two spaces
/// of indent, `": "` between a member and its value, and a final line feed.
fn layout(value: &J) -> Vec<u8> {
    let mut out = serde_json::to_vec_pretty(value).unwrap();
    out.push(b'\n');
    out
}

fn file_bytes() -> Vec<u8> {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../spikes/vectors/reason/random.json");
    std::fs::read(path).expect("random.json")
}

fn file() -> J {
    let value: J = serde_json::from_slice(&file_bytes()).expect("vector JSON");
    assert_eq!(value.at("contract").str(), "reason");
    value
}

/// The limits every random set has unless one is tightened (reading 20).
const RANDOM_LIMITS: Limits = Limits {
    max_facts: 100,
    max_candidates: 1000,
    max_held: 1000,
};

/// A rule set's text: its lines, each ending in a line feed.
fn text(case: &J) -> String {
    case.at("input")
        .at("rules")
        .items()
        .iter()
        .map(|line| format!("{}\n", line.str()))
        .collect()
}

/// The crate's answer to one R1 case, with its members in the order of
/// section 8: `id`, `hash`, `lints`; for an accepted set `run`, which is the
/// run or `{"error": ...}`; and `why` and `why_not` when the input asks.
fn answer(case: &J) -> J {
    let name = case.at("name").str();
    let input = case.at("input");
    let rs = parse_toml(&text(case)).unwrap_or_else(|e| panic!("{name}: refused: {e}"));
    let lints: Vec<J> = check(&rs)
        .iter()
        .map(|f| {
            J::Obj(vec![
                ("lint".into(), J::Str(f.lint.code().into())),
                ("part".into(), J::Str(f.part.to_string())),
            ])
        })
        .collect();
    let mut out = vec![
        ("id".to_string(), J::Str(rs.id().to_string())),
        ("hash".to_string(), J::Str(hash(&rs))),
        ("lints".to_string(), J::Arr(lints)),
    ];
    let Ok(compiled) = compile(rs) else {
        return J::Obj(out);
    };
    let mut facts = compiled.facts();
    for fact in input.at("facts").items() {
        facts
            .insert(fact.atom())
            .unwrap_or_else(|e| panic!("{name}: fact {fact:?}: {e}"));
    }
    match run(&facts) {
        Err(error) => out.push(("run".into(), J::Obj(vec![("error".into(), J::of(&error))]))),
        Ok(r) => {
            out.push(("run".into(), J::of(&r)));
            if let Some(queries) = input.get("why") {
                let answers = queries.items().iter().map(|a| J::of(&r.why(&a.atom())));
                out.push(("why".into(), J::Arr(answers.collect())));
            }
            if let Some(queries) = input.get("why_not") {
                let answers = queries
                    .items()
                    .iter()
                    .map(|q| J::of(&r.why_not(q.at("rule").str(), &q.at("head").atom())));
                out.push(("why_not".into(), J::Arr(answers.collect())));
            }
        }
    }
    J::Obj(out)
}

#[test]
fn every_random_case_agrees_with_the_reference_byte_for_byte() {
    let bytes = file_bytes();
    let mut written = file();
    let J::Obj(top) = &mut written else {
        panic!("not an object");
    };
    let (_, J::Arr(cases)) = top.iter_mut().find(|(k, _)| k == "cases").unwrap() else {
        panic!("no cases");
    };
    assert_eq!(cases.len(), 2000);
    let mut differ = Vec::new();
    for (n, case) in cases.iter_mut().enumerate() {
        let name = case.at("name").str().to_string();
        assert_eq!(name, format!("R1-{n:04}"));
        let got = answer(case);
        let J::Obj(members) = case else {
            panic!("{name}: not an object");
        };
        let (_, expect) = members.iter_mut().find(|(k, _)| k == "expect").unwrap();
        if *expect != got {
            if differ.is_empty() {
                eprintln!(
                    "{name}\n  file:  {}\n  crate: {}",
                    serde_json::to_string(expect).unwrap(),
                    serde_json::to_string(&got).unwrap()
                );
            }
            differ.push(name);
        }
        *expect = got;
    }
    assert!(
        differ.is_empty(),
        "{} cases differ from the reference, the first {:?}",
        differ.len(),
        &differ[..differ.len().min(10)]
    );
    // Every case agrees; the file written again with the crate's answers
    // is the reference's file, byte for byte.
    let again = layout(&written);
    assert!(again == bytes, "the file written again differs");
}

#[test]
fn the_layout_is_the_reference_s() {
    // Read and written again unchanged, the file is the same bytes: the
    // reader keeps every member's order and the writer the layout of
    // `canon.layout`, empty lists and objects included.
    let bytes = file_bytes();
    assert!(layout(&file()) == bytes);
    let small: J =
        serde_json::from_str(r#"{"b": [], "a": {}, "c": [1, -2, null, true, "x"]}"#).unwrap();
    assert_eq!(
        String::from_utf8(layout(&small)).unwrap(),
        concat!(
            "{\n  \"b\": [],\n  \"a\": {},\n  \"c\": [\n",
            "    1,\n    -2,\n    null,\n    true,\n    \"x\"\n  ]\n}\n"
        )
    );
    assert!(serde_json::from_str::<J>("[1.5]").is_err(), "a float");
    assert!(
        serde_json::from_str::<J>(r#"{"a": 1, "a": 2}"#).is_err(),
        "a member twice"
    );
}

#[test]
fn the_crate_s_answers_hold_the_contract_s_counts() {
    // Contract, "Random sets": what the 2,000 cases hold, counted from the
    // crate's own answers, so the file compared is the one the contract
    // describes.
    let mut count: BTreeMap<String, usize> = BTreeMap::new();
    let mut add = |key: String| *count.entry(key).or_default() += 1;
    for case in file().at("cases").items() {
        let got = answer(case);
        let r = got.at("run");
        if let Some(error) = r.get("error") {
            let mut key = format!("error {}", error.at("code").str());
            if let Some(limit) = error.get("limit") {
                key = format!("{key} {}", limit.str());
            }
            add(key);
            continue;
        }
        add("concluded".into());
        // A set whose limits are not the random sets' own was given one
        // limit at the total its run reaches or one less (reading 20); one
        // that concludes meets that limit exactly.
        let limits = parse_toml(&text(case)).unwrap().limits();
        if limits != RANDOM_LIMITS {
            add("meets a limit exactly".into());
        }
        let stages = r.at("trace").items();
        add(format!("stages {}", stages.len()));
        if !r.at("undecided").items().is_empty() {
            add("with undecided".into());
        }
        for st in stages {
            for c in st.at("candidates").items() {
                add(format!("fate {}", c.at("fate").str()));
                let body: Vec<Atom> = c.at("body").items().iter().map(J::atom).collect();
                for (key, reads) in [
                    (
                        "built-in",
                        body.iter().any(|a| a.undecided_conflict().is_some()),
                    ),
                    ("at-least", body.iter().any(|a| a.predicate() == "at-least")),
                    ("below", body.iter().any(|a| a.predicate() == "below")),
                ] {
                    if reads {
                        add(format!("reading {key}"));
                    }
                }
            }
        }
        for w in got.at("why").items() {
            add(match w {
                J::Null => "why null".into(),
                _ if w.get("given").is_some() => "why given".into(),
                _ if w.get("by").is_some() => "why held".into(),
                _ => "why undecided".into(),
            });
        }
        for w in got.at("why_not").items() {
            add(format!("why not {}", w.at("reason").str()));
        }
    }
    let want: BTreeMap<String, usize> = [
        ("concluded", 1851),
        ("meets a limit exactly", 141),
        ("error fixed-conflict", 48),
        ("error limit max_facts", 34),
        ("error limit max_candidates", 28),
        ("error limit max_held", 39),
        ("with undecided", 165),
        ("stages 1", 941),
        ("stages 2", 802),
        ("stages 3", 108),
        ("fate held", 9381),
        ("fate overturned", 2137),
        ("fate blocked", 504),
        ("fate outranked", 527),
        ("fate undecided", 1019),
        ("reading built-in", 92),
        ("reading at-least", 633),
        ("reading below", 489),
        ("why given", 595),
        ("why held", 646),
        ("why undecided", 41),
        ("why null", 569),
        ("why not held", 612),
        ("why not refused", 249),
        ("why not missing", 961),
        ("why not no-joint-match", 29),
    ]
    .into_iter()
    .map(|(k, n)| (k.to_string(), n))
    .collect();
    assert_eq!(count, want);
}
