//! The spine of foundation section 6.1: one scripted session of three
//! turns, A, B and C, played through the crates under test on `MemLog`
//! and on `SqliteLog`, and its twelve checks, one test each per log
//! (contract section 6). Every step's outcome is first compared with the
//! one the Python reference wrote into the scenario; each test then checks
//! what its foundation check says, on top.

#![allow(clippy::unwrap_used)]

mod common;

use std::collections::BTreeSet;
use std::fs;

use common::*;
use evidence_log::VerifyOptions;
use evidence_store::{verify_log, verify_store, LogRead, MemLog, SqliteLog};
use pneuma_profile::{check_profile, Content, Data, Kind, Record, Seq};
use pneuma_recall::Scope;
use pneuma_state::State;
use pneuma_synth::scenario::text;
use pneuma_synth::Scenario;
use pneuma_vault::{BlobState, Ledger, EXPORT_FILE};
use serde_json::Value;

/// The kinds of the records a capture step wrote, in order.
fn kinds<L: Ledger>(p: &Played<L>, step: usize) -> Vec<&'static str> {
    let ids = p.got[step]["records"].as_array().unwrap();
    let facts = facts(&p.runner);
    ids.iter()
        .map(|id| {
            facts
                .iter()
                .find(|i| i.id.as_str() == id.as_str().unwrap())
                .unwrap()
                .record
                .kind
                .name()
        })
        .collect()
}

/// Check 1: the three batches, each one commit, A's next prompt in A's.
fn check_01<L: Ledger>() {
    let s = scenario();
    let p = play::<L>(&s, 11);
    let traces = p.runner.traces();
    let new: Vec<usize> = (0..11).filter(|&i| p.got[i]["outcome"] == "new").collect();
    assert_eq!(new.len(), 3);
    for (i, t) in traces.iter().enumerate() {
        let wrote = new.contains(&i);
        assert_eq!(t.commits, u64::from(wrote), "step {i}");
        assert_eq!(
            t.head.1 - t.head.0,
            if wrote {
                p.got[i]["records"].as_array().unwrap().len() as u64
            } else {
                0
            },
            "step {i}"
        );
    }
    // Each batch one received_at.
    let facts = facts(&p.runner);
    for &i in &new {
        let ids: BTreeSet<&str> = p.got[i]["records"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_str().unwrap())
            .collect();
        let times: BTreeSet<_> = facts
            .iter()
            .filter(|f| ids.contains(f.id.as_str()))
            .map(|f| f.received_at)
            .collect();
        assert_eq!(times.len(), 1, "step {i}");
    }
    assert_eq!(
        kinds(&p, new[0]),
        [
            "prompt",
            "turn",
            "witness",
            "place-claim",
            "prompt",
            "next-prompt",
            "session"
        ]
    );
    assert_eq!(
        kinds(&p, new[1]),
        ["turn", "witness", "place-claim", "prompt", "next-prompt"]
    );
    assert_eq!(kinds(&p, new[2]), ["turn", "witness", "place-claim"]);
    // A's next prompt is B's prompt, written in A's batch: B's turn names
    // it, and the next-prompt record of A's batch is about A.
    let a_batch = p.got[new[0]]["records"].as_array().unwrap();
    let b = facts.iter().find(|f| f.id == id(&s, "b")).unwrap();
    let prompt = b.record.data.get("prompt").unwrap().as_list().unwrap();
    assert_eq!(prompt.len(), 1);
    assert_eq!(prompt[0].as_text(), a_batch[4].as_str());
    let next = facts
        .iter()
        .find(|f| f.id.as_str() == a_batch[5].as_str().unwrap())
        .unwrap();
    assert_eq!(next.record.subject.key, id(&s, "a").as_str());
}

/// Check 2: grades, scores and products as of the last seq, the fold's
/// own and a fresh one's.
fn check_02<L: Ledger>() {
    let s = scenario();
    let n = s.steps().len();
    let p = play::<L>(&s, n);
    let last = &p.got[n - 1];
    assert_eq!(s.steps()[n - 1]["step"], "expect");
    let head = p.runner.head().unwrap();
    assert_eq!(last["head"], head.to_string().as_str());
    let want = [
        ("a", "thin", "60", "2/9"),
        ("b", "established", "120", "4/9"),
        ("c", "thin", "48", "2/9"),
    ];
    let fresh = State::as_of(
        p.runner.vault().unwrap().facts(),
        Seq(head),
        pneuma_decide::shipped().unwrap(),
    )
    .unwrap();
    for (name, grade, score, product) in want {
        let rid = id(&s, name);
        let row = last["records"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["record"] == rid.as_str())
            .unwrap();
        assert_eq!(
            [&row["grade"], &row["score"], &row["product"]],
            [grade, score, product],
            "{name}"
        );
        for st in [p.runner.state(), &fresh] {
            let v = st.record(&rid).unwrap();
            assert_eq!(v.graded.grade.name(), grade);
            assert_eq!(v.score.to_string(), score);
            assert_eq!(pneuma_grade::product(&v.levels).to_string(), product);
        }
    }
    assert_eq!(fresh.head(), p.runner.state().head());
}

/// Check 3: codes from the walk rule, never stored in the log.
fn check_03<L: Ledger>() {
    let s = scenario();
    let export = find(&s, 0, "export");
    let p = play::<L>(&s, export + 1);
    let codes = p.got[export]["codes"].as_array().unwrap();
    let of = |name: &str| {
        codes
            .iter()
            .find(|c| c["record"] == id(&s, name).as_str())
            .unwrap()["codes"]
            .clone()
    };
    let place = serde_json::json!({"place": "18340530"});
    assert_eq!(of("a"), place);
    assert_eq!(of("c"), place);
    assert_eq!(
        of("b"),
        serde_json::json!({"place": "18340530", "also-b6": "9927891870"})
    );
    for (seq, line) in lines(&p.runner) {
        for code in ["18340530", "9927891870"] {
            assert!(!line.contains(code), "seq {seq}");
        }
    }
    // The export's codes file holds them, from the walk rule.
    let held = fs::read_to_string(p.runner.exports()[0].join(EXPORT_FILE)).unwrap();
    assert!(held.contains("\"18340530\"") && held.contains("\"9927891870\""));
}

/// Is there a JSON number anywhere in `v`?
fn has_number(v: &Value) -> bool {
    match v {
        Value::Number(_) => true,
        Value::Array(a) => a.iter().any(has_number),
        Value::Object(m) => m.values().any(has_number),
        _ => false,
    }
}

/// Check 4: every record passes the profile checker; no JSON number.
fn check_04<L: Ledger>() {
    let s = scenario();
    let p = play::<L>(&s, s.steps().len());
    let log = p.runner.vault().unwrap().log();
    let facts = facts(&p.runner);
    assert!(facts.len() > 20);
    let mut rules = 0;
    for item in &facts {
        let bytes = log.object(item.id.as_str()).unwrap().unwrap().bytes;
        let v = evidence_core::json::parse(bytes.as_bytes()).unwrap();
        let record = check_profile(&v).unwrap();
        assert_eq!(record, item.record, "seq {}", item.seq.0);
        let mut json: Value = serde_json::from_str(&bytes).unwrap();
        // A rule-set record's inline value is the shipped set in the rule
        // engine's own JSON, which holds small integers (profile reading
        // 24; contract reading 12). Every other value is a string.
        if item.record.kind == Kind::Rules {
            let inline = json["content"].as_object_mut().unwrap().remove("inline");
            assert!(inline.is_some(), "seq {}", item.seq.0);
            rules += 1;
        }
        assert!(!has_number(&json), "seq {}: {bytes}", item.seq.0);
    }
    assert_eq!(rules, 6);
}

/// Check 5: delivered again, the events return the first receipts, write
/// no blob file and leave the head where it was.
fn check_05<L: Ledger>() {
    let s = scenario();
    let p = play::<L>(&s, 22);
    let first: Vec<&Value> = p.got[..11]
        .iter()
        .filter(|o| o["outcome"] == "new")
        .collect();
    let again: Vec<&Value> = p.got[11..22]
        .iter()
        .filter(|o| o["outcome"] != "none")
        .collect();
    assert_eq!(again.len(), 3);
    for (f, a) in first.iter().zip(&again) {
        assert_eq!(a["outcome"], "already");
        assert_eq!(a["records"], f["records"]);
    }
    for t in &p.runner.traces()[11..22] {
        assert_eq!(t.head.0, t.head.1);
        assert_eq!(t.blobs.0, t.blobs.1);
        assert_eq!(t.commits, 0);
    }
}

/// Check 6: nothing waits; each capture returns its turn's id and grade.
fn check_06<L: Ledger>() {
    let s = scenario();
    let p = play::<L>(&s, 11);
    let turns: Vec<&Value> = p.got.iter().filter_map(|o| o.get("turn")).collect();
    assert_eq!(turns.len(), 3);
    for (t, name) in turns.iter().zip(["a", "b", "c"]) {
        assert_eq!(t["record"], id(&s, name).as_str());
        assert!(t["grade"].is_string() && t["score"].is_string());
    }
    // Written as the step returned, in the log and in the fold.
    for (i, o) in p.got.iter().enumerate() {
        if let Some(t) = o.get("turn") {
            let tr = &p.runner.traces()[i];
            assert!(tr.head.1 > tr.head.0);
            let rid = pneuma_profile::RecordId::parse(t["record"].as_str().unwrap()).unwrap();
            assert!(p.runner.state().record(&rid).is_some());
        }
    }
}

/// Check 7: recall: B's own word, an unknown word, the core, cites "17",
/// and use facts that name ids, never words.
fn check_07<L: Ledger>() {
    let s = scenario();
    let first = after(&s);
    let n = find(&s, first, "export");
    let p = play::<L>(&s, n);
    let b = id(&s, "b");
    let hit = &p.got[first];
    assert_eq!(hit["hits"].as_array().unwrap().len(), 1);
    assert_eq!(hit["hits"][0]["record"], b.as_str());
    let why = hit["hits"][0]["why"].as_str().unwrap();
    assert!(why.contains("under b1") && why.contains("grade established"));
    let unknown = &p.got[first + 1];
    assert_eq!(unknown["abstain"], "unknown-terms");
    assert_eq!(p.runner.traces()[first + 1].index_same, Some(true));
    assert_eq!(p.got[first + 2]["abstain"], "unknown-place");
    assert_eq!(s.steps()[first + 2]["query"]["place"], "b0");
    assert_eq!(p.got[first + 4]["refused"][0], "cites-above-16");
    assert_eq!(s.steps()[first + 4]["query"]["cites"], "17");
    // Every lookup left the index's bytes as they were.
    for t in &p.runner.traces()[first..n] {
        assert_ne!(t.index_same, Some(false));
    }
    // The use facts name ids and never a query's words.
    let words: Vec<String> = s.steps()[first..n]
        .iter()
        .map(|x| String::from_utf8(text(&x["query"]["text"], "$").unwrap()).unwrap())
        .flat_map(|t| pneuma_recall::terms(&t))
        .collect();
    let log = p.runner.vault().unwrap().log();
    let uses: Vec<_> = facts(&p.runner)
        .into_iter()
        .filter(|i| i.record.kind == Kind::Use)
        .collect();
    assert!(uses.len() >= 4);
    for u in &uses {
        let bytes = log.object(u.id.as_str()).unwrap().unwrap().bytes;
        for w in &words {
            assert!(!bytes.to_lowercase().contains(w.as_str()), "{w}");
        }
    }
    let use_b = uses
        .iter()
        .find(|u| u.id.as_str() == hit["use"].as_str().unwrap())
        .unwrap();
    let Content::Inline(inline) = &use_b.record.content else {
        panic!("inline")
    };
    assert_eq!(
        inline.get("hits"),
        Some(&Data::List(vec![Data::text(b.as_str())]))
    );
}

/// Check 8: in period 5199 A and C have rolled off and B is returned.
fn check_08<L: Ledger>() {
    let s = scenario();
    let n = s.steps().len();
    let p = play::<L>(&s, n);
    let clock = find(&s, 0, "clock");
    assert_eq!(p.got[clock]["period"], "5199");
    for (i, name) in [(clock + 1, "a"), (clock + 2, "c")] {
        let o = &p.got[i];
        assert_eq!(o["hits"], serde_json::json!([]), "{name}");
        assert!(o["why_not"]
            .as_array()
            .unwrap()
            .contains(&Value::from("rolled-off")));
        let query = text(&s.steps()[i]["query"]["text"], "$").unwrap();
        let before = &p.got[after(&s) + if name == "a" { 5 } else { 6 }];
        assert_eq!(before["hits"][0]["record"], id(&s, name).as_str());
        assert_eq!(
            query,
            text(
                &s.steps()[after(&s) + if name == "a" { 5 } else { 6 }]["query"]["text"],
                "$"
            )
            .unwrap()
        );
    }
    assert_eq!(p.got[clock + 3]["hits"][0]["record"], id(&s, "b").as_str());
}

/// Check 9: one byte of B's blob changed: B's word abstains
/// `none-verified`, A's and C's are returned, and the verifier reports
/// `blob-altered` for B and nothing else.
fn check_09<L: Ledger>() {
    let s = scenario();
    let mut p = play::<L>(&s, after(&s));
    let b = id(&s, "b");
    plant_blob_byte(&p.runner, &b);
    assert_eq!(
        p.runner.vault().unwrap().open_blob(&b).unwrap().0,
        BlobState::Altered
    );
    let got = p.runner.play(&plant_steps(&s, "blob-byte")).unwrap();
    assert_eq!(got[0]["abstain"], "none-verified");
    assert_eq!(got[0]["checked"], serde_json::json!([b.as_str()]));
    assert_eq!(got[1]["hits"][0]["record"], id(&s, "a").as_str());
    assert_eq!(got[2]["hits"][0]["record"], id(&s, "c").as_str());
    assert_eq!(
        got[3]["findings"],
        serde_json::json!([{"finding": "blob-altered", "record": b.as_str()}])
    );
}

/// B's grade event, calling B Durable with one more linked turn than it
/// has.
fn durable(e: &mut Record) {
    let Content::Inline(Data::Map(inline)) = &mut e.content else {
        panic!("inline")
    };
    let Some(Data::Map(counts)) = inline.get_mut("counts") else {
        panic!("counts")
    };
    let Some(Data::Text(linked)) = counts.get_mut("linked") else {
        panic!("linked")
    };
    *linked = (linked.parse::<u64>().unwrap() + 1).to_string();
    inline.insert("grade".into(), Data::text("durable"));
}

/// Check 10: the export verifies in a fresh process with no keys and
/// recomputes A, B and C; a forged grade event gives `grade-mismatch`
/// naming the linked factor; a hand-edited line fails CER's check; the
/// canary search finds no prompt or reply text.
fn check_10<L: Ledger>() {
    let s = scenario();
    let export = find(&s, 0, "export");
    let p = play::<L>(&s, export + 2);
    let dir = &p.runner.exports()[0];
    let clean = verify_in_fresh_process(dir);
    assert_eq!(clean.code, 0, "{}", clean.stdout);
    assert_eq!(clean.report["passed"], true);
    // The process's grades are the scenario's export verify step's.
    let mut grades: Vec<Value> = clean.report["grades"].as_array().unwrap().clone();
    grades.sort_by_key(|g| g["record"].as_str().unwrap().to_string());
    assert_eq!(Value::Array(grades), p.got[export + 1]["grades"]);
    for (name, grade) in [("a", "thin"), ("b", "established"), ("c", "thin")] {
        assert!(clean.report["grades"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!({"record": id(&s, name).as_str(), "grade": grade})));
    }
    // The canary search finds nothing, and finds a text planted beside it.
    assert_eq!(canaries(&s, dir), Vec::<String>::new());
    let control = tempfile::tempdir().unwrap();
    copy_dir(dir, control.path());
    fs::write(control.path().join("planted"), &texts(&s)[0]).unwrap();
    assert!(!canaries(&s, control.path()).is_empty());

    // A hand-edited line.
    let edited = tempfile::tempdir().unwrap();
    copy_dir(dir, edited.path());
    let segment = files_under(edited.path())
        .into_iter()
        .find(|(_, b)| contains(b, b"\"capture\":\"on\""))
        .unwrap();
    let text = String::from_utf8(segment.1).unwrap();
    fs::write(
        &segment.0,
        text.replacen("\"capture\":\"on\"", "\"capture\":\"no\"", 1),
    )
    .unwrap();
    let r = verify_in_fresh_process(edited.path());
    assert_eq!(r.code, 1, "{}", r.stdout);
    let f = findings(&r.report);
    assert!(
        f.iter().any(|(finding, _, _)| finding == "log-invalid"),
        "{f:?}"
    );

    // A forged grade event for B, in the run's own idle pass.
    let dir2 = tempfile::tempdir().unwrap();
    let mut forged = pneuma_synth::Runner::<L>::new(&s, &dir2.path().join("run")).unwrap();
    let idle = find(&s, 0, "idle");
    forged.run(&s.steps()[..idle]).unwrap();
    forged.forge(s.name("b").unwrap(), Box::new(durable));
    // One idle pass: the next would write B's grade again.
    forged.run(&s.steps()[idle..=idle]).unwrap();
    forged
        .run(&[serde_json::json!({"step": "export"})])
        .unwrap();
    let r = verify_in_fresh_process(&forged.exports()[0]);
    assert_eq!(r.code, 1, "{}", r.stdout);
    assert_eq!(
        findings(&r.report),
        vec![(
            "grade-mismatch".to_string(),
            s.name("b").unwrap().to_string(),
            "inline.counts.linked".to_string()
        )]
    );
}

/// Check 11 on `SqliteLog`: a copy of the vault, its writer closed, one
/// object row of B edited through rusqlite with the guard triggers
/// dropped and created again.
fn row_sqlite(p: &mut Played<SqliteLog>, s: &Scenario) {
    let b = id(s, "b");
    let (_, edited) = edited_object(&p.runner, &b);
    p.runner.close();
    let copy = p.dir.path().join("copy");
    copy_dir(p.runner.root(), &copy);
    let triggers = edit_object_row(&log_db(&copy), &b, &edited);
    assert_eq!(triggers.len(), 6);
    let report = verify_store(&store(&copy), VerifyOptions::default()).unwrap();
    assert!(report
        .findings
        .iter()
        .any(|f| f.reference.as_deref() == Some(b.as_str()) && f.seq.is_some()));
    // The original is as it was.
    let report = verify_store(&store(p.runner.root()), VerifyOptions::default()).unwrap();
    assert!(report.findings.is_empty());
    p.runner.open_at(&copy).unwrap();
}

/// Check 11 on `MemLog`, which has no file: the same edit made in every
/// read of the log, then the vault opened again (reading 9).
fn row_mem(p: &mut Played<MemLog>, s: &Scenario) {
    let b = id(s, "b");
    let (held, edited) = edited_object(&p.runner, &b);
    p.runner.watch().edit(&held, &edited);
    let report = verify_log(p.runner.vault().unwrap().log(), VerifyOptions::default()).unwrap();
    assert!(report
        .findings
        .iter()
        .any(|f| f.reference.as_deref() == Some(b.as_str()) && f.seq.is_some()));
    p.runner.reopen().unwrap();
}

/// Check 11: a hand-edited log: CER's check reports the line, the
/// verifier gives `log-invalid` for B and for no other record, B's word
/// abstains `none-verified`, and A's and C's words return verified hits.
fn check_11<L: Ledger>(row: fn(&mut Played<L>, &Scenario)) {
    let s = scenario();
    let mut p = play::<L>(&s, after(&s));
    row(&mut p, &s);
    let got = p.runner.play(&plant_steps(&s, "object-row")).unwrap();
    let b = id(&s, "b");
    assert_eq!(got[0]["abstain"], "none-verified");
    assert_eq!(got[1]["hits"][0]["record"], id(&s, "a").as_str());
    assert_eq!(got[2]["hits"][0]["record"], id(&s, "c").as_str());
    let f = findings(&got[3]);
    let named: BTreeSet<&str> = f
        .iter()
        .filter(|(finding, record, _)| finding == "log-invalid" && !record.is_empty())
        .map(|(_, record, _)| record.as_str())
        .collect();
    assert_eq!(named, BTreeSet::from([b.as_str()]));
    assert!(!f
        .iter()
        .any(|(_, record, _)| record == id(&s, "a").as_str()));
}

/// The scenario with B's planted tokens replaced by plain words.
fn without_tokens(s: &Scenario) -> Scenario {
    let mut v = s.value().clone();
    for step in v["steps"].as_array_mut().unwrap() {
        if step["event"]["event"] != "tool" {
            continue;
        }
        for part in ["input", "output"] {
            for piece in step["event"][part]["text"].as_array_mut().unwrap() {
                if piece.get("utf8_hex").is_some() {
                    *piece = Value::from("plain words");
                }
            }
        }
        step.as_object_mut().unwrap().remove("expect");
    }
    v.as_object_mut().unwrap().remove("plants");
    Scenario::from_value(v).unwrap()
}

/// Check 12: B's tool input and output tokens are redacted before
/// sealing, counted with no leftovers; a token's term finds nothing; and
/// grades and codes are what they are without the tokens.
fn check_12<L: Ledger>() {
    let s = scenario();
    let first = after(&s);
    let export = find(&s, first, "export");
    let p = play::<L>(&s, export + 1);
    let b = id(&s, "b");
    let expect = &p.got[first - 1];
    let row = |e: &Value, i: usize| e["records"][i].clone();
    let rows = expect["records"].as_array().unwrap();
    let at = rows.iter().position(|r| r["record"] == b.as_str()).unwrap();
    let screen = &rows[at]["screen"];
    assert_eq!(screen["redacted"]["secret-assign"], "1");
    assert_eq!(screen["redacted"]["provider-key"], "1");
    for (k, n) in screen["leftovers"].as_object().unwrap() {
        assert_eq!(n, "0", "{k}");
    }
    let (state, bytes) = p.runner.vault().unwrap().open_blob(&b).unwrap();
    assert_eq!(state, BlobState::Live);
    let body = String::from_utf8_lossy(&bytes.unwrap()).to_string();
    assert!(body.contains("[redacted:secret-assign]") && body.contains("[redacted:provider-key]"));
    assert!(!body.contains("SecretValue123"));
    // Neither token's term is indexed; the query of both abstains.
    let scope = Scope {
        client: s.setup()["client"].as_str().unwrap().to_string(),
        scope: s.setup()["scope"].as_str().unwrap().to_string(),
    };
    for term in ["secretvalue123", "ab1cd2ef3gh4ij5kl6mn7op8qr9st0uv1wx2yz3"] {
        let tid = p.runner.index().term_id(term);
        assert!(p.runner.index().lookup(&scope, &tid).is_none(), "{term}");
    }
    let secrets = export - 1;
    assert_eq!(p.got[secrets]["abstain"], "unknown-terms");
    assert_eq!(p.got[secrets]["unknown"], "2");
    // Grades and codes as without the tokens.
    let plain = without_tokens(&s);
    let dir = tempfile::tempdir().unwrap();
    let mut q = pneuma_synth::Runner::<L>::new(&plain, &dir.path().join("run")).unwrap();
    let got = q.run(&plain.steps()[..first]).unwrap();
    let other = &got[first - 1];
    let turn_b = got[..11]
        .iter()
        .filter_map(|o| o.get("turn"))
        .nth(1)
        .unwrap();
    let at2 = other["records"]
        .as_array()
        .unwrap()
        .iter()
        .position(|r| r["record"] == turn_b["record"])
        .unwrap();
    assert_ne!(turn_b["record"], b.as_str());
    for key in [
        "grade", "score", "product", "levels", "counts", "place", "also", "codes",
    ] {
        assert_eq!(row(expect, at)[key], row(other, at2)[key], "{key}");
    }
    assert_eq!(row(other, at2)["screen"]["redacted"]["secret-assign"], "0");
}

macro_rules! spine {
    ($m:ident, $log:ty, $row:ident) => {
        mod $m {
            use super::*;

            #[test]
            fn check_01_three_batches_one_commit_each() {
                check_01::<$log>();
            }

            #[test]
            fn check_02_grades_as_of_the_last_seq() {
                check_02::<$log>();
            }

            #[test]
            fn check_03_codes_from_the_walk_rule_never_in_the_log() {
                check_03::<$log>();
            }

            #[test]
            fn check_04_every_record_passes_the_profile_checker() {
                check_04::<$log>();
            }

            #[test]
            fn check_05_a_second_delivery_returns_the_first_receipts() {
                check_05::<$log>();
            }

            #[test]
            fn check_06_nothing_waits() {
                check_06::<$log>();
            }

            #[test]
            fn check_07_recall_and_its_use_facts() {
                check_07::<$log>();
            }

            #[test]
            fn check_08_a_and_c_roll_off_in_5199() {
                check_08::<$log>();
            }

            #[test]
            fn check_09_one_byte_of_b_s_blob() {
                check_09::<$log>();
            }

            #[test]
            fn check_10_the_export_in_a_fresh_process() {
                check_10::<$log>();
            }

            #[test]
            fn check_11_a_hand_edited_log() {
                check_11::<$log>($row);
            }

            #[test]
            fn check_12_b_s_tool_tokens_are_redacted() {
                check_12::<$log>();
            }
        }
    };
}

spine!(mem, MemLog, row_mem);
spine!(sqlite, SqliteLog, row_sqlite);
