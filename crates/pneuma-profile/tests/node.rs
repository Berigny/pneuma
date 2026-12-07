//! Foundation step F2.3 (`docs/contracts/profile.md`, section 12): every id
//! and `at` agrees in Python, Rust and Node.
//!
//! Python wrote the vectors. The crate seals every O case's record and
//! computes every A case's `at`, and writes them to a scratch file. Then
//! `tests/js/profile.mjs` runs CER's JavaScript reference from the CER
//! checkout Cargo built `evidence-core` from, found through `cargo metadata`
//! as `crates/pneuma-lattice/tests/dictionaries.rs` finds it: it checks
//! every profile vector and the crate's values against CER's, and writes
//! CER's values back, which this test compares with the crate's (T18, T19).
//! The other tests plant faults the script must refuse (T20): in the
//! crate's values, in the CER checkout, and in a copy of the vectors.
//!
//! Needs `node` (Node 22) on the path, or `NODE`, and `git`.
//! `PNEUMA_SKIP_NODE=1` skips these tests where Node is not installed, as
//! the codes round trip does; CI never sets it.

// Reads the vectors, writes scratch files, and runs rustc, cargo, git and
// node, which the library never does.
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

mod common;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

use common::{cases, cer, name, records, root};
use evidence_core::{canon, object, time};
use pneuma_profile::{deterministic_at, seal, Kind};
use serde_json::{json, Value};

/// The commit the workspace pins CER at (`Cargo.toml`).
const PINNED: &str = "015d60cd31265d56bf155ece4e653e0afcad8ed5";

/// The host's target triple, from the `host:` line of `rustc -vV`.
fn host_triple() -> String {
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let out = Command::new(rustc)
        .arg("-vV")
        .output()
        .expect("rustc -vV runs");
    assert!(out.status.success(), "rustc -vV failed");
    String::from_utf8(out.stdout)
        .expect("rustc -vV prints UTF-8")
        .lines()
        .find_map(|l| l.strip_prefix("host: "))
        .expect("rustc -vV names the host")
        .trim()
        .to_string()
}

/// The CER checkout Cargo built evidence-core from: the pinned commit.
///
/// `cargo metadata` runs offline and filtered to the host: unfiltered, it
/// needs every package in Cargo.lock on disk, including ones only other
/// platforms build, which a fresh runner never downloads.
fn cer_root() -> PathBuf {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let out = Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--offline"])
        .args(["--filter-platform", &host_triple()])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("cargo metadata runs");
    assert!(
        out.status.success(),
        "cargo metadata: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let meta: Value = serde_json::from_slice(&out.stdout).expect("metadata JSON");
    let package = meta["packages"]
        .as_array()
        .expect("packages")
        .iter()
        .find(|p| p["name"] == "evidence-core")
        .expect("evidence-core in the graph");
    assert!(
        package["id"].as_str().is_some_and(|id| id.contains(PINNED)),
        "evidence-core is not at the pinned commit: {}",
        package["id"]
    );
    let manifest = PathBuf::from(package["manifest_path"].as_str().expect("manifest path"));
    manifest
        .ancestors()
        .nth(3)
        .expect("crates/evidence-core/Cargo.toml")
        .to_path_buf()
}

/// Node, or nothing where it is missing and `PNEUMA_SKIP_NODE` is set.
fn node() -> Option<String> {
    let node = std::env::var("NODE").unwrap_or_else(|_| "node".to_string());
    if Command::new(&node).arg("--version").output().is_err() {
        assert!(
            std::env::var_os("PNEUMA_SKIP_NODE").is_some(),
            "node not found: install Node 22, set NODE, or set PNEUMA_SKIP_NODE=1 to skip"
        );
        return None;
    }
    Some(node)
}

/// A scratch folder of this test's own, removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new(label: &str) -> Scratch {
        static N: AtomicUsize = AtomicUsize::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "pneuma-profile-node-{label}-{}-{n}",
            std::process::id()
        ));
        if dir.exists() {
            std::fs::remove_dir_all(&dir).unwrap();
        }
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The crate's ids and canonical texts of every O case, and its `at` for
/// every A case, in the vectors' order.
fn rust_values() -> Value {
    let objects: Vec<Value> = records()
        .iter()
        .map(|(n, r, _)| {
            let (id, bytes) = seal(r).unwrap_or_else(|e| panic!("{n}: {e}"));
            json!({"name": n, "id": id.as_str(), "canonical": String::from_utf8(bytes).unwrap()})
        })
        .collect();
    let parse = |v: &Value| time::parse(v.as_str().unwrap()).unwrap();
    let ats: Vec<Value> = cases("at.json")
        .iter()
        .map(|c| {
            let prevs: Vec<_> = c["input"]["prevs"]
                .as_array()
                .unwrap()
                .iter()
                .map(parse)
                .collect();
            let at = deterministic_at(parse(&c["input"]["read"]), &prevs);
            json!({"name": name(c), "at": at})
        })
        .collect();
    json!({"objects": objects, "ats": ats})
}

/// `node tests/js/profile.mjs --cer <cer>`, with `--rust <out>` if given.
fn run(node: &str, cer: &Path, out: Option<&Path>) -> Output {
    run_on(node, cer, out, None)
}

/// [`run`], with `--vectors <vectors>` if given.
fn run_on(node: &str, cer: &Path, out: Option<&Path>, vectors: Option<&Path>) -> Output {
    let mut command = Command::new(node);
    command
        .arg(root().join("tests/js/profile.mjs"))
        .arg("--cer")
        .arg(cer);
    if let Some(out) = out {
        command.arg("--rust").arg(out);
    }
    if let Some(vectors) = vectors {
        command.arg("--vectors").arg(vectors);
    }
    command.output().expect("node runs")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// Runs git in `dir`, which must succeed.
fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .expect("git runs");
    assert!(out.status.success(), "git {args:?}: {}", text(&out.stderr));
}

#[test]
fn t18_t19_every_id_and_at_agree_in_python_rust_and_node() {
    let Some(node) = node() else { return };
    let cer = cer_root();
    let dir = Scratch::new("agree");
    let mine = rust_values();
    assert_eq!(mine["objects"].as_array().unwrap().len(), 45);
    assert_eq!(mine["ats"].as_array().unwrap().len(), 11);
    std::fs::write(dir.0.join("rust.json"), mine.to_string()).unwrap();
    let out = run(&node, &cer, Some(&dir.0));
    assert!(
        out.status.success(),
        "{}{}",
        text(&out.stdout),
        text(&out.stderr)
    );
    // Every vector file went through CER's JavaScript, and every value of
    // the crate's file.
    let stdout = text(&out.stdout);
    let summary = stdout
        .trim()
        .strip_prefix(&format!("profile: CER's JavaScript at {PINNED} agrees: "))
        .unwrap_or_else(|| panic!("{stdout}"));
    assert_eq!(
        summary.split(", ").collect::<Vec<_>>(),
        [
            "45 objects",
            "22 schema hashes",
            "67 refused objects",
            "11 ats",
            "14 times",
            "25 lanes",
            "19 keys",
            "45 Rust objects",
            "11 Rust ats"
        ]
    );
    // CER's values, as Node wrote them back, are the crate's.
    let theirs: Value =
        serde_json::from_slice(&std::fs::read(dir.0.join("node.json")).unwrap()).unwrap();
    assert_eq!(theirs, mine);
}

#[test]
fn t20_node_refuses_rusts_values_with_an_id_a_text_or_an_at_changed_or_a_case_left_out() {
    let Some(node) = node() else { return };
    let cer = cer_root();
    let mine = rust_values();
    let other_id = mine["objects"][1]["id"].clone();
    let spaced = mine["objects"][0]["canonical"]
        .as_str()
        .unwrap()
        .replacen('{', "{ ", 1);
    type Fault = Box<dyn Fn(&mut Value)>;
    let faults: Vec<(&str, Fault, &str)> = vec![
        (
            "an id",
            Box::new(move |v| v["objects"][0]["id"] = other_id.clone()),
            "rust.json: O1-setting",
        ),
        (
            "a canonical text with a space",
            Box::new(move |v| v["objects"][0]["canonical"] = json!(spaced)),
            "rust.json: O1-setting",
        ),
        (
            "an at",
            Box::new(|v| v["ats"][0]["at"] = json!("2026-12-07T09:15:00.124Z")),
            "rust.json: the ats",
        ),
        (
            "a case left out",
            Box::new(|v| {
                v["objects"].as_array_mut().unwrap().pop();
            }),
            "rust.json: the O cases",
        ),
    ];
    for (what, plant, says) in faults {
        let dir = Scratch::new("fault");
        let mut values = mine.clone();
        plant(&mut values);
        assert_ne!(values, mine, "{what}");
        std::fs::write(dir.0.join("rust.json"), values.to_string()).unwrap();
        let out = run(&node, &cer, Some(&dir.0));
        let stderr = text(&out.stderr);
        assert!(!out.status.success(), "{what}: Node passed");
        assert!(stderr.contains(says), "{what}: {stderr}");
        assert!(!dir.0.join("node.json").exists(), "{what}");
    }
}

#[test]
fn t20_node_refuses_a_cer_checkout_with_a_changed_file_or_at_another_commit() {
    let Some(node) = node() else { return };
    let cer = cer_root();
    let dir = Scratch::new("clone");
    let clone = dir.0.join("cer");
    git(
        &dir.0,
        &[
            "clone",
            "--quiet",
            "--shared",
            "--no-checkout",
            cer.to_str().unwrap(),
            "cer",
        ],
    );
    git(&clone, &["checkout", "--quiet", "--detach", PINNED]);
    let out = run(&node, &clone, None);
    assert!(out.status.success(), "{}", text(&out.stderr));

    // A tracked file of the reference changed.
    let file = clone.join("tools/reference/log.mjs");
    let mut bytes = std::fs::read(&file).unwrap();
    bytes.extend_from_slice(b"\n");
    std::fs::write(&file, bytes).unwrap();
    let out = run(&node, &clone, None);
    assert!(!out.status.success());
    assert!(
        text(&out.stderr).contains("has changed files"),
        "{}",
        text(&out.stderr)
    );
    git(
        &clone,
        &["checkout", "--quiet", "--", "tools/reference/log.mjs"],
    );

    // Another commit, with the same files.
    git(
        &clone,
        &[
            "-c",
            "user.name=pneuma-test",
            "-c",
            "user.email=pneuma-test@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "--quiet",
            "--allow-empty",
            "--no-verify",
            "-m",
            "another commit",
        ],
    );
    let out = run(&node, &clone, None);
    assert!(!out.status.success());
    assert!(
        text(&out.stderr).contains(&format!("not the pinned {PINNED}")),
        "{}",
        text(&out.stderr)
    );
}

/// The case of a vector file with this name, to change in place.
fn case_mut<'a>(file: &'a mut Value, wanted: &str) -> &'a mut Value {
    file["cases"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|c| c["name"] == wanted)
        .unwrap_or_else(|| panic!("no case {wanted}"))
}

/// O1-turn with its `schema.hash` changed and sealed again, so its id,
/// canonical text and lane still agree with CER's and only the schema hash
/// is wrong.
fn reseal_with_another_schema_hash(v: &mut Value) {
    let c = case_mut(v, "O1-turn");
    let mut obj: Value = serde_json::from_str(c["expect"]["canonical"].as_str().unwrap()).unwrap();
    obj.as_object_mut().unwrap().remove("id");
    obj["schema"]["hash"] = json!(Kind::Setting.schema_hash());
    let sealed = object::seal(&cer(&obj));
    c["expect"]["id"] = json!(sealed.get("id").unwrap().as_str().unwrap());
    c["expect"]["canonical"] = json!(canon::canonicalize(&sealed));
}

#[test]
fn t20_node_refuses_each_vector_file_with_a_value_changed() {
    let Some(node) = node() else { return };
    let cer = cer_root();
    let vectors = root().join("spikes/vectors/profile");
    let other_id = format!("sha256:{}", "0".repeat(64));
    type Plant = Box<dyn Fn(&mut Value)>;
    let set = |case: &'static str, path: &'static [&'static str], to: Value| -> Plant {
        Box::new(move |v: &mut Value| {
            let mut at = case_mut(v, case);
            for part in path {
                at = match at {
                    Value::Array(items) => &mut items[part.parse::<usize>().unwrap()],
                    other => &mut other[*part],
                };
            }
            *at = to.clone();
        })
    };
    // (file, what, the change, a case name the refusal names). Each change
    // is read by one comparison of the script, so leaving that comparison
    // out lets the run pass.
    let faults: Vec<(&str, &str, Plant, &str)> = vec![
        (
            "objects.json",
            "an id",
            set("O1-turn", &["expect", "id"], json!(other_id)),
            "O1-turn",
        ),
        (
            "objects.json",
            "a canonical text with a space",
            Box::new(|v: &mut Value| {
                let c = case_mut(v, "O1-turn");
                let spaced = c["expect"]["canonical"]
                    .as_str()
                    .unwrap()
                    .replacen('{', "{ ", 1);
                c["expect"]["canonical"] = json!(spaced);
            }),
            "O1-turn",
        ),
        (
            "objects.json",
            "a lane",
            set(
                "O1-turn",
                &["expect", "lane"],
                json!("assert:pneuma/prompt"),
            ),
            "O1-turn",
        ),
        (
            "objects.json",
            "an object's schema hash, sealed again",
            Box::new(reseal_with_another_schema_hash),
            "O1-turn",
        ),
        (
            "objects.json",
            "a rule set's hash",
            set("O7-decay", &["expect", "hash"], json!(other_id)),
            "O7-decay",
        ),
        (
            "objects.json",
            "a kind's schema hash in O10",
            set(
                "O10-kinds",
                &["expect", "kinds", "2", "schema_hash"],
                json!(other_id),
            ),
            "O10-kinds: turn",
        ),
        (
            "objects.json",
            "a kind's lane in O10",
            set(
                "O10-kinds",
                &["expect", "kinds", "2", "lane"],
                json!("assert:pneuma/prompt"),
            ),
            "O10-kinds: turn",
        ),
        (
            "objects.json",
            "a schema file O10 leaves out",
            Box::new(|v: &mut Value| {
                case_mut(v, "O10-kinds")["expect"]["kinds"]
                    .as_array_mut()
                    .unwrap()
                    .pop();
            }),
            "O10-kinds",
        ),
        (
            "bad.json",
            "a refused object CER refuses too",
            Box::new(|v: &mut Value| {
                let c = case_mut(v, "B1-not-assert");
                let mut obj: Value =
                    serde_json::from_str(c["input"]["object"].as_str().unwrap()).unwrap();
                obj.as_object_mut().unwrap().remove("subject");
                c["input"]["object"] = json!(obj.to_string());
            }),
            "B1-not-assert: CER refuses",
        ),
        (
            "bad.json",
            "a refused object held sealed",
            Box::new(|v: &mut Value| {
                let c = case_mut(v, "B1-not-assert");
                let mut obj: Value =
                    serde_json::from_str(c["input"]["object"].as_str().unwrap()).unwrap();
                obj["id"] = json!(format!("sha256:{}", "0".repeat(64)));
                c["input"]["object"] = json!(obj.to_string());
            }),
            "B1-not-assert: held unsealed",
        ),
        (
            "at.json",
            "an at",
            set(
                "A1-no-prev",
                &["expect", "at"],
                json!("2026-12-07T09:15:00.124Z"),
            ),
            "A1-no-prev",
        ),
        (
            "periods.json",
            "seconds",
            set("D3-first-of-second", &["expect", "secs"], json!("345601")),
            "D3-first-of-second",
        ),
        (
            "periods.json",
            "nanoseconds",
            set("D3-first-of-second", &["expect", "nanos"], json!("1")),
            "D3-first-of-second",
        ),
        (
            "periods.json",
            "a period",
            set("D3-first-of-second", &["expect", "period"], json!("2")),
            "D3-first-of-second",
        ),
        (
            "periods.json",
            "a day",
            set("D3-first-of-second", &["expect", "day"], json!("5")),
            "D3-first-of-second",
        ),
        (
            "lanes.json",
            "a lane",
            set("L2-next-version", &["expect", "lane"], json!("record")),
            "L2-next-version",
        ),
        (
            "idem.json",
            "a key",
            set("K1-event", &["expect", "key"], json!("0".repeat(64))),
            "K1-event",
        ),
        (
            "idem.json",
            "a message",
            set("K1-event", &["expect", "message_hex"], json!("00")),
            "K1-event",
        ),
        (
            "idem.json",
            "an error code",
            set("K11-short-key", &["error"], json!("bad-witness-hash")),
            "K11-short-key",
        ),
    ];
    // The copy as it is passes.
    let clean = Scratch::new("vectors");
    for file in std::fs::read_dir(&vectors).unwrap() {
        let file = file.unwrap();
        std::fs::copy(file.path(), clean.0.join(file.file_name())).unwrap();
    }
    let out = run_on(&node, &cer, None, Some(&clean.0));
    assert!(out.status.success(), "{}", text(&out.stderr));
    for (file, what, plant, says) in faults {
        let dir = Scratch::new("vector-fault");
        for f in std::fs::read_dir(&clean.0).unwrap() {
            let f = f.unwrap();
            std::fs::copy(f.path(), dir.0.join(f.file_name())).unwrap();
        }
        let path = dir.0.join(file);
        let before: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        let mut after = before.clone();
        plant(&mut after);
        assert_ne!(after, before, "{what}");
        std::fs::write(&path, serde_json::to_vec_pretty(&after).unwrap()).unwrap();
        let out = run_on(&node, &cer, None, Some(&dir.0));
        let stderr = text(&out.stderr);
        assert!(!out.status.success(), "{file}, {what}: Node passed");
        assert!(stderr.contains(says), "{file}, {what}: {stderr}");
    }
    // A file the script does not check.
    std::fs::write(clean.0.join("extra.json"), "{}").unwrap();
    let out = run_on(&node, &cer, None, Some(&clean.0));
    assert!(!out.status.success(), "an extra file: Node passed");
    assert!(
        text(&out.stderr).contains("holds other files"),
        "{}",
        text(&out.stderr)
    );
}
