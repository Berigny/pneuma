//! The scenario format `pneuma-scenario/0` (contract sections 2 and 3): a
//! text's bytes, decimal strings, and the check of a scenario's form, each
//! refusal in the reference's order (`tools/ref/synth.py`).

use serde_json::{Map, Value};

use crate::error::ScenarioError;
use crate::words::words;

/// The format's name, a scenario's `format` member.
pub const FORMAT: &str = "pneuma-scenario/0";

/// The steps the runner takes.
pub const STEPS: [&str; 13] = [
    "capture",
    "paste",
    "idle",
    "recall",
    "clock",
    "export",
    "verify",
    "expect",
    "checkpoint",
    "erase",
    "backup",
    "anchor",
    "restore",
];

/// Which anchor file a `restore` step opens the vault with: the last one
/// an `anchor` step wrote, or none.
pub const RESTORE_ANCHORS: [&str; 2] = ["last", "none"];

/// The foundation's other steps, refused with `later-step` (reading 3).
pub const LATER: [&str; 10] = [
    "card",
    "get",
    "brief",
    "reply",
    "act",
    "place",
    "retract",
    "supersede",
    "contradict",
    "taint",
];

/// The edits a plant makes (section 5).
pub const PLANTS: [&str; 2] = ["blob-byte", "object-row"];

/// What a `verify` step checks.
pub const TARGETS: [&str; 2] = ["vault", "export"];

/// The hook events a `capture` step delivers.
pub const EVENTS: [&str; 5] = ["prompt", "stop", "display", "tool", "end"];

/// The setup's members, all required.
pub const SETUP: [&str; 12] = [
    "name",
    "client",
    "scope",
    "caller",
    "vault_seed",
    "capture_seed",
    "signer_seed",
    "recovery",
    "setting_at",
    "vault_clock",
    "capture_clock",
    "clock",
];

/// A decimal string's value, below `below`: `0` or digits with no leading
/// zero. `bad-decimal` otherwise.
pub fn decimal(v: &Value, at: &str, below: u128) -> Result<u128, ScenarioError> {
    let bad = || ScenarioError::new("bad-decimal", at);
    let s = v.as_str().ok_or_else(bad)?;
    // An empty string has no digit that is not one, and does not parse.
    let digits = s.bytes().all(|b| b.is_ascii_digit());
    if !digits || (s.len() > 1 && s.starts_with('0')) {
        return Err(bad());
    }
    match s.parse::<u128>() {
        Ok(n) if n < below => Ok(n),
        _ => Err(bad()),
    }
}

/// A decimal string's value as a u64, below `below`.
pub fn decimal_u64(v: &Value, at: &str, below: u128) -> Result<u64, ScenarioError> {
    let n = decimal(v, at, below)?;
    u64::try_from(n).map_err(|_| ScenarioError::new("bad-decimal", at))
}

fn is_hex(s: &str) -> bool {
    s.len().is_multiple_of(2) && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn unhex(s: &str) -> Vec<u8> {
    s.as_bytes()
        .chunks(2)
        .map(|p| {
            let digit = |b: u8| match b {
                b'0'..=b'9' => b - b'0',
                _ => b - b'a' + 10,
            };
            digit(p[0]) * 16 + digit(p[1])
        })
        .collect()
}

/// A hex string's bytes; `bad-member` unless it is lowercase hex of whole
/// bytes, at least one.
pub fn hex_bytes(v: &Value, at: &str) -> Result<Vec<u8>, ScenarioError> {
    match v.as_str() {
        Some(s) if !s.is_empty() && is_hex(s) => Ok(unhex(s)),
        _ => Err(ScenarioError::new("bad-member", at)),
    }
}

fn piece(spec: &Value, at: &str) -> Result<Vec<u8>, ScenarioError> {
    let bad = || ScenarioError::new("bad-text", at);
    match spec {
        Value::String(s) => {
            if s.bytes().all(|b| (0x20..0x7f).contains(&b)) {
                Ok(s.as_bytes().to_vec())
            } else {
                Err(bad())
            }
        }
        Value::Object(m) if m.len() == 1 && m.contains_key("words") => {
            let w = m["words"].as_object().ok_or_else(bad)?;
            if w.len() != 2 || !w.contains_key("seed") || !w.contains_key("count") {
                return Err(bad());
            }
            let seed = decimal_u64(&w["seed"], at, 1 << 64)?;
            let count = decimal_u64(&w["count"], at, 1 << 16)?;
            Ok(words(seed, count)?.into_bytes())
        }
        Value::Object(m)
            if m.contains_key("utf8_hex") && m.keys().all(|k| k == "utf8_hex" || k == "note") =>
        {
            let h = m["utf8_hex"].as_str().ok_or_else(bad)?;
            if !is_hex(h) || m.get("note").is_some_and(|n| !n.is_string()) {
                return Err(bad());
            }
            let bytes = unhex(h);
            if std::str::from_utf8(&bytes).is_err() {
                return Err(bad());
            }
            Ok(bytes)
        }
        _ => Err(bad()),
    }
}

/// A text's bytes (section 2.3): a printable ASCII string, a `utf8_hex`
/// carrier, a words spec, or a list of those joined with nothing between.
pub fn text(spec: &Value, at: &str) -> Result<Vec<u8>, ScenarioError> {
    match spec {
        Value::Array(parts) => {
            let mut out = Vec::new();
            for (i, p) in parts.iter().enumerate() {
                out.extend(piece(p, &format!("{at}[{i}]"))?);
            }
            Ok(out)
        }
        _ => piece(spec, at),
    }
}

/// `bad-member` unless `v` is an object holding every required member and
/// no member that is neither required nor optional.
fn members<'v>(
    v: &'v Value,
    required: &[&str],
    optional: &[&str],
    at: &str,
) -> Result<&'v Map<String, Value>, ScenarioError> {
    let m = v
        .as_object()
        .ok_or_else(|| ScenarioError::new("bad-member", at))?;
    let missing = required.iter().any(|r| !m.contains_key(*r));
    let extra = m
        .keys()
        .any(|k| !required.contains(&k.as_str()) && !optional.contains(&k.as_str()));
    if missing || extra {
        return Err(ScenarioError::new("bad-member", at));
    }
    Ok(m)
}

fn event(e: &Value, at: &str) -> Result<(), ScenarioError> {
    let kind = e.get("event").and_then(Value::as_str);
    let Some(kind) = kind.filter(|k| EVENTS.contains(k)) else {
        return Err(ScenarioError::new("bad-member", &format!("{at}.event")));
    };
    let m = match kind {
        "end" => members(e, &["event", "session"], &["client"], at)?,
        "tool" => {
            let m = members(
                e,
                &["event", "session", "turn", "kind", "input", "output"],
                &["client"],
                at,
            )?;
            for part in ["input", "output"] {
                let where_ = format!("{at}.{part}");
                let p = members(&m[part], &["form", "text"], &[], &where_)?;
                if !matches!(p["form"].as_str(), Some("text" | "json")) {
                    return Err(ScenarioError::new("bad-member", &format!("{where_}.form")));
                }
                text(&p["text"], &format!("{where_}.text"))?;
            }
            m
        }
        _ => {
            let m = members(
                e,
                &["event", "session", "turn", "text"],
                &["client", "event_id", "labels", "origin"],
                at,
            )?;
            text(&m["text"], &format!("{at}.text"))?;
            m
        }
    };
    for name in ["session", "turn", "kind", "event_id", "client", "origin"] {
        if m.get(name).is_some_and(|v| !v.is_string()) {
            return Err(ScenarioError::new("bad-member", &format!("{at}.{name}")));
        }
    }
    Ok(())
}

/// Check one step's form.
pub fn step(s: &Value, at: &str) -> Result<(), ScenarioError> {
    let Some(name) = s.get("step").and_then(Value::as_str) else {
        return Err(ScenarioError::new("bad-step", at));
    };
    if LATER.contains(&name) {
        return Err(ScenarioError::new("later-step", &format!("{at}: {name}")));
    }
    if !STEPS.contains(&name) {
        return Err(ScenarioError::new("bad-step", &format!("{at}: {name}")));
    }
    let more: &[&str] = match name {
        "capture" => &["step", "event"],
        "paste" => &["step", "session", "id", "text"],
        "recall" => &["step", "query"],
        "clock" => &["step", "advance"],
        "verify" => &["step", "of"],
        "erase" => &["step", "record", "by"],
        "restore" => &["step", "secret", "anchor_file"],
        _ => &["step"],
    };
    let m = members(s, more, &["expect"], at)?;
    match name {
        "capture" => event(&m["event"], &format!("{at}.event"))?,
        "paste" => {
            for name in ["session", "id"] {
                if !m[name].is_string() {
                    return Err(ScenarioError::new("bad-member", &format!("{at}.{name}")));
                }
            }
            text(&m["text"], &format!("{at}.text"))?;
        }
        "recall" => {
            let where_ = format!("{at}.query");
            let q = members(
                &m["query"],
                &["text"],
                &["place", "includes", "cites", "limit"],
                &where_,
            )?;
            text(&q["text"], &format!("{where_}.text"))?;
            for name in ["place", "includes", "cites"] {
                if q.get(name).is_some_and(|v| !v.is_string()) {
                    return Err(ScenarioError::new(
                        "bad-member",
                        &format!("{where_}.{name}"),
                    ));
                }
            }
            if let Some(limit) = q.get("limit") {
                decimal(limit, &format!("{where_}.limit"), 1 << 32)?;
            }
        }
        "clock" => {
            decimal(&m["advance"], &format!("{at}.advance"), 1 << 53)?;
        }
        "verify" if !m["of"].as_str().is_some_and(|t| TARGETS.contains(&t)) => {
            return Err(ScenarioError::new("bad-member", &format!("{at}.of")));
        }
        "erase" => {
            if !m["record"].as_str().is_some_and(is_record_id) {
                return Err(ScenarioError::new("bad-member", &format!("{at}.record")));
            }
            if !is_person(&m["by"]) {
                return Err(ScenarioError::new("bad-member", &format!("{at}.by")));
            }
        }
        "restore" => {
            if !m["secret"]
                .as_str()
                .is_some_and(|s| s.len() == 64 && is_hex(s))
            {
                return Err(ScenarioError::new("bad-member", &format!("{at}.secret")));
            }
            if !m["anchor_file"]
                .as_str()
                .is_some_and(|a| RESTORE_ANCHORS.contains(&a))
            {
                return Err(ScenarioError::new(
                    "bad-member",
                    &format!("{at}.anchor_file"),
                ));
            }
        }
        _ => {}
    }
    Ok(())
}

/// A record id: `sha256:` and 64 lowercase hex.
fn is_record_id(s: &str) -> bool {
    s.strip_prefix("sha256:")
        .is_some_and(|h| h.len() == 64 && is_hex(h))
}

/// The person's id, for pastes and erasures: `human:` and 32 lowercase hex
/// (reading 16).
fn is_person(v: &Value) -> bool {
    v.as_str()
        .and_then(|s| s.strip_prefix("human:"))
        .is_some_and(|k| is_key(&Value::from(k)))
}

fn is_key(v: &Value) -> bool {
    v.as_str().is_some_and(|s| s.len() == 32 && is_hex(s))
}

fn time(v: &Value, at: &str) -> Result<(), ScenarioError> {
    match v.as_str().map(pneuma_evidence::time::parse) {
        Some(Ok(_)) => Ok(()),
        _ => Err(ScenarioError::new("bad-member", at)),
    }
}

/// Check a scenario's form (section 3): its members, its setup, each step
/// and each plant, in that order; the first problem is the refusal.
pub fn check(scenario: &Value) -> Result<(), ScenarioError> {
    let top = members(
        scenario,
        &["format", "name", "setup", "steps"],
        &["about", "names", "plants"],
        "$",
    )?;
    if top["format"].as_str() != Some(FORMAT) {
        return Err(ScenarioError::new("bad-format", "$.format"));
    }
    let setup = members(&top["setup"], &SETUP, &["person"], "$.setup")?;
    if setup.get("person").is_some_and(|p| !is_person(p)) {
        return Err(ScenarioError::new("bad-member", "$.setup.person"));
    }
    for name in ["vault_seed", "capture_seed", "signer_seed", "recovery"] {
        hex_bytes(&setup[name], &format!("$.setup.{name}"))?;
    }
    for name in ["signer_seed", "recovery"] {
        if setup[name].as_str().map(str::len) != Some(64) {
            return Err(ScenarioError::new("bad-member", &format!("$.setup.{name}")));
        }
    }
    for name in ["scope", "caller"] {
        if !is_key(&setup[name]) {
            return Err(ScenarioError::new("bad-member", &format!("$.setup.{name}")));
        }
    }
    for name in ["setting_at", "clock"] {
        time(&setup[name], &format!("$.setup.{name}"))?;
    }
    for name in ["vault_clock", "capture_clock"] {
        let at = format!("$.setup.{name}");
        let list = setup[name]
            .as_array()
            .ok_or_else(|| ScenarioError::new("bad-member", &at))?;
        for (i, t) in list.iter().enumerate() {
            time(t, &format!("{at}[{i}]"))?;
        }
    }
    let steps = top["steps"]
        .as_array()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| ScenarioError::new("bad-step", "$.steps"))?;
    for (i, s) in steps.iter().enumerate() {
        step(s, &format!("$.steps[{i}]"))?;
    }
    let plants = match top.get("plants") {
        Some(p) => p
            .as_array()
            .ok_or_else(|| ScenarioError::new("bad-plant", "$.plants"))?
            .as_slice(),
        None => &[],
    };
    for (i, p) in plants.iter().enumerate() {
        let at = format!("$.plants[{i}]");
        let m = members(p, &["plant", "record", "after", "steps"], &[], &at)?;
        if !m["plant"].as_str().is_some_and(|k| PLANTS.contains(&k)) {
            return Err(ScenarioError::new("bad-plant", &format!("{at}.plant")));
        }
        let after = decimal(&m["after"], &format!("{at}.after"), 1 << 64)?;
        if after > steps.len() as u128 {
            return Err(ScenarioError::new("bad-plant", &format!("{at}.after")));
        }
        let plant_steps = m["steps"]
            .as_array()
            .ok_or_else(|| ScenarioError::new("bad-plant", &format!("{at}.steps")))?;
        for (j, s) in plant_steps.iter().enumerate() {
            step(s, &format!("{at}.steps[{j}]"))?;
        }
    }
    Ok(())
}

/// A scenario whose form is checked.
#[derive(Clone, Debug, PartialEq)]
pub struct Scenario(Value);

impl Scenario {
    /// Parse and check a scenario's text: `bad-format` when it is not JSON.
    pub fn parse(text: &str) -> Result<Scenario, ScenarioError> {
        let v: Value =
            serde_json::from_str(text).map_err(|_| ScenarioError::new("bad-format", "$"))?;
        Scenario::from_value(v)
    }

    /// Check a scenario's value.
    pub fn from_value(v: Value) -> Result<Scenario, ScenarioError> {
        check(&v)?;
        Ok(Scenario(v))
    }

    /// The whole value.
    pub fn value(&self) -> &Value {
        &self.0
    }

    /// The setup.
    pub fn setup(&self) -> &Value {
        &self.0["setup"]
    }

    /// The steps.
    pub fn steps(&self) -> &[Value] {
        self.0["steps"].as_array().map_or(&[], Vec::as_slice)
    }

    /// The plants.
    pub fn plants(&self) -> &[Value] {
        self.0
            .get("plants")
            .and_then(Value::as_array)
            .map_or(&[], Vec::as_slice)
    }

    /// A record id the scenario names, such as `b` for turn B.
    pub fn name(&self, label: &str) -> Option<&str> {
        self.0.get("names")?.get(label)?.as_str()
    }
}
