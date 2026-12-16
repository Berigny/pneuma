//! Profile data and inline content as typed values: strings, lists and
//! objects, and nothing else (contract section 3.1). A JSON number, boolean
//! or null has no place here, so a count is a decimal string by type, and
//! `"10"` stays a string.

use std::collections::BTreeMap;

use pneuma_evidence::canon;
use pneuma_evidence::json::Value;

/// A value of the profile data or of a data kind's inline content.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Data {
    /// A string: a decimal, an id, a name or a token.
    Text(String),
    /// A list, in its own order; a set is a list in ascending order.
    List(Vec<Data>),
    /// An object, its fields by name.
    Map(BTreeMap<String, Data>),
}

impl Data {
    /// A string.
    pub fn text(s: impl Into<String>) -> Data {
        Data::Text(s.into())
    }

    /// A decimal string, `0|[1-9][0-9]*`. The profile check refuses one
    /// above 2^53 - 1.
    pub fn decimal(n: u64) -> Data {
        Data::Text(n.to_string())
    }

    /// An object of these fields; a later field of one name replaces an
    /// earlier one.
    pub fn map<K: Into<String>>(fields: impl IntoIterator<Item = (K, Data)>) -> Data {
        Data::Map(fields.into_iter().map(|(k, v)| (k.into(), v)).collect())
    }

    /// A set: the items in the order the profile requires, strictly
    /// ascending by the bytes of a string and by the canonical bytes of any
    /// other item, with repeats dropped (contract section 3.2).
    pub fn set(items: impl IntoIterator<Item = Data>) -> Data {
        let keyed: BTreeMap<Vec<u8>, Data> = items
            .into_iter()
            .map(|item| (order_key(&item.to_value()), item))
            .collect();
        Data::List(keyed.into_values().collect())
    }

    /// The field of an object, if this is one and has it.
    pub fn get(&self, field: &str) -> Option<&Data> {
        match self {
            Data::Map(fields) => fields.get(field),
            _ => None,
        }
    }

    /// The string, if this is one.
    pub fn as_text(&self) -> Option<&str> {
        match self {
            Data::Text(s) => Some(s),
            _ => None,
        }
    }

    /// The items, if this is a list.
    pub fn as_list(&self) -> Option<&[Data]> {
        match self {
            Data::List(items) => Some(items),
            _ => None,
        }
    }

    /// The JSON value CER hashes.
    pub fn to_value(&self) -> Value {
        match self {
            Data::Text(s) => Value::String(s.clone()),
            Data::List(items) => Value::Array(items.iter().map(Data::to_value).collect()),
            Data::Map(fields) => Value::Object(
                fields
                    .iter()
                    .map(|(k, v)| (k.clone(), v.to_value()))
                    .collect(),
            ),
        }
    }

    /// The value as profile data, or `None` if it holds a number, a
    /// boolean, a null or a repeated member name anywhere.
    pub fn from_value(value: &Value) -> Option<Data> {
        match value {
            Value::String(s) => Some(Data::Text(s.clone())),
            Value::Array(items) => items
                .iter()
                .map(Data::from_value)
                .collect::<Option<_>>()
                .map(Data::List),
            Value::Object(members) => {
                let mut fields = BTreeMap::new();
                for (k, v) in members {
                    if fields.insert(k.clone(), Data::from_value(v)?).is_some() {
                        return None;
                    }
                }
                Some(Data::Map(fields))
            }
            Value::Null | Value::Bool(_) | Value::Number(_) => None,
        }
    }
}

/// The key a set's items ascend by: a string's bytes, or any other item's
/// canonical bytes.
pub(crate) fn order_key(item: &Value) -> Vec<u8> {
    match item {
        Value::String(s) => s.as_bytes().to_vec(),
        other => canon::canonicalize(other).into_bytes(),
    }
}
