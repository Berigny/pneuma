//! The round-trip vector, `spikes/vectors/round-trip.json`, read into the
//! binary when it is built: its record and its tagged code, whose
//! coordinate is the 194-bit code as a decimal string.

use serde_json::{Map, Value};

/// The vector's bytes as the build read them.
pub const ROUND_TRIP: &str = include_str!("../../vectors/round-trip.json");

/// The vector's record and tagged code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Code {
    /// The record the code belongs to.
    pub record: String,
    /// `profile`, `dictionary` and `coordinate`, each a string.
    pub tagged: Map<String, Value>,
}

/// The code of `text`, a round-trip vector, checked: its `tagged`
/// coordinate is its `code`, a canonical decimal string of `digits`
/// digits, and every field of `tagged` is a string. `None` otherwise.
pub fn code_of(text: &str) -> Option<Code> {
    let v: Value = serde_json::from_str(text).ok()?;
    let code = v.get("code")?.as_str()?;
    let digits = v.get("digits")?.as_u64()?;
    let tagged = v.get("tagged")?.as_object()?.clone();
    let canonical = !code.is_empty()
        && code.bytes().all(|b| b.is_ascii_digit())
        && (code == "0" || !code.starts_with('0'));
    let ok = canonical
        && u64::try_from(code.len()).ok() == Some(digits)
        && tagged.get("coordinate").and_then(Value::as_str) == Some(code)
        && tagged.values().all(Value::is_string);
    ok.then(|| Code {
        record: v.get("record").and_then(Value::as_str).unwrap_or("").into(),
        tagged,
    })
}

/// The code of the vector the build read.
pub fn code() -> Option<Code> {
    code_of(ROUND_TRIP)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_built_in_vector_has_its_code() {
        let c = code().expect("the vector's code");
        assert_eq!(c.record, "max-kind-of-trio-26");
        let coord = c.tagged["coordinate"].as_str().expect("a string");
        assert_eq!(coord.len(), 59);
    }

    #[test]
    fn a_code_that_is_not_a_canonical_decimal_string_is_refused() {
        let good = r#"{"record":"r","code":"120","digits":3,"tagged":{"coordinate":"120"}}"#;
        assert!(code_of(good).is_some());
        for bad in [
            r#"{"record":"r","code":"0120","digits":4,"tagged":{"coordinate":"0120"}}"#,
            r#"{"record":"r","code":"12a","digits":3,"tagged":{"coordinate":"12a"}}"#,
            r#"{"record":"r","code":"120","digits":4,"tagged":{"coordinate":"120"}}"#,
            r#"{"record":"r","code":"120","digits":3,"tagged":{"coordinate":"121"}}"#,
            r#"{"record":"r","code":"120","digits":3,"tagged":{"coordinate":120}}"#,
            r#"{"record":"r","code":120,"digits":3,"tagged":{"coordinate":"120"}}"#,
            r#"{"record":"r","code":"120","digits":3,"tagged":{"coordinate":"120","bits":8}}"#,
            "not json",
        ] {
            assert!(code_of(bad).is_none(), "{bad}");
        }
    }
}
