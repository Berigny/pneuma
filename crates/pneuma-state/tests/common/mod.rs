//! Shared by the crate's tests: the vector files of
//! `spikes/vectors/state/`, their log items as typed values, each view and
//! state written as the vectors write them, and a log folded seq by seq
//! into the steps the vectors carry.

// Each test file uses the part it needs.
#![allow(dead_code)]
// Reads the vector files from disk, which the library never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

use std::collections::BTreeMap;
use std::path::PathBuf;

use pneuma_decide::Shipped;
use pneuma_grade::Factor;
use pneuma_profile::{
    seal, Actor, Content, Data, Kind, LogItem, MemFactLog, Record, RecordId, RunStamp, Seq,
    Subject, SubjectType,
};
use pneuma_state::{MadeState, RecordView, State};
use serde_json::{json, Value};

/// The repository's root.
pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The shipped sets, compiled in.
pub fn shipped() -> &'static Shipped {
    pneuma_decide::shipped().unwrap()
}

/// A vector file of the state contract.
pub fn read_json(name: &str) -> Value {
    let path = root().join("spikes/vectors/state").join(name);
    let value: Value =
        serde_json::from_slice(&std::fs::read(path).expect("vector file")).expect("vector JSON");
    assert_eq!(value["contract"], "state", "{name}");
    value
}

/// A vector file's cases.
pub fn cases(name: &str) -> Vec<Value> {
    read_json(name)["cases"].as_array().expect("cases").clone()
}

/// The case of a name, from the scripted sessions.
pub fn session(wanted: &str) -> Value {
    cases("sessions.json")
        .into_iter()
        .find(|c| name(c) == wanted)
        .unwrap_or_else(|| panic!("no case {wanted}"))
}

/// A case's name.
pub fn name(case: &Value) -> &str {
    case["name"].as_str().expect("name")
}

/// Profile data from a vector's JSON: strings, lists and objects.
pub fn data(v: &Value) -> Data {
    match v {
        Value::String(s) => Data::text(s.as_str()),
        Value::Array(items) => Data::List(items.iter().map(data).collect()),
        Value::Object(fields) => Data::map(fields.iter().map(|(k, v)| (k.as_str(), data(v)))),
        other => panic!("not profile data: {other}"),
    }
}

/// The typed record a log item carries.
pub fn record(r: &Value) -> Record {
    let kind = Kind::from_name(r["kind"].as_str().unwrap()).unwrap();
    let actor = &r["actor"];
    let id = actor["id"].as_str().unwrap().to_string();
    let actor = match actor["kind"].as_str().unwrap() {
        "service" => {
            assert_eq!(id, pneuma_profile::SERVICE);
            Actor::Service
        }
        "human" => Actor::Human { id },
        "agent" => Actor::Agent {
            id,
            on_behalf_of: actor["on_behalf_of"].as_str().unwrap().to_string(),
        },
        other => panic!("actor kind {other}"),
    };
    let content = &r["content"];
    let content = match content.get("hash") {
        Some(hash) => Content::Blob {
            hash: hash.as_str().unwrap().to_string(),
        },
        None => Content::Inline(data(&content["inline"])),
    };
    Record {
        kind,
        subject: Subject {
            kind: SubjectType::from_name(r["subject"]["type"].as_str().unwrap()).unwrap(),
            key: r["subject"]["key"].as_str().unwrap().to_string(),
        },
        actor,
        at: r["at"].as_str().unwrap().to_string(),
        prev: r["prev"]
            .as_array()
            .unwrap()
            .iter()
            .map(|id| RecordId::parse(id.as_str().unwrap()).unwrap())
            .collect(),
        content,
        data: data(&r["data"]),
    }
}

/// A log item `{seq, received_at, id, record}` as the vectors write it,
/// its id as given, whether or not it is the record's own.
pub fn item(v: &Value) -> LogItem {
    LogItem {
        seq: Seq(v["seq"].as_str().unwrap().parse().unwrap()),
        received_at: pneuma_evidence::time::parse(v["received_at"].as_str().unwrap()).unwrap(),
        id: RecordId::parse(v["id"].as_str().unwrap()).unwrap(),
        record: record(&v["record"]),
    }
}

/// A case's log as items.
pub fn log(case: &Value) -> Vec<LogItem> {
    case["input"]["log"]
        .as_array()
        .unwrap()
        .iter()
        .map(item)
        .collect()
}

/// A log as a fact log.
pub fn fact_log(items: &[LogItem]) -> MemFactLog {
    let mut out = MemFactLog::new();
    for i in items {
        out.push(i.clone()).unwrap();
    }
    out
}

fn decimal(n: impl ToString) -> Value {
    Value::String(n.to_string())
}

/// A view as the vectors write it (contract, section 5.1).
pub fn view_json(v: &RecordView) -> Value {
    // Each item as its name and the seq it counts from, which decides
    // whether it still counts once its record is erased (reading 30).
    let names = |f: Factor| -> Vec<Value> {
        v.items
            .iter()
            .filter(|(c, _)| c.factor() == f)
            .map(|(c, seq)| json!([c.name(), decimal(seq.0)]))
            .collect()
    };
    let l = &v.levels;
    json!({
        "record": v.record,
        "kind": v.kind.name(),
        "seq": decimal(v.seq.0),
        "written": decimal(v.written.0),
        "counts": {
            "intact": decimal(v.counts.intact),
            "linked": decimal(v.counts.linked),
            "constraint": decimal(v.counts.constraint),
            "adaptation": decimal(v.counts.adaptation),
        },
        "items": {
            "linked": names(Factor::Linked),
            "constraint": names(Factor::Constraint),
            "adaptation": names(Factor::Adaptation),
        },
        "levels": [
            decimal(l.intact.value()),
            decimal(l.linked.value()),
            decimal(l.constraint_and_adaptation.value()),
        ],
        "score": decimal(v.score),
        "counted": v.graded.counted.name(),
        "capped": v.graded.capped.name(),
        "grade": v.graded.grade.name(),
        "standing": {
            "cap": v.standing.cap,
            "demoted": v.standing.demoted,
            "disputed": v.standing.disputed,
        },
        "history": v.history.spans().iter()
            .map(|(age, g)| json!([decimal(age), g.name()]))
            .collect::<Vec<_>>(),
        "ticks": decimal(v.ticks),
        "state": v.state.name(),
        "place": v.place.as_ref().map(|p| json!({
            "place": p.place, "also": p.also, "source": p.source,
        })),
        "claims": v.claims.iter()
            .map(|(claim, state)| json!({"claim": claim, "state": state.name()}))
            .collect::<Vec<_>>(),
        "links": v.links,
        "tainted": v.tainted,
        "matched": v.matched,
        "erased": v.erased,
        "withdrawn": v.withdrawn,
    })
}

/// A supersession's or contradiction's state as the vectors write it.
pub fn made_json(m: &MadeState) -> Value {
    json!({"made": m.id, "state": m.state.name()})
}

/// What one seq gives, as the vectors write it (section 8.1).
#[derive(Debug, PartialEq)]
pub struct Step {
    pub seq: Value,
    pub records: Vec<Value>,
    pub made: Vec<Value>,
    pub due: Vec<Value>,
}

impl Step {
    pub fn json(&self) -> Value {
        json!({"seq": self.seq, "records": self.records, "made": self.made, "due": self.due})
    }
}

/// A fold seq by seq, with what the vectors last carried of each view and
/// state.
pub struct Folding {
    pub state: State,
    views: BTreeMap<String, Value>,
    made: BTreeMap<String, Value>,
}

impl Folding {
    pub fn new(state: State) -> Folding {
        Folding {
            state,
            views: BTreeMap::new(),
            made: BTreeMap::new(),
        }
    }

    /// Folds one item and gives the step: the views and states that
    /// changed, and the ids of the events due, each of which passes the
    /// profile check and reads at the head and its period.
    pub fn step(&mut self, item: &LogItem) -> Step {
        self.state
            .apply(item)
            .unwrap_or_else(|e| panic!("seq {}: {e}", item.seq.0));
        let mut records = Vec::new();
        for v in self.state.records() {
            let j = view_json(v);
            if self.views.get(&v.record) != Some(&j) {
                self.views.insert(v.record.clone(), j.clone());
                records.push(j);
            }
        }
        let mut made = Vec::new();
        for m in self.state.made() {
            let j = made_json(m);
            if self.made.get(&m.id) != Some(&j) {
                self.made.insert(m.id.clone(), j.clone());
                made.push(j);
            }
        }
        let now = self.state.head_period().unwrap();
        let due = self.state.due_events(now).unwrap();
        let ids = due
            .iter()
            .map(|e| {
                let (id, _) = seal(e).unwrap_or_else(|err| panic!("a due event: {err}"));
                let stamp = RunStamp::from_data(&e.data).unwrap();
                assert_eq!(stamp.read, self.state.head());
                assert_eq!(stamp.period, now);
                Value::String(id.as_str().to_string())
            })
            .collect();
        Step {
            seq: decimal(item.seq.0),
            records,
            made,
            due: ids,
        }
    }

    /// Every view and state, as the case's `final` writes them.
    pub fn last(&self) -> Value {
        final_json(&self.state)
    }
}

/// A fold's views and states as a case's `final` writes them, with no due
/// event.
pub fn final_json(state: &State) -> Value {
    json!({
        "records": state.records().iter().map(view_json).collect::<Vec<_>>(),
        "made": state.made().iter().map(made_json).collect::<Vec<_>>(),
        "due": [],
    })
}

/// The first field two JSON values differ at, for a failure's message.
pub fn first_difference(want: &Value, got: &Value, at: &str) -> String {
    match (want, got) {
        (Value::Object(a), Value::Object(b)) => {
            for (k, v) in a {
                match b.get(k) {
                    Some(w) if w == v => {}
                    Some(w) => return first_difference(v, w, &format!("{at}.{k}")),
                    None => return format!("{at}.{k}: missing"),
                }
            }
            match b.keys().find(|k| !a.contains_key(*k)) {
                Some(k) => format!("{at}.{k}: extra"),
                None => format!("{at}: equal"),
            }
        }
        (Value::Array(a), Value::Array(b)) => {
            for (i, (v, w)) in a.iter().zip(b).enumerate() {
                if v != w {
                    return first_difference(v, w, &format!("{at}[{i}]"));
                }
            }
            format!("{at}: {} items, not {}", b.len(), a.len())
        }
        _ => format!("{at}: {got}, not {want}"),
    }
}
