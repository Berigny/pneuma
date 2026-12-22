// From CER's evidence-core at commit 015d60cd, changed since (NOTICE).
//! RFC 8785 JSON Canonicalization Scheme (JCS) and SHA-256 digests.
//!
//! Output matches ECMAScript `JSON.stringify` for primitives, with object
//! members sorted by UTF-16 code units. The number formatter is checked against
//! V8's output in `test-vectors/numbers.json`.

use sha2::{Digest, Sha256};

use crate::json::Value;

/// Canonical JSON text for `v`.
pub fn canonicalize(v: &Value) -> String {
    let mut out = String::new();
    write_value(&mut out, v);
    out
}

/// `"sha256:" + hex(sha256(canonical bytes))`.
pub fn digest(v: &Value) -> String {
    sha256_hex(canonicalize(v).as_bytes())
}

/// The digest of `v` without its member `key`, as `digest(&v.without(key))`
/// gives it, written without copying `v`.
pub fn digest_without(v: &Value, key: &str) -> String {
    let mut out = String::new();
    match v {
        Value::Object(members) => write_members(&mut out, members, Some(key)),
        other => write_value(&mut out, other),
    }
    sha256_hex(out.as_bytes())
}

/// `"sha256:" + hex(sha256(bytes))`.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let hash = Sha256::digest(bytes);
    let mut out = String::with_capacity(7 + 64);
    out.push_str("sha256:");
    for b in hash.iter() {
        out.push(char::from(HEX[usize::from(b >> 4)]));
        out.push(char::from(HEX[usize::from(b & 15)]));
    }
    out
}

fn write_value(out: &mut String, v: &Value) {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(true) => out.push_str("true"),
        Value::Bool(false) => out.push_str("false"),
        Value::Number(n) => out.push_str(&format_number(*n)),
        Value::String(s) => write_string(out, s),
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_value(out, item);
            }
            out.push(']');
        }
        Value::Object(members) => write_members(out, members, None),
    }
}

const HEX: &[u8; 16] = b"0123456789abcdef";

/// An object's members, sorted by UTF-16 code units, leaving out any
/// member named `skip`.
fn write_members(out: &mut String, members: &[(String, Value)], skip: Option<&str>) {
    let mut sorted: Vec<&(String, Value)> = members
        .iter()
        .filter(|(k, _)| Some(k.as_str()) != skip)
        .collect();
    sorted.sort_by(|a, b| a.0.encode_utf16().cmp(b.0.encode_utf16()));
    out.push('{');
    for (i, (k, val)) in sorted.into_iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        write_string(out, k);
        out.push(':');
        write_value(out, val);
    }
    out.push('}');
}

fn write_string(out: &mut String, s: &str) {
    out.push('"');
    // Runs of characters that need no escape are copied whole.
    let mut rest = s;
    while let Some(at) = rest.find(|c: char| c == '"' || c == '\\' || (c as u32) < 0x20) {
        // Every character that needs an escape is ASCII, one byte long.
        let (run, tail) = rest.split_at(at);
        let (escaped, tail) = tail.split_at(1);
        out.push_str(run);
        rest = tail;
        match escaped.chars().next().expect("one ASCII character") {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            // The other control characters, the only ones left.
            c => out.push_str(&format!("\\u{:04x}", c as u32)),
        }
    }
    out.push_str(rest);
    out.push('"');
}

/// ECMAScript `Number.prototype.toString()` for a finite double.
///
/// Rust's `{:e}` gives the shortest digits that round-trip; the ECMAScript
/// rules (ECMA-262, Number::toString) then decide where the point goes.
///
/// # Panics
/// If `n` is not finite. The parser never produces such a value.
pub fn format_number(n: f64) -> String {
    assert!(n.is_finite(), "JCS cannot represent {n}");
    if n == 0.0 {
        return "0".to_string(); // also -0
    }
    // An integer below 2^53 is its own digits: every integer up to there is
    // a double, so no shorter digits round-trip and no tie can arise.
    if n.fract() == 0.0 && n.abs() < SAFE_INTEGER {
        return (n as i64).to_string();
    }
    format_general(n)
}

/// 2^53: below it, every integer is exactly a double.
const SAFE_INTEGER: f64 = 9_007_199_254_740_992.0;

/// `format_number` for any finite, nonzero `n`, by its shortest digits.
fn format_general(n: f64) -> String {
    let (digits, exp) = shortest_digits(n.abs());
    let k = digits.len() as i32;
    let point = exp + 1; // ECMAScript's n: digits * 10^(point - k)

    let mut out = String::new();
    if n < 0.0 {
        out.push('-');
    }
    if k <= point && point <= 21 {
        out.push_str(&digits);
        out.push_str(&"0".repeat((point - k) as usize));
    } else if 0 < point && point <= 21 {
        out.push_str(&digits[..point as usize]);
        out.push('.');
        out.push_str(&digits[point as usize..]);
    } else if -6 < point && point <= 0 {
        out.push_str("0.");
        out.push_str(&"0".repeat((-point) as usize));
        out.push_str(&digits);
    } else {
        let e = point - 1;
        out.push_str(&digits[..1]);
        if k > 1 {
            out.push('.');
            out.push_str(&digits[1..]);
        }
        out.push('e');
        out.push(if e < 0 { '-' } else { '+' });
        out.push_str(&e.abs().to_string());
    }
    out
}

/// Shortest round-tripping significant digits of `x > 0` and the decimal
/// exponent of the first digit, with ECMAScript's tie-break.
///
/// Rust's `{:e}` already gives the shortest, closest digits, but when the exact
/// value lies exactly halfway between two candidates it rounds up. ECMA-262
/// chooses the even candidate (e.g. 1424953923781206.25 -> "...206.2").
fn shortest_digits(x: f64) -> (String, i32) {
    let (digits, exp) = split_sci(&format!("{x:e}"));
    // Every double has a finite decimal expansion of at most 767 significant
    // digits, so 800 digits of precision print it exactly.
    let (exact, exact_exp) = split_sci(&format!("{x:.800e}"));
    let k = digits.len();
    if exact_exp == exp && exact.len() > k {
        let (head, tail) = exact.split_at(k);
        let is_tie = tail.starts_with('5') && tail[1..].bytes().all(|b| b == b'0');
        let head_is_even = head.as_bytes()[k - 1] % 2 == 0;
        if is_tie && head != digits && head_is_even {
            let candidate = format!("{}.{}e{exp}", &head[..1], &head[1..]);
            if candidate.parse::<f64>() == Ok(x) {
                let trimmed = head.trim_end_matches('0');
                return (trimmed.to_string(), exp);
            }
        }
    }
    (digits, exp)
}

/// `"d.ddde±x"` -> (`"dddd"` without trailing zeros, x).
fn split_sci(s: &str) -> (String, i32) {
    let (mantissa, exp) = s.split_once('e').expect("LowerExp output has an exponent");
    let mut digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    while digits.len() > 1 && digits.ends_with('0') {
        digits.pop();
    }
    (digits, exp.parse().expect("integer exponent"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::parse;

    #[test]
    fn rfc8785_appendix_b_samples() {
        for (bits, want) in [
            (0x0000000000000000u64, "0"),
            (0x8000000000000000, "0"),
            (0x0000000000000001, "5e-324"),
            (0x7fefffffffffffff, "1.7976931348623157e+308"),
            (0x4340000000000000, "9007199254740992"),
            (0x4430000000000000, "295147905179352830000"),
            (0x44b52d02c7e14af6, "1e+23"),
            (0x444b1ae4d6e2ef50, "1e+21"),
            (0x3eb0c6f7a0b5ed8d, "0.000001"),
            (0x3eb0c6f7a0b5ed8c, "9.999999999999997e-7"),
            (0x41b3de4355555553, "333333333.3333332"),
            (0xbecbf647612f3696, "-0.0000033333333333333333"),
            (0x43143ff3c1cb0959, "1424953923781206.2"),
        ] {
            assert_eq!(
                format_number(f64::from_bits(bits)),
                want,
                "bits {bits:016x}"
            );
        }
    }

    #[test]
    fn rfc8785_key_order_is_utf16() {
        let v = parse(
            r#"{"\u20ac":"Euro","\r":"CR","\ufb33":"Hebrew","1":"One","\ud83d\ude00":"Smiley","\u0080":"Control","\u00f6":"Latin"}"#
                .as_bytes(),
        )
        .unwrap();
        let order: Vec<String> = match crate::json::parse(canonicalize(&v).as_bytes()).unwrap() {
            Value::Object(m) => m
                .into_iter()
                .map(|(_, v)| v.as_str().unwrap().to_string())
                .collect(),
            _ => unreachable!(),
        };
        assert_eq!(
            order,
            ["CR", "One", "Control", "Latin", "Euro", "Smiley", "Hebrew"]
        );
    }

    #[test]
    fn an_integer_below_two_to_the_53_prints_as_the_general_path_prints_it() {
        let mut cases: Vec<f64> = (1..=100_000).map(f64::from).collect();
        for p in 0..=53 {
            let two = (0..p).fold(1.0_f64, |x, _| x * 2.0);
            cases.extend([two - 1.0, two, two + 1.0, two * 10.0, two * 1000.0]);
        }
        for p in 0..=22 {
            let ten = (0..p).fold(1.0_f64, |x, _| x * 10.0);
            cases.extend([ten - 1.0, ten, ten + 1.0, ten * 7.0]);
        }
        cases.extend([
            SAFE_INTEGER - 2.0,
            SAFE_INTEGER - 1.0,
            SAFE_INTEGER,
            SAFE_INTEGER + 2.0,
        ]);
        let mut fast = 0;
        for n in cases.into_iter().flat_map(|n| [n, -n]) {
            assert_eq!(format_number(n), format_general(n), "{n}");
            fast += usize::from(n.abs() < SAFE_INTEGER);
        }
        assert!(fast > 200_000);
        // Not integers, or not below 2^53: the general path's alone.
        for n in [0.5, -1.5, 1e-7, 123.456, SAFE_INTEGER, 1e21, 2e22, -3e300] {
            assert_eq!(format_number(n), format_general(n), "{n}");
        }
        assert_eq!(format_number(SAFE_INTEGER - 1.0), "9007199254740991");
        assert_eq!(format_number(-42.0), "-42");
    }

    #[test]
    fn an_object_hashed_without_a_member_is_hashed_as_its_copy_without_it() {
        for text in [
            r#"{"id":"x","b":"\u0001\"\\\n tab\t","a":[1,2.5,{"id":"inner","\u20ac":null}]}"#,
            r#"{"a":1}"#,
            r#"{"id":"only"}"#,
            r#"[{"id":"x"}]"#,
            r#""id""#,
        ] {
            let v = parse(text.as_bytes()).unwrap();
            assert_eq!(digest_without(&v, "id"), digest(&v.without("id")), "{text}");
        }
    }

    #[test]
    fn a_string_is_written_with_every_escape_and_its_runs_between() {
        let v = Value::String("a\"b\\c\u{8}d\u{c}e\nf\rg\th\u{1}i\u{1f}j\u{20}\u{7f}é😀".into());
        assert_eq!(
            canonicalize(&v),
            "\"a\\\"b\\\\c\\bd\\fe\\nf\\rg\\th\\u0001i\\u001fj \u{7f}é😀\""
        );
        assert_eq!(canonicalize(&Value::String(String::new())), "\"\"");
    }

    #[test]
    fn a_digest_is_sha256_in_lowercase_hex() {
        assert_eq!(
            sha256_hex(b"abc"),
            "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
