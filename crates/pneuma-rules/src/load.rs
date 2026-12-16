//! Loading a rule set from TOML (`docs/contracts/reason.md`, section 1).
//!
//! Phase 1 reads the document: its keys, types, names, kinds, tokens and
//! atom syntax, and repeats within one array. Phase 2 runs only when phase 1
//! found nothing, and checks what one entry says about another. A refused
//! set is a [`LoadError`] holding every code found, in [`LoadCode::ALL`]
//! order. Each function below names the step of the Python reference
//! (`tools/ref/reason.py`) it matches.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use toml::{Table, Value};

use crate::set::{
    status_of, Atom, Conflict, ConflictForm, Engine, Kind, Limits, Origin, Outranks, Overturn,
    Predicate, Rule, RuleKind, RuleSet,
};
use crate::syntax::{
    is_constant, is_name, is_predicate_name, is_set_id, is_token, is_value, is_var, is_variable,
    COMPARISONS, SAFE_INT, UNDECIDED,
};
use crate::{text, Param};

/// Why a text is not a rule set (section 1.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LoadCode {
    /// Text that is not TOML 1.0 every reader reads alike.
    NotToml,
    /// A key a table does not have.
    UnknownMember,
    /// A required key missing.
    MissingMember,
    /// A value of the wrong TOML type, a float parameter included.
    WrongType,
    /// An `id` not of the form `pneuma-rules-<name>/<n>`.
    BadId,
    /// An `engine` other than `pneuma-reason/0` or `pneuma-reason/1`.
    WrongEngine,
    /// A name that breaks section 1.2.
    BadName,
    /// An unknown kind, or an enum kind or enum list naming no declared enum.
    BadKind,
    /// A constant not of its kind, a bad token, an integer out of range, an
    /// unknown origin or rule kind, an empty enum or target list, an enum
    /// list's value its enum lacks, or a flag on the wrong origin.
    BadValue,
    /// A repeat: two predicates with one name, or one value twice within an
    /// enum, enum list, target list, key or body.
    Duplicate,
    /// A malformed atom.
    BadAtom,
    /// A variable of two kinds, a comparison over a variable that is not a
    /// count, or a pair conflict whose keys' kinds differ.
    KindMismatch,
    /// A comparison whose variable no predicate atom of its body binds, or
    /// a status built-in with a variable no predicate or `undecided` atom of
    /// its body binds.
    UnboundComparison,
    /// A comparison naming no integer or decimal parameter.
    UnknownParam,
    /// A key position outside its predicate's arity, negative or past
    /// 2^53 - 1; a pair's keys of different lengths; a pair with `a` equal
    /// to `b`.
    BadKey,
}

impl LoadCode {
    /// Every code, in the contract's order.
    pub const ALL: [LoadCode; 15] = [
        LoadCode::NotToml,
        LoadCode::UnknownMember,
        LoadCode::MissingMember,
        LoadCode::WrongType,
        LoadCode::BadId,
        LoadCode::WrongEngine,
        LoadCode::BadName,
        LoadCode::BadKind,
        LoadCode::BadValue,
        LoadCode::Duplicate,
        LoadCode::BadAtom,
        LoadCode::KindMismatch,
        LoadCode::UnboundComparison,
        LoadCode::UnknownParam,
        LoadCode::BadKey,
    ];

    /// The code's kebab-case spelling.
    pub fn code(self) -> &'static str {
        match self {
            LoadCode::NotToml => "not-toml",
            LoadCode::UnknownMember => "unknown-member",
            LoadCode::MissingMember => "missing-member",
            LoadCode::WrongType => "wrong-type",
            LoadCode::BadId => "bad-id",
            LoadCode::WrongEngine => "wrong-engine",
            LoadCode::BadName => "bad-name",
            LoadCode::BadKind => "bad-kind",
            LoadCode::BadValue => "bad-value",
            LoadCode::Duplicate => "duplicate",
            LoadCode::BadAtom => "bad-atom",
            LoadCode::KindMismatch => "kind-mismatch",
            LoadCode::UnboundComparison => "unbound-comparison",
            LoadCode::UnknownParam => "unknown-param",
            LoadCode::BadKey => "bad-key",
        }
    }
}

impl fmt::Display for LoadCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// A text that is not a rule set: every code found, in [`LoadCode::ALL`]
/// order. It names codes only, never the text.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{}", self.codes.iter().map(|c| c.code()).collect::<Vec<_>>().join(", "))]
pub struct LoadError {
    codes: Vec<LoadCode>,
}

impl LoadError {
    fn new(codes: BTreeSet<LoadCode>) -> LoadError {
        LoadError {
            codes: codes.into_iter().collect(),
        }
    }

    /// Every code found, in [`LoadCode::ALL`] order, none twice.
    pub fn codes(&self) -> &[LoadCode] {
        &self.codes
    }
}

type Codes = BTreeSet<LoadCode>;

/// Read a rule set from TOML text: `parse_toml`.
pub fn parse_toml(text: &str) -> Result<RuleSet, LoadError> {
    let Some(data) = text::read(text) else {
        return Err(LoadError::new(BTreeSet::from([LoadCode::NotToml])));
    };
    load(&data)
}

const TOP: [&str; 10] = [
    "id",
    "engine",
    "enums",
    "params",
    "predicate",
    "rule",
    "overturn",
    "conflict",
    "outranks",
    "limits",
];
const LIMITS: [&str; 3] = ["max_facts", "max_candidates", "max_held"];

/// An integer, never a boolean: `_int`.
fn int(value: &Value) -> Option<i64> {
    value.as_integer()
}

/// `_members`: unknown keys, then missing required ones.
fn members(entry: &Table, allowed: &[&str], required: &[&str], codes: &mut Codes) {
    if entry.keys().any(|k| !allowed.contains(&k.as_str())) {
        codes.insert(LoadCode::UnknownMember);
    }
    if required.iter().any(|k| !entry.contains_key(*k)) {
        codes.insert(LoadCode::MissingMember);
    }
}

/// `_tables`: the entries of an array of tables.
fn tables<'d>(data: &'d Table, key: &str, codes: &mut Codes) -> Vec<&'d Table> {
    let Some(value) = data.get(key) else {
        return Vec::new();
    };
    let Some(items) = value.as_array() else {
        codes.insert(LoadCode::WrongType);
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in items {
        match item.as_table() {
            Some(entry) => out.push(entry),
            None => {
                codes.insert(LoadCode::WrongType);
            }
        }
    }
    out
}

/// `_string`: a string member, `None` when absent or of another type.
fn string(entry: &Table, key: &str, codes: &mut Codes) -> Option<String> {
    let value = entry.get(key)?;
    match value.as_str() {
        Some(s) => Some(s.to_string()),
        None => {
            codes.insert(LoadCode::WrongType);
            None
        }
    }
}

/// `_flag`: a boolean member, false when absent.
fn flag(entry: &Table, key: &str, codes: &mut Codes) -> bool {
    match entry.get(key) {
        None => false,
        Some(Value::Boolean(b)) => *b,
        Some(_) => {
            codes.insert(LoadCode::WrongType);
            false
        }
    }
}

/// A list of strings, or `None` when the value is not one.
fn strings(value: &Value) -> Option<Vec<String>> {
    value
        .as_array()?
        .iter()
        .map(|v| v.as_str().map(str::to_string))
        .collect()
}

fn has_repeat<T: Ord>(items: &[T]) -> bool {
    items.iter().collect::<BTreeSet<_>>().len() != items.len()
}

/// `_atom`: phase 1 of one atom, its shape and the syntax of its parts. A
/// status built-in is an atom only in a body under `pneuma-reason/1`.
fn atom(value: &Value, codes: &mut Codes, head: bool, reads: Engine) -> Option<Atom> {
    let Some(parts) = strings(value) else {
        codes.insert(LoadCode::WrongType);
        return None;
    };
    let Some((first, args)) = parts.split_first() else {
        codes.insert(LoadCode::BadAtom);
        return None;
    };
    if !head && COMPARISONS.contains(&first.as_str()) {
        if let [var, param] = args {
            if is_variable(var) && is_name(param) {
                return Some(Atom::new(parts));
            }
        }
        codes.insert(LoadCode::BadAtom);
        return None;
    }
    let ok = match (first.strip_prefix(UNDECIDED), status_of(first)) {
        (Some(conflict), _) if !head => is_name(conflict),
        (_, Some((_, claim))) if !head && reads == Engine::Reason1 => is_name(claim),
        _ => is_predicate_name(first),
    };
    if !ok {
        codes.insert(LoadCode::BadAtom);
        return None;
    }
    let mut good = true;
    for arg in args {
        if is_var(arg) {
            if !is_variable(arg) {
                codes.insert(LoadCode::BadAtom);
                return None;
            }
        } else if !is_constant(arg) {
            codes.insert(LoadCode::BadValue);
            good = false;
        }
    }
    good.then(|| Atom::new(parts))
}

/// `_body`: the valid atoms of a body; a repeat among them is `duplicate`.
fn body(value: &Value, codes: &mut Codes, reads: Engine) -> Vec<Atom> {
    let Some(items) = value.as_array() else {
        codes.insert(LoadCode::WrongType);
        return Vec::new();
    };
    let atoms: Vec<Atom> = items
        .iter()
        .filter_map(|item| atom(item, codes, false, reads))
        .collect();
    if has_repeat(&atoms) {
        codes.insert(LoadCode::Duplicate);
    }
    atoms
}

/// `_names`: a list of names, each checked, none twice.
fn names(value: &Value, codes: &mut Codes) -> Vec<String> {
    let Some(items) = strings(value) else {
        codes.insert(LoadCode::WrongType);
        return Vec::new();
    };
    if items.iter().any(|n| !is_name(n)) {
        codes.insert(LoadCode::BadName);
    }
    if has_repeat(&items) {
        codes.insert(LoadCode::Duplicate);
    }
    items
}

/// `_positions`: key positions, from 0 to 2^53 - 1, none twice.
fn positions(value: &Value, codes: &mut Codes) -> Vec<u64> {
    let Some(items) = value
        .as_array()
        .and_then(|a| a.iter().map(int).collect::<Option<Vec<i64>>>())
    else {
        codes.insert(LoadCode::WrongType);
        return Vec::new();
    };
    if items.iter().any(|&k| !(0..=SAFE_INT).contains(&k)) {
        codes.insert(LoadCode::BadKey);
    }
    if has_repeat(&items) {
        codes.insert(LoadCode::Duplicate);
    }
    items.iter().map(|&k| k.unsigned_abs()).collect()
}

/// An entry as phase 1 reads it: `None` where the reference holds `None`.
struct DraftPredicate {
    name: Option<String>,
    args: Vec<String>,
    origin: Option<Origin>,
    model_writable: bool,
    counted: bool,
}

struct DraftRule {
    id: Option<String>,
    kind: Option<RuleKind>,
    head: Option<Atom>,
    body: Vec<Atom>,
}

struct DraftOverturn {
    id: Option<String>,
    targets: Vec<String>,
    body: Vec<Atom>,
}

enum DraftForm {
    Functional {
        predicate: Option<String>,
        key: Vec<u64>,
    },
    Pair {
        a: Option<String>,
        b: Option<String>,
        key_a: Vec<u64>,
        key_b: Vec<u64>,
    },
}

struct DraftConflict {
    id: Option<String>,
    form: DraftForm,
    may_be_undecided: bool,
}

/// `load`: phase 1, then phase 2 when phase 1 found nothing.
fn load(data: &Table) -> Result<RuleSet, LoadError> {
    let mut codes = Codes::new();
    members(data, &TOP, &["id", "engine", "limits"], &mut codes);

    let set_id = string(data, "id", &mut codes);
    if set_id.as_deref().is_some_and(|id| !is_set_id(id)) {
        codes.insert(LoadCode::BadId);
    }
    let engine_text = string(data, "engine", &mut codes);
    let engine = engine_text.as_deref().and_then(Engine::parse);
    if engine_text.is_some() && engine.is_none() {
        codes.insert(LoadCode::WrongEngine);
    }
    // What the text may hold: a set naming no engine it may name is read as
    // `pneuma-reason/0`'s.
    let reads = engine.unwrap_or(Engine::Reason0);

    let drafts = Drafts {
        set_id,
        engine,
        enums: load_enums(data, &mut codes),
        params: load_params(data, &mut codes),
        predicates: load_predicates(data, &mut codes, reads),
        rules: load_rules(data, &mut codes, reads),
        overturns: load_overturns(data, &mut codes, reads),
        conflicts: load_conflicts(data, &mut codes),
        outranks: load_outranks(data, &mut codes),
        limits: load_limits(data, &mut codes),
    };
    if !codes.is_empty() {
        return Err(LoadError::new(codes));
    }
    let rs = drafts
        .assemble()
        .ok_or_else(|| LoadError::new(BTreeSet::from([LoadCode::MissingMember])))?;
    references(&rs, &mut codes);
    if !codes.is_empty() {
        return Err(LoadError::new(codes));
    }
    Ok(rs)
}

/// A table member, or an empty table when absent; `wrong-type` when it is
/// not a table.
fn sub_table(data: &Table, key: &str, codes: &mut Codes) -> Table {
    match data.get(key) {
        None => Table::new(),
        Some(Value::Table(t)) => t.clone(),
        Some(_) => {
            codes.insert(LoadCode::WrongType);
            Table::new()
        }
    }
}

fn load_enums(data: &Table, codes: &mut Codes) -> Vec<(String, Vec<String>)> {
    let mut out = Vec::new();
    for (name, values) in &sub_table(data, "enums", codes) {
        if !is_name(name) {
            codes.insert(LoadCode::BadName);
        }
        let Some(values) = strings(values) else {
            codes.insert(LoadCode::WrongType);
            continue;
        };
        if values.is_empty() || values.iter().any(|v| !is_token(v)) {
            codes.insert(LoadCode::BadValue);
        }
        if has_repeat(&values) {
            codes.insert(LoadCode::Duplicate);
        }
        out.push((name.clone(), values));
    }
    out
}

fn load_params(data: &Table, codes: &mut Codes) -> Vec<(String, Option<Param>)> {
    let mut out = Vec::new();
    for (name, value) in &sub_table(data, "params", codes) {
        if !is_name(name) {
            codes.insert(LoadCode::BadName);
        }
        let param = match value {
            Value::Integer(n) => {
                if !(-SAFE_INT..=SAFE_INT).contains(n) {
                    codes.insert(LoadCode::BadValue);
                }
                Some(Param::Integer(*n))
            }
            Value::String(digits) => {
                if !crate::syntax::is_decimal(digits) {
                    codes.insert(LoadCode::BadValue);
                }
                Some(Param::Decimal(digits.clone()))
            }
            Value::Table(list) => {
                members(list, &["enum", "values"], &["enum", "values"], codes);
                let enum_name = string(list, "enum", codes);
                if enum_name.as_deref().is_some_and(|e| !is_name(e)) {
                    codes.insert(LoadCode::BadName);
                }
                let values = match list.get("values") {
                    None => Vec::new(),
                    Some(v) => strings(v).unwrap_or_else(|| {
                        codes.insert(LoadCode::WrongType);
                        Vec::new()
                    }),
                };
                if values.iter().any(|v| !is_token(v)) {
                    codes.insert(LoadCode::BadValue);
                }
                if has_repeat(&values) {
                    codes.insert(LoadCode::Duplicate);
                }
                enum_name.map(|enum_name| Param::EnumList {
                    enum_name,
                    values: values.into_iter().collect(),
                })
            }
            _ => {
                codes.insert(LoadCode::WrongType);
                None
            }
        };
        out.push((name.clone(), param));
    }
    out
}

fn load_predicates(data: &Table, codes: &mut Codes, reads: Engine) -> Vec<DraftPredicate> {
    let mut out = Vec::new();
    for entry in tables(data, "predicate", codes) {
        members(
            entry,
            &["name", "args", "origin", "model_writable", "counted"],
            &["name", "args", "origin"],
            codes,
        );
        let name = string(entry, "name", codes);
        if name.as_deref().is_some_and(|n| !is_predicate_name(n)) {
            codes.insert(LoadCode::BadName);
        }
        let args = match entry.get("args") {
            None => Vec::new(),
            Some(v) => strings(v).unwrap_or_else(|| {
                codes.insert(LoadCode::WrongType);
                Vec::new()
            }),
        };
        if args.iter().any(|k| Kind::parse(k).is_none()) {
            codes.insert(LoadCode::BadKind);
        }
        let origin_text = string(entry, "origin", codes);
        let origin = origin_text
            .as_deref()
            .and_then(|o| Origin::ALL.into_iter().find(|x| x.code() == o));
        // A request is `pneuma-reason/1`'s (reading 69), and so is a
        // reported fact (reading 73).
        let request_on_zero = origin == Some(Origin::Request) && reads != Engine::Reason1;
        let reported_on_zero = origin == Some(Origin::Reported) && reads != Engine::Reason1;
        if (origin_text.is_some() && origin.is_none()) || request_on_zero || reported_on_zero {
            codes.insert(LoadCode::BadValue);
        }
        let model_writable = flag(entry, "model_writable", codes);
        let counted = flag(entry, "counted", codes);
        if model_writable && origin.is_some_and(|o| !o.is_given()) {
            codes.insert(LoadCode::BadValue);
        }
        if counted && origin.is_some_and(|o| o != Origin::Derived) {
            codes.insert(LoadCode::BadValue);
        }
        out.push(DraftPredicate {
            name,
            args,
            origin,
            model_writable,
            counted,
        });
    }
    let named: Vec<&str> = out
        .iter()
        .filter_map(|p| p.name.as_deref())
        .filter(|n| is_name(n))
        .collect();
    if has_repeat(&named) {
        codes.insert(LoadCode::Duplicate);
    }
    out
}

fn load_rules(data: &Table, codes: &mut Codes, reads: Engine) -> Vec<DraftRule> {
    let mut out = Vec::new();
    for entry in tables(data, "rule", codes) {
        let all = ["id", "kind", "head", "body"];
        members(entry, &all, &all, codes);
        let id = string(entry, "id", codes);
        if id.as_deref().is_some_and(|i| !is_name(i)) {
            codes.insert(LoadCode::BadName);
        }
        let kind_text = string(entry, "kind", codes);
        let kind = match kind_text.as_deref() {
            Some("fixed") => Some(RuleKind::Fixed),
            Some("default") => Some(RuleKind::Default),
            Some(_) => {
                codes.insert(LoadCode::BadValue);
                None
            }
            None => None,
        };
        let head = entry.get("head").and_then(|h| atom(h, codes, true, reads));
        let body = entry
            .get("body")
            .map(|b| body(b, codes, reads))
            .unwrap_or_default();
        out.push(DraftRule {
            id,
            kind,
            head,
            body,
        });
    }
    out
}

fn load_overturns(data: &Table, codes: &mut Codes, reads: Engine) -> Vec<DraftOverturn> {
    let mut out = Vec::new();
    for entry in tables(data, "overturn", codes) {
        let all = ["id", "targets", "body"];
        members(entry, &all, &all, codes);
        let id = string(entry, "id", codes);
        if id.as_deref().is_some_and(|i| !is_name(i)) {
            codes.insert(LoadCode::BadName);
        }
        let targets = entry
            .get("targets")
            .map(|t| names(t, codes))
            .unwrap_or_default();
        // As the reference: a list that gives no target, through being empty
        // or not a list of strings, is also an empty target list.
        if targets.is_empty() && entry.get("targets").is_some_and(Value::is_array) {
            codes.insert(LoadCode::BadValue);
        }
        let body = entry
            .get("body")
            .map(|b| body(b, codes, reads))
            .unwrap_or_default();
        out.push(DraftOverturn { id, targets, body });
    }
    out
}

fn reserved_name(name: &Option<String>, codes: &mut Codes) {
    if name.as_deref().is_some_and(|n| !is_predicate_name(n)) {
        codes.insert(LoadCode::BadName);
    }
}

fn load_conflicts(data: &Table, codes: &mut Codes) -> Vec<DraftConflict> {
    let mut out = Vec::new();
    for entry in tables(data, "conflict", codes) {
        let functional = entry.contains_key("predicate");
        if functional {
            members(
                entry,
                &["id", "may_be_undecided", "predicate", "key"],
                &["id", "predicate", "key"],
                codes,
            );
        } else {
            members(
                entry,
                &["id", "may_be_undecided", "a", "b", "key_a", "key_b"],
                &["id", "a", "b", "key_a", "key_b"],
                codes,
            );
        }
        let id = string(entry, "id", codes);
        if id.as_deref().is_some_and(|i| !is_name(i)) {
            codes.insert(LoadCode::BadName);
        }
        let may_be_undecided = flag(entry, "may_be_undecided", codes);
        let keys = |key: &str, codes: &mut Codes| {
            entry
                .get(key)
                .map(|k| positions(k, codes))
                .unwrap_or_default()
        };
        let form = if functional {
            let predicate = string(entry, "predicate", codes);
            reserved_name(&predicate, codes);
            DraftForm::Functional {
                predicate,
                key: keys("key", codes),
            }
        } else {
            let a = string(entry, "a", codes);
            let b = string(entry, "b", codes);
            reserved_name(&a, codes);
            reserved_name(&b, codes);
            let key_a = keys("key_a", codes);
            let key_b = keys("key_b", codes);
            if key_a.len() != key_b.len() || (a.is_some() && a == b) {
                codes.insert(LoadCode::BadKey);
            }
            DraftForm::Pair { a, b, key_a, key_b }
        };
        out.push(DraftConflict {
            id,
            form,
            may_be_undecided,
        });
    }
    out
}

fn load_outranks(data: &Table, codes: &mut Codes) -> Vec<(Option<String>, Option<String>)> {
    let mut out = Vec::new();
    for entry in tables(data, "outranks", codes) {
        members(entry, &["higher", "lower"], &["higher", "lower"], codes);
        let higher = string(entry, "higher", codes);
        let lower = string(entry, "lower", codes);
        for name in [&higher, &lower] {
            if name.as_deref().is_some_and(|n| !is_name(n)) {
                codes.insert(LoadCode::BadName);
            }
        }
        out.push((higher, lower));
    }
    out
}

fn load_limits(data: &Table, codes: &mut Codes) -> [u64; 3] {
    let raw = sub_table(data, "limits", codes);
    if data.get("limits").is_some_and(Value::is_table) {
        members(&raw, &LIMITS, &LIMITS, codes);
    }
    let mut out = [0; 3];
    for (slot, name) in out.iter_mut().zip(LIMITS) {
        let value = match raw.get(name) {
            None => 0,
            Some(v) => int(v).unwrap_or_else(|| {
                codes.insert(LoadCode::WrongType);
                0
            }),
        };
        if !(0..=SAFE_INT).contains(&value) {
            codes.insert(LoadCode::BadValue);
        }
        *slot = value.unsigned_abs();
    }
    out
}

/// Everything phase 1 read.
struct Drafts {
    set_id: Option<String>,
    engine: Option<Engine>,
    enums: Vec<(String, Vec<String>)>,
    params: Vec<(String, Option<Param>)>,
    predicates: Vec<DraftPredicate>,
    rules: Vec<DraftRule>,
    overturns: Vec<DraftOverturn>,
    conflicts: Vec<DraftConflict>,
    outranks: Vec<(Option<String>, Option<String>)>,
    limits: [u64; 3],
}

impl Drafts {
    /// The set, once phase 1 found nothing. Every member a draft lacks
    /// would have been `missing-member` or `wrong-type`, so this gives
    /// `None` only if phase 1 missed one.
    fn assemble(self) -> Option<RuleSet> {
        let Drafts {
            set_id,
            engine,
            enums,
            params,
            predicates,
            rules,
            overturns,
            conflicts,
            outranks,
            limits,
        } = self;
        let mut preds = BTreeMap::new();
        for p in predicates {
            let name = p.name?;
            let args = p
                .args
                .iter()
                .map(|k| Kind::parse(k))
                .collect::<Option<Vec<_>>>()?;
            let predicate = Predicate {
                name: name.clone(),
                args,
                origin: p.origin?,
                model_writable: p.model_writable,
                counted: p.counted,
            };
            preds.insert(name, predicate);
        }
        let mut param_map = BTreeMap::new();
        for (name, param) in params {
            param_map.insert(name, param?);
        }
        let mut rule_list = Vec::new();
        for r in rules {
            rule_list.push(Rule {
                id: r.id?,
                kind: r.kind?,
                head: r.head?,
                body: r.body.into_iter().collect(),
            });
        }
        let mut overturn_list = Vec::new();
        for o in overturns {
            overturn_list.push(Overturn {
                id: o.id?,
                targets: o.targets.into_iter().collect(),
                body: o.body.into_iter().collect(),
            });
        }
        let mut conflict_list = Vec::new();
        for c in conflicts {
            let form = match c.form {
                DraftForm::Functional { predicate, key } => ConflictForm::Functional {
                    predicate: predicate?,
                    key,
                },
                DraftForm::Pair { a, b, key_a, key_b } => ConflictForm::Pair {
                    a: a?,
                    b: b?,
                    key_a,
                    key_b,
                },
            };
            conflict_list.push(Conflict {
                id: c.id?,
                form,
                may_be_undecided: c.may_be_undecided,
            });
        }
        let mut pairs = Vec::new();
        for (higher, lower) in outranks {
            pairs.push(Outranks {
                higher: higher?,
                lower: lower?,
            });
        }
        let [max_facts, max_candidates, max_held] = limits;
        Some(RuleSet {
            id: set_id?,
            engine: engine?,
            enums: enums
                .into_iter()
                .map(|(name, values)| (name, values.into_iter().collect()))
                .collect(),
            params: param_map,
            predicates: preds,
            rules: rule_list,
            overturns: overturn_list,
            conflicts: conflict_list,
            outranks: pairs,
            limits: Limits {
                max_facts,
                max_candidates,
                max_held,
            },
        })
    }
}

/// An atom's arity, and its arguments' kinds when known.
type Signature = (usize, Option<Vec<Kind>>);

/// What an atom's first element tells phase 2: its arity, and its
/// arguments' kinds when known. `None` when nothing is known: an undeclared
/// predicate, or a conflict id that names no single conflict
/// (`_signature`). A status built-in has its claim's signature.
fn signature(rs: &RuleSet, name: &str) -> Option<Signature> {
    let kinds_of = |p: &Predicate, key: &[u64]| -> Option<Vec<Kind>> {
        key.iter()
            .map(|&k| usize::try_from(k).ok().and_then(|k| p.args.get(k)).cloned())
            .collect()
    };
    if let Some(id) = name.strip_prefix(UNDECIDED) {
        let found: Vec<&Conflict> = rs.conflicts.iter().filter(|c| c.id == id).collect();
        let [c] = found[..] else {
            return None;
        };
        return Some(match &c.form {
            ConflictForm::Functional { predicate, key } => (
                key.len(),
                rs.predicates.get(predicate).and_then(|p| kinds_of(p, key)),
            ),
            ConflictForm::Pair { a, b, key_a, key_b } => [(a, key_a), (b, key_b)]
                .into_iter()
                .find_map(|(name, key)| {
                    let kinds = kinds_of(rs.predicates.get(name)?, key)?;
                    Some((key.len(), Some(kinds)))
                })
                .unwrap_or((key_a.len(), None)),
        });
    }
    let name = status_of(name).map_or(name, |(_, claim)| claim);
    rs.predicates
        .get(name)
        .map(|p| (p.args.len(), Some(p.args.clone())))
}

/// `_clause`: phase 2 of one rule (head and body) or overturn condition
/// (body alone). A status built-in is a test, as a comparison is: a
/// predicate or `undecided` atom of the body binds its variables.
fn clause(rs: &RuleSet, head: Option<&Atom>, body: &BTreeSet<Atom>, codes: &mut Codes) {
    let mut kinds: BTreeMap<&str, BTreeSet<&Kind>> = BTreeMap::new();
    let mut bound: BTreeSet<&str> = BTreeSet::new();
    let sigs: Vec<(&Atom, bool, Option<Signature>)> = head
        .map(|h| (h, false))
        .into_iter()
        .chain(body.iter().map(|a| (a, true)))
        .filter(|(a, _)| !a.is_comparison())
        .map(|(a, in_body)| (a, in_body, signature(rs, a.predicate())))
        .collect();
    for (atom, in_body, sig) in &sigs {
        if *in_body && atom.status().is_none() {
            bound.extend(atom.variables());
        }
        let Some((arity, arg_kinds)) = sig else {
            continue;
        };
        if atom.args().len() != *arity {
            codes.insert(LoadCode::BadAtom);
            continue;
        }
        let Some(arg_kinds) = arg_kinds else {
            continue;
        };
        for (arg, kind) in atom.args().iter().zip(arg_kinds) {
            if is_var(arg) {
                kinds.entry(arg).or_default().insert(kind);
            } else {
                let declared = match kind {
                    Kind::Enum(name) => rs.enums.contains_key(name),
                    _ => true,
                };
                if declared && !is_value(kind, arg, &rs.enums) {
                    codes.insert(LoadCode::BadValue);
                }
            }
        }
    }
    if kinds.values().any(|found| found.len() > 1) {
        codes.insert(LoadCode::KindMismatch);
    }
    let unbound = body
        .iter()
        .filter(|a| a.status().is_some())
        .any(|a| a.variables().any(|v| !bound.contains(v)));
    if unbound {
        codes.insert(LoadCode::UnboundComparison);
    }
    for atom in body.iter().filter(|a| a.is_comparison()) {
        let [var, param] = atom.args() else {
            continue;
        };
        if !bound.contains(var.as_str()) {
            codes.insert(LoadCode::UnboundComparison);
        } else if kinds
            .get(var.as_str())
            .is_some_and(|found| found.iter().any(|k| **k != Kind::Count))
        {
            codes.insert(LoadCode::KindMismatch);
        }
        if !matches!(
            rs.params.get(param),
            Some(Param::Integer(_) | Param::Decimal(_))
        ) {
            codes.insert(LoadCode::UnknownParam);
        }
    }
}

/// The kind of a predicate's argument at a key position.
fn arg_kind(p: &Predicate, k: u64) -> Option<&Kind> {
    usize::try_from(k).ok().and_then(|k| p.args.get(k))
}

/// `_references`: phase 2, what one entry says about another.
fn references(rs: &RuleSet, codes: &mut Codes) {
    for p in rs.predicates.values() {
        for kind in &p.args {
            if let Kind::Enum(name) = kind {
                if !rs.enums.contains_key(name) {
                    codes.insert(LoadCode::BadKind);
                }
            }
        }
    }
    for param in rs.params.values() {
        if let Param::EnumList { enum_name, values } = param {
            match rs.enums.get(enum_name) {
                None => {
                    codes.insert(LoadCode::BadKind);
                }
                Some(declared) => {
                    if !values.is_subset(declared) {
                        codes.insert(LoadCode::BadValue);
                    }
                }
            }
        }
    }
    let within = |p: &Predicate, key: &[u64]| {
        key.iter()
            .all(|&k| usize::try_from(k).is_ok_and(|k| k < p.args.len()))
    };
    for c in &rs.conflicts {
        match &c.form {
            ConflictForm::Functional { predicate, key } => {
                if rs
                    .predicates
                    .get(predicate)
                    .is_some_and(|p| !within(p, key))
                {
                    codes.insert(LoadCode::BadKey);
                }
            }
            ConflictForm::Pair { a, b, key_a, key_b } => {
                let pa = rs.predicates.get(a);
                let pb = rs.predicates.get(b);
                let in_a = pa.filter(|p| within(p, key_a));
                let in_b = pb.filter(|p| within(p, key_b));
                if (pa.is_some() && in_a.is_none()) || (pb.is_some() && in_b.is_none()) {
                    codes.insert(LoadCode::BadKey);
                }
                if let (Some(pa), Some(pb)) = (in_a, in_b) {
                    let differ = key_a
                        .iter()
                        .zip(key_b)
                        .any(|(&i, &j)| arg_kind(pa, i) != arg_kind(pb, j));
                    if differ {
                        codes.insert(LoadCode::KindMismatch);
                    }
                }
            }
        }
    }
    for r in &rs.rules {
        clause(rs, Some(&r.head), &r.body, codes);
    }
    for o in &rs.overturns {
        clause(rs, None, &o.body, codes);
    }
}
