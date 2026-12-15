//! The thin verifier over an export (contract section 11.2), most of it
//! through `pneuma-verify-export` in a process of its own with an empty
//! environment and an empty HOME: a clean export, a forged grade event, a
//! hand-edited line, the canary search, and each check of `pneuma.json`.

#![allow(clippy::unwrap_used)]

mod common;

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

use common::*;
use evidence_store::SqliteLog;
use pneuma_vault::EXPORT_FILE;
use pneuma_verify::{verify_export, verify_export_without, Finding};
use serde_json::Value;

/// What the binary gave: its exit code and its report, if it wrote one.
struct Run {
    code: i32,
    report: Option<Value>,
    stdout: String,
}

/// Run `pneuma-verify-export` over `dir` in a fresh process: no variable
/// from this one, HOME an empty folder, and the folder as its working
/// folder.
fn run(args: &[&Path]) -> Run {
    let home = tempfile::tempdir().unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_pneuma-verify-export"))
        .args(args)
        .env_clear()
        .env("HOME", home.path())
        .current_dir(home.path())
        .output()
        .unwrap();
    assert!(
        fs::read_dir(home.path()).unwrap().next().is_none(),
        "HOME untouched"
    );
    let stdout = String::from_utf8(out.stdout).unwrap();
    Run {
        code: out.status.code().unwrap(),
        report: serde_json::from_str(&stdout).ok(),
        stdout,
    }
}

/// The findings of a report as (finding, seq, record, factor) strings.
fn findings(report: &Value) -> Vec<[String; 4]> {
    report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            ["finding", "seq", "record", "factor"]
                .map(|k| f.get(k).and_then(Value::as_str).unwrap_or("").to_string())
        })
        .collect()
}

fn finding(f: Finding, seq: &str, record: &str, factor: &str) -> [String; 4] {
    [f.code(), seq, record, factor].map(str::to_string)
}

/// A session of turns A, B and C, exported to `export` under its root.
fn exported(
    forge: &dyn Fn(&mut pneuma_profile::Record),
) -> (Session<SqliteLog>, std::path::PathBuf) {
    let s = Session::<SqliteLog>::forged(forge);
    let out = s.root.path().join("export");
    s.export(&out);
    (s, out)
}

#[test]
fn a_clean_export_passes_in_a_fresh_process_and_recomputes_a_b_and_c() {
    let (s, out) = exported(&|_| {});
    let r = run(&[&out]);
    assert_eq!(r.code, 0, "{}", r.stdout);
    let report = r.report.unwrap();
    assert_eq!(report["passed"], Value::Bool(true));
    assert_eq!(findings(&report), Vec::<[String; 4]>::new());
    assert_eq!(report["v"], "pneuma-verify-report/0");
    // Every count a decimal string.
    let head = s.head().0.to_string();
    assert_eq!(report["as_of"], head.as_str());
    assert_eq!(report["unsigned_tail"], head.as_str());
    assert_eq!(report["records"], "25");
    assert_eq!(report["events"], "4");
    assert_eq!(report["codes"], "4");
    let grade = |n: usize| {
        report["grades"]
            .as_array()
            .unwrap()
            .iter()
            .find(|g| g["record"] == s.turns[n].as_str())
            .map(|g| g["grade"].as_str().unwrap().to_string())
    };
    assert_eq!(
        [grade(0), grade(1), grade(2)],
        ["thin", "established", "thin"].map(|g| Some(g.to_string()))
    );
    // The process's report is the library's, as one line.
    let lib = verify_export(&out).unwrap();
    assert_eq!(r.stdout, format!("{}\n", lib.to_json()));
}

#[test]
fn no_prompt_or_reply_text_is_in_an_export() {
    let (_s, out) = exported(&|_| {});
    let files = files_under(&out);
    assert!(files.len() >= 3);
    for n in 1..=3 {
        for reply in [false, true] {
            let text = words(n, reply);
            let hex: String = text.bytes().map(|b| format!("{b:02x}")).collect();
            for needle in [text.as_bytes(), hex.as_bytes(), &text.as_bytes()[..12]] {
                for (path, bytes) in &files {
                    assert!(!contains(bytes, needle), "{} in {}", text, path.display());
                }
            }
        }
    }
    // The search finds the text where it is.
    let planted = out.join("planted");
    fs::write(&planted, words(2, true)).unwrap();
    assert!(files_under(&out)
        .iter()
        .any(|(_, b)| contains(b, words(2, true).as_bytes())));
    fs::remove_file(planted).unwrap(); // DELETE-OK(test: undo the control)
}

#[test]
fn a_forged_grade_event_fails_the_export_with_grade_mismatch() {
    let (s, out) = exported(&durable_b);
    let b = s.turns[1].to_string();
    let (event, _) = s.last_grade(&s.turns[1]);
    let seq = s
        .vault
        .facts()
        .items()
        .iter()
        .find(|i| i.id == event)
        .unwrap()
        .seq
        .0
        .to_string();
    let r = run(&[&out]);
    assert_eq!(r.code, 1, "{}", r.stdout);
    let report = r.report.unwrap();
    assert_eq!(report["passed"], Value::Bool(false));
    assert_eq!(
        findings(&report),
        [finding(
            Finding::GradeMismatch,
            &seq,
            &b,
            "inline.counts.linked"
        )]
    );
    // Left out, the export passes.
    assert!(verify_export_without(&out, Finding::GradeMismatch)
        .unwrap()
        .passed());
}

/// B's grade event after C's capture, calling B Durable with one more
/// linked turn than it has.
fn durable_b(e: &mut pneuma_profile::Record) {
    use pneuma_profile::{Content, Data};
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

/// The first segment file of an export.
fn segment(out: &Path) -> std::path::PathBuf {
    let mut files: Vec<_> = fs::read_dir(out)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
        .collect();
    files.sort();
    files.remove(0)
}

#[test]
fn a_hand_edited_line_fails_cer_s_check() {
    let (_s, out) = exported(&|_| {});
    let path = segment(&out);
    let text = fs::read_to_string(&path).unwrap();
    // The setting's capture turned off, in its line's object.
    let edited = text.replacen("\"capture\":\"on\"", "\"capture\":\"no\"", 1);
    assert_ne!(edited, text);
    fs::write(&path, edited).unwrap();
    let r = run(&[&out]);
    assert_eq!(r.code, 1, "{}", r.stdout);
    let found = findings(&r.report.unwrap());
    // CER's two findings: the segment's hash, and the object at seq 9,
    // the setting, whose content no longer hashes to its own.
    let cer: Vec<_> = found.iter().filter(|f| f[0] == "log-invalid").collect();
    let file = path.file_name().unwrap().to_str().unwrap();
    assert_eq!(cer.len(), 2, "{found:?}");
    assert_eq!(
        cer[0][1..],
        ["", file, "S_SEGMENT_HASH"].map(str::to_string)
    );
    assert_eq!(
        (cer[1][1].as_str(), cer[1][3].as_str()),
        ("9", "S_OBJECT_INVALID")
    );
    // The setting left out, the replay differs downstream: each grade
    // event differs from it, and the codes of a record placed without it
    // (contract, reading 7).
    assert!(found
        .iter()
        .all(|f| ["log-invalid", "grade-mismatch", "code-mismatch"].contains(&f[0].as_str())));
}

/// Rewrite `pneuma.json` through `edit` of its text.
fn edit_side(out: &Path, edit: impl FnOnce(String) -> String) {
    let path = out.join(EXPORT_FILE);
    let text = fs::read_to_string(&path).unwrap();
    let edited = edit(text.clone());
    assert_ne!(edited, text);
    fs::write(&path, edited).unwrap();
}

#[test]
fn each_edit_of_pneuma_json_is_its_finding() {
    let (s, clean) = exported(&|_| {});
    let a = s.turns[0].to_string();
    let b = s.turns[1].to_string();
    let copy = |name: &str| {
        let to = s.root.path().join(name);
        copy_dir(&clean, &to);
        to
    };
    // The text of one record's entry in the codes list, edited.
    let entry = |t: String, record: &str, edit: &dyn Fn(&str) -> String| {
        let end = t.find(&format!(",\"record\":\"{record}\"}}")).unwrap();
        let start = t[..end].rfind("{\"codes\":").unwrap();
        format!("{}{}{}", &t[..start], edit(&t[start..end]), &t[end..])
    };
    let side = |name: &str, edit: &dyn Fn(String) -> String| {
        let out = copy(name);
        edit_side(&out, edit);
        let report = verify_export(&out).unwrap();
        assert!(!report.passed());
        report
            .findings
            .iter()
            .map(|f| (f.finding, f.record.clone(), f.factor.clone()))
            .collect::<Vec<_>>()
    };
    let invalid = |member: &str| {
        vec![(
            Finding::ProfileInvalid,
            None,
            format!("pneuma.json{member}"),
        )]
    };
    let mismatch = |record: &str, name: &str| {
        vec![(
            Finding::CodeMismatch,
            Some(record.to_string()),
            name.to_string(),
        )]
    };
    // A's code changed: code-mismatch naming A and the code's name.
    assert_eq!(
        side("code", &|t| entry(t, &a, &|e| e
            .replace("18340530", "18340531"))),
        mismatch(&a, "place")
    );
    // B's "also" code gone.
    assert_eq!(
        side("also", &|t| t.replace("\"also-b6\":\"9927891870\",", "")),
        mismatch(&b, "also-b6")
    );
    // A code the walk does not give.
    assert_eq!(
        side("extra", &|t| entry(t, &a, &|e| e
            .replace("{\"place\"", "{\"also-b2\":\"7\",\"place\""))),
        mismatch(&a, "also-b2")
    );
    // A record with codes it does not have.
    let c = s.turns[2].to_string();
    assert_eq!(
        side("unplaced", &|t| t.replacen(
            &format!(",\"record\":\"{c}\"}}"),
            ",\"record\":\"sha256:00\"}",
            1
        )),
        [mismatch("sha256:00", "place"), mismatch(&c, "place")].concat()
    );
    // Not canonical, the wrong profile, size or rule sets, no codes list.
    assert_eq!(side("spaced", &|t| format!(" {t}")), invalid(""));
    assert_eq!(
        side("profile", &|t| t.replace("pneuma/0", "pneuma/1")),
        invalid(".profile")
    );
    assert_eq!(
        side("size", &|t| t.replace(
            &format!("\"size\":\"{}\"", s.head().0),
            "\"size\":\"1\""
        )),
        invalid(".size")
    );
    assert_eq!(
        side("rules", &|t| t.replacen(
            "pneuma-rules-",
            "pneuma-rulez-",
            1
        )),
        invalid(".rules")
    );
    assert_eq!(
        side("codes", &|t| t.replacen("\"codes\":[", "\"codes\":[1,", 1)),
        invalid(".codes")
    );
    assert_eq!(
        side("member", &|t| t.replace("\"size\"", "\"sizes\"")),
        invalid("")
    );
    // Not there.
    let out = copy("gone");
    fs::remove_file(out.join(EXPORT_FILE)).unwrap(); // DELETE-OK(test: a lost file)
    let report = verify_export(&out).unwrap();
    assert_eq!(report.findings.len(), 1);
    assert_eq!(report.findings[0].factor, "pneuma.json");
    // Each left out.
    let report = verify_export_without(&out, Finding::ProfileInvalid).unwrap();
    assert!(report.passed());
}

#[test]
fn the_binary_refuses_no_export_or_the_wrong_arguments() {
    let empty = tempfile::tempdir().unwrap();
    assert_eq!(run(&[]).code, 2);
    assert_eq!(run(&[empty.path(), empty.path()]).code, 2);
    let r = run(&[empty.path()]);
    assert_eq!((r.code, r.stdout.as_str()), (2, ""));
    assert!(verify_export(empty.path()).is_err());
    // A folder name that is not UTF-8 is refused as no export, not a panic.
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let not_utf8 = empty.path().join(std::ffi::OsStr::from_bytes(b"bad\xff"));
        let r = run(&[not_utf8.as_path()]);
        assert_eq!((r.code, r.stdout.as_str()), (2, ""));
    }
}

#[test]
fn the_binary_gives_the_reason_when_standard_output_fails() {
    let (_s, out) = exported(&|_| {});
    let home = tempfile::tempdir().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_pneuma-verify-export"))
        .arg(&out)
        .env_clear()
        .env("HOME", home.path())
        .current_dir(home.path())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Its standard output closed before it writes the report: exit 2,
    // with the reason on standard error (contract section 10).
    drop(child.stdout.take());
    let done = child.wait_with_output().unwrap();
    assert_eq!(done.status.code(), Some(2));
    let stderr = String::from_utf8(done.stderr).unwrap();
    assert!(stderr.contains("standard output"), "{stderr}");
}

#[test]
fn an_export_after_a_checkpoint_verifies_offline_and_its_retry_changes_nothing() {
    let (mut s, _) = exported(&|_| {});
    let signer = evidence_store::SeedSigner::from_hex(&"5e".repeat(32)).unwrap();
    let info = s.vault.checkpoint(&signer).unwrap();
    s.another(4);
    let out = s.root.path().join("checked");
    s.export(&out);
    let r = run(&[&out]);
    assert_eq!(r.code, 0, "{}", r.stdout);
    let report = r.report.unwrap();
    assert_eq!(report["passed"], Value::Bool(true));
    let head = s.head().0;
    assert_eq!(report["as_of"], head.to_string().as_str());
    // The checkpoint signs everything before its own two lines.
    assert_eq!(
        report["unsigned_tail"],
        (head - info.size).to_string().as_str()
    );
    assert_eq!(report["codes"], "5");
    // The same export again writes nothing and verifies the same.
    let files = files_under(&out);
    s.export(&out);
    assert_eq!(files_under(&out), files);
    assert_eq!(run(&[&out]).stdout, r.stdout);
    // The anchor file is the vault's: the full verifier checks it over an
    // export; here the vault's own check holds.
    let a = s.vault.anchor_file().unwrap();
    assert_eq!(
        s.vault.check_anchor_file(&a),
        pneuma_vault::AnchorVerdict::Equal
    );
}
