//! The profile check (contract section 5): every problem of an object
//! that CER's own object check has accepted, as (rule, JSON pointer).

use std::fmt;

use pneuma_evidence::json::Value;
use pneuma_evidence::time;

use crate::data::{order_key, Data};
use crate::forms::{self, agent_id, human_id, pair, parse_decimal, service_id};
use crate::kind::{ActorKind, ContentForm, Kind, PrevForm, SubjectType};
use crate::names::named;
use crate::record::{Actor, Content, Record, RecordId, Subject};
use crate::schema::{schema, Form, Type};
use crate::{BLOB_MEDIA, JSON_MEDIA, PROFILE, SYSTEM};

named! {
    /// The 25 rules of the profile check, in the order its problems sort
    /// (contract section 5.1). [`check_profile_without`] leaves one out.
    pub enum ProfileRule by code {
        /// 1: `op` is not `assert`.
        NotAssert = "not-assert",
        /// 2: `schema.ref` is not `pneuma/<kind>@1` for one of the 25 kinds.
        UnknownKind = "unknown-kind",
        /// 3: `schema.hash` is not the hash of the kind's schema file.
        SchemaHash = "schema-hash",
        /// 4: `subject.system` is not `pneuma`.
        SubjectSystem = "subject-system",
        /// 5: `subject.type` is not one of the kind's.
        SubjectType = "subject-type",
        /// 6: the key is not in its subject type's form.
        SubjectKey = "subject-key",
        /// 7: `actor.kind` is not one of the kind's.
        ActorKind = "actor-kind",
        /// 8: `actor.id` is not in its actor kind's form.
        ActorId = "actor-id",
        /// 9: an agent's `on_behalf_of` is not a human id, or another actor
        /// has one.
        OnBehalfOf = "on-behalf-of",
        /// 10: `at` has other than three fraction digits.
        AtForm = "at-form",
        /// 11: `prev` is not empty for a kind whose `prev` is `none`.
        PrevNotAllowed = "prev-not-allowed",
        /// 12: the media type, `inline` or `uri` is not the kind's content
        /// form.
        ContentForm = "content-form",
        /// 13: `ext` is missing or its keys are not exactly `pneuma/0`.
        ExtKeys = "ext-keys",
        /// 14: a field the table declares is missing.
        MissingField = "missing-field",
        /// 15: a field the table does not declare.
        UnknownField = "unknown-field",
        /// 16: a JSON number where a string, list or object belongs.
        JsonNumber = "json-number",
        /// 17: a JSON boolean where a string, list or object belongs.
        JsonBoolean = "json-boolean",
        /// 18: `null`, or a string, list or object where another belongs.
        WrongType = "wrong-type",
        /// 19: `""`.
        EmptyValue = "empty-value",
        /// 20: a decimal not in its form, or above 2^53 - 1.
        BadDecimal = "bad-decimal",
        /// 21: a string not in its enum.
        BadToken = "bad-token",
        /// 22: a string not in its type's form.
        BadFormat = "bad-format",
        /// 23: a list shorter than its `min` or longer than its `max`.
        ListSize = "list-size",
        /// 24: a set not strictly ascending, or `prev` not ascending.
        ListOrder = "list-order",
        /// 25: a rule-set record whose `inline.id`, `inline.engine`,
        /// `content.hash` or `subject.key` disagree with its profile data.
        RulesMismatch = "rules-mismatch",
    }
}

/// One problem: the rule an object breaks and where, as a JSON pointer
/// (RFC 6901) into the object. It holds no text from the object: its path
/// is made of the schema files' field names and list indices, and an
/// undeclared field is reported at the object that holds it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Problem {
    /// The rule broken.
    pub rule: ProfileRule,
    /// Where: `/ext/pneuma~10` is the profile data.
    pub pointer: String,
}

impl Problem {
    /// The rule's code, such as `bad-decimal`.
    pub fn code(&self) -> &'static str {
        self.rule.code()
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at {}", self.rule, self.pointer)
    }
}

/// The record an object holds, or every problem it has, sorted by the
/// rule's place in [`ProfileRule::ALL`], then by the pointer's bytes.
///
/// It runs after CER's `object::check` (CER `crates/evidence-core/src/object.rs:41`)
/// and ignores `id`, so a refused object can be checked before it is
/// sealed. On a value CER never checked, a member CER requires that no
/// profile rule names (`prev` as a list of hashes, `content.hash`) may be
/// missing; the result is then an empty problem list, not a record.
pub fn check_profile(v: &Value) -> Result<Record, Vec<Problem>> {
    let found = problems(v, None);
    if !found.is_empty() {
        return Err(found);
    }
    record_of(v).ok_or(found)
}

/// The problems of [`check_profile`] with one rule left out: the removal
/// seam (foundation 2.5). As the walk checker's seam does, it skips that
/// rule's condition rather than dropping its reports afterwards. Each
/// condition reads only the object, never another rule's verdict, and
/// where two would meet on one value the contract gives the value to one
/// of them (section 5.1), so the result is the full list less that rule's
/// reports, which the vector tests check for every rule and case. It gives
/// a list, not a record, since with some rules left out an object can pass
/// that no [`Record`] holds, such as one of an unknown kind or with a
/// number in its profile data. Only for showing that each rule decides
/// some case; never use it to judge an object.
pub fn check_profile_without(v: &Value, rule: ProfileRule) -> Vec<Problem> {
    problems(v, Some(rule))
}

/// A JSON pointer from its parts: `~` as `~0` and `/` as `~1`.
fn pointer(base: &str, part: &str) -> String {
    format!("{base}/{}", part.replace('~', "~0").replace('/', "~1"))
}

/// Where the profile data is.
fn data_pointer() -> String {
    pointer("", "ext") + &pointer("", PROFILE)
}

/// The problems found so far, and the rule left out, if any.
struct Found {
    problems: Vec<Problem>,
    without: Option<ProfileRule>,
}

impl Found {
    /// Whether a rule's condition runs: every rule's but the one left out.
    fn on(&self, rule: ProfileRule) -> bool {
        self.without != Some(rule)
    }

    /// Reports a rule broken at a pointer. Every caller has asked
    /// [`Found::on`] before it tested the rule's condition.
    fn push(&mut self, rule: ProfileRule, pointer: impl Into<String>) {
        self.problems.push(Problem {
            rule,
            pointer: pointer.into(),
        });
    }

    /// Reports a value of the wrong JSON type: one of `json-number`,
    /// `json-boolean` and `wrong-type`, by the value's own type.
    fn wrong_type(&mut self, value: &Value, at: &str) {
        let rule = type_rule(value);
        if self.on(rule) {
            self.push(rule, at);
        }
    }
}

fn text<'a>(v: Option<&'a Value>, member: &str) -> Option<&'a str> {
    v.and_then(|v| v.get(member)).and_then(Value::as_str)
}

/// An `at` as `format_millis` writes it: exactly three fraction digits, a
/// real UTC instant.
fn at_ok(at: Option<&str>) -> bool {
    at.is_some_and(|at| at.len() == 24 && time::parse(at).is_ok())
}

fn key_ok(subject: SubjectType, key: &str) -> bool {
    match subject {
        SubjectType::SelfKey | SubjectType::Session | SubjectType::Scope | SubjectType::Run => {
            forms::lower_hex(key, 32)
        }
        SubjectType::Record => Form::Record.holds(key),
        SubjectType::Pair => pair(key),
        SubjectType::Set => forms::set_id(key),
    }
}

fn actor_id_ok(kind: ActorKind, id: &str) -> bool {
    match kind {
        ActorKind::Agent => agent_id(id),
        ActorKind::Human => human_id(id),
        ActorKind::Service => service_id(id),
    }
}

/// The problem code for a value of the wrong JSON type.
fn type_rule(value: &Value) -> ProfileRule {
    match value {
        Value::Bool(_) => ProfileRule::JsonBoolean,
        Value::Number(_) => ProfileRule::JsonNumber,
        _ => ProfileRule::WrongType,
    }
}

/// Every problem of one value against its table type. The conditions on
/// one string are disjoint: `""` is only `empty-value`, and a decimal's
/// form is only `bad-decimal`'s, so leaving one rule out never hands its
/// value to another.
fn check_value(value: &Value, t: &Type, at: &str, out: &mut Found) {
    use ProfileRule::{BadDecimal, BadFormat, BadToken, EmptyValue, ListOrder, ListSize};
    match t {
        Type::Object(fields) => {
            let Some(members) = value.as_object() else {
                return out.wrong_type(value, at);
            };
            for (name, _) in fields {
                if out.on(ProfileRule::MissingField) && value.get(name).is_none() {
                    out.push(ProfileRule::MissingField, pointer(at, name));
                }
            }
            // An undeclared member's name is the object's own text, of any
            // length, so the report points at the object that holds it,
            // once, and never echoes the name (contract reading 28).
            if out.on(ProfileRule::UnknownField)
                && members
                    .iter()
                    .any(|(name, _)| !fields.iter().any(|(f, _)| f == name))
            {
                out.push(ProfileRule::UnknownField, at);
            }
            for (name, sub) in fields {
                if let Some(member) = value.get(name) {
                    check_value(member, sub, &pointer(at, name), out);
                }
            }
        }
        Type::List {
            item,
            min,
            max,
            set,
        } => {
            let Some(items) = value.as_array() else {
                return out.wrong_type(value, at);
            };
            for (i, member) in items.iter().enumerate() {
                check_value(member, item, &pointer(at, &i.to_string()), out);
            }
            if out.on(ListSize) && !(*min..=*max).contains(&items.len()) {
                out.push(ListSize, at);
            }
            if out.on(ListOrder) && *set {
                let keys: Vec<Vec<u8>> = items.iter().map(order_key).collect();
                if keys.windows(2).any(|w| w[0] >= w[1]) {
                    out.push(ListOrder, at);
                }
            }
        }
        Type::Enum(names) => match value.as_str() {
            None => out.wrong_type(value, at),
            Some(s) => {
                if out.on(EmptyValue) && s.is_empty() {
                    out.push(EmptyValue, at);
                }
                if out.on(BadToken) && !s.is_empty() && !names.iter().any(|n| n == s) {
                    out.push(BadToken, at);
                }
            }
        },
        Type::Text(form) => match value.as_str() {
            None => out.wrong_type(value, at),
            Some(s) => {
                let decimal = *form == Form::Decimal;
                if out.on(EmptyValue) && s.is_empty() {
                    out.push(EmptyValue, at);
                }
                if out.on(BadDecimal) && !s.is_empty() && decimal && parse_decimal(s).is_none() {
                    out.push(BadDecimal, at);
                }
                if out.on(BadFormat) && !s.is_empty() && !decimal && !form.holds(s) {
                    out.push(BadFormat, at);
                }
            }
        },
    }
}

/// The kind a `schema.ref` names: `pneuma/<kind>@1` for one of the 25.
fn kind_of(reference: Option<&str>) -> Option<Kind> {
    reference
        .and_then(|r| r.strip_prefix("pneuma/"))
        .and_then(|r| r.strip_suffix("@1"))
        .and_then(Kind::from_name)
}

/// Every problem of an object, sorted, with the condition of `without`,
/// if it names a rule, never run: the removal seam. The log rules
/// (contract section 5.1) are not here: they need the log.
fn problems(v: &Value, without: Option<ProfileRule>) -> Vec<Problem> {
    use ProfileRule as R;
    let mut out = Found {
        problems: Vec::new(),
        without,
    };
    let subject = v.get("subject");
    if out.on(R::NotAssert) && text(Some(v), "op") != Some("assert") {
        out.push(R::NotAssert, "/op");
    }
    if out.on(R::SubjectSystem) && text(subject, "system") != Some(SYSTEM) {
        out.push(R::SubjectSystem, "/subject/system");
    }
    if out.on(R::AtForm) && !at_ok(text(Some(v), "at")) {
        out.push(R::AtForm, "/at");
    }
    let ext = v.get("ext").and_then(Value::as_object);
    if out.on(R::ExtKeys) && !matches!(ext, Some([(key, _)]) if key == PROFILE) {
        out.push(R::ExtKeys, "/ext");
    }
    // Without a kind there is no table to check the rest against, whether
    // or not unknown-kind is left out.
    let Some(kind) = kind_of(text(v.get("schema"), "ref")) else {
        if out.on(R::UnknownKind) {
            out.push(R::UnknownKind, "/schema/ref");
        }
        return sorted(out);
    };
    let spec = schema(kind);
    if out.on(R::SchemaHash) && text(v.get("schema"), "hash") != Some(spec.hash.as_str()) {
        out.push(R::SchemaHash, "/schema/hash");
    }
    let stype = text(subject, "type").and_then(SubjectType::from_name);
    if out.on(R::SubjectType) && !stype.is_some_and(|s| spec.subjects.contains(&s)) {
        out.push(R::SubjectType, "/subject/type");
    }
    // A key has a form to check only under a subject type the profile
    // knows, whether or not it is one of this kind's.
    if let Some(stype) = stype {
        if out.on(R::SubjectKey) && !text(subject, "key").is_some_and(|key| key_ok(stype, key)) {
            out.push(R::SubjectKey, "/subject/key");
        }
    }
    let actor = v.get("actor");
    let akind = text(actor, "kind").and_then(ActorKind::from_name);
    if out.on(R::ActorKind) && !akind.is_some_and(|a| spec.actors.contains(&a)) {
        out.push(R::ActorKind, "/actor/kind");
    }
    let id = text(actor, "id");
    if out.on(R::ActorId) && !akind.is_some_and(|a| id.is_some_and(|id| actor_id_ok(a, id))) {
        out.push(R::ActorId, "/actor/id");
    }
    let sponsor = actor.and_then(|a| a.get("on_behalf_of"));
    let sponsor_ok = match akind {
        Some(ActorKind::Agent) => sponsor.and_then(Value::as_str).is_some_and(human_id),
        _ => sponsor.is_none(),
    };
    if out.on(R::OnBehalfOf) && !sponsor_ok {
        out.push(R::OnBehalfOf, "/actor/on_behalf_of");
    }
    let prev: Vec<&str> = v
        .get("prev")
        .and_then(Value::as_array)
        .map(|p| p.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    if out.on(R::PrevNotAllowed) && spec.prev == PrevForm::Empty && !prev.is_empty() {
        out.push(R::PrevNotAllowed, "/prev");
    }
    // prev's order whatever the kind's prev form, so it never waits on
    // prev-not-allowed.
    if out.on(R::ListOrder) && prev.windows(2).any(|w| w[0] >= w[1]) {
        out.push(R::ListOrder, "/prev");
    }
    let content = v.get("content");
    let want = match spec.content {
        ContentForm::Blob => BLOB_MEDIA,
        ContentForm::Inline | ContentForm::RuleSet => JSON_MEDIA,
    };
    let inline = content.and_then(|c| c.get("inline"));
    if out.on(R::ContentForm)
        && (text(content, "media_type") != Some(want)
            || content.and_then(|c| c.get("uri")).is_some()
            || inline.is_some() != (want == JSON_MEDIA))
    {
        out.push(R::ContentForm, "/content");
    }
    let data = v.get("ext").and_then(|e| e.get(PROFILE));
    if let (Some(data), Some(_)) = (data, ext) {
        check_value(data, &spec.ext, &data_pointer(), &mut out);
    }
    if let (Some(table), Some(inline)) = (&spec.inline, inline) {
        check_value(inline, table, "/content/inline", &mut out);
    }
    if out.on(R::RulesMismatch) && spec.content == ContentForm::RuleSet {
        if let Some(data @ Value::Object(_)) = data {
            let agrees = inline.is_some_and(|i| {
                matches!(i, Value::Object(_))
                    && i.get("id") == data.get("set")
                    && i.get("engine") == data.get("engine")
            }) && content.and_then(|c| c.get("hash")) == data.get("hash")
                && subject.and_then(|s| s.get("key")) == data.get("set");
            if !agrees {
                out.push(R::RulesMismatch, data_pointer());
            }
        }
    }
    sorted(out)
}

fn sorted(found: Found) -> Vec<Problem> {
    let mut out = found.problems;
    out.sort_by(|a, b| (a.rule, a.pointer.as_bytes()).cmp(&(b.rule, b.pointer.as_bytes())));
    out
}

/// The record of an object that has no problem.
fn record_of(v: &Value) -> Option<Record> {
    let kind = kind_of(text(v.get("schema"), "ref"))?;
    let subject = v.get("subject");
    let actor = v.get("actor");
    let id = || text(actor, "id").map(str::to_string);
    let actor = match text(actor, "kind").and_then(ActorKind::from_name)? {
        ActorKind::Service => Actor::Service,
        ActorKind::Human => Actor::Human { id: id()? },
        ActorKind::Agent => Actor::Agent {
            id: id()?,
            on_behalf_of: text(actor, "on_behalf_of")?.to_string(),
        },
    };
    let content = v.get("content")?;
    let content = match kind.content() {
        ContentForm::Blob => Content::Blob {
            hash: text(Some(content), "hash")?.to_string(),
        },
        ContentForm::Inline => Content::Inline(Data::from_value(content.get("inline")?)?),
        ContentForm::RuleSet => Content::RuleSet(content.get("inline")?.clone()),
    };
    Some(Record {
        kind,
        subject: Subject {
            kind: text(subject, "type").and_then(SubjectType::from_name)?,
            key: text(subject, "key")?.to_string(),
        },
        actor,
        at: text(Some(v), "at")?.to_string(),
        prev: v
            .get("prev")?
            .as_array()?
            .iter()
            .map(|id| id.as_str().and_then(RecordId::parse))
            .collect::<Option<_>>()?,
        content,
        data: Data::from_value(v.get("ext")?.get(PROFILE)?)?,
    })
}
