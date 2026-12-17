//! The normalised set and its hash (`docs/contracts/reason.md`, section 6).
//!
//! The set becomes one JSON value in which every list whose order carries
//! no meaning is sorted and absent flags are written out. Its hash is
//! `sha256:` and the lowercase hex SHA-256 of that value's canonical bytes
//! (RFC 8785), so TOML formatting and order never change it, and any change
//! of meaning does. The engine computes it itself; `pneuma-decide`, which may
//! depend on the evidence store, tests that it equals the store's
//! `canon::digest` of the same value (foundation section 3.3).

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::ser::{SerializeMap, SerializeSeq};
use serde::{Serialize, Serializer};
use sha2::{Digest, Sha256};

use crate::set::{Atom, ConflictForm, Limit, RuleSet};
use crate::Param;

/// A JSON value: what the normalised set is made of. It holds no float
/// and no null, which no rule set has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Json {
    /// `true` or `false`.
    Bool(bool),
    /// An integer; a rule set's are all within 2^53 - 1.
    Int(i64),
    /// A string.
    Str(String),
    /// An array.
    List(Vec<Json>),
    /// An object, its members by name.
    Map(BTreeMap<String, Json>),
}

impl Json {
    /// The RFC 8785 bytes: members sorted by their UTF-16 code units, no
    /// whitespace, strings with only `"`, `\` and the control characters
    /// escaped, integers in decimal.
    pub fn canonical(&self) -> Vec<u8> {
        let mut out = String::new();
        self.write(&mut out);
        out.into_bytes()
    }

    fn write(&self, out: &mut String) {
        match self {
            Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Json::Int(n) => {
                let _ = write!(out, "{n}");
            }
            Json::Str(s) => write_string(s, out),
            Json::List(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    item.write(out);
                }
                out.push(']');
            }
            Json::Map(members) => {
                let mut sorted: Vec<(&String, &Json)> = members.iter().collect();
                sorted.sort_by(|a, b| a.0.encode_utf16().cmp(b.0.encode_utf16()));
                out.push('{');
                for (i, (name, value)) in sorted.into_iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write_string(name, out);
                    out.push(':');
                    value.write(out);
                }
                out.push('}');
            }
        }
    }
}

fn write_string(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\u{c}' => out.push_str("\\f"),
            '\r' => out.push_str("\\r"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

impl Serialize for Json {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Json::Bool(b) => serializer.serialize_bool(*b),
            Json::Int(n) => serializer.serialize_i64(*n),
            Json::Str(s) => serializer.serialize_str(s),
            Json::List(items) => {
                let mut seq = serializer.serialize_seq(Some(items.len()))?;
                for item in items {
                    seq.serialize_element(item)?;
                }
                seq.end()
            }
            Json::Map(members) => {
                let mut map = serializer.serialize_map(Some(members.len()))?;
                for (name, value) in members {
                    map.serialize_entry(name, value)?;
                }
                map.end()
            }
        }
    }
}

fn str(s: &str) -> Json {
    Json::Str(s.to_string())
}

fn strs<'a>(items: impl IntoIterator<Item = &'a String>) -> Json {
    Json::List(items.into_iter().map(|s| str(s)).collect())
}

fn int(n: u64) -> Json {
    Json::Int(i64::try_from(n).unwrap_or(i64::MAX))
}

fn map<const N: usize>(members: [(&str, Json); N]) -> Json {
    Json::Map(
        members
            .into_iter()
            .map(|(name, value)| (name.to_string(), value))
            .collect(),
    )
}

fn atom(a: &Atom) -> Json {
    strs(a.parts())
}

/// Entries sorted by id, and entries that tie on id, which only a set the
/// checker refuses has, by their canonical bytes.
fn by_id(mut entries: Vec<(String, Json)>) -> Json {
    entries.sort_by_cached_key(|(id, value)| (id.clone(), value.canonical()));
    Json::List(entries.into_iter().map(|(_, value)| value).collect())
}

fn param(p: &Param) -> Json {
    match p {
        Param::Integer(n) => Json::Int(*n),
        Param::Decimal(digits) => str(digits),
        Param::EnumList { enum_name, values } => {
            map([("enum", str(enum_name)), ("values", strs(values))])
        }
    }
}

/// The set as one JSON value: `{id, engine, enums, params, predicates,
/// rules, overturns, conflicts, outranks, limits}`, as section 6 lists.
pub fn normalise(rs: &RuleSet) -> Json {
    let enums = rs
        .enums
        .iter()
        .map(|(name, values)| (name.clone(), strs(values)))
        .collect();
    let params = rs
        .params
        .iter()
        .map(|(name, p)| (name.clone(), param(p)))
        .collect();
    let predicates = rs
        .predicates
        .values()
        .map(|p| {
            let args = Json::List(p.args.iter().map(|k| Json::Str(k.to_string())).collect());
            let value = map([
                ("name", str(&p.name)),
                ("args", args),
                ("origin", str(p.origin.code())),
                ("model_writable", Json::Bool(p.model_writable)),
                ("counted", Json::Bool(p.counted)),
            ]);
            (p.name.clone(), value)
        })
        .collect();
    let rules = rs
        .rules
        .iter()
        .map(|r| {
            let value = map([
                ("id", str(&r.id)),
                ("kind", str(r.kind.code())),
                ("head", atom(&r.head)),
                ("body", Json::List(r.body.iter().map(atom).collect())),
            ]);
            (r.id.clone(), value)
        })
        .collect();
    let overturns = rs
        .overturns
        .iter()
        .map(|o| {
            let value = map([
                ("id", str(&o.id)),
                ("targets", strs(&o.targets)),
                ("body", Json::List(o.body.iter().map(atom).collect())),
            ]);
            (o.id.clone(), value)
        })
        .collect();
    let keys = |key: &[u64]| Json::List(key.iter().map(|&k| int(k)).collect());
    let conflicts = rs
        .conflicts
        .iter()
        .map(|c| {
            let undecided = Json::Bool(c.may_be_undecided);
            let value = match &c.form {
                ConflictForm::Functional { predicate, key } => map([
                    ("id", str(&c.id)),
                    ("predicate", str(predicate)),
                    ("key", keys(key)),
                    ("may_be_undecided", undecided),
                ]),
                ConflictForm::Pair { a, b, key_a, key_b } => map([
                    ("id", str(&c.id)),
                    ("a", str(a)),
                    ("b", str(b)),
                    ("key_a", keys(key_a)),
                    ("key_b", keys(key_b)),
                    ("may_be_undecided", undecided),
                ]),
            };
            (c.id.clone(), value)
        })
        .collect();
    let mut pairs: Vec<_> = rs.outranks.iter().collect();
    pairs.sort();
    let outranks = Json::List(
        pairs
            .into_iter()
            .map(|p| map([("higher", str(&p.higher)), ("lower", str(&p.lower))]))
            .collect(),
    );
    let limits = Json::Map(
        Limit::ALL
            .into_iter()
            .map(|l| (l.code().to_string(), int(rs.limits.get(l))))
            .collect(),
    );
    map([
        ("id", str(&rs.id)),
        ("engine", str(rs.engine())),
        ("enums", Json::Map(enums)),
        ("params", Json::Map(params)),
        ("predicates", by_id(predicates)),
        ("rules", by_id(rules)),
        ("overturns", by_id(overturns)),
        ("conflicts", by_id(conflicts)),
        ("outranks", outranks),
        ("limits", limits),
    ])
}

/// `sha256:` and the lowercase hex SHA-256 of the normalised set's
/// canonical bytes.
pub fn hash(rs: &RuleSet) -> String {
    let digest = Sha256::digest(normalise(rs).canonical());
    let mut out = String::from("sha256:");
    for byte in digest.iter() {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_bytes_follow_rfc_8785() {
        let value = Json::Map(BTreeMap::from([
            (
                "b".to_string(),
                Json::List(vec![Json::Int(-7), Json::Bool(true)]),
            ),
            ("a".to_string(), str("q\"\\\u{1}\n\u{e9}")),
            ("\u{e000}".to_string(), Json::Bool(false)),
            ("\u{1f600}".to_string(), Json::Bool(true)),
        ]));
        // U+1F600 is the surrogate pair D83D DE00, which sorts before E000
        // in UTF-16 though not in UTF-8.
        let want = "{\"a\":\"q\\\"\\\\\\u0001\\n\u{e9}\",\"b\":[-7,true],\"\u{1f600}\":true,\"\u{e000}\":false}";
        assert_eq!(String::from_utf8(value.canonical()).unwrap(), want);
    }

    #[test]
    fn only_control_characters_are_written_as_unicode_escapes() {
        let value = Json::Str("a b\u{1f}\u{7f}\"\\\n".into());
        assert_eq!(
            String::from_utf8(value.canonical()).unwrap(),
            "\"a b\\u001f\u{7f}\\\"\\\\\\n\""
        );
    }

    #[test]
    fn the_digest_is_lowercase_hex_sha256() {
        // SHA-256 of the two bytes "{}".
        let digest = Sha256::digest(Json::Map(BTreeMap::new()).canonical());
        let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(
            hex,
            "44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a"
        );
    }
}
