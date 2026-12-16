//! Foundation step F2.2: the profile's properties (`docs/contracts/profile.md`,
//! T5, T7 and T11; foundation 5.1), over the 48 records of `objects.json`
//! with fields redrawn:
//!
//! - typed to bytes to `check_profile` is the identity: a record seals to
//!   bytes CER accepts, and the profile check of CER's value gives the
//!   record back;
//! - any one field change changes the id;
//! - a decimal field refuses leading zeros, signs and values above
//!   2^53 - 1 (`bad-decimal`), and a JSON number (`json-number`), each at
//!   the field's own pointer and nothing else;
//! - `"10"` stays a string: in the bytes, in CER's value and in the record
//!   the check gives back.
//!
//! The fields and their forms are read from the schema files here, apart
//! from the crate's own reading of them, so a fault in that reading cannot
//! hide itself.

// Reads the vector and schema files from disk, which the library never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::BTreeMap;
use std::sync::LazyLock;

use common::{hex, records, root};
use pneuma_evidence::canon;
use pneuma_evidence::json::{self, Value as Cer};
use pneuma_evidence::object;
use pneuma_log::clock::format_millis;
use pneuma_profile::{
    check_profile, parse_decimal, seal, to_object, Actor, Content, Data, Kind, Problem,
    ProfileError, ProfileRule, Record, RecordId, SubjectType, Timestamp, MAX_DECIMAL,
};
use proptest::prelude::*;
use proptest::sample::Index;
use serde_json::{json, Value};

// ---------------------------------------------------------------------------
// The records and their fields, read apart from the crate.

/// The records of `objects.json`, once.
static BASES: LazyLock<Vec<Record>> =
    LazyLock::new(|| records().into_iter().map(|(_, r, _)| r).collect());

/// Each kind's schema file, once.
static SCHEMAS: LazyLock<BTreeMap<Kind, Value>> = LazyLock::new(|| {
    Kind::ALL
        .iter()
        .map(|&kind| {
            let path = root().join(format!("schemas/pneuma/{}@1.json", kind.name()));
            (
                kind,
                serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap(),
            )
        })
        .collect()
});

/// Where a string of a record's data stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    /// The profile data, `ext["pneuma/0"]`.
    Ext,
    /// A data kind's inline content.
    Inline,
}

/// One string of a record's data: where it stands, its type in the schema
/// file (a form's name or an enum) and whether it is inside a set of two
/// or more, whose order a new value could break.
#[derive(Clone, Debug)]
struct Leaf {
    place: Place,
    path: Vec<String>,
    form: Value,
    in_set: bool,
}

impl Leaf {
    fn is_decimal(&self) -> bool {
        self.form == "decimal"
    }

    /// The leaf's JSON pointer into the object.
    fn pointer(&self) -> String {
        let base = match self.place {
            Place::Ext => "/ext/pneuma~10",
            Place::Inline => "/content/inline",
        };
        let mut out = base.to_string();
        for seg in &self.path {
            out.push('/');
            out.push_str(&seg.replace('~', "~0").replace('/', "~1"));
        }
        out
    }

    /// The leaf's path in the object, member names and list indexes.
    fn segments(&self) -> Vec<String> {
        let base = match self.place {
            Place::Ext => ["ext", "pneuma/0"],
            Place::Inline => ["content", "inline"],
        };
        base.iter()
            .map(|s| s.to_string())
            .chain(self.path.iter().cloned())
            .collect()
    }
}

/// Every string of `d`, whose schema type is `ty`.
fn walk(
    d: &Data,
    ty: &Value,
    path: &mut Vec<String>,
    in_set: bool,
    place: Place,
    out: &mut Vec<Leaf>,
) {
    if ty.is_string() || ty.get("enum").is_some() {
        assert!(d.as_text().is_some(), "a string at {path:?}");
        out.push(Leaf {
            place,
            path: path.clone(),
            form: ty.clone(),
            in_set,
        });
    } else if let Some(fields) = ty.get("object").and_then(Value::as_object) {
        assert_eq!(fields.len(), {
            let Data::Map(m) = d else {
                panic!("an object at {path:?}")
            };
            m.len()
        });
        for (field, sub) in fields {
            path.push(field.clone());
            walk(d.get(field).unwrap(), sub, path, in_set, place, out);
            path.pop();
        }
    } else {
        // A set of two or more, whose order a new value could break.
        let items = d.as_list().unwrap();
        let crowded = ty.get("set") == Some(&Value::Bool(true)) && items.len() > 1;
        for (i, item) in items.iter().enumerate() {
            path.push(i.to_string());
            walk(item, &ty["list"], path, in_set || crowded, place, out);
            path.pop();
        }
    }
}

/// Every string of a record's profile data and inline content.
fn leaves(r: &Record) -> Vec<Leaf> {
    let schema = &SCHEMAS[&r.kind];
    let mut out = Vec::new();
    let ext = json!({ "object": schema["ext"] });
    walk(&r.data, &ext, &mut Vec::new(), false, Place::Ext, &mut out);
    if let Content::Inline(d) = &r.content {
        let inline = json!({ "object": schema["inline"] });
        walk(d, &inline, &mut Vec::new(), false, Place::Inline, &mut out);
    }
    out
}

/// The decimal strings of a record outside any set.
fn decimal_leaves(r: &Record) -> Vec<Leaf> {
    leaves(r)
        .into_iter()
        .filter(|l| l.is_decimal() && !l.in_set)
        .collect()
}

fn data_mut<'a>(r: &'a mut Record, leaf: &Leaf) -> &'a mut Data {
    let mut d = match (leaf.place, &mut r.content) {
        (Place::Ext, _) => &mut r.data,
        (Place::Inline, Content::Inline(d)) => d,
        (Place::Inline, other) => panic!("no inline data: {other:?}"),
    };
    for seg in &leaf.path {
        d = match d {
            Data::Map(fields) => fields.get_mut(seg).unwrap(),
            Data::List(items) => &mut items[seg.parse::<usize>().unwrap()],
            Data::Text(_) => panic!("a string has no {seg}"),
        };
    }
    d
}

fn data_at<'a>(r: &'a Record, leaf: &Leaf) -> &'a Data {
    let mut d = match (leaf.place, &r.content) {
        (Place::Ext, _) => &r.data,
        (Place::Inline, Content::Inline(d)) => d,
        (Place::Inline, other) => panic!("no inline data: {other:?}"),
    };
    for seg in &leaf.path {
        d = match d {
            Data::Map(fields) => &fields[seg],
            Data::List(items) => &items[seg.parse::<usize>().unwrap()],
            Data::Text(_) => panic!("a string has no {seg}"),
        };
    }
    d
}

fn value_mut<'a>(v: &'a mut Cer, segments: &[String]) -> &'a mut Cer {
    let mut v = v;
    for seg in segments {
        v = match v {
            Cer::Object(members) => &mut members.iter_mut().find(|(k, _)| k == seg).unwrap().1,
            Cer::Array(items) => &mut items[seg.parse::<usize>().unwrap()],
            other => panic!("no {seg} in {other:?}"),
        };
    }
    v
}

// ---------------------------------------------------------------------------
// One field changed.

/// A field of a record that can take another value in its form.
#[derive(Clone, Debug)]
enum Field {
    Leaf(Leaf),
    At,
    ActorId,
    OnBehalfOf,
    BlobHash,
    SubjectKey,
    Prev,
}

/// Every field of a record that can be redrawn alone and still seal: a
/// string of its data outside a set with more than one value in its form
/// (a rule-set record's decimals only, the rest agreeing with its inline
/// rule set), `at`, the actor's ids, a blob's hash, a subject key that is
/// not a rule-set id, and a single `prev`.
fn fields(r: &Record) -> Vec<Field> {
    let mut out: Vec<Field> = leaves(r)
        .into_iter()
        .filter(|l| !l.in_set)
        .filter(|l| r.kind != Kind::Rules || l.is_decimal())
        .filter(|l| {
            l.form
                .get("enum")
                .is_none_or(|e| e.as_array().unwrap().len() > 1)
        })
        .map(Field::Leaf)
        .collect();
    out.push(Field::At);
    if !matches!(r.actor, Actor::Service) {
        out.push(Field::ActorId);
    }
    if matches!(r.actor, Actor::Agent { .. }) {
        out.push(Field::OnBehalfOf);
    }
    if matches!(r.content, Content::Blob { .. }) {
        out.push(Field::BlobHash);
    }
    if r.subject.kind != SubjectType::Set {
        out.push(Field::SubjectKey);
    }
    if r.prev.len() == 1 {
        out.push(Field::Prev);
    }
    out
}

/// The randomness one change draws from.
type Draw = (Index, u64, [u8; 32]);

fn draw() -> impl Strategy<Value = Draw> {
    (any::<Index>(), any::<u64>(), any::<[u8; 32]>())
}

fn hash(b: &[u8; 32]) -> String {
    format!("sha256:{}", hex(b))
}

/// A string in a schema type's form other than `old`, mostly.
fn redraw(form: &Value, old: &str, v: u64, b: &[u8; 32]) -> String {
    if let Some(names) = form.get("enum").and_then(Value::as_array) {
        let i = names.iter().position(|n| n == old).unwrap();
        let skip = usize::try_from(v % u64::try_from(names.len() - 1).unwrap()).unwrap();
        return names[(i + 1 + skip) % names.len()]
            .as_str()
            .unwrap()
            .to_string();
    }
    match form.as_str().unwrap() {
        "decimal" => {
            let old = parse_decimal(old).unwrap();
            ((old + 1 + v % MAX_DECIMAL) % (MAX_DECIMAL + 1)).to_string()
        }
        "hash" | "record" => hash(b),
        "key" => hex(&b[..16]),
        "keyed" => hex(b),
        "name" => format!("n{v}"),
        "fraction" => format!("{}/1", v % MAX_DECIMAL),
        "set-id" => format!("pneuma-rules-x/{v}"),
        "model-id" => format!("m/{v}"),
        "address" => format!("b{}", v % 27),
        "atom-item" => format!("a{v}"),
        other => panic!("no form {other}"),
    }
}

/// A time from 1970 to 9999, to the millisecond.
fn at_from(v: u64) -> String {
    const SECS: u64 = 253_402_300_800;
    let secs = i64::try_from(v % SECS).unwrap();
    let nanos = u32::try_from((v / SECS) % 1000).unwrap() * 1_000_000;
    format_millis(Timestamp { secs, nanos })
}

fn change(r: &mut Record, field: &Field, v: u64, b: &[u8; 32]) {
    let key = hex(&b[..16]);
    match field {
        Field::Leaf(leaf) => {
            let d = data_mut(r, leaf);
            let new = redraw(&leaf.form, d.as_text().unwrap(), v, b);
            *d = Data::text(new);
        }
        Field::At => r.at = at_from(v),
        Field::ActorId => match &mut r.actor {
            Actor::Human { id } => *id = format!("human:{key}"),
            Actor::Agent { id, .. } => *id = format!("agent:{key}"),
            Actor::Service => panic!("the service's id is fixed"),
        },
        Field::OnBehalfOf => match &mut r.actor {
            Actor::Agent { on_behalf_of, .. } => *on_behalf_of = format!("human:{key}"),
            other => panic!("no on_behalf_of: {other:?}"),
        },
        Field::BlobHash => match &mut r.content {
            Content::Blob { hash: h } => *h = hash(b),
            other => panic!("not a blob: {other:?}"),
        },
        Field::SubjectKey => {
            r.subject.key = match r.subject.kind {
                SubjectType::Record => hash(b),
                SubjectType::Pair => {
                    let flipped: [u8; 32] = b.map(|x| !x);
                    let (x, y) = (hash(b), hash(&flipped));
                    let (lo, hi) = if x < y { (x, y) } else { (y, x) };
                    format!("{lo},{hi}")
                }
                _ => key,
            }
        }
        Field::Prev => r.prev = vec![RecordId::parse(&hash(b)).unwrap()],
    }
}

fn apply(r: &mut Record, (index, v, b): &Draw) {
    let fields = fields(r);
    change(r, index.get(&fields), *v, b);
}

/// A record's object with a JSON number in place of one string, its
/// content hash kept in step, sealed and accepted by CER.
fn with_number(r: &Record, leaf: &Leaf, n: u64) -> Cer {
    let mut obj = to_object(r);
    *value_mut(&mut obj, &leaf.segments()) = json::parse(n.to_string().as_bytes()).unwrap();
    if leaf.place == Place::Inline {
        let digest = canon::digest(value_mut(&mut obj, &["content".into(), "inline".into()]));
        *value_mut(&mut obj, &["content".into(), "hash".into()]) = Cer::String(digest);
    }
    object::check_value(object::seal(&obj)).unwrap().value
}

fn only(rule: ProfileRule, leaf: &Leaf) -> Vec<Problem> {
    vec![Problem {
        rule,
        pointer: leaf.pointer(),
    }]
}

/// Seals, checks the bytes with CER and the profile, and gives the record
/// the check gives back.
fn round_trip(r: &Record) -> Result<Record, String> {
    let (id, bytes) = seal(r).map_err(|e| e.to_string())?;
    let checked = object::check(&bytes).map_err(|e| e.to_string())?;
    if checked.id != id.as_str() || object::compute_id(&checked.value) != id.as_str() {
        return Err(format!("CER's id {} is not {id}", checked.id));
    }
    if canon::canonicalize(&object::seal(&to_object(r))).as_bytes() != bytes.as_slice() {
        return Err("the bytes are not to_object's, sealed".to_string());
    }
    check_profile(&checked.value).map_err(|p| format!("{p:?}"))
}

// ---------------------------------------------------------------------------
// Every field, every record.

#[test]
fn the_fields_cover_every_form_and_every_part_of_a_record() {
    let mut forms = std::collections::BTreeSet::new();
    let mut parts = std::collections::BTreeSet::new();
    for r in BASES.iter() {
        for f in fields(r) {
            match f {
                Field::Leaf(l) => {
                    let form = l.form.as_str().map_or("enum".to_string(), str::to_string);
                    forms.insert(form);
                }
                other => {
                    parts.insert(format!("{other:?}"));
                }
            }
        }
    }
    let forms: Vec<&str> = forms.iter().map(String::as_str).collect();
    assert_eq!(
        forms,
        [
            "address",
            "atom-item",
            "decimal",
            "enum",
            "fraction",
            "hash",
            "key",
            "model-id",
            "name",
            "record",
            "set-id"
        ]
    );
    let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
    assert_eq!(
        parts,
        [
            "ActorId",
            "At",
            "BlobHash",
            "OnBehalfOf",
            "Prev",
            "SubjectKey"
        ]
    );
}

#[test]
fn every_one_field_change_of_every_record_changes_the_id() {
    let b: [u8; 32] = std::array::from_fn(|i| u8::try_from(i * 7 + 1).unwrap());
    let mut changed = 0;
    for r in BASES.iter() {
        let id = seal(r).unwrap().0;
        for f in fields(r) {
            // The first draw that gives another value.
            let s = (1..)
                .map(|v| {
                    let mut s = r.clone();
                    change(&mut s, &f, v, &b);
                    s
                })
                .find(|s| s != r)
                .unwrap();
            let (other, _) = seal(&s).unwrap_or_else(|e| panic!("{f:?} of {:?}: {e}", r.kind));
            assert_ne!(other, id, "{f:?} of {:?}", r.kind);
            assert_eq!(round_trip(&s), Ok(s), "{f:?}");
            changed += 1;
        }
    }
    assert!(changed > 400, "{changed} fields");
}

#[test]
fn ten_stays_a_string_in_every_decimal_field() {
    let mut kinds = std::collections::BTreeSet::new();
    for r in BASES.iter() {
        for leaf in decimal_leaves(r) {
            let mut s = r.clone();
            *data_mut(&mut s, &leaf) = Data::text("10");
            let (_, bytes) = seal(&s).unwrap();
            // In the bytes: a JSON string.
            let parsed: Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(
                parsed.pointer(&leaf.pointer()),
                Some(&json!("10")),
                "{}",
                leaf.pointer()
            );
            // In CER's value: a string.
            let checked = object::check(&bytes).unwrap();
            let mut cer = checked.value.clone();
            assert_eq!(
                value_mut(&mut cer, &leaf.segments()),
                &Cer::String("10".into())
            );
            // In the record the check gives back: a string, and the record.
            let back = check_profile(&checked.value).unwrap();
            assert_eq!(data_at(&back, &leaf), &Data::text("10"));
            assert_eq!(back, s);
            kinds.insert(r.kind);
        }
    }
    // Every kind whose records carry a decimal outside a set was tried.
    let expect: Vec<Kind> = Kind::ALL
        .into_iter()
        .filter(|k| SCHEMAS[k].to_string().contains("\"decimal\""))
        .collect();
    assert_eq!(kinds.into_iter().collect::<Vec<_>>(), expect);
}

#[test]
fn a_json_number_is_not_profile_data() {
    for text in ["10", "0", "9007199254740991"] {
        let n = json::parse(text.as_bytes()).unwrap();
        assert_eq!(Data::from_value(&n), None);
        let nested = Cer::Array(vec![Cer::String("10".into()), n]);
        assert_eq!(Data::from_value(&nested), None);
    }
}

// ---------------------------------------------------------------------------
// Drawn changes.

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    /// Typed to bytes to `check_profile` is the identity, after any number
    /// of field changes.
    #[test]
    fn typed_to_bytes_to_check_profile_is_the_identity(
        base in 0..45usize,
        draws in prop::collection::vec(draw(), 0..8),
    ) {
        let mut r = BASES[base].clone();
        for d in &draws {
            apply(&mut r, d);
        }
        prop_assert_eq!(round_trip(&r), Ok(r.clone()));
    }

    /// Any one field change changes the id.
    #[test]
    fn any_one_field_change_changes_the_id(
        base in 0..45usize,
        before in prop::collection::vec(draw(), 0..4),
        d in draw(),
    ) {
        let mut r = BASES[base].clone();
        for b in &before {
            apply(&mut r, b);
        }
        let mut s = r.clone();
        apply(&mut s, &d);
        prop_assume!(s != r);
        let (a, _) = seal(&r).unwrap();
        let (b, _) = seal(&s).unwrap();
        prop_assert_ne!(a, b);
    }

    /// A decimal field refuses leading zeros, signs, values above 2^53 - 1
    /// and JSON numbers, each at its own pointer and nothing else, and
    /// takes every decimal up to 2^53 - 1.
    #[test]
    fn decimal_fields_refuse_leading_zeros_signs_and_json_numbers(
        base in 0..45usize,
        pick in any::<Index>(),
        n in 0..=MAX_DECIMAL,
        zeros in 1..4usize,
        above in (MAX_DECIMAL + 1)..=u64::MAX,
    ) {
        let r = &BASES[base];
        let decimals = decimal_leaves(r);
        prop_assume!(!decimals.is_empty());
        let leaf = pick.get(&decimals);
        let bad = [
            format!("{}{n}", "0".repeat(zeros)),
            format!("-{n}"),
            format!("+{n}"),
            above.to_string(),
        ];
        for text in bad {
            let mut s = r.clone();
            *data_mut(&mut s, leaf) = Data::text(text.as_str());
            prop_assert_eq!(
                seal(&s).map(|_| ()),
                Err(ProfileError::Problems(only(ProfileRule::BadDecimal, leaf))),
                "{}", text
            );
        }
        let mut s = r.clone();
        *data_mut(&mut s, leaf) = Data::decimal(n);
        prop_assert_eq!(round_trip(&s), Ok(s.clone()));
        let number = with_number(r, leaf, n);
        prop_assert_eq!(check_profile(&number), Err(only(ProfileRule::JsonNumber, leaf)));
    }
}
