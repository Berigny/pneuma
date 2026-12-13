//! Foundation step F1.2 against `spikes/vectors/reason/`
//! (`docs/contracts/reason.md`, sections 1, 2, 4.1, 6 and 7):
//!
//! - `lints.json`: every L fixture gives its lints, and passes the checker
//!   with its own lint left out; every P case gives its load codes or its
//!   fact code.
//! - `conformance.json`: every X case's set gives its id, hash and lints, and
//!   X12's removals give their parts and lints. The runs are in `runs.rs`.
//! - `hash.json`: every H text gives its id and hash, and its normalised
//!   value where the file carries one.
//! - The contract itself: `Lint::ALL`, `LoadCode::ALL`, `FactError::ALL`
//!   and `WhyNot::ALL` list their codes in the order of its tables.

// Reads the vector files from disk, which the library never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;
use std::path::PathBuf;

use pneuma_rules::{
    check, check_without, compile, hash, normalise, parse_toml, Atom, FactError, Finding, Lint,
    LoadCode, PartId, RuleSet, WhyNot,
};
use serde_json::{json, Value};

fn read_json(name: &str) -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../spikes/vectors/reason")
        .join(name);
    let value: Value =
        serde_json::from_slice(&std::fs::read(path).expect("vector file")).expect("vector JSON");
    assert_eq!(value["contract"], "reason", "{name}");
    value
}

fn cases(name: &str) -> Vec<Value> {
    read_json(name)["cases"].as_array().expect("cases").clone()
}

/// A rule set's text: its lines, each ending in a line feed. A line that is
/// not printable ASCII, such as P1-bom's first, is a `utf8_hex` carrier
/// (section 8).
fn text(case: &Value) -> String {
    case["input"]["rules"]
        .as_array()
        .expect("rules")
        .iter()
        .map(|line| format!("{}\n", line_text(line)))
        .collect()
}

fn line_text(line: &Value) -> String {
    if let Some(plain) = line.as_str() {
        return plain.to_string();
    }
    let hex = line["utf8_hex"].as_str().expect("a line or a carrier");
    let bytes: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).expect("hex"))
        .collect();
    String::from_utf8(bytes).expect("UTF-8")
}

fn name(case: &Value) -> &str {
    case["name"].as_str().expect("name")
}

fn load(case: &Value) -> RuleSet {
    parse_toml(&text(case)).unwrap_or_else(|e| panic!("{}: refused with {e}", name(case)))
}

fn findings_json(findings: &[Finding]) -> Value {
    Value::Array(
        findings
            .iter()
            .map(|f| json!({"lint": f.lint.code(), "part": f.part.to_string()}))
            .collect(),
    )
}

fn parts_json(rs: &RuleSet) -> Value {
    Value::Array(rs.parts().iter().map(|p| json!(p.to_string())).collect())
}

fn lint_of(code: &str) -> Lint {
    Lint::ALL
        .into_iter()
        .find(|l| l.code() == code)
        .unwrap_or_else(|| panic!("no lint {code}"))
}

/// The codes in the first column of the first table under a heading of the
/// contract, in order (`docs/contracts/reason.md`, "Conformance": each
/// enum's table lists its codes in the order of its `ALL`).
fn contract_table(heading: &str, first: &str) -> Vec<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/contracts/reason.md");
    let text = std::fs::read_to_string(path).expect("the contract");
    let rows: Vec<Vec<&str>> = text
        .lines()
        .skip_while(|line| *line != heading)
        .skip(1)
        .skip_while(|line| !line.starts_with('|'))
        .take_while(|line| line.starts_with('|'))
        .map(|line| line.trim_matches('|').split('|').map(str::trim).collect())
        .collect();
    assert_eq!(rows.first().map(|r| r[0]), Some(first), "{heading}");
    rows[2..]
        .iter()
        .map(|row| {
            row[0]
                .strip_prefix('`')
                .and_then(|c| c.strip_suffix('`'))
                .unwrap_or_else(|| panic!("{heading}: {}", row[0]))
                .to_string()
        })
        .collect()
}

#[test]
fn each_enum_lists_its_codes_in_the_order_of_the_contract_s_table() {
    let lints: Vec<&str> = Lint::ALL.iter().map(|l| l.code()).collect();
    assert_eq!(contract_table("### 2.2 The lints", "Lint"), lints);
    let loads: Vec<&str> = LoadCode::ALL.iter().map(|c| c.code()).collect();
    assert_eq!(contract_table("### 1.5 Load errors", "Code"), loads);
    let facts: Vec<&str> = FactError::ALL.iter().map(|c| c.code()).collect();
    assert_eq!(contract_table("### 4.1 Facts", "Code"), facts);
    assert_eq!(contract_table("### 5.2 Why not", "Reason"), WhyNot::ALL);
}

#[test]
fn every_lint_fixture_gives_its_lints_and_passes_without_them() {
    let mut seen = BTreeSet::new();
    for case in cases("lints.json")
        .iter()
        .filter(|c| name(c).starts_with('L'))
    {
        let rs = load(case);
        let findings = check(&rs);
        assert_eq!(
            findings_json(&findings),
            case["expect"]["lints"],
            "{}",
            name(case)
        );
        let lints: BTreeSet<Lint> = findings.iter().map(|f| f.lint).collect();
        if name(case).starts_with("L14-") {
            // The edges of the lints' matching: none, one or several
            // findings, and each lint left out removes only its own.
            for &lint in &lints {
                let rest: Vec<Finding> = findings
                    .iter()
                    .filter(|f| f.lint != lint)
                    .cloned()
                    .collect();
                assert_eq!(check_without(&rs, lint), rest, "{}", name(case));
            }
            assert_eq!(compile(rs).is_ok(), findings.is_empty(), "{}", name(case));
            continue;
        }
        assert!(
            !findings.is_empty(),
            "{}: a fixture with no finding",
            name(case)
        );
        if let Some(without) = case["expect"].get("without") {
            // L13: each lint left out alone removes only its own findings.
            let want: Vec<Value> = lints
                .iter()
                .map(|&l| {
                    let rest: Vec<Finding> =
                        findings.iter().filter(|f| f.lint != l).cloned().collect();
                    json!({"lint": l.code(), "lints": findings_json(&rest)})
                })
                .collect();
            assert_eq!(Value::Array(want.clone()), *without, "{}", name(case));
            for entry in want {
                let lint = lint_of(entry["lint"].as_str().unwrap());
                assert_eq!(findings_json(&check_without(&rs, lint)), entry["lints"]);
            }
        } else {
            // L1-L12 and L15-L17: the fixture gives its lint and no other, and passes the
            // checker with that lint left out.
            assert_eq!(lints.len(), 1, "{}: {lints:?}", name(case));
            let lint = *lints.first().unwrap();
            assert_eq!(check_without(&rs, lint), [], "{}", name(case));
            assert!(compile(rs).is_err(), "{}", name(case));
        }
        seen.extend(lints);
    }
    assert_eq!(
        seen,
        Lint::ALL.into_iter().collect(),
        "a lint with no fixture"
    );
}

#[test]
fn removal_over_every_lint() {
    // For each lint in Lint::ALL, some fixture is refused by the checker and
    // accepted once that lint, and only that lint, is left out.
    let sets: Vec<RuleSet> = cases("lints.json")
        .iter()
        .filter(|c| name(c).starts_with('L'))
        .map(load)
        .collect();
    for lint in Lint::ALL {
        let decides = sets.iter().any(|rs| {
            !check(rs).is_empty()
                && check_without(rs, lint).is_empty()
                && Lint::ALL
                    .into_iter()
                    .filter(|&other| other != lint)
                    .all(|other| !check_without(rs, other).is_empty())
        });
        assert!(decides, "{lint}: removing it accepts no fixture");
    }
}

#[test]
fn every_load_case_gives_its_codes() {
    let mut seen = BTreeSet::new();
    for case in cases("lints.json")
        .iter()
        .filter(|c| c["expect"].get("load").is_some())
    {
        let err = parse_toml(&text(case))
            .err()
            .unwrap_or_else(|| panic!("{}: loaded", name(case)));
        let got: Vec<&str> = err.codes().iter().map(|c| c.code()).collect();
        assert_eq!(json!(got), case["expect"]["load"], "{}", name(case));
        seen.extend(err.codes().iter().copied());
    }
    assert_eq!(
        seen,
        LoadCode::ALL.into_iter().collect(),
        "a load code with no case"
    );
}

#[test]
fn every_fact_case_gives_its_code() {
    let mut seen = BTreeSet::new();
    for case in cases("lints.json")
        .iter()
        .filter(|c| c["expect"].get("fact").is_some())
    {
        let compiled = compile(load(case)).expect("the P cases' set is accepted");
        let fact: Vec<String> = serde_json::from_value(case["input"]["fact"].clone()).unwrap();
        let atom = Atom::new(fact);
        let mut facts = compiled.facts();
        let code = facts.insert(atom.clone()).expect_err(name(case));
        assert_eq!(code.code(), case["expect"]["fact"], "{}", name(case));
        assert_eq!(compiled.fact_error(&atom), Some(code));
        assert!(facts.is_empty(), "{}: a refused fact was kept", name(case));
        seen.insert(code);
    }
    assert_eq!(
        seen,
        FactError::ALL.into_iter().collect(),
        "a fact code with no case"
    );
}

#[test]
fn every_conformance_set_gives_its_id_hash_and_lints() {
    for case in cases("conformance.json") {
        let rs = load(&case);
        let expect = &case["expect"];
        if name(&case).starts_with("X12") {
            // Removal: the set's parts, and each part's removal with what is
            // left and its lints; `runs.rs` runs each one.
            assert_eq!(parts_json(&rs), expect["parts"], "{}", name(&case));
            let without = expect["without"].as_array().unwrap();
            assert_eq!(without.len(), rs.parts().len(), "{}", name(&case));
            for (part, entry) in rs.parts().iter().zip(without) {
                assert_eq!(json!(part.to_string()), entry["part"]);
                let less = rs.without(part);
                assert_eq!(
                    parts_json(&less),
                    entry["parts"],
                    "{} less {part}",
                    name(&case)
                );
                assert_eq!(
                    findings_json(&check(&less)),
                    entry["lints"],
                    "{} less {part}",
                    name(&case)
                );
            }
            continue;
        }
        assert_eq!(rs.id(), expect["id"], "{}", name(&case));
        assert_eq!(hash(&rs), expect["hash"], "{}", name(&case));
        let findings = check(&rs);
        assert_eq!(findings_json(&findings), expect["lints"], "{}", name(&case));
        match compile(rs) {
            Ok(compiled) => {
                assert!(findings.is_empty());
                assert_eq!(compiled.hash(), expect["hash"]);
                assert_eq!(compiled.id(), expect["id"]);
            }
            Err(refused) => assert_eq!(refused, findings),
        }
    }
}

#[test]
fn removing_a_rule_takes_its_pairs_and_targets() {
    let rs = parse_toml(concat!(
        "id = \"pneuma-rules-t/0\"\n",
        "engine = \"pneuma-reason/0\"\n",
        "enums = { thing = [\"t1\"] }\n",
        "limits = { max_facts = 9, max_candidates = 9, max_held = 9 }\n",
        "predicate = [\n",
        "  { name = \"a\", args = [\"enum:thing\"], origin = \"checked\" },\n",
        "  { name = \"b\", args = [\"enum:thing\"], origin = \"checked\" },\n",
        "  { name = \"p\", args = [\"enum:thing\"], origin = \"derived\" },\n",
        "  { name = \"q\", args = [\"enum:thing\"], origin = \"derived\" },\n",
        "]\n",
        "rule = [\n",
        "  { id = \"r1\", kind = \"default\", head = [\"p\", \"?t\"], body = [[\"a\", \"?t\"]] },\n",
        "  { id = \"r2\", kind = \"default\", head = [\"q\", \"?t\"], body = [[\"a\", \"?t\"]] },\n",
        "]\n",
        "overturn = [\n",
        "  { id = \"o1\", targets = [\"r1\"], body = [[\"b\", \"?t\"]] },\n",
        "  { id = \"o2\", targets = [\"r1\", \"r2\"], body = [[\"b\", \"?t\"]] },\n",
        "]\n",
        "outranks = [{ higher = \"r1\", lower = \"r2\" }]\n",
    ))
    .unwrap();
    let names =
        |rs: &RuleSet| -> Vec<String> { rs.parts().iter().map(PartId::to_string).collect() };
    assert_eq!(
        names(&rs),
        [
            "outranks:r1>r2",
            "overturn:o1",
            "overturn:o2",
            "rule:r1",
            "rule:r2"
        ]
    );
    let less = rs.without(&"rule:r1".parse().unwrap());
    assert_eq!(names(&less), ["overturn:o2", "rule:r2"]);
    assert_eq!(
        less.overturns()[0].targets,
        BTreeSet::from(["r2".to_string()])
    );
    assert_eq!(check(&less), []);
    // Each other kind of part goes alone.
    for part in ["overturn:o2", "outranks:r1>r2"] {
        let less = rs.without(&part.parse().unwrap());
        let mut want = names(&rs);
        want.retain(|p| p != part);
        assert_eq!(names(&less), want);
    }
    // A part the set does not hold changes nothing.
    assert_eq!(rs.without(&"conflict:none".parse().unwrap()), rs);
}

#[test]
fn every_hash_text_gives_its_id_and_hash() {
    let all = cases("hash.json");
    let h1 = &all[0];
    assert_eq!(name(h1), "H1");
    let mut hashes = BTreeSet::new();
    for case in &all {
        let rs = load(case);
        let expect = &case["expect"];
        assert_eq!(rs.id(), expect["id"], "{}", name(case));
        let got = hash(&rs);
        assert_eq!(got, expect["hash"], "{}", name(case));
        if let Some(normalised) = expect.get("normalised") {
            assert_eq!(
                serde_json::to_value(normalise(&rs)).unwrap(),
                *normalised,
                "{}",
                name(case)
            );
            // The hash is of the canonical bytes of exactly that value.
            let bytes = normalise(&rs).canonical();
            let reread: Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(reread, *normalised, "{}", name(case));
        }
        hashes.insert(got);
    }
    // H2 to H10's first forms share H1's hash; every change gives its own.
    let changed = all
        .iter()
        .filter(|c| c["expect"]["hash"] != h1["expect"]["hash"])
        .count();
    assert_eq!(hashes.len(), changed + 1, "two changes share a hash");
    assert!(changed >= 28, "only {changed} changes");
}

#[test]
fn a_float_parameter_is_refused_in_toml_and_json() {
    use pneuma_rules::Param;
    use std::collections::BTreeMap;

    // In a rule set, through the loader: P4-float's own text, then others.
    let base = cases("lints.json")
        .into_iter()
        .find(|c| name(c) == "P4-float")
        .unwrap();
    let err = parse_toml(&text(&base)).unwrap_err();
    assert_eq!(err.codes(), [LoadCode::WrongType]);
    for value in ["2.5", "-0.0", "inf", "nan", "1e3", "2E-1"] {
        let t = text(&base).replace("min_n = 2.0", &format!("min_n = {value}"));
        assert_eq!(
            parse_toml(&t).unwrap_err().codes(),
            [LoadCode::WrongType],
            "{value}"
        );
    }

    // On its own, through serde: the three forms read, and a float, boolean,
    // array, out-of-range integer or malformed decimal does not.
    let toml_param =
        |text: &str| toml::from_str::<BTreeMap<String, Param>>(text).map(|m| m["p"].clone());
    assert_eq!(toml_param("p = 2").unwrap(), Param::Integer(2));
    assert_eq!(
        toml_param("p = \"12\"").unwrap(),
        Param::Decimal("12".into())
    );
    assert_eq!(
        toml_param("p = { enum = \"choice\", values = [\"two\", \"one\"] }").unwrap(),
        Param::EnumList {
            enum_name: "choice".into(),
            values: BTreeSet::from(["one".into(), "two".into()]),
        }
    );
    for bad in [
        "p = 2.0",
        "p = 2.5",
        "p = inf",
        "p = true",
        "p = [1]",
        "p = 9007199254740992",
        "p = \"012\"",
    ] {
        assert!(toml_param(bad).is_err(), "{bad}");
    }
    let json_param = |text: &str| serde_json::from_str::<Param>(text);
    assert_eq!(
        json_param("-9007199254740991").unwrap(),
        Param::Integer(-9_007_199_254_740_991)
    );
    assert_eq!(
        json_param("\"9007199254740993\"").unwrap(),
        Param::Decimal("9007199254740993".into())
    );
    assert!(json_param("{\"enum\": \"choice\", \"values\": [\"one\"]}").is_ok());
    for bad in [
        "2.0",
        "2.5",
        "1e3",
        "-0.5",
        "true",
        "null",
        "[2]",
        "9007199254740992",
        "18446744073709551616",
        "\"-1\"",
        "{\"enum\": \"choice\"}",
        "{\"enum\": \"choice\", \"values\": [\"one\", \"one\"]}",
        "{\"enum\": \"choice\", \"values\": [\"a b\"]}",
        "{\"enum\": \"Choice\", \"values\": []}",
        "{\"enum\": \"choice\", \"values\": [], \"x\": 1}",
    ] {
        assert!(json_param(bad).is_err(), "{bad}");
    }
    // Written as the normalised form, and read back.
    for p in [
        Param::Integer(-70),
        Param::Decimal("9007199254740993".into()),
        Param::EnumList {
            enum_name: "choice".into(),
            values: BTreeSet::from(["one".into(), "three".into()]),
        },
    ] {
        let written = serde_json::to_string(&p).unwrap();
        assert_eq!(json_param(&written).unwrap(), p);
    }
}

#[test]
fn only_text_every_reader_reads_alike_loads() {
    // Reading 27, as the reference's own test has it: a value a 64-bit
    // reader cannot hold and a byte-order mark are not-toml; a float it
    // holds is read and then refused as a parameter.
    let base = text(
        &cases("lints.json")
            .into_iter()
            .find(|c| name(c) == "P1-integer")
            .unwrap(),
    );
    let codes = |t: &str| {
        parse_toml(t)
            .err()
            .map(|e| e.codes().to_vec())
            .unwrap_or_default()
    };
    for (value, want) in [
        ("inf", LoadCode::WrongType),
        ("nan", LoadCode::WrongType),
        ("1e-400", LoadCode::WrongType),
        ("1e308", LoadCode::WrongType),
        ("9223372036854775807", LoadCode::BadValue),
        ("-9223372036854775808", LoadCode::BadValue),
        ("1e999", LoadCode::NotToml),
        ("-1e999", LoadCode::NotToml),
        ("9223372036854775808", LoadCode::NotToml),
        ("-9223372036854775809", LoadCode::NotToml),
        ("0x8000000000000000", LoadCode::NotToml),
    ] {
        let t = base.replace("min_n = 9223372036854775808", &format!("min_n = {value}"));
        assert_eq!(codes(&t), [want], "{value}");
    }
    let good = base.replace("min_n = 9223372036854775808", "min_n = 2");
    assert!(parse_toml(&good).is_ok());
    assert_eq!(codes(&format!("\u{feff}{good}")), [LoadCode::NotToml]);

    // A key position runs from 0 to 2^53 - 1 and below the arity.
    let conflict =
        |k: &str| format!("{good}conflict = [{{ id = \"c1\", predicate = \"n\", key = [{k}] }}]\n");
    assert!(parse_toml(&conflict("0")).is_ok());
    for k in ["-1", "2", "9007199254740992", "9223372036854775807"] {
        assert_eq!(codes(&conflict(k)), [LoadCode::BadKey], "{k}");
    }
}
