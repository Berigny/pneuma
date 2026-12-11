//! Shared by the crate's tests: the vector files of `spikes/vectors/grades/`,
//! their values as typed ones, the contract's tables and the shipped rule
//! sets the vectors name.

// Each test file uses the part it needs.
#![allow(dead_code)]
// Reads the vector files, the contract and the rule sets from disk, which
// the library never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

use std::path::PathBuf;

use pneuma_grade::{final_grade, Grade, Level, Levels, RecallState, Standing, Windows};
use pneuma_rules::{compile, parse_toml, Compiled, RuleSet};
use serde_json::Value;

/// The repository's root.
pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A vector file of the grades contract.
pub fn read_json(name: &str) -> Value {
    let path = root().join("spikes/vectors/grades").join(name);
    let value: Value =
        serde_json::from_slice(&std::fs::read(path).expect("vector file")).expect("vector JSON");
    assert_eq!(value["contract"], "grades", "{name}");
    assert_eq!(value["version"], "1", "{name}");
    value
}

/// A vector file's cases.
pub fn cases(name: &str) -> Vec<Value> {
    read_json(name)["cases"].as_array().expect("cases").clone()
}

/// A case's name.
pub fn name(case: &Value) -> &str {
    case["name"].as_str().expect("name")
}

/// The one case of a file with this name.
pub fn case_named(file: &str, wanted: &str) -> Value {
    let mut found = cases(file).into_iter().filter(|c| name(c) == wanted);
    let case = found
        .next()
        .unwrap_or_else(|| panic!("{file}: no case {wanted}"));
    assert!(found.next().is_none(), "{file}: two cases {wanted}");
    case
}

/// A decimal string as a signed integer: an age, a period or a count.
pub fn int(v: &Value) -> i64 {
    v.as_str()
        .expect("a decimal string")
        .parse()
        .expect("decimal")
}

/// A decimal string as an unsigned integer.
pub fn uint(v: &Value) -> u64 {
    v.as_str()
        .expect("a decimal string")
        .parse()
        .expect("decimal")
}

/// A decimal string as a 32-bit count.
pub fn count(v: &Value) -> u32 {
    v.as_str()
        .expect("a decimal string")
        .parse()
        .expect("decimal")
}

/// A grade by name.
pub fn grade(v: &Value) -> Grade {
    let text = v.as_str().expect("a grade name");
    Grade::from_name(text).unwrap_or_else(|| panic!("no grade {text}"))
}

/// A level triple, `[intact, linked, constraint-and-adaptation]`.
pub fn levels(v: &Value) -> Levels {
    let l: Vec<Level> = v
        .as_array()
        .expect("three levels")
        .iter()
        .map(|x| Level::ALL[usize::try_from(x.as_u64().expect("a level")).unwrap()])
        .collect();
    assert_eq!(l.len(), 3);
    Levels {
        intact: l[0],
        linked: l[1],
        constraint_and_adaptation: l[2],
    }
}

/// Levels as the vectors write them.
pub fn levels_json(l: &Levels) -> Value {
    Value::from(l.triple().map(|x| u64::from(x.value())).to_vec())
}

/// A tier as the vectors write it: a number, or null for none.
pub fn tier_json(t: Option<u8>) -> Value {
    t.map_or(Value::Null, Value::from)
}

/// The windows of a case.
pub fn windows(v: &Value) -> Windows {
    let field = |name: &str| u32::try_from(v[name].as_u64().expect(name)).unwrap();
    let keys: Vec<&str> = v
        .as_object()
        .expect("windows")
        .keys()
        .map(String::as_str)
        .collect();
    let mut want = vec!["disputed_expiry", "fade_every", "fade_out", "thin_rolloff"];
    want.sort_unstable();
    let mut got = keys.clone();
    got.sort_unstable();
    assert_eq!(got, want, "the four windows");
    Windows {
        thin_rolloff: field("thin_rolloff"),
        disputed_expiry: field("disputed_expiry"),
        fade_every: field("fade_every"),
        fade_out: field("fade_out"),
    }
}

/// A recall state by name.
pub fn state(v: &Value) -> RecallState {
    let text = v.as_str().expect("a state name");
    RecallState::ALL
        .into_iter()
        .find(|s| s.name() == text)
        .unwrap_or_else(|| panic!("no state {text}"))
}

/// The grades contract.
pub fn contract() -> String {
    std::fs::read_to_string(root().join("docs/contracts/grades.md")).expect("the contract")
}

/// The cells of a Markdown table row, split on `|` unless a backslash
/// escapes it, as `tools/ref/cases.py` splits them.
pub fn cells(line: &str) -> Vec<String> {
    let mut text = line.trim();
    text = text.strip_prefix('|').unwrap_or(text);
    if text.ends_with('|') && !text.ends_with("\\|") {
        text = &text[..text.len() - 1];
    }
    let mut out = Vec::new();
    let mut cell = String::new();
    let mut escaped = false;
    for c in text.chars() {
        if c == '|' && !escaped {
            out.push(cell.trim().to_string());
            cell.clear();
        } else {
            cell.push(c);
        }
        escaped = c == '\\';
    }
    out.push(cell.trim().to_string());
    out
}

/// The body rows of the first table whose header's first cell is `first`,
/// as the generator reads them (`tools/make_grades_vectors.py`,
/// `table_rows`).
pub fn table(markdown: &str, first: &str) -> Vec<Vec<String>> {
    let lines: Vec<&str> = markdown.lines().collect();
    let start = lines
        .iter()
        .position(|l| l.trim_start().starts_with('|') && cells(l)[0] == first)
        .unwrap_or_else(|| panic!("no table headed {first}"));
    lines[start + 2..]
        .iter()
        .take_while(|l| l.trim_start().starts_with('|'))
        .map(|l| cells(l))
        .collect()
}

/// The text inside a cell's one code span.
pub fn code(cell: &str) -> &str {
    cell.strip_prefix('`')
        .and_then(|c| c.strip_suffix('`'))
        .filter(|c| !c.contains('`'))
        .unwrap_or_else(|| panic!("{cell} is not one code span"))
}

/// A shipped rule set, parsed.
pub fn rule_set(name: &str) -> RuleSet {
    let text = std::fs::read_to_string(root().join("rules").join(format!("{name}.toml")))
        .expect("a shipped set");
    parse_toml(&text).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// A shipped rule set, compiled.
pub fn compiled(name: &str) -> Compiled {
    compile(rule_set(name)).unwrap_or_else(|f| panic!("{name}: {f:?}"))
}

/// Question 5's sixth reading and the two stricter ones (contract section
/// 4.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading {
    /// The cap before the mark: `thin(t)` from the grade counted and
    /// capped.
    Default,
    /// The lowest level before the cap: `thin(t)` from the counted grade.
    LowestLevel,
    /// The cap wins: `thin(t)` only for an uncapped record counted Thin.
    CapWins,
}

impl Reading {
    /// The three, the vectors' first.
    pub const ALL: [Reading; 3] = [Reading::Default, Reading::LowestLevel, Reading::CapWins];
}

/// Whether plain code writes `thin(t)` for a record a contradiction names,
/// under each reading: the one fact that differs between them, written
/// from the two grades `final_grade` returns beside the final one. The
/// crate's tests write `thin(t)` only through this.
pub fn thin_fact(counted: Grade, cap: bool, reading: Reading) -> bool {
    let graded = final_grade(
        counted,
        &Standing {
            cap,
            ..Standing::default()
        },
    )
    .unwrap();
    match reading {
        Reading::Default => graded.capped == Grade::Thin,
        Reading::LowestLevel => graded.counted == Grade::Thin,
        Reading::CapWins => graded.counted == Grade::Thin && !cap,
    }
}
