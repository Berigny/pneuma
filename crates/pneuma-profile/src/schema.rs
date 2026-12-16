//! The kinds' schema files, compiled in and read once (contract section
//! 3.3). The tables live only in `schemas/pneuma/`, which the Python
//! reference reads too, so neither side writes a table of its own.

use std::sync::LazyLock;

use pneuma_evidence::canon;
use pneuma_evidence::json::{self, Value};

use crate::kind::{ActorKind, AtForm, ContentForm, Kind, PrevForm, SubjectType};
use crate::names::named;
use crate::PROFILE;

named! {
    /// The string types of the field tables (contract section 3.2).
    pub(crate) enum Form by name {
        Decimal = "decimal",
        Record = "record",
        Hash = "hash",
        Key = "key",
        Keyed = "keyed",
        Address = "address",
        SetId = "set-id",
        Name = "name",
        ModelId = "model-id",
        Fraction = "fraction",
        AtomItem = "atom-item",
    }
}

/// A field's type, as its table declares it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Type {
    /// A string of one form.
    Text(Form),
    /// One of the listed names.
    Enum(Vec<String>),
    /// A list of `min` to `max` items; a set when `set` holds.
    List {
        item: Box<Type>,
        min: usize,
        max: usize,
        set: bool,
    },
    /// An object with exactly these fields, in the file's order.
    Object(Vec<(String, Type)>),
}

/// What one schema file declares, with its hash and its kind's lane.
#[derive(Debug)]
pub(crate) struct Schema {
    pub(crate) bytes: &'static [u8],
    pub(crate) reference: String,
    pub(crate) hash: String,
    pub(crate) lane: String,
    pub(crate) subjects: Vec<SubjectType>,
    pub(crate) actors: Vec<ActorKind>,
    pub(crate) content: ContentForm,
    pub(crate) at: AtForm,
    pub(crate) prev: PrevForm,
    /// The table of the profile data, an object type.
    pub(crate) ext: Type,
    /// The table of the inline content, an object type, for an inline kind.
    pub(crate) inline: Option<Type>,
}

/// The schema files, in `Kind::ALL`'s order.
const FILES: [&[u8]; 25] = [
    include_bytes!("../../../schemas/pneuma/setting@1.json"),
    include_bytes!("../../../schemas/pneuma/prompt@1.json"),
    include_bytes!("../../../schemas/pneuma/turn@1.json"),
    include_bytes!("../../../schemas/pneuma/next-prompt@1.json"),
    include_bytes!("../../../schemas/pneuma/witness@1.json"),
    include_bytes!("../../../schemas/pneuma/check@1.json"),
    include_bytes!("../../../schemas/pneuma/use@1.json"),
    include_bytes!("../../../schemas/pneuma/act@1.json"),
    include_bytes!("../../../schemas/pneuma/place-claim@1.json"),
    include_bytes!("../../../schemas/pneuma/retraction@1.json"),
    include_bytes!("../../../schemas/pneuma/note@1.json"),
    include_bytes!("../../../schemas/pneuma/decision@1.json"),
    include_bytes!("../../../schemas/pneuma/supersession@1.json"),
    include_bytes!("../../../schemas/pneuma/contradiction@1.json"),
    include_bytes!("../../../schemas/pneuma/grade@1.json"),
    include_bytes!("../../../schemas/pneuma/link@1.json"),
    include_bytes!("../../../schemas/pneuma/fold@1.json"),
    include_bytes!("../../../schemas/pneuma/taint@1.json"),
    include_bytes!("../../../schemas/pneuma/rules@1.json"),
    include_bytes!("../../../schemas/pneuma/idle-run@1.json"),
    include_bytes!("../../../schemas/pneuma/erasure@1.json"),
    include_bytes!("../../../schemas/pneuma/error@1.json"),
    include_bytes!("../../../schemas/pneuma/session@1.json"),
    include_bytes!("../../../schemas/pneuma/erasure-reapplied@1.json"),
    include_bytes!("../../../schemas/pneuma/not-captured@1.json"),
];

/// The 25 schemas, read on first use. The files are compiled in and every
/// test reads them, so a file the reader refuses fails every test.
static SCHEMAS: LazyLock<Vec<Schema>> = LazyLock::new(|| {
    Kind::ALL
        .into_iter()
        .zip(FILES)
        .map(|(kind, bytes)| {
            load(kind, bytes)
                .unwrap_or_else(|e| panic!("schemas/pneuma/{}@1.json: {e}", kind.name()))
        })
        .collect()
});

/// The schema of a kind.
pub(crate) fn schema(kind: Kind) -> &'static Schema {
    &SCHEMAS[kind as usize]
}

/// A schema file's members, in the order its layout writes them.
const MEMBERS: [&str; 11] = [
    "schema", "profile", "kind", "about", "subject", "actors", "content", "at", "prev", "ext",
    "inline",
];

/// A value in the vector files' layout, as the reference writes it
/// (`canon.layout`: two-space indent, `": "` and `","` with a line break
/// between members), without the final newline. A schema file holds only
/// printable ASCII names and small integers, whose text here is CER's
/// canonical text.
fn layout(value: &Value, indent: usize, out: &mut String) {
    let (open, close, items): (char, char, Vec<(Option<&str>, &Value)>) = match value {
        Value::Object(members) => (
            '{',
            '}',
            members.iter().map(|(k, v)| (Some(k.as_str()), v)).collect(),
        ),
        Value::Array(items) => ('[', ']', items.iter().map(|v| (None, v)).collect()),
        scalar => return out.push_str(&canon::canonicalize(scalar)),
    };
    out.push(open);
    if !items.is_empty() {
        for (i, (name, item)) in items.into_iter().enumerate() {
            out.push_str(if i == 0 { "\n" } else { ",\n" });
            out.push_str(&" ".repeat(indent + 2));
            if let Some(name) = name {
                out.push_str(&canon::canonicalize(&Value::String(name.to_string())));
                out.push_str(": ");
            }
            layout(item, indent + 2, out);
        }
        out.push('\n');
        out.push_str(&" ".repeat(indent));
    }
    out.push(close);
}

/// A schema file's declarations, refusing one that names another kind,
/// holds a value this reader does not know, or is not byte for byte the
/// layout the reference writes and refuses otherwise: each record's
/// `schema.hash` is the hash of these bytes, so a checkout that changed
/// them (line endings, say) would change every id of the kind.
pub(crate) fn load(kind: Kind, bytes: &'static [u8]) -> Result<Schema, String> {
    if bytes.contains(&b'\r') {
        return Err("a carriage return: the file's line endings were changed".to_string());
    }
    let value = json::parse(bytes).map_err(|e| e.to_string())?;
    let mut text = String::new();
    layout(&value, 0, &mut text);
    text.push('\n');
    if text.as_bytes() != bytes {
        return Err("not in the vector files' layout".to_string());
    }
    let reference = format!("pneuma/{}@1", kind.name());
    let named = |member: &str| value.get(member).and_then(Value::as_str);
    if named("schema") != Some(reference.as_str())
        || named("kind") != Some(kind.name())
        || named("profile") != Some(PROFILE)
    {
        return Err("schema, kind or profile names another".to_string());
    }
    let one = |member: &str| named(member).ok_or_else(|| format!("{member} is not a name"));
    let content = ContentForm::from_name(one("content")?).ok_or("content is not a form")?;
    let at = AtForm::from_name(one("at")?).ok_or("at is not a form")?;
    let prev = PrevForm::from_name(one("prev")?).ok_or("prev is not a form")?;
    let ext = read_object(value.get("ext"))?;
    let inline = match value.get("inline") {
        Some(Value::Null) => None,
        other => Some(read_object(other)?),
    };
    if inline.is_some() != (content == ContentForm::Inline) {
        return Err("an inline table exactly when the content is inline".to_string());
    }
    let members: Vec<&str> = value
        .as_object()
        .map(|m| m.iter().map(|(k, _)| k.as_str()).collect())
        .unwrap_or_default();
    if members != MEMBERS {
        return Err(format!("the members {MEMBERS:?}, in that order"));
    }
    let schema_member = Value::Object(vec![("ref".to_string(), Value::String(reference.clone()))]);
    let object = Value::Object(vec![
        ("op".to_string(), Value::String("assert".to_string())),
        ("schema".to_string(), schema_member),
    ]);
    Ok(Schema {
        bytes,
        hash: canon::sha256_hex(bytes),
        lane: pneuma_log::lane_of(&object),
        reference,
        subjects: read_names(value.get("subject"), SubjectType::from_name)?,
        actors: read_names(value.get("actors"), ActorKind::from_name)?,
        content,
        at,
        prev,
        ext,
        inline,
    })
}

fn read_names<T>(value: Option<&Value>, from: fn(&str) -> Option<T>) -> Result<Vec<T>, String> {
    value
        .and_then(Value::as_array)
        .ok_or("not a list of names")?
        .iter()
        .map(|item| item.as_str().and_then(from).ok_or("an unknown name"))
        .collect::<Result<_, _>>()
        .map_err(str::to_string)
}

fn read_object(value: Option<&Value>) -> Result<Type, String> {
    let members = value
        .and_then(Value::as_object)
        .ok_or("a table is an object")?;
    members
        .iter()
        .map(|(name, t)| Ok((name.clone(), read_type(t)?)))
        .collect::<Result<_, String>>()
        .map(Type::Object)
}

fn read_type(value: &Value) -> Result<Type, String> {
    if let Some(name) = value.as_str() {
        return Form::from_name(name)
            .map(Type::Text)
            .ok_or_else(|| format!("unknown type {name:?}"));
    }
    let members = value.as_object().ok_or("a type is a name or an object")?;
    let mut keys: Vec<&str> = members.iter().map(|(k, _)| k.as_str()).collect();
    keys.sort_unstable();
    match keys.as_slice() {
        ["enum"] => read_names(value.get("enum"), |s| Some(s.to_string())).map(Type::Enum),
        ["object"] => read_object(value.get("object")),
        ["list", "max", "min"] | ["list", "max", "min", "set"] => {
            let item = read_type(value.get("list").ok_or("a list names its items")?)?;
            let set = match value.get("set") {
                None | Some(Value::Bool(true)) => keys.len() == 4,
                Some(_) => return Err("set is only ever true".to_string()),
            };
            Ok(Type::List {
                item: Box::new(item),
                min: count(value.get("min"))?,
                max: count(value.get("max"))?,
                set,
            })
        }
        _ => Err(format!("a type with the members {keys:?}")),
    }
}

/// A list bound: a JSON integer from 0, read through CER's canonical text
/// so that no float is handled here.
fn count(value: Option<&Value>) -> Result<usize, String> {
    match value {
        Some(n @ Value::Number(_)) => canon::canonicalize(n)
            .parse()
            .map_err(|_| "a list bound is an integer from 0".to_string()),
        _ => Err("a list bound is a number".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A schema file of `kind` with one member's text replaced, laid out
    /// again so that only the planted value is wrong.
    fn planted(kind: Kind, from: &str, to: &str) -> &'static [u8] {
        let text = std::str::from_utf8(FILES[kind as usize]).unwrap();
        assert!(text.contains(from), "{from} in {kind}'s file");
        let value = json::parse(text.replacen(from, to, 1).as_bytes()).unwrap();
        let mut out = String::new();
        layout(&value, 0, &mut out);
        out.push('\n');
        Box::leak(out.into_bytes().into_boxed_slice())
    }

    #[test]
    fn every_file_loads_with_its_own_kind() {
        for (kind, bytes) in Kind::ALL.into_iter().zip(FILES) {
            let s = load(kind, bytes).unwrap();
            assert_eq!(s.reference, format!("pneuma/{}@1", kind.name()));
            assert!(matches!(s.ext, Type::Object(_)));
        }
        // A file read as another kind's names that kind's ref and kind.
        assert!(load(Kind::Prompt, FILES[Kind::Turn as usize]).is_err());
    }

    #[test]
    fn a_file_that_names_another_kind_or_profile_is_refused() {
        for (from, to) in [
            (
                "\"schema\": \"pneuma/turn@1\"",
                "\"schema\": \"pneuma/turn@2\"",
            ),
            ("\"kind\": \"turn\"", "\"kind\": \"prompt\""),
            ("\"profile\": \"pneuma/0\"", "\"profile\": \"pneuma/1\""),
        ] {
            assert!(
                load(Kind::Turn, planted(Kind::Turn, from, to)).is_err(),
                "{to}"
            );
        }
    }

    #[test]
    fn an_unknown_value_is_refused() {
        for (kind, from, to) in [
            (Kind::Turn, "\"content\": \"blob\"", "\"content\": \"text\""),
            (Kind::Turn, "\"content\": \"blob\"", "\"content\": 1"),
            (Kind::Turn, "\"at\": \"clock\"", "\"at\": \"wall\""),
            (Kind::Turn, "\"prev\": \"none\"", "\"prev\": \"keeps\""),
            (Kind::Turn, "\"self\"", "\"own\""),
            (Kind::Turn, "\"self\"", "1"),
            (Kind::Turn, "\"service\"\n", "\"robot\"\n"),
            (Kind::Turn, "\"scope\": \"key\"", "\"scope\": \"word\""),
            (Kind::Turn, "\"scope\": \"key\"", "\"scope\": 7"),
            (
                Kind::Turn,
                "\"scope\": \"key\"",
                "\"scope\": {\"enum\": \"key\"}",
            ),
            (
                Kind::Turn,
                "\"scope\": \"key\"",
                "\"scope\": {\"enum\": [1]}",
            ),
            (
                Kind::Turn,
                "\"scope\": \"key\"",
                "\"scope\": {\"object\": []}",
            ),
            (
                Kind::Turn,
                "\"scope\": \"key\"",
                "\"scope\": {\"other\": \"key\"}",
            ),
            (Kind::Turn, "\"min\": 0", "\"min\": -1"),
            (Kind::Turn, "\"min\": 0", "\"min\": 0.5"),
            (Kind::Turn, "\"min\": 0", "\"min\": \"0\""),
            (Kind::Turn, "\"set\": true", "\"set\": false"),
            (Kind::Turn, "\"set\": true", "\"set\": 1"),
            (Kind::Turn, "\"ext\": {", "\"ext\": [], \"x\": {"),
            (Kind::Turn, "\"inline\": null", "\"inline\": {}"),
            (Kind::Use, "\"inline\": {", "\"inline\": null, \"x\": {"),
        ] {
            assert!(load(kind, planted(kind, from, to)).is_err(), "{to}");
        }
    }

    #[test]
    fn a_file_whose_bytes_are_not_the_layout_is_refused() {
        let leak =
            |text: String| -> &'static [u8] { Box::leak(text.into_bytes().into_boxed_slice()) };
        let turn = std::str::from_utf8(FILES[Kind::Turn as usize]).unwrap();
        for (what, bytes) in [
            (
                "line endings as a checkout may convert them",
                leak(turn.replace('\n', "\r\n")),
            ),
            ("one carriage return", leak(turn.replacen('\n', "\r\n", 1))),
            ("four-space indent", leak(turn.replace("  ", "    "))),
            ("no final newline", leak(turn.trim_end().to_string())),
            (
                "a space before a colon",
                leak(turn.replacen("\": ", "\" : ", 1)),
            ),
            (
                "members out of order",
                leak(turn.replacen(
                    "\"profile\": \"pneuma/0\",\n  \"kind\": \"turn\"",
                    "\"kind\": \"turn\",\n  \"profile\": \"pneuma/0\"",
                    1,
                )),
            ),
        ] {
            assert_ne!(bytes, FILES[Kind::Turn as usize], "{what}");
            assert!(load(Kind::Turn, bytes).is_err(), "{what}");
        }
        // Every committed file is its own layout.
        for (kind, bytes) in Kind::ALL.into_iter().zip(FILES) {
            let mut text = String::new();
            layout(&json::parse(bytes).unwrap(), 0, &mut text);
            assert_eq!(format!("{text}\n").as_bytes(), bytes, "{kind}");
        }
    }

    #[test]
    fn a_list_without_its_items_is_refused() {
        let bytes = planted(
            Kind::Turn,
            "\"list\": \"record\",\n      \"min\": 0,\n      \"max\": 1",
            "\"lists\": \"record\",\n      \"min\": 0,\n      \"max\": 1",
        );
        assert!(load(Kind::Turn, bytes).is_err());
    }

    #[test]
    fn lists_read_their_bounds_and_whether_they_are_sets() {
        let s = load(Kind::Turn, FILES[Kind::Turn as usize]).unwrap();
        let Type::Object(fields) = &s.ext else {
            panic!("an object")
        };
        let field = |name: &str| &fields.iter().find(|(n, _)| n == name).unwrap().1;
        assert_eq!(
            field("prompt"),
            &Type::List {
                item: Box::new(Type::Text(Form::Record)),
                min: 0,
                max: 1,
                set: false
            }
        );
        assert!(matches!(
            field("labels"),
            Type::List {
                max: 5,
                set: true,
                ..
            }
        ));
    }
}
