//! Parameters (`docs/contracts/reason.md`, section 1.3): an integer, a
//! decimal string or an enum list, and nothing else.
//!
//! [`Param`] reads through serde from any format, so the normalised form
//! that a rule-set record carries reads back as it was written. A float,
//! boolean, date or array is refused in every format, as the loader refuses
//! it in TOML (`wrong-type`).

use std::collections::BTreeSet;
use std::fmt;

use serde::de::{self, MapAccess, SeqAccess, Visitor};
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::syntax::{is_decimal, is_name, is_token, SAFE_INT};

/// A parameter's value.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Param {
    /// An integer from -(2^53 - 1) to 2^53 - 1.
    Integer(i64),
    /// A decimal string `0|[1-9][0-9]*`, of any length. It differs from the
    /// integer of the same digits: `2` and `"2"` hash apart.
    Decimal(String),
    /// Distinct values of a declared enum. Their order carries no meaning;
    /// no rule reads them, and plain code that uses the set may.
    EnumList {
        /// The enum the values belong to.
        enum_name: String,
        /// The values.
        values: BTreeSet<String>,
    },
}

impl Serialize for Param {
    /// The normalised form of section 6: an integer as a JSON integer, a
    /// decimal as a string, an enum list as `{enum, values}` with its values
    /// sorted.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Param::Integer(n) => serializer.serialize_i64(*n),
            Param::Decimal(digits) => serializer.serialize_str(digits),
            Param::EnumList { enum_name, values } => {
                let mut map = serializer.serialize_map(Some(2))?;
                map.serialize_entry("enum", enum_name)?;
                map.serialize_entry("values", values)?;
                map.end()
            }
        }
    }
}

struct ParamVisitor;

const EXPECTING: &str =
    "an integer from -(2^53 - 1) to 2^53 - 1, a decimal string, or an enum list";

impl<'de> Visitor<'de> for ParamVisitor {
    type Value = Param;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(EXPECTING)
    }

    fn visit_i64<E: de::Error>(self, n: i64) -> Result<Param, E> {
        if (-SAFE_INT..=SAFE_INT).contains(&n) {
            Ok(Param::Integer(n))
        } else {
            Err(E::invalid_value(de::Unexpected::Signed(n), &self))
        }
    }

    fn visit_u64<E: de::Error>(self, n: u64) -> Result<Param, E> {
        match i64::try_from(n) {
            Ok(n) => self.visit_i64(n),
            Err(_) => Err(E::invalid_value(de::Unexpected::Unsigned(n), &self)),
        }
    }

    fn visit_str<E: de::Error>(self, digits: &str) -> Result<Param, E> {
        if is_decimal(digits) {
            Ok(Param::Decimal(digits.to_string()))
        } else {
            Err(E::invalid_value(de::Unexpected::Str(digits), &self))
        }
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Param, A::Error> {
        let mut enum_name: Option<String> = None;
        let mut values: Option<Vec<String>> = None;
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "enum" if enum_name.is_none() => enum_name = Some(map.next_value()?),
                "values" if values.is_none() => values = Some(map.next_value::<Tokens>()?.0),
                "enum" | "values" => {
                    return Err(de::Error::duplicate_field("an enum list's member"))
                }
                _ => return Err(de::Error::unknown_field(&key, &["enum", "values"])),
            }
        }
        let enum_name = enum_name.ok_or_else(|| de::Error::missing_field("enum"))?;
        let values = values.ok_or_else(|| de::Error::missing_field("values"))?;
        if !is_name(&enum_name) {
            return Err(de::Error::invalid_value(
                de::Unexpected::Str(&enum_name),
                &"an enum's name",
            ));
        }
        let set: BTreeSet<String> = values.iter().cloned().collect();
        if set.len() != values.len() {
            return Err(de::Error::custom("an enum list holds a value twice"));
        }
        Ok(Param::EnumList {
            enum_name,
            values: set,
        })
    }
}

/// An enum list's values: a sequence of tokens.
struct Tokens(Vec<String>);

impl<'de> Deserialize<'de> for Tokens {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Tokens, D::Error> {
        struct TokensVisitor;
        impl<'de> Visitor<'de> for TokensVisitor {
            type Value = Tokens;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a list of an enum's values")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Tokens, A::Error> {
                let mut out = Vec::new();
                while let Some(value) = seq.next_element::<String>()? {
                    if !is_token(&value) {
                        return Err(de::Error::invalid_value(
                            de::Unexpected::Str(&value),
                            &"an enum's value",
                        ));
                    }
                    out.push(value);
                }
                Ok(Tokens(out))
            }
        }
        deserializer.deserialize_seq(TokensVisitor)
    }
}

impl<'de> Deserialize<'de> for Param {
    /// Reads any of the three forms. Every other type, a float included, is
    /// refused: the visitor takes no float, so serde's own refusal of an
    /// unexpected type answers it.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Param, D::Error> {
        deserializer.deserialize_any(ParamVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn refusal(text: &str) -> String {
        serde_json::from_str::<Param>(text).unwrap_err().to_string()
    }

    #[test]
    fn refusals_say_what_was_expected() {
        for text in ["2.5", "true", "[1]", "9007199254740992", "\"x\""] {
            assert!(refusal(text).contains(EXPECTING), "{text}");
        }
        let list = refusal(r#"{"enum": "thing", "values": "t1"}"#);
        assert!(list.contains("a list of an enum's values"), "{list}");
    }

    #[test]
    fn an_enum_list_names_each_member_once() {
        for text in [
            r#"{"enum": "thing", "enum": "other", "values": []}"#,
            r#"{"enum": "thing", "values": [], "values": ["t1"]}"#,
        ] {
            assert!(refusal(text).contains("duplicate field"), "{text}");
        }
        assert!(refusal(r#"{"enum": "thing", "kind": 1}"#).contains("unknown field"));
    }
}
