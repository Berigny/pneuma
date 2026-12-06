//! T4 (spec section 2.6): every case of `coordinate.json` through
//! `evidence-coordinate` at the pinned commit, compared as canonical JSON as
//! CER's own vectors are, and again through this crate's [`Code`] wrappers.

mod common;

use evidence_coordinate::{factors_value, Error};
use evidence_core::canon::canonicalize;
use evidence_core::json::{self, Value};
use pneuma_codes::{decode, divides, encode, Code};

fn cases(kind: &str) -> Vec<Value> {
    let all = json::parse(&common::read_bytes("coordinate.json")).expect("valid JSON");
    all.get(kind)
        .and_then(Value::as_array)
        .expect("cases")
        .to_vec()
}

fn text(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("{key}"))
        .to_string()
}

fn same(got: &Value, want: Option<&Value>, name: &str) {
    let want = want.unwrap_or_else(|| panic!("{name}: no expectation"));
    assert_eq!(canonicalize(got), canonicalize(want), "{name}");
}

fn outcome<T>(r: Result<T, Error>, ok: impl Fn(T) -> Value) -> (Value, &'static str) {
    match r {
        Ok(v) => (ok(v), "expect"),
        Err(e) => (e.to_value(), "error"),
    }
}

#[test]
fn t4_encode() {
    let d = common::dictionaries();
    let cases = cases("encode");
    assert_eq!(cases.len(), 15);
    for case in cases {
        let name = text(&case, "name");
        let dict = d
            .by_profile(&text(&case, "dictionary"))
            .expect("a pneuma dictionary");
        let facets: Vec<String> = case
            .get("facets")
            .and_then(Value::as_array)
            .unwrap()
            .iter()
            .map(|f| f.as_str().unwrap().to_string())
            .collect();
        let (got, key) = outcome(dict.encode(&facets), Value::String);
        same(&got, case.get(key), &name);
        // The same through the wrapper, whose result is a Code.
        let (got, key) = outcome(encode(dict, &facets), |c: Code| {
            Value::String(c.into_string())
        });
        same(&got, case.get(key), &name);
    }
}

#[test]
fn t4_decode() {
    let d = common::dictionaries();
    let cases = cases("decode");
    assert_eq!(cases.len(), 15);
    for case in cases {
        let name = text(&case, "name");
        let dict = d
            .by_profile(&text(&case, "dictionary"))
            .expect("a pneuma dictionary");
        let coordinate = case.get("coordinate").unwrap();
        // CER's value form takes the JSON as it is, so a JSON number gives
        // P_COORDINATE_SYNTAX.
        let (got, key) = outcome(dict.decode_value(coordinate), |f| factors_value(&f));
        same(&got, case.get(key), &name);
        // The wrapper: a JSON number never becomes a Code, and Code::parse
        // gives decode's first two errors.
        let via_code = match coordinate.as_str() {
            None => Err(Error::Syntax),
            Some(s) => Code::parse(s).and_then(|c| decode(dict, &c)),
        };
        let (got, key) = outcome(via_code, |f| factors_value(&f));
        same(&got, case.get(key), &name);
    }
}

#[test]
fn t4_divides() {
    let d = common::dictionaries();
    let cases = cases("divides");
    assert_eq!(cases.len(), 9);
    for case in cases {
        let name = text(&case, "name");
        let dict = d
            .by_profile(&text(&case, "dictionary"))
            .expect("a pneuma dictionary");
        let (query, coordinate) = (case.get("query").unwrap(), case.get("coordinate").unwrap());
        let (got, key) = outcome(dict.divides_value(query, coordinate), Value::Bool);
        same(&got, case.get(key), &name);
        let parse = |v: &Value| v.as_str().ok_or(Error::Syntax).and_then(Code::parse);
        let via_code = parse(query).and_then(|q| {
            // The query is decoded before the code.
            dict.decode(q.as_str())?;
            parse(coordinate).and_then(|c| divides(dict, &q, &c))
        });
        let (got, key) = outcome(via_code, Value::Bool);
        same(&got, case.get(key), &name);
    }
}

#[test]
fn code_syntax_and_range() {
    for ok in ["1", "5", "10", "18340530"] {
        assert_eq!(Code::parse(ok).unwrap().as_str(), ok);
    }
    for (bad, err) in [
        ("", Error::Syntax),
        ("0", Error::Syntax),
        ("018340530", Error::Syntax),
        ("-5", Error::Syntax),
        ("+5", Error::Syntax),
        ("5 ", Error::Syntax),
        ("5\n", Error::Syntax),
        ("1e3", Error::Syntax),
        ("1.0", Error::Syntax),
        ("١٢", Error::Syntax),
    ] {
        assert_eq!(Code::parse(bad), Err(err), "{bad:?}");
    }
    // 2^1024 − 1 is the largest code; 2^1024 is out of range, and so is any
    // string of 310 digits.
    let two_1024 = "179769313486231590772930519078902473361797697894230657273430081157732675805500963132708477322407536021120113879871393357658789768814416622492847430639474124377767893424865485276302219601246094119453082952085005768838150682342462881473913110540827237163350510684586298239947245938479716304835356329624224137216";
    assert_eq!(two_1024.len(), 309);
    let below = format!("{}5", &two_1024[..308]);
    assert_eq!(Code::parse(&below).unwrap().bits(), 1024);
    assert_eq!(Code::parse(two_1024), Err(Error::Range));
    assert_eq!(Code::parse(&"1".repeat(310)), Err(Error::Range));
    assert_eq!(Code::parse(&"9".repeat(309)), Err(Error::Range));
    // Bits and exact multiplication, on decimal strings.
    let bits = |s: &str| Code::parse(s).unwrap().bits();
    assert_eq!(
        [
            bits("1"),
            bits("2"),
            bits("3"),
            bits("4"),
            bits("255"),
            bits("256")
        ],
        [1, 2, 2, 3, 8, 9]
    );
    assert_eq!(bits("9007199254740991"), 53);
    assert_eq!(bits("9007199254740992"), 54);
    assert_eq!(bits("18446744073709551616"), 65);
    let c = Code::parse("18340530").unwrap();
    assert_eq!(c.times(462).unwrap().as_str(), "8473324860");
    assert_eq!(c.times(1).unwrap(), c);
    assert_eq!(AsRef::<str>::as_ref(&c), "18340530");
    assert_eq!(c.times(0), Err(Error::Syntax));
    assert_eq!(Code::parse(&below).unwrap().times(2), Err(Error::Range));
    assert_eq!(Code::one().as_str(), "1");
}
