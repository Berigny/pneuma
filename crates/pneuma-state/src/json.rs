//! The batches the fold builds for the decide builders, as the JSON values
//! CER reads (decide contract, section 9.2): strings, booleans, lists and
//! objects, every seq and count a decimal string.

use pneuma_evidence::json::Value;

/// A string.
pub(crate) fn s(t: impl Into<String>) -> Value {
    Value::String(t.into())
}

/// A decimal string.
pub(crate) fn n(v: u64) -> Value {
    Value::String(v.to_string())
}

/// A list.
pub(crate) fn list(items: impl IntoIterator<Item = Value>) -> Value {
    Value::Array(items.into_iter().collect())
}

/// A list of strings.
pub(crate) fn strings<'a>(items: impl IntoIterator<Item = &'a str>) -> Value {
    list(items.into_iter().map(s))
}

/// An object of these members, in this order.
pub(crate) fn obj<const N: usize>(members: [(&str, Value); N]) -> Value {
    Value::Object(
        members
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect(),
    )
}

/// An object with a member added at its end.
pub(crate) fn with(mut v: Value, name: &str, value: Value) -> Value {
    if let Value::Object(members) = &mut v {
        members.push((name.to_string(), value));
    }
    v
}
