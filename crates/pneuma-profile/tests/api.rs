//! Foundation step F2.2: the crate's types against the contract
//! (`docs/contracts/profile.md`): each kind's table as its schema file
//! gives it (section 2), profile data and its sets (section 3), the run
//! stamp (section 3.4), the record's parts, the error codes, and the fact
//! log (section 11, T17).

// Reads the vector and schema files from disk, which the library never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

mod common;

use common::{record_named, root};
use pneuma_evidence::json;
use pneuma_evidence::time;
use pneuma_evidence::{canon, object};
use pneuma_profile::{
    period_of, seal, Actor, ActorKind, AtForm, Conclusion, Content, ContentForm, Data, FactLog,
    Kind, LogItem, MemFactLog, Period, PrevForm, Problem, ProfileError, ProfileRule, ReadItem,
    RecordId, RuleSetRef, RunStamp, Seq, SubjectType, Timestamp, ENGINE,
};
use serde_json::Value;

// ---------------------------------------------------------------------------
// Kinds and their tables (section 2).

fn names<T: Copy>(items: &[T], name: impl Fn(T) -> &'static str) -> Vec<&'static str> {
    items.iter().map(|&t| name(t)).collect()
}

#[test]
fn each_kind_reads_its_table_from_its_schema_file() {
    for kind in Kind::ALL {
        let path = root().join(format!("schemas/pneuma/{}@1.json", kind.name()));
        let file: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        let strings = |member: &str| -> Vec<&str> {
            file[member]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| s.as_str().unwrap())
                .collect()
        };
        assert_eq!(file["kind"], kind.name());
        assert_eq!(file["schema"], kind.schema_ref());
        assert_eq!(
            names(kind.subjects(), SubjectType::name),
            strings("subject"),
            "{kind}"
        );
        assert_eq!(
            names(kind.actors(), ActorKind::name),
            strings("actors"),
            "{kind}"
        );
        assert_eq!(file["content"], kind.content().name(), "{kind}");
        assert_eq!(file["at"], kind.at().name(), "{kind}");
        assert_eq!(file["prev"], kind.prev().name(), "{kind}");
        assert_eq!(Kind::from_name(kind.name()), Some(kind));
        assert_eq!(kind.to_string(), kind.name());
    }
    // Section 2.1's split of the 25, and the contract's readings 5 and 6.
    let with = |f: &dyn Fn(Kind) -> bool| -> Vec<&str> {
        Kind::ALL
            .into_iter()
            .filter(|&k| f(k))
            .map(Kind::name)
            .collect()
    };
    assert_eq!(
        with(&|k| k.at() == AtForm::Derived),
        ["witness", "check", "grade", "link", "fold", "rules", "idle-run", "error"]
    );
    assert_eq!(
        with(&|k| k.prev() == PrevForm::Replaces),
        ["setting", "grade", "link", "fold", "idle-run"]
    );
    assert_eq!(
        with(&|k| k.content() == ContentForm::Blob),
        ["prompt", "turn", "note", "decision", "supersession"]
    );
    assert_eq!(with(&|k| k.content() == ContentForm::RuleSet), ["rules"]);
}

#[test]
fn every_enum_spells_its_names_and_reads_them_back() {
    fn round<T: Copy + PartialEq + std::fmt::Debug + std::fmt::Display>(
        all: &[T],
        name: impl Fn(T) -> &'static str,
        from: impl Fn(&str) -> Option<T>,
    ) -> Vec<&'static str> {
        for &t in all {
            assert_eq!(from(name(t)), Some(t));
            assert_eq!(t.to_string(), name(t));
        }
        assert_eq!(from("nothing"), None);
        assert_eq!(from(""), None);
        names(all, name)
    }
    assert_eq!(
        round(&SubjectType::ALL, SubjectType::name, SubjectType::from_name),
        ["self", "session", "scope", "run", "record", "pair", "set"]
    );
    assert_eq!(
        round(&ActorKind::ALL, ActorKind::name, ActorKind::from_name),
        ["agent", "human", "service"]
    );
    assert_eq!(
        round(&ContentForm::ALL, ContentForm::name, ContentForm::from_name),
        ["blob", "inline", "rule-set"]
    );
    assert_eq!(
        round(&AtForm::ALL, AtForm::name, AtForm::from_name),
        ["clock", "derived"]
    );
    assert_eq!(
        round(&PrevForm::ALL, PrevForm::name, PrevForm::from_name),
        ["none", "replaces"]
    );
    assert_eq!(round(&Kind::ALL, Kind::name, Kind::from_name).len(), 25);
    assert_eq!(
        round(&ProfileRule::ALL, ProfileRule::code, ProfileRule::from_name).len(),
        25
    );
}

// ---------------------------------------------------------------------------
// Profile data (section 3).

#[test]
fn data_holds_strings_lists_and_objects() {
    let d = Data::map([
        ("b", Data::text("1")),
        ("a", Data::decimal(10)),
        ("b", Data::text("2")),
    ]);
    // A later field of one name replaces the earlier one.
    assert_eq!(d.get("b"), Some(&Data::text("2")));
    assert_eq!(d.get("a").and_then(Data::as_text), Some("10"));
    assert_eq!(d.get("c"), None);
    assert_eq!(Data::text("x").get("a"), None);
    assert_eq!(Data::List(vec![]).get("a"), None);
    assert_eq!(d.as_text(), None);
    assert_eq!(d.as_list(), None);
    assert_eq!(Data::text("x").as_list(), None);
    assert_eq!(
        Data::List(vec![Data::text("x")]).as_list(),
        Some(&[Data::text("x")][..])
    );
    assert_eq!(Data::decimal(0), Data::text("0"));
    assert_eq!(Data::decimal(u64::MAX), Data::text("18446744073709551615"));
    // Through CER's value and back, members in canonical order.
    let v = d.to_value();
    assert_eq!(
        pneuma_evidence::canon::canonicalize(&v),
        r#"{"a":"10","b":"2"}"#
    );
    assert_eq!(Data::from_value(&v), Some(d));
}

#[test]
fn data_refuses_numbers_booleans_nulls_and_repeated_members() {
    for text in [
        "null",
        "true",
        "false",
        "1",
        r#"["1", 1]"#,
        r#"{"a": {"b": [null]}}"#,
        r#"{"a": "1", "a": "2"}"#,
    ] {
        // CER's parser refuses a repeated member, so build it by hand.
        let v = json::parse(text.as_bytes()).unwrap_or_else(|_| {
            json::Value::Object(vec![
                ("a".into(), json::Value::String("1".into())),
                ("a".into(), json::Value::String("2".into())),
            ])
        });
        assert_eq!(Data::from_value(&v), None, "{text}");
    }
    let nested = json::parse(br#"{"a": [{"b": "1"}, "2"], "c": {}}"#).unwrap();
    assert!(Data::from_value(&nested).is_some());
}

#[test]
fn a_set_ascends_by_bytes_and_by_canonical_bytes_and_drops_repeats() {
    let set = Data::set(["b", "a", "B", "b", "aa"].map(Data::text));
    assert_eq!(
        set,
        Data::List(["B", "a", "aa", "b"].map(Data::text).to_vec())
    );
    // Objects by their canonical text: `hash` sorts before `set`, so a
    // stamp's rule sets ascend by hash (reading 13).
    let rule =
        |set: &str, hash: &str| Data::map([("set", Data::text(set)), ("hash", Data::text(hash))]);
    let set = Data::set([rule("a", "y"), rule("b", "x"), rule("a", "y")]);
    assert_eq!(set, Data::List(vec![rule("b", "x"), rule("a", "y")]));
    // A list's canonical text against a string's bytes: `[` is 0x5b.
    let set = Data::set([Data::text("z"), Data::List(vec![]), Data::text("A")]);
    assert_eq!(
        set,
        Data::List(vec![Data::text("A"), Data::List(vec![]), Data::text("z")])
    );
    assert_eq!(Data::set([]), Data::List(vec![]));
}

// ---------------------------------------------------------------------------
// The run stamp (section 3.4).

fn o3() -> Data {
    record_named("O3-full-stamp").data
}

#[test]
fn the_full_stamp_reads_back_and_writes_its_own_bytes() {
    let stamp = RunStamp::from_data(&o3()).unwrap();
    assert_eq!(stamp.read, Seq(41));
    assert_eq!(stamp.period, Period(5198));
    assert_eq!(stamp.rules.len(), 3);
    assert_eq!(stamp.rules[0].set, "pneuma-rules-standing/0");
    assert!(stamp.engine);
    assert_eq!(stamp.conclusions.len(), 2);
    assert_eq!(stamp.conclusions[0].atom[0], "standing");
    assert_eq!(stamp.conclusions[0].rules, ["by-count", "thin-cap"]);
    assert_eq!(stamp.conclusions[0].overturns, ["disputed-hold"]);
    assert_eq!(stamp.model.as_deref(), Some("test-model/1"));
    assert_eq!(stamp.to_data(), o3());

    // Written from any order, the sets come out in the profile's.
    let mut shuffled = stamp.clone();
    shuffled.rules.reverse();
    shuffled.conclusions.reverse();
    shuffled.conclusions[1].rules.reverse();
    shuffled.rules.push(stamp.rules[1].clone());
    assert_eq!(shuffled.to_data(), o3());

    // And the record holding it seals.
    let mut r = record_named("O3-full-stamp");
    r.data = shuffled.to_data();
    assert_eq!(
        seal(&r).unwrap().0,
        seal(&record_named("O3-full-stamp")).unwrap().0
    );
}

#[test]
fn the_empty_stamp_has_no_engine_and_no_model() {
    let data = record_named("O2-stamp-empty").data;
    let stamp = RunStamp::from_data(&data).unwrap();
    assert_eq!(
        stamp,
        RunStamp {
            read: Seq(41),
            period: Period(5198),
            rules: vec![],
            engine: false,
            conclusions: vec![],
            model: None,
        }
    );
    assert_eq!(stamp.to_data(), data);
    let one = RunStamp {
        rules: vec![RuleSetRef {
            set: "pneuma-rules-x/0".into(),
            hash: format!("sha256:{}", "0".repeat(64)),
        }],
        conclusions: vec![Conclusion {
            set: "pneuma-rules-x/0".into(),
            atom: vec!["p".into(), "b".into(), "a".into()],
            rules: vec![],
            overturns: vec![],
        }],
        ..stamp
    };
    // An atom keeps its own order: it is a list, not a set.
    let back = RunStamp::from_data(&one.to_data()).unwrap();
    assert_eq!(back, one);
    assert_eq!(back.conclusions[0].atom, ["p", "b", "a"]);
}

#[test]
fn a_negative_period_is_written_with_its_sign_and_refused() {
    let mut stamp = RunStamp::from_data(&o3()).unwrap();
    stamp.period = Period(-1);
    let data = stamp.to_data();
    assert_eq!(data.get("period"), Some(&Data::text("-1")));
    assert_eq!(RunStamp::from_data(&data), None);
    let mut r = record_named("O3-full-stamp");
    r.data = data;
    assert_eq!(
        seal(&r).unwrap_err(),
        ProfileError::Problems(vec![Problem {
            rule: ProfileRule::BadDecimal,
            pointer: "/ext/pneuma~10/period".into(),
        }])
    );
}

#[test]
fn a_stamp_out_of_form_reads_as_none() {
    let edit = |field: &str, value: Option<Data>| -> Option<RunStamp> {
        let Data::Map(mut fields) = o3() else {
            panic!("an object")
        };
        match value {
            Some(v) => fields.insert(field.to_string(), v),
            None => fields.remove(field),
        };
        RunStamp::from_data(&Data::Map(fields))
    };
    let text = |s: &str| Some(Data::text(s));
    let list = |items: &[&str]| Some(Data::List(items.iter().map(|&s| Data::text(s)).collect()));
    for field in ["read", "period", "rules", "engine", "conclusions", "model"] {
        assert_eq!(edit(field, None), None, "{field} missing");
    }
    assert_eq!(edit("read", text("041")), None);
    assert_eq!(edit("read", list(&["41"])), None);
    assert_eq!(edit("period", text("+5198")), None);
    assert_eq!(edit("engine", list(&["pneuma-reason/1"])), None);
    assert_eq!(edit("engine", list(&[ENGINE, ENGINE])), None);
    assert_eq!(edit("engine", text(ENGINE)), None);
    assert_eq!(
        edit("engine", Some(Data::List(vec![Data::List(vec![])]))),
        None
    );
    assert!(edit("engine", list(&[])).is_some_and(|s| !s.engine));
    assert_eq!(edit("model", list(&["a/1", "b/1"])), None);
    assert_eq!(
        edit("model", Some(Data::List(vec![Data::List(vec![])]))),
        None
    );
    assert_eq!(edit("model", text("a/1")), None);
    assert_eq!(edit("rules", list(&["x"])), None);
    assert_eq!(edit("rules", text("x")), None);
    assert_eq!(edit("conclusions", list(&["x"])), None);
    let missing = |drop: &str| {
        let Some(Data::List(items)) = o3().get("conclusions").cloned() else {
            panic!()
        };
        let mut first = items[0].clone();
        if let Data::Map(f) = &mut first {
            f.remove(drop);
        }
        edit("conclusions", Some(Data::List(vec![first])))
    };
    for field in ["set", "atom", "rules", "overturns"] {
        assert_eq!(missing(field), None, "conclusion without {field}");
    }
    let Some(Data::List(rules)) = o3().get("rules").cloned() else {
        panic!()
    };
    for drop in ["set", "hash"] {
        let mut first = rules[0].clone();
        if let Data::Map(f) = &mut first {
            f.remove(drop);
        }
        assert_eq!(
            edit("rules", Some(Data::List(vec![first]))),
            None,
            "rule set without {drop}"
        );
    }
    let mut bad_atom = o3();
    if let Data::Map(f) = &mut bad_atom {
        let Some(Data::List(cs)) = f.get_mut("conclusions") else {
            panic!()
        };
        let Data::Map(c) = &mut cs[0] else { panic!() };
        c.insert("atom".into(), Data::List(vec![Data::List(vec![])]));
    }
    assert_eq!(RunStamp::from_data(&bad_atom), None);
    assert_eq!(RunStamp::from_data(&Data::text("x")), None);
}

// ---------------------------------------------------------------------------
// A record's parts.

#[test]
fn actors_content_and_ids() {
    let human = Actor::Human {
        id: format!("human:{}", "a".repeat(32)),
    };
    let agent = Actor::Agent {
        id: format!("agent:{}", "b".repeat(32)),
        on_behalf_of: format!("human:{}", "a".repeat(32)),
    };
    assert_eq!(Actor::Service.kind(), ActorKind::Service);
    assert_eq!(Actor::Service.id(), pneuma_profile::SERVICE);
    assert_eq!(human.kind(), ActorKind::Human);
    assert_eq!(human.id(), format!("human:{}", "a".repeat(32)));
    assert_eq!(agent.kind(), ActorKind::Agent);
    assert_eq!(agent.id(), format!("agent:{}", "b".repeat(32)));

    let hash = format!("sha256:{}", "c".repeat(64));
    let blob = Content::Blob { hash: hash.clone() };
    assert_eq!(blob, Content::Blob { hash: hash.clone() });
    assert_ne!(
        blob,
        Content::Blob {
            hash: format!("sha256:{}", "d".repeat(64))
        }
    );
    assert_ne!(blob, Content::Inline(Data::text(hash.as_str())));
    assert_ne!(
        Content::Inline(Data::text("x")),
        Content::Inline(Data::text("y"))
    );
    assert_eq!(
        Content::Inline(Data::text("x")),
        Content::Inline(Data::text("x"))
    );
    // A rule set compares by its canonical bytes, so member order is
    // nothing and a number's spelling is nothing.
    let a = json::parse(br#"{"b": 1, "a": [true]}"#).unwrap();
    let b = json::parse(br#"{"a": [true], "b": 1.0}"#).unwrap();
    let c = json::parse(br#"{"a": [false], "b": 1}"#).unwrap();
    assert_eq!(Content::RuleSet(a.clone()), Content::RuleSet(b));
    assert_ne!(Content::RuleSet(a.clone()), Content::RuleSet(c));
    assert_ne!(
        Content::RuleSet(a),
        Content::Inline(Data::Map(Default::default()))
    );

    assert_eq!(
        RecordId::parse(&hash).map(|id| id.to_string()),
        Some(hash.clone())
    );
    assert_eq!(RecordId::parse(&hash).unwrap().as_str(), hash);
    for bad in [
        "",
        "sha256:",
        &hash.to_uppercase(),
        &hash[..70],
        &format!("{hash}0"),
    ] {
        assert_eq!(RecordId::parse(bad), None, "{bad}");
    }
}

#[test]
fn errors_give_their_codes_and_no_content() {
    let id = RecordId::parse(&format!("sha256:{}", "e".repeat(64))).unwrap();
    let problems = vec![
        Problem {
            rule: ProfileRule::BadDecimal,
            pointer: "/ext/pneuma~10/read".into(),
        },
        Problem {
            rule: ProfileRule::ListOrder,
            pointer: "/prev".into(),
        },
    ];
    assert_eq!(problems[0].code(), "bad-decimal");
    assert_eq!(
        problems[0].to_string(),
        "bad-decimal at /ext/pneuma~10/read"
    );
    // CER's own refusal: an `at` that is no real instant.
    let mut r = record_named("O1-grade");
    r.at = "2026-02-30T00:00:00.000Z".into();
    let object = seal(&r).unwrap_err();
    let cases = [
        (object, "object", "object: E_TIMESTAMP".to_string()),
        (
            ProfileError::Problems(problems),
            "profile",
            "profile: bad-decimal at /ext/pneuma~10/read, list-order at /prev".to_string(),
        ),
        (ProfileError::ShortKey, "short-key", "short-key".to_string()),
        (
            ProfileError::BadWitnessHash,
            "bad-witness-hash",
            "bad-witness-hash".to_string(),
        ),
        (
            ProfileError::FieldTooLong,
            "field-too-long",
            "field-too-long".to_string(),
        ),
        (
            ProfileError::SeqNotAfter {
                seq: Seq(3),
                last: Seq(5),
            },
            "seq-not-after",
            "seq-not-after: 3 after 5".to_string(),
        ),
        (
            ProfileError::ReceivedBefore { seq: Seq(7) },
            "received-before",
            "received-before: seq 7".to_string(),
        ),
        (
            ProfileError::DuplicateId { id: id.clone() },
            "duplicate-id",
            format!("duplicate-id: {id}"),
        ),
        (
            ProfileError::IdMismatch { seq: Seq(9) },
            "id-mismatch",
            "id-mismatch: seq 9".to_string(),
        ),
    ];
    for (error, code, text) in cases {
        assert_eq!(error.code(), code);
        assert_eq!(error.to_string(), text);
    }
}

#[test]
fn an_undeclared_member_is_reported_at_its_object_and_its_name_never_shown() {
    // A member's name is the object's own text, of any length: the refusal
    // names the object that holds it and never the name (readings 14, 28).
    let marker = "synthetic marker phrase";
    let names = [
        format!("the person said: {marker}"),
        format!("{marker}\nprofile: forged line"),
        format!("{marker} {}", "x".repeat(1 << 20)),
    ];
    for name in names {
        let mut r = record_named("O1-grade");
        let Data::Map(data) = &mut r.data else {
            panic!("a stamp is an object")
        };
        data.insert(name.clone(), Data::text("1"));
        let Content::Inline(Data::Map(inline)) = &mut r.content else {
            panic!("a grade is inline")
        };
        let Some(Data::Map(counts)) = inline.get_mut("counts") else {
            panic!("counts is an object")
        };
        counts.insert(name, Data::text("1"));
        let err = seal(&r).unwrap_err();
        assert_eq!(err.code(), "profile");
        let shown = err.to_string();
        assert_eq!(
            shown,
            "profile: unknown-field at /content/inline/counts, unknown-field at /ext/pneuma~10"
        );
        assert!(!format!("{err:?}").contains(marker));
    }
}

// ---------------------------------------------------------------------------
// The fact log (section 11, T17).

fn at(text: &str) -> Timestamp {
    time::parse(text).unwrap()
}

fn item(seq: u64, received: &str, case: &str) -> LogItem {
    LogItem::new(Seq(seq), at(received), record_named(case)).unwrap()
}

fn log_of(items: &[LogItem]) -> MemFactLog {
    let mut log = MemFactLog::new();
    for i in items {
        log.push(i.clone()).unwrap();
    }
    log
}

#[test]
fn t17_upto_holds_the_items_up_to_a_seq_and_by_id_finds_each() {
    let items = [
        item(1, "2026-12-07T09:15:00.000Z", "O1-setting"),
        item(2, "2026-12-07T09:15:00.000Z", "O1-turn"),
        item(4, "2026-12-07T09:15:01.000Z", "O1-grade"),
        item(9, "2026-12-07T09:16:00.000Z", "O1-rules"),
    ];
    assert_eq!(items[0].id, seal(&record_named("O1-setting")).unwrap().0);
    let log = log_of(&items);
    assert_eq!(log.items(), &items);
    for (seq, n) in [
        (0, 0),
        (1, 1),
        (2, 2),
        (3, 2),
        (4, 3),
        (8, 3),
        (9, 4),
        (u64::MAX, 4),
    ] {
        assert_eq!(log.upto(Seq(seq)), &items[..n], "upto {seq}");
    }
    for i in &items {
        assert_eq!(log.by_id(&i.id), Some(i));
    }
    let absent = seal(&record_named("O1-error")).unwrap().0;
    assert_eq!(log.by_id(&absent), None);
    let empty = MemFactLog::new();
    assert_eq!(empty.upto(Seq(u64::MAX)), &[]);
    assert_eq!(empty.by_id(&absent), None);
    // A log can start at seq 0.
    assert!(
        log_of(&[item(0, "1970-01-01T00:00:00.000Z", "O1-note")])
            .upto(Seq(0))
            .len()
            == 1
    );
}

#[test]
fn a_log_refuses_an_item_out_of_order_twice_or_not_its_own_and_stays_as_it_was() {
    let first = [
        item(5, "2026-12-07T09:15:01.000Z", "O1-setting"),
        item(6, "2026-12-07T09:15:02.000Z", "O1-turn"),
    ];
    let check = |next: LogItem, expect: ProfileError| {
        let mut log = log_of(&first);
        assert_eq!(log.push(next).unwrap_err(), expect);
        assert_eq!(log.items(), &first);
        assert_eq!(log.upto(Seq(u64::MAX)).len(), 2);
    };
    let later = "2026-12-07T09:15:03.000Z";
    for seq in [0, 5, 6] {
        check(
            item(seq, later, "O1-grade"),
            ProfileError::SeqNotAfter {
                seq: Seq(seq),
                last: Seq(6),
            },
        );
    }
    // A seq not after the last is reported before a time going back.
    check(
        item(6, "2026-12-07T09:15:00.000Z", "O1-grade"),
        ProfileError::SeqNotAfter {
            seq: Seq(6),
            last: Seq(6),
        },
    );
    check(
        item(7, "2026-12-07T09:15:01.999Z", "O1-grade"),
        ProfileError::ReceivedBefore { seq: Seq(7) },
    );
    let again = item(7, later, "O1-setting");
    check(again.clone(), ProfileError::DuplicateId { id: again.id });
    // An id that is not its record's.
    let mut wrong = item(7, later, "O1-grade");
    wrong.id = first[0].id.clone();
    check(
        wrong,
        ProfileError::DuplicateId {
            id: first[0].id.clone(),
        },
    );
    let mut wrong = item(7, later, "O1-grade");
    wrong.id = seal(&record_named("O1-error")).unwrap().0;
    check(wrong, ProfileError::IdMismatch { seq: Seq(7) });
    // A record that does not seal.
    let mut bad = record_named("O1-grade");
    bad.at = "2026-02-30T00:00:00.000Z".into();
    let refused = LogItem::new(Seq(7), at(later), bad.clone()).unwrap_err();
    assert_eq!(refused.code(), "object");
    let mut unsealed = item(7, later, "O1-grade");
    unsealed.record = bad;
    check(unsealed, refused);
    // The same time as the last item's is not going back.
    let mut log = log_of(&first);
    let same = item(7, "2026-12-07T09:15:02.000Z", "O1-grade");
    log.push(same.clone()).unwrap();
    assert_eq!(log.by_id(&same.id), Some(&same));
    assert_eq!(log.upto(Seq(6)).len(), 2);
}

#[test]
fn a_read_item_is_refused_and_taken_as_push_refuses_and_takes_it() {
    let first = [
        item(5, "2026-12-07T09:15:01.000Z", "O1-setting"),
        item(6, "2026-12-07T09:15:02.000Z", "O1-turn"),
    ];
    let later = "2026-12-07T09:15:03.000Z";
    let mut wrong = item(7, later, "O1-grade");
    wrong.id = seal(&record_named("O1-error")).unwrap().0;
    let mut unsealed = item(7, later, "O1-grade");
    unsealed.record.at = "2026-02-30T00:00:00.000Z".into();
    // Each item with the stored object it is read from: its record's own
    // sealed bytes, as CER's check gives them back.
    let stored = |case: &str| object::check(&seal(&record_named(case)).unwrap().1).unwrap();
    let mut taken = vec![
        (item(7, later, "O1-grade"), stored("O1-grade")),
        (
            item(7, "2026-12-07T09:15:02.000Z", "O1-grade"),
            stored("O1-grade"),
        ),
    ];
    taken.extend((0..=6).map(|seq| (item(seq, later, "O1-grade"), stored("O1-grade"))));
    taken.extend([
        (
            item(7, "2026-12-07T09:15:01.999Z", "O1-grade"),
            stored("O1-grade"),
        ),
        (item(7, later, "O1-setting"), stored("O1-setting")),
        (wrong.clone(), stored("O1-grade")),
        (unsealed.clone(), stored("O1-grade")),
    ]);
    for (next, checked) in taken {
        let mut pushed = log_of(&first);
        let mut read = log_of(&first);
        let by_push = pushed.push(next.clone());
        match ReadItem::new(next.clone(), &checked) {
            Ok(checked) => {
                assert_eq!(checked.item(), &next);
                assert_eq!(read.push_read(checked), by_push);
            }
            // Only an item whose record is not its id's is given back,
            // whole; push refuses it too.
            Err(back) => {
                assert_eq!(*back, next);
                assert!(matches!(
                    by_push,
                    Err(ProfileError::IdMismatch { .. } | ProfileError::Object(_))
                ));
            }
        }
        assert_eq!(read.items(), pushed.items());
        for item in pushed.items() {
            assert_eq!(read.by_id(&item.id), Some(item));
        }
    }
}

#[test]
fn a_read_item_is_its_stored_object_whatever_the_order_of_members_and_nothing_else() {
    for case in ["O1-grade", "O1-turn", "O1-setting", "O1-note"] {
        let item = item(7, "2026-12-07T09:15:03.000Z", case);
        let checked = object::check(&seal(&item.record).unwrap().1).unwrap();
        let with = |value: json::Value| object::Checked {
            value,
            ..checked.clone()
        };
        let read = |value: json::Value| ReadItem::new(item.clone(), &with(value)).is_ok();
        assert!(read(checked.value.clone()), "{case}");
        // Members in another order, at every depth: the same canonical
        // bytes, so the same object.
        assert!(read(reorder(&checked.value)), "{case}");
        // Any change to a member's value, at any depth, is another object.
        for changed in changes(&checked.value) {
            assert!(!read(changed.clone()), "{case}: {changed:?}");
            assert_ne!(
                canon::canonicalize(&changed.without("id")),
                canon::canonicalize(&checked.value.without("id")),
                "{case}: a change the canonical form would not see"
            );
        }
        // A member more or less than the record's object and its id.
        let json::Value::Object(members) = &checked.value else {
            panic!("{case}: a stored object");
        };
        let mut more = members.clone();
        more.push(("more".into(), json::Value::Null));
        assert!(!read(json::Value::Object(more)), "{case}");
        let less: Vec<_> = members.iter().filter(|(k, _)| k != "id").cloned().collect();
        assert!(!read(json::Value::Object(less.clone())), "{case}");
        let mut no_id = less;
        no_id.push(("other".into(), json::Value::Null));
        assert!(!read(json::Value::Object(no_id)), "{case}");
        // Another id than the item's, however the members compare.
        let mut other = checked.clone();
        other.id = seal(&record_named("O1-error"))
            .unwrap()
            .0
            .as_str()
            .to_string();
        assert!(ReadItem::new(item.clone(), &other).is_err(), "{case}");
        // A stored value that is not an object.
        assert!(!read(json::Value::Array(vec![])), "{case}");
    }
}

/// A value with every object's members in reverse order.
fn reorder(v: &json::Value) -> json::Value {
    match v {
        json::Value::Object(m) => json::Value::Object(
            m.iter()
                .rev()
                .map(|(k, v)| (k.clone(), reorder(v)))
                .collect(),
        ),
        json::Value::Array(a) => json::Value::Array(a.iter().map(reorder).collect()),
        other => other.clone(),
    }
}

/// Copies of an object, each with one change below its `id`: a string, a
/// number or a boolean altered, an array's last item dropped or one added,
/// or an object's member renamed, wherever one is.
fn changes(v: &json::Value) -> Vec<json::Value> {
    use json::Value::{Array, Bool, Null, Number, Object, String};
    let mut out = Vec::new();
    match v {
        String(s) => out.push(String(format!("{s}x"))),
        Number(n) => out.push(Number(n + 1.0)),
        Bool(b) => out.push(Bool(!b)),
        Null => out.push(Bool(false)),
        Array(a) => {
            out.push(Array(a.iter().cloned().chain([Null]).collect()));
            if let Some((_, rest)) = a.split_last() {
                out.push(Array(rest.to_vec()));
            }
            for (i, item) in a.iter().enumerate() {
                for changed in changes(item) {
                    let mut a = a.clone();
                    a[i] = changed;
                    out.push(Array(a));
                }
            }
        }
        Object(m) => {
            for (i, (key, item)) in m.iter().enumerate() {
                if key == "id" {
                    continue;
                }
                let mut renamed = m.clone();
                renamed[i].0 = format!("{key}x");
                out.push(Object(renamed));
                for changed in changes(item) {
                    let mut m = m.clone();
                    m[i].1 = changed;
                    out.push(Object(m));
                }
            }
        }
    }
    out
}

#[test]
fn a_log_compares_times_built_by_hand_as_the_instants_they_add_up_to() {
    let hand = |seq: u64, secs: i64, nanos: u32, case: &str| {
        LogItem::new(Seq(seq), Timestamp { secs, nanos }, record_named(case)).unwrap()
    };
    // Two seconds held in nanos: the first time is period 1, the second
    // period 0, so the second goes back.
    let first = hand(5, 345_598, 2_000_000_000, "O1-setting");
    let back = hand(6, 345_599, 0, "O1-turn");
    assert_eq!(period_of(first.received_at), Period(1));
    assert_eq!(period_of(back.received_at), Period(0));
    let mut log = log_of(std::slice::from_ref(&first));
    assert_eq!(
        log.push(back).unwrap_err(),
        ProfileError::ReceivedBefore { seq: Seq(6) }
    );
    assert_eq!(log.items(), std::slice::from_ref(&first));
    // Four seconds held in nanos: the second time is later.
    let first = hand(5, 345_599, 0, "O1-setting");
    let later = hand(6, 345_598, 4_000_000_000, "O1-turn");
    let mut log = log_of(std::slice::from_ref(&first));
    log.push(later.clone()).unwrap();
    assert_eq!(log.items(), &[first, later]);
}
