//! The scenario `pastes-and-siblings` (foundation 6.2; contract section
//! 6.2): repeated stops and a rewind as siblings, a late stop, a display
//! copy that differs, an unmatched paste kept out of recall and then
//! matched by the hook path, and a second paste as adaptation, played on
//! `MemLog` and on `SqliteLog`. Every step's outcome is compared with the
//! one the Python reference wrote into the scenario; each test then checks
//! the records the outcomes name.

#![allow(clippy::unwrap_used)]

use evidence_store::{MemLog, SqliteLog};
use pneuma_profile::{Actor, Content, Data, FactLog, Kind, LogItem, RecordId, Seq};
use pneuma_synth::{Runner, Scenario};
use pneuma_vault::Ledger;
use serde_json::Value;

fn scenario() -> Scenario {
    Scenario::parse(include_str!("../scenarios/pastes-and-siblings.json")).unwrap()
}

fn id(s: &Scenario, name: &str) -> RecordId {
    RecordId::parse(s.name(name).unwrap()).unwrap()
}

/// The scenario played and compared, with the facts its vault holds.
fn played<L: Ledger>() -> (Scenario, Vec<Value>, Vec<LogItem>) {
    let s = scenario();
    let dir = tempfile::tempdir().unwrap();
    let mut runner = Runner::<L>::new(&s, &dir.path().join("run")).unwrap();
    let got = runner.play(s.steps()).unwrap();
    let facts = runner.vault().unwrap().facts().upto(Seq(u64::MAX)).to_vec();
    (s, got, facts)
}

fn record<'f>(facts: &'f [LogItem], id: &RecordId) -> &'f pneuma_profile::Record {
    &facts.iter().find(|i| &i.id == id).unwrap().record
}

fn text_of<'d>(d: &'d Data, field: &str) -> &'d str {
    d.get(field).and_then(Data::as_text).unwrap()
}

fn witnesses_of(facts: &[LogItem], subject: &RecordId) -> Vec<String> {
    facts
        .iter()
        .filter(|i| i.record.kind == Kind::Witness && i.record.subject.key == subject.as_str())
        .filter_map(|i| match &i.record.content {
            Content::Inline(d) => d.get("copy").and_then(Data::as_text).map(str::to_string),
            _ => None,
        })
        .collect()
}

fn pastes_and_siblings<L: Ledger>() {
    let (s, got, facts) = played::<L>();
    let n = |name: &str| id(&s, name);
    // The pastes: by the person, saved Collapsed and kept out of recall,
    // the second joining the first.
    for x in ["x1", "x2"] {
        let r = record(&facts, &n(x));
        assert!(matches!(r.actor, Actor::Human { .. }), "{x}");
        assert_eq!(text_of(&r.data, "path"), "paste");
    }
    assert_eq!(witnesses_of(&facts, &n("x2")), [n("x1").as_str()]);
    assert_eq!(got[2]["hits"], Value::Array(Vec::new()));
    assert!(got[2]["why_not"]
        .as_array()
        .unwrap()
        .contains(&Value::from("unmatched-paste")));
    // Two stops of t1 and a rewind: siblings, with one turn key and prompt.
    let t1 = record(&facts, &n("t1a"));
    for sibling in ["t1b", "t1c"] {
        let r = record(&facts, &n(sibling));
        assert_eq!(r.data.get("turn"), t1.data.get("turn"), "{sibling}");
        assert_eq!(r.data.get("prompt"), t1.data.get("prompt"), "{sibling}");
        assert_eq!(
            r.data.get("flags"),
            Some(&Data::List(Vec::new())),
            "{sibling}"
        );
    }
    // The display copy that differs, its own capture.
    assert_eq!(
        text_of(&record(&facts, &n("d")).data, "path"),
        "display-hook"
    );
    // The hook capture matches the latest paste; recall then holds it.
    assert!(witnesses_of(&facts, &n("t2")).contains(&n("x2").as_str().to_string()));
    let hits: Vec<&str> = got[16]["hits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| h["record"].as_str().unwrap())
        .collect();
    assert_eq!(hits, [n("t2").as_str()]);
    // A stop after the session's end: a sibling flagged late.
    let late = record(&facts, &n("t3b"));
    assert_eq!(
        late.data.get("turn"),
        record(&facts, &n("t3a")).data.get("turn")
    );
    assert_eq!(
        late.data.get("flags"),
        Some(&Data::List(vec![Data::text("late")]))
    );
}

#[test]
fn pastes_and_siblings_on_mem_log() {
    pastes_and_siblings::<MemLog>();
}

#[test]
fn pastes_and_siblings_on_sqlite_log() {
    pastes_and_siblings::<SqliteLog>();
}
