//! Deterministic checks on cleaned text. Their results describe the adapter's
//! checks of that text. The caller owns any subsequent evidence decision.

use crate::api::{CheckResult, CheckResults};
use serde::de::{self, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// A structural subset of JSON Schema. Serde rejects unsupported types and
/// keywords, including external references, when loading the configuration.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
pub enum JsonSchema {
    Object {
        #[serde(default)]
        properties: BTreeMap<String, JsonSchema>,
        #[serde(default)]
        required: BTreeSet<String>,
        #[serde(default = "allow_additional", rename = "additionalProperties")]
        additional_properties: bool,
    },
    Array {
        items: Box<JsonSchema>,
    },
    String {},
    Number {},
    Boolean {},
    Null {},
}

fn allow_additional() -> bool {
    true
}

impl JsonSchema {
    fn matches(&self, value: &Value) -> bool {
        match self {
            Self::Object {
                properties,
                required,
                additional_properties,
            } => value.as_object().is_some_and(|object| {
                required.iter().all(|key| object.contains_key(key))
                    && object.iter().all(|(key, value)| match properties.get(key) {
                        Some(schema) => schema.matches(value),
                        None => *additional_properties,
                    })
            }),
            Self::Array { items } => value
                .as_array()
                .is_some_and(|values| values.iter().all(|value| items.matches(value))),
            Self::String {} => value.is_string(),
            Self::Number {} => value.is_number(),
            Self::Boolean {} => value.is_boolean(),
            Self::Null {} => value.is_null(),
        }
    }
}

/// Reject repeated decoded member names at every depth before trusting the
/// parsed value. JSON syntax is checked separately.
struct UniqueMembers;

impl<'de> Deserialize<'de> for UniqueMembers {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(UniqueMembers)
    }
}

impl<'de> Visitor<'de> for UniqueMembers {
    type Value = Self;

    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("JSON with unique object members")
    }

    fn visit_bool<E: de::Error>(self, _: bool) -> Result<Self, E> {
        Ok(self)
    }

    fn visit_i64<E: de::Error>(self, _: i64) -> Result<Self, E> {
        Ok(self)
    }

    fn visit_u64<E: de::Error>(self, _: u64) -> Result<Self, E> {
        Ok(self)
    }

    fn visit_f64<E: de::Error>(self, _: f64) -> Result<Self, E> {
        Ok(self)
    }

    fn visit_str<E: de::Error>(self, _: &str) -> Result<Self, E> {
        Ok(self)
    }

    fn visit_unit<E: de::Error>(self) -> Result<Self, E> {
        Ok(self)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut sequence: A) -> Result<Self, A::Error> {
        while sequence.next_element::<UniqueMembers>()?.is_some() {}
        Ok(self)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut object: A) -> Result<Self, A::Error> {
        let mut names = BTreeSet::new();
        while let Some(name) = object.next_key::<String>()? {
            if !names.insert(name) {
                return Err(de::Error::custom("duplicate JSON member"));
            }
            object.next_value::<UniqueMembers>()?;
        }
        Ok(self)
    }
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct CheckConfig {
    pub required_terms: Vec<String>,
    pub banned_terms: Vec<String>,
    pub word_cap: Option<u64>,
    pub abstention_phrases: Vec<String>,
    pub require_valid_json: bool,
    pub schema: Option<JsonSchema>,
}

fn record(results: &mut CheckResults, name: &'static str, pass: bool, reason: &'static str) {
    results.insert(
        name,
        CheckResult {
            pass,
            why_not: (!pass).then(|| vec![reason]),
        },
    );
}

/// Check cleaned text. The result contains only checks that actually ran.
pub fn check(text: &str, cfg: &CheckConfig) -> CheckResults {
    let mut results = CheckResults::new();
    record(&mut results, "nonempty", !text.is_empty(), "empty-response");
    let lower = text.to_lowercase();
    let has = |term: &String| lower.contains(&term.to_lowercase());

    if !cfg.required_terms.is_empty() {
        record(
            &mut results,
            "required_terms",
            cfg.required_terms.iter().all(has),
            "missing-required-term",
        );
    }
    if !cfg.banned_terms.is_empty() {
        record(
            &mut results,
            "banned_terms",
            !cfg.banned_terms.iter().any(has),
            "banned-term",
        );
    }
    if let Some(cap) = cfg.word_cap {
        record(
            &mut results,
            "word_cap",
            text.split_whitespace().count() as u64 <= cap,
            "word-cap-exceeded",
        );
    }
    if !cfg.abstention_phrases.is_empty() {
        record(
            &mut results,
            "abstention_wording",
            !cfg.abstention_phrases.iter().any(has),
            "abstention-wording",
        );
    }
    if cfg.require_valid_json || cfg.schema.is_some() {
        let json = serde_json::from_str(text);
        record(&mut results, "json_syntax", json.is_ok(), "invalid-json");
        if let (Some(schema), Ok(value)) = (&cfg.schema, json) {
            let (pass, reason) = if serde_json::from_str::<UniqueMembers>(text).is_ok() {
                (schema.matches(&value), "schema-mismatch")
            } else {
                (false, "duplicate-json-member")
            };
            record(&mut results, "schema_valid", pass, reason);
        }
    }
    results
}
