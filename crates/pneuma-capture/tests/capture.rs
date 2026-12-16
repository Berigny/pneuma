//! The capturer through a real vault (contract sections 4, 6, 7 and 8):
//! re-ingest, the screen on every sealed stream, two write batches under a
//! clock that repeats or stays in one millisecond, the idle timeout, the
//! settings, copy groups from the log, and the refusals.

// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

mod common;

use common::*;
use evidence_store::{Clock, MemLog, ScriptClock, SqliteLog};
use std::collections::BTreeSet;

use pneuma_capture::{
    copy_groups, decode_body, encode_body, same_text, Act, ActKind, Applies, CaptureError,
    CapturePath, CaptureRule, Capturer, Card, Client, CloseCause, Flag, GapCause, HookEvent, How,
    Label, NotGiven, Origin, Parent, Paste, Prior, SessionRef, Settings, Shown, Start, StoredPart,
    Switch, ToolKind, Turn, HOOK_TOOLS, KEY_BYTES, MCP_PREFIX, OWN_SERVER, PART_HEADER,
};
use pneuma_match::Form;
use pneuma_place::PartKind;
use pneuma_profile::{Content, Data, FactLog, Kind, RecordId, Timestamp};
use pneuma_screen::{leftovers, Class};
use pneuma_state::State;
use pneuma_vault::{BlobState, Ledger, SeededEntropy, Vault, VaultError, Written};

const PROVIDER_KEY: &[u8] = b"sk-Ab1Cd2Ef3Gh4Ij5Kl6Mn7Op8Qr9St0Uv1Wx2Yz3";
const SECRET_ASSIGN: &[u8] = b"password=SecretValue123";
const BEARER: &[u8] = b"Authorization: Bearer d2hhdGV2ZXI=";

fn at(secs: i64, millis: u32) -> String {
    evidence_log::clock::format_millis(t(9 * 3600 + secs, millis * 1_000_000))
}

/// A vault whose clock gives the genesis, the shipped sets and the setting
/// one second apart, then `then`; the setting written.
fn vault<L: Ledger>(rig: &Rig, then: &[Timestamp]) -> Vault<L> {
    let mut readings = vec![t(9 * 3600, 0), t(9 * 3600 + 1, 0), t(9 * 3600 + 2, 0)];
    readings.extend_from_slice(then);
    let mut v = rig.init::<L>(
        ScriptClock::from_timestamps(readings),
        b"capture-test-vault",
    );
    v.append_events(&[setting(&at(1, 500))]).unwrap();
    v
}

fn capturer<L: Ledger>(v: &mut Vault<L>) -> Capturer<'_, L> {
    let clock = ScriptClock::from_timestamps((0..20).map(|i| t(9 * 3600 + 100 + i, 0)));
    Capturer::new(
        v,
        pneuma_decide::shipped().unwrap(),
        SCOPE,
        Box::new(SeededEntropy::new(b"capture-test-capture")),
        Box::new(clock),
    )
    .unwrap()
}

/// Seconds after the setting, one batch each.
fn seconds(n: i64) -> Vec<Timestamp> {
    (0..n).map(|i| t(9 * 3600 + 3 + i, 0)).collect()
}

fn spine() -> Vec<HookEvent> {
    let mut input = b"{\"cmd\":\"git diff --stat\",\"env\":\"".to_vec();
    input.extend_from_slice(SECRET_ASSIGN);
    input.extend_from_slice(b"\"}");
    let mut output = b"3 files changed\n".to_vec();
    output.extend_from_slice(PROVIDER_KEY);
    vec![
        prompt("s1", "t1", b"How should the notes be grouped?"),
        stop("s1", "t1", b"By area, then by change."),
        display("s1", "t1", b"By area, then by change."),
        prompt("s1", "t2", b"List the files that changed."),
        tool("s1", "t2", "shell", &input, &output),
        stop("s1", "t2", b"Three files changed."),
        display("s1", "t2", b"Three files changed."),
        prompt("s1", "t3", b"Thanks."),
        stop("s1", "t3", b"You are welcome."),
        display("s1", "t3", b"You are welcome."),
        end("s1"),
    ]
}

fn reingest<L: Ledger>() {
    let rig = Rig::new();
    let mut v = vault::<L>(&rig, &seconds(6));
    let mut c = capturer(&mut v);
    let mut first = Vec::new();
    for e in spine() {
        let w = c.on_event(e).unwrap();
        assert!(matches!(w, Written::New(_)));
        if !w.receipts().is_empty() {
            first.push(w.into_receipts());
        }
    }
    assert_eq!(first.len(), 3, "three capture batches");
    let head = head(c.vault());
    let blobs = rig.blob_files();
    let mut again = Vec::new();
    for e in spine() {
        match c.on_event(e).unwrap() {
            Written::Already(r) => again.push(r),
            Written::New(r) => assert!(r.is_empty(), "a second delivery writes nothing"),
            Written::Erased(_) => panic!("nothing here is erased"),
        }
    }
    // The same receipts, each marked a duplicate (vault contract, reading
    // 23).
    let unmarked = |rs: &[Vec<evidence_store::Receipt>]| {
        rs.iter()
            .map(|r| {
                r.iter()
                    .map(|x| {
                        assert!(x.duplicate);
                        evidence_store::Receipt {
                            duplicate: false,
                            ..x.clone()
                        }
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(unmarked(&again), first, "the original receipts");
    assert_eq!(head, common::head(c.vault()), "the head is unchanged");
    assert_eq!(blobs, rig.blob_files(), "no blob file");
    // The capturer's sessions carry the held turns forward: a new turn after
    // the re-ingest names C as its previous turn.
    let c_id = RecordId::parse(&first[2][0].reference).unwrap();
    c.on_event(prompt("s1", "t4", b"One more.")).unwrap();
    c.on_event(stop("s1", "t4", b"Sure.")).unwrap();
    let w = c.on_event(end("s1")).unwrap();
    let id = RecordId::parse(&w.receipts()[1].reference).unwrap();
    let item = c.vault().facts().by_id(&id).unwrap();
    assert_eq!(
        item.record.data.get("previous").unwrap(),
        &pneuma_profile::Data::List(vec![pneuma_profile::Data::text(c_id.as_str())])
    );
}

#[test]
fn reingest_returns_the_original_receipts_on_mem_log() {
    reingest::<MemLog>();
}

#[test]
fn reingest_returns_the_original_receipts_on_sqlite_log() {
    reingest::<SqliteLog>();
}

#[test]
fn each_capture_returns_its_record_ids_and_grade() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(3));
    let mut c = capturer(&mut v);
    let mut grades = Vec::new();
    for e in spine() {
        let w = c.on_event(e).unwrap();
        for r in w.receipts() {
            let id = RecordId::parse(&r.reference).unwrap();
            if let Some(view) = c.view(&id) {
                grades.push((view.graded.grade.name(), view.score));
            }
        }
    }
    assert_eq!(
        grades,
        [("thin", 60), ("established", 120), ("thin", 48)],
        "foundation 6.1's A, B and C"
    );
}

/// Every live blob's stored parts, by record.
fn stored<L: Ledger>(v: &Vault<L>) -> Vec<(Kind, Vec<StoredPart>)> {
    v.facts()
        .items()
        .iter()
        .filter(|i| matches!(i.record.content, Content::Blob { .. }))
        .map(|i| {
            let (state, bytes) = v.open_blob(&i.id).unwrap();
            assert_eq!(state, BlobState::Live);
            (i.record.kind, decode_body(&bytes.unwrap()).unwrap())
        })
        .collect()
}

fn holds(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

#[test]
fn every_stream_is_screened_before_it_is_sealed() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(2));
    let mut c = capturer(&mut v);
    let with = |a: &[u8], b: &[u8]| [a, b].concat();
    let events = vec![
        prompt("s1", "t1", &with(b"Use ", BEARER)),
        tool(
            "s1",
            "t1",
            "file-edit",
            &with(b"{\"k\":\"", PROVIDER_KEY),
            SECRET_ASSIGN,
        ),
        stop("s1", "t1", &with(b"Set ", PROVIDER_KEY)),
        display("s1", "t1", &with(b"Set with ", SECRET_ASSIGN)),
        prompt("s1", "t2", &with(b"Again ", SECRET_ASSIGN)),
        end("s1"),
    ];
    for e in events {
        c.on_event(e).unwrap();
    }
    let all = stored(c.vault());
    let kinds: Vec<Kind> = all.iter().map(|(k, _)| *k).collect();
    assert_eq!(
        kinds,
        [Kind::Prompt, Kind::Turn, Kind::Turn, Kind::Prompt],
        "the prompt, the reply, the display copy and the closing prompt"
    );
    let reply_parts: Vec<PartKind> = all[1].1.iter().map(|p| p.kind).collect();
    assert_eq!(
        reply_parts,
        [PartKind::Text, PartKind::ToolUse, PartKind::ToolResult]
    );
    for (_, parts) in &all {
        for p in parts {
            for secret in [PROVIDER_KEY, SECRET_ASSIGN, BEARER] {
                assert!(!holds(&p.bytes, secret), "a planted token was sealed");
            }
            assert!(holds(&p.bytes, b"[redacted:"));
            assert!(leftovers(&p.bytes).values().all(|&n| n == 0));
        }
    }
    // Each record counts its own hits, and no leftovers.
    for item in c.vault().facts().items() {
        let Some(screen) = item.record.data.get("screen") else {
            continue;
        };
        let red = screen.get("redacted").unwrap();
        let total: u64 = Class::ALL
            .iter()
            .map(|c| {
                red.get(c.name())
                    .unwrap()
                    .as_text()
                    .unwrap()
                    .parse::<u64>()
                    .unwrap()
            })
            .sum();
        let left = screen.get("leftovers").unwrap();
        assert!(Class::ALL
            .iter()
            .all(|c| left.get(c.name()).unwrap().as_text() == Some("0")));
        let want = if item.record.kind == Kind::Turn
            && item.record.data.get("path").unwrap().as_text() == Some("hook-stop")
        {
            3
        } else {
            1
        };
        assert_eq!(total, want, "{:?}", item.record.kind);
    }
}

/// A file-edit tool's input holding a private key as JSON carries it: one
/// line, its line ends as `\n` escapes (vector W12).
const ESCAPED_PEM_EDIT: &[u8] = b"{\"file_path\":\"/tmp/project/id_rsa\",\"old_string\":\"\",\"new_string\":\"-----BEGIN RSA PRIVATE KEY-----\\nMIIEsyntheticKeyBody0123456789\\n-----END RSA PRIVATE KEY-----\\n\"}";

#[test]
fn an_escaped_private_key_in_a_file_edit_is_sealed_redacted() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(1));
    let mut c = capturer(&mut v);
    for e in [
        prompt("s1", "t1", b"Add the deploy key."),
        tool(
            "s1",
            "t1",
            "file-edit",
            ESCAPED_PEM_EDIT,
            b"The file was written.",
        ),
        stop("s1", "t1", b"Added."),
        display("s1", "t1", b"Added."),
        end("s1"),
    ] {
        c.on_event(e).unwrap();
    }
    let all = stored(c.vault());
    let input = all
        .iter()
        .flat_map(|(_, parts)| parts)
        .find(|p| p.kind == PartKind::ToolUse)
        .unwrap();
    assert!(
        !holds(&input.bytes, b"synthetic"),
        "the key body was sealed"
    );
    let json: serde_json::Value = serde_json::from_slice(&input.bytes).unwrap();
    assert_eq!(json["new_string"], "[redacted:private-key]", "still JSON");
    let turn = c
        .vault()
        .facts()
        .items()
        .iter()
        .find(|i| i.record.kind == Kind::Turn)
        .unwrap()
        .record
        .data
        .clone();
    let screen = turn.get("screen").unwrap();
    assert_eq!(screen.get("version").unwrap().as_text(), Some("2"));
    let count = |side: &str, class: Class| {
        screen
            .get(side)
            .unwrap()
            .get(class.name())
            .unwrap()
            .as_text()
            .map(str::to_string)
    };
    assert_eq!(count("redacted", Class::PrivateKey).as_deref(), Some("1"));
    assert!(Class::ALL
        .iter()
        .all(|&k| count("leftovers", k).as_deref() == Some("0")));
}

#[test]
fn an_event_s_debug_output_holds_no_captured_bytes() {
    for e in [
        prompt("s1", "t1", PROVIDER_KEY),
        stop("s1", "t1", SECRET_ASSIGN),
        tool("s1", "t1", "file-edit", BEARER, PROVIDER_KEY),
        HookEvent::PasteReceived(Paste {
            session: session("s1"),
            id: b"x1".to_vec(),
            bytes: [SECRET_ASSIGN, BEARER].concat(),
        }),
        HookEvent::CardCalled(Card {
            session: session("s1"),
            bytes: [PROVIDER_KEY, SECRET_ASSIGN].concat(),
        }),
    ] {
        let shown = format!("{e:?}");
        for secret in [PROVIDER_KEY, SECRET_ASSIGN, BEARER] {
            assert!(!holds(shown.as_bytes(), secret), "{shown}");
            let as_list = format!("{secret:?}");
            assert!(!shown.contains(&as_list[1..as_list.len() - 1]), "{shown}");
        }
        assert!(shown.contains(" bytes>"), "{shown}");
    }
}

#[test]
fn a_leftover_is_written_with_the_record_never_held() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(2));
    let mut c = capturer(&mut v);
    // A provider-key shape too short to redact (S4): one leftover.
    let short = b"sk-12345678901234567";
    c.on_event(prompt("s1", "t1", b"Show the key.")).unwrap();
    c.on_event(stop("s1", "t1", &[b"It is ".as_slice(), short].concat()))
        .unwrap();
    let written = c.on_event(end("s1")).unwrap();
    assert!(matches!(written, Written::New(_)), "written at once");
    let turn = c
        .vault()
        .facts()
        .items()
        .iter()
        .find(|i| i.record.kind == Kind::Turn)
        .unwrap();
    let left = turn
        .record
        .data
        .get("screen")
        .unwrap()
        .get("leftovers")
        .unwrap();
    for class in Class::ALL {
        let want = if *class == Class::ProviderKey {
            "1"
        } else {
            "0"
        };
        assert_eq!(
            left.get(class.name()).unwrap().as_text(),
            Some(want),
            "{class:?}"
        );
    }
    let parts = &stored(c.vault())[1].1;
    assert!(parts.iter().any(|p| holds(&p.bytes, short)));
}

/// Two turns of one session, each closed by the next prompt, then the
/// session's end: three batches.
fn two_turns<L: Ledger>(v: &mut Vault<L>) -> Vec<Written> {
    let mut c = capturer(v);
    let mut out = Vec::new();
    for e in [
        prompt("s1", "t1", b"First."),
        stop("s1", "t1", b"One."),
        display("s1", "t1", b"One."),
        prompt("s1", "t2", b"Second."),
        stop("s1", "t2", b"Two."),
        display("s1", "t2", b"Two."),
        end("s1"),
    ] {
        let w = c.on_event(e).unwrap();
        if !w.receipts().is_empty() {
            out.push(w);
        }
    }
    out
}

/// The write batches the fold reads from a log alone: runs of consecutive
/// items with one `received_at` (state contract, reading 1).
fn batches<L: Ledger>(v: &Vault<L>) -> Vec<(Timestamp, usize)> {
    let mut out: Vec<(Timestamp, usize)> = Vec::new();
    for item in v.facts().items() {
        match out.last_mut() {
            Some((at, n)) if *at == item.received_at => *n += 1,
            _ => out.push((item.received_at, 1)),
        }
    }
    out
}

fn two_write_batches(then: &[Timestamp]) {
    for log in 0..2 {
        let rig = Rig::new();
        let (written, runs, folded) = if log == 0 {
            let mut v = vault::<MemLog>(&rig, then);
            let w = two_turns(&mut v);
            let runs = batches(&v);
            let folded = Capturer::new(
                &mut v,
                pneuma_decide::shipped().unwrap(),
                SCOPE,
                Box::new(SeededEntropy::new(b"again")),
                Box::new(ScriptClock::from_timestamps([t(0, 0)])),
            )
            .map(|c| c.state().head());
            (w, runs, folded)
        } else {
            let mut v = vault::<SqliteLog>(&rig, then);
            let w = two_turns(&mut v);
            let runs = batches(&v);
            let folded = Capturer::new(
                &mut v,
                pneuma_decide::shipped().unwrap(),
                SCOPE,
                Box::new(SeededEntropy::new(b"again")),
                Box::new(ScriptClock::from_timestamps([t(0, 0)])),
            )
            .map(|c| c.state().head());
            (w, runs, folded)
        };
        assert_eq!(written.len(), 2, "two capture batches");
        // The shipped sets, the setting and the two captures, the first
        // with its session's record.
        let sizes: Vec<usize> = runs.iter().map(|(_, n)| *n).collect();
        assert_eq!(sizes, [6, 1, 7, 3], "two write batches to the fold");
        assert!(runs.windows(2).all(|w| w[0].0 < w[1].0));
        // At its CER seq: the genesis's two lines come first.
        assert_eq!(folded.unwrap().0, 19, "the fold takes every item");
    }
}

#[test]
fn a_repeated_reading_gives_two_write_batches() {
    let x = t(9 * 3600 + 3, 0);
    two_write_batches(&[x, x, x, t(9 * 3600 + 4, 0)]);
}

#[test]
fn a_reading_in_the_same_millisecond_gives_two_write_batches() {
    let x = t(9 * 3600 + 3, 100_000);
    two_write_batches(&[x, t(9 * 3600 + 3, 900_000), t(9 * 3600 + 3, 1_000_000)]);
}

#[test]
fn a_batch_the_vault_cannot_open_is_refused_and_writes_nothing() {
    let rig = Rig::new();
    let x = t(9 * 3600 + 2, 0);
    let mut v = vault::<MemLog>(&rig, &[x; 100]);
    let before = head(&v);
    let mut c = capturer(&mut v);
    c.on_event(prompt("s1", "t1", b"Ask.")).unwrap();
    c.on_event(stop("s1", "t1", b"Answer.")).unwrap();
    let err = c.on_event(end("s1")).unwrap_err();
    assert_eq!(err, CaptureError::Vault("clock-behind"));
    assert_eq!(err.code(), "vault");
    assert_eq!(before, head(c.vault()));
    assert!(rig.blob_files().is_empty());
}

#[test]
fn a_closing_prompt_whose_close_is_refused_opens_the_next_turn() {
    // The vault's clock repeats the setting's reading for one batch, so
    // the close prompt B makes is refused; the next readings move on.
    let rig = Rig::new();
    let x = t(9 * 3600 + 2, 0);
    let mut then = vec![x; 100];
    then.extend(seconds(2));
    let mut v = vault::<MemLog>(&rig, &then);
    let mut c = capturer(&mut v);
    c.on_event(prompt("s1", "t1", b"Ask A.")).unwrap();
    c.on_event(stop("s1", "t1", b"Answer A.")).unwrap();
    let err = c.on_event(prompt("s1", "t2", b"Ask B.")).unwrap_err();
    assert_eq!(err, CaptureError::Vault("clock-behind"));
    // B's stop retries A's close first, which now succeeds: A's batch, with
    // B's prompt as its closing prompt, and B's turn open with B's stop.
    let w = c.on_event(stop("s1", "t2", b"Answer B.")).unwrap();
    assert!(matches!(w, Written::New(ref r) if !r.is_empty()));
    let w = c.on_event(end("s1")).unwrap();
    assert!(matches!(w, Written::New(ref r) if !r.is_empty()));
    let kinds = |k: Kind| {
        c.vault()
            .facts()
            .items()
            .iter()
            .filter(|i| i.record.kind == k)
            .count()
    };
    assert_eq!(kinds(Kind::Turn), 2, "A and B are both written");
    assert_eq!(kinds(Kind::Prompt), 2);
}

#[test]
fn an_event_after_a_refused_close_returns_the_close_s_new_batch() {
    // As above, but B's prompt is followed at once by C's.
    let rig = Rig::new();
    let x = t(9 * 3600 + 2, 0);
    let mut then = vec![x; 100];
    then.extend(seconds(3));
    let mut v = vault::<MemLog>(&rig, &then);
    let mut c = capturer(&mut v);
    c.on_event(prompt("s1", "t1", b"Ask A.")).unwrap();
    c.on_event(stop("s1", "t1", b"Answer A.")).unwrap();
    let err = c.on_event(prompt("s1", "t2", b"Ask B.")).unwrap_err();
    assert_eq!(err, CaptureError::Vault("clock-behind"));
    // C's prompt closes A again, a new batch, then closes B, whose prompt
    // that batch holds: it returns the new batch, not B's `Already`.
    let w = c.on_event(prompt("s1", "t3", b"Ask C.")).unwrap();
    let turn = c
        .vault()
        .facts()
        .items()
        .iter()
        .find(|i| i.record.kind == Kind::Turn)
        .unwrap()
        .id
        .clone();
    assert!(
        matches!(w, Written::New(ref r) if r.iter().any(|x| x.reference == turn.as_str())),
        "{w:?}"
    );
}

#[test]
fn a_prompt_without_a_reply_is_written_alone_and_held_after() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(4));
    let mut c = capturer(&mut v);
    c.on_event(prompt("s1", "t1", b"First.")).unwrap();
    let w = c.on_event(prompt("s1", "t2", b"Second.")).unwrap();
    // The prompt, and its session's record with the session's first capture.
    assert_eq!(w.receipts().len(), 2);
    let held = RecordId::parse(&w.receipts()[0].reference).unwrap();
    c.on_event(stop("s1", "t2", b"Answer.")).unwrap();
    let w = c.on_event(end("s1")).unwrap();
    // The second prompt opened t2 and is written with it.
    let ids = ids(&w);
    assert_eq!(ids.len(), 3);
    let turn = c
        .vault()
        .facts()
        .by_id(&RecordId::parse(&ids[1]).unwrap())
        .unwrap()
        .record
        .clone();
    assert_eq!(turn.kind, Kind::Turn);
    assert_eq!(
        turn.data.get("prompt").unwrap(),
        &pneuma_profile::Data::List(vec![pneuma_profile::Data::text(&ids[0])])
    );
    // A second delivery of the first prompt alone is found held.
    c.on_event(prompt("s1", "t1", b"First.")).unwrap();
    match c.on_event(prompt("s1", "t2", b"Second.")).unwrap() {
        Written::Already(r) => assert_eq!(r[0].reference, held.as_str()),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_session_end_with_nothing_open_writes_nothing() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(2));
    let before = head(&v);
    let mut c = capturer(&mut v);
    assert!(c.on_event(end("s9")).unwrap().receipts().is_empty());
    assert!(c
        .on_event(HookEvent::Tick(t(50, 0)))
        .unwrap()
        .receipts()
        .is_empty());
    c.on_event(prompt("s1", "t1", b"Ask.")).unwrap();
    c.on_event(end("s1")).unwrap();
    assert!(c.on_event(end("s1")).unwrap().receipts().is_empty());
    assert_eq!(
        head(c.vault()),
        before + 2,
        "only the prompt and its session's record"
    );
}

#[test]
fn names_and_codes() {
    for c in Client::ALL {
        assert_eq!(Client::from_name(c.name()), Some(c));
    }
    assert_eq!(Client::from_name("unknown"), None);
    let names: Vec<&str> = Client::ALL.iter().map(|c| c.name()).collect();
    assert_eq!(
        names,
        ["claude-code", "codex-cli", "cursor", "desktop", "other"]
    );
    for l in Label::ALL {
        assert_eq!(Label::from_name(l.name()), Some(l));
    }
    let names: Vec<&str> = Label::ALL.iter().map(|l| l.name()).collect();
    assert_eq!(
        names,
        ["actor", "client", "model", "prompt-origin", "turn-id"]
    );
    assert_eq!(Label::from_name("x"), None);
    assert_eq!(Origin::from_name("person"), Some(Origin::Person));
    assert_eq!(Origin::from_name("automated"), Some(Origin::Automated));
    assert_eq!(Origin::from_name("model"), None);
    assert_eq!(Origin::Automated.name(), "automated");
    for p in CapturePath::ALL {
        assert_eq!(CapturePath::from_name(p.name()), Some(p));
    }
    let names: Vec<&str> = CapturePath::ALL.iter().map(|p| p.name()).collect();
    assert_eq!(names, ["hook-stop", "display-hook", "paste", "card"]);
    assert_eq!(CapturePath::from_name("import"), None);
    for a in ActKind::ALL {
        assert_eq!(ActKind::from_name(a.name()), Some(a));
    }
    let names: Vec<&str> = ActKind::ALL.iter().map(|a| a.name()).collect();
    assert_eq!(
        names,
        [
            "attach",
            "copy",
            "restore",
            "reuse",
            "taint-cleared",
            "withdraw"
        ]
    );
    let alone: Vec<&str> = ActKind::ALL
        .iter()
        .filter(|a| a.alone())
        .map(|a| a.name())
        .collect();
    assert_eq!(alone, ["restore", "taint-cleared", "withdraw"]);
    assert_eq!(ActKind::from_name("open"), None);
    for r in CaptureRule::ALL {
        assert_eq!(CaptureRule::from_name(r.name()), Some(r));
    }
    let names: Vec<&str> = CaptureRule::ALL.iter().map(|r| r.name()).collect();
    assert_eq!(
        names,
        [
            "automated",
            "paste-match",
            "paste-repeat",
            "card-chain",
            "card-witness",
            "lineage",
            "taint-read",
            "flag",
            "clear",
            "parent",
            "gap",
            "capture-off"
        ]
    );
    assert_eq!(CaptureRule::from_name("x"), None);
    let errors = [
        CaptureError::UnknownTool,
        CaptureError::Record,
        CaptureError::BadBody,
        CaptureError::Vault("store"),
        CaptureError::Fold("seq-order"),
        CaptureError::CopyGroup,
        CaptureError::NotOwnSession,
        CaptureError::Erased,
        CaptureError::AlreadyWithdrawn,
        CaptureError::NotWithdrawn,
    ];
    let codes: Vec<&str> = errors.iter().map(CaptureError::code).collect();
    assert_eq!(codes, CaptureError::ALL);
    assert_eq!(
        CaptureError::from(VaultError::ClockBehind),
        CaptureError::Vault("clock-behind")
    );
    assert_eq!(
        CaptureError::from(pneuma_state::StateError::SeqOrder),
        CaptureError::Fold("seq-order")
    );
    assert_eq!(CaptureError::NotOwnSession.to_string(), "not-own-session");
    for k in ToolKind::ALL {
        assert_eq!(ToolKind::from_name(k.name()), Some(k));
    }
    assert_eq!(ToolKind::from_name("calendar"), None);
    assert_eq!(KEY_BYTES * 2, 32);
    assert_eq!(PART_HEADER, 6);
}

// -- Section 9: taint sources

/// The six kinds are the shipped evidence set's enum `tool`, in its order,
/// and every hook name maps to one of them (section 9.4).
#[test]
fn the_tool_kinds_are_the_evidence_set_s_enum() {
    let shipped = pneuma_decide::shipped().unwrap();
    let names: BTreeSet<String> = ToolKind::ALL.iter().map(|k| k.name().to_string()).collect();
    assert_eq!(&names, shipped.tool_kinds());
    assert_eq!(
        ToolKind::ALL.map(ToolKind::name),
        [
            "web-fetch",
            "web-search",
            "outside-tool",
            "shell",
            "file-read",
            "file-edit"
        ]
    );
    for (client, name, kind) in HOOK_TOOLS {
        assert_eq!(ToolKind::of_hook(client, name), Ok(kind), "{name}");
    }
    for client in Client::ALL {
        assert_eq!(
            ToolKind::of_hook(client, &format!("{MCP_PREFIX}notes__search")),
            Ok(ToolKind::OutsideTool)
        );
        assert_eq!(
            ToolKind::of_hook(client, &format!("{MCP_PREFIX}{OWN_SERVER}__recall")),
            Err(CaptureError::UnknownTool)
        );
        assert_eq!(
            ToolKind::of_hook(client, "TodoWrite"),
            Err(CaptureError::UnknownTool)
        );
    }
}

/// A taint source's tool writes its session's taint event at once, by the
/// service, naming no record; a second delivery is held; a kind the list
/// leaves out writes nothing (section 9.1).
#[test]
fn a_taint_source_s_tool_writes_its_taint_at_once() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(6));
    let mut c = capturer(&mut v);
    c.on_event(prompt("s1", "t1", b"Look it up.")).unwrap();
    let w = c
        .on_event(tool("s1", "t1", "web-fetch", b"{}", b"page"))
        .unwrap();
    assert_eq!(kinds_of(c.vault(), &w), ["taint"]);
    let item = c.vault().facts().items().last().unwrap().clone();
    assert_eq!(
        item.record.subject.kind,
        pneuma_profile::SubjectType::Session
    );
    assert_eq!(item.record.actor, pneuma_profile::Actor::Service);
    let Content::Inline(inline) = &item.record.content else {
        panic!("inline");
    };
    assert_eq!(
        inline.get("source").and_then(Data::as_text),
        Some("web-fetch")
    );
    assert_eq!(inline.get("record"), Some(&Data::List(Vec::new())));
    let again = c
        .on_event(tool("s1", "t1", "web-fetch", b"{}", b"page"))
        .unwrap();
    assert_eq!(again, Written::Already(w.receipts().to_vec()));
    // Another read, of the same tool with other output, is its own taint
    // event.
    let other = c
        .on_event(tool("s1", "t1", "web-fetch", b"{}", b"another page"))
        .unwrap();
    assert!(matches!(other, Written::New(_)));
    assert_eq!(kinds_of(c.vault(), &other), ["taint"]);
    // So is the first read's bytes in the other forms.
    let HookEvent::ToolUsed(mut swapped) = tool("s1", "t1", "web-fetch", b"{}", b"page") else {
        panic!("a tool use");
    };
    swapped.input.form = Form::Text;
    swapped.output.form = Form::Json;
    let swapped = c.on_event(HookEvent::ToolUsed(swapped)).unwrap();
    assert!(matches!(swapped, Written::New(_)));
    assert_eq!(kinds_of(c.vault(), &swapped), ["taint"]);
    for kind in ["shell", "file-read", "file-edit"] {
        assert_eq!(
            c.on_event(tool("s1", "t1", kind, b"{}", b"ok")),
            Ok(Written::New(Vec::new()))
        );
    }
    // The turn closed after the read is tainted; its session's key is the
    // taint event's subject.
    let w = c.on_event(stop("s1", "t1", b"It says so.")).unwrap();
    assert!(w.receipts().is_empty());
    let w = c.on_event(end("s1")).unwrap();
    let reply = RecordId::parse(&ids(&w)[1]).unwrap();
    let view = c.view(&reply).unwrap();
    assert!(view.tainted);
    assert_eq!(
        view.session.as_deref(),
        Some(item.record.subject.key.as_str())
    );
}

/// A second delivery of a taint source's tool writes no second taint, but
/// returns the close it settled: a prompt whose close the vault refused
/// waits, and the tool's arrival closes the turn with it (section 9.1).
#[test]
fn a_second_read_returns_the_close_it_settles() {
    // The vault's clock gives the taint's batch its reading, then repeats
    // it for every read of the next batch, so the close B's prompt makes is
    // refused; the next readings move on.
    let rig = Rig::new();
    let x = t(9 * 3600 + 3, 0);
    let mut then = vec![x; 1 + 100];
    then.extend((1..4).map(|i| t(9 * 3600 + 3 + i, 0)));
    let mut v = vault::<MemLog>(&rig, &then);
    let mut c = capturer(&mut v);
    c.on_event(prompt("s1", "t1", b"Look it up.")).unwrap();
    let read = c
        .on_event(tool("s1", "t1", "web-fetch", b"{}", b"page"))
        .unwrap();
    assert_eq!(kinds_of(c.vault(), &read), ["taint"]);
    c.on_event(stop("s1", "t1", b"It says so.")).unwrap();
    let err = c.on_event(prompt("s1", "t2", b"And then?")).unwrap_err();
    assert_eq!(err, CaptureError::Vault("clock-behind"));
    let w = c
        .on_event(tool("s1", "t1", "web-fetch", b"{}", b"page"))
        .unwrap();
    assert!(matches!(w, Written::New(_)), "{w:?}");
    assert!(kinds_of(c.vault(), &w).contains(&"turn"));
    assert!(!kinds_of(c.vault(), &w).contains(&"taint"));
}

/// A changed `taint_sources` list is a new version of the evidence set:
/// its hash changes, and the shipped sets refuse to load it (section 9.1).
#[test]
fn a_changed_taint_list_is_a_new_rule_version() {
    let shipped = include_str!("../../../rules/evidence.toml");
    let line = r#"taint_sources = { enum = "tool", values = ["web-fetch", "web-search", "outside-tool"] }"#;
    assert!(shipped.contains(line));
    let changed = shipped.replace(
        line,
        r#"taint_sources = { enum = "tool", values = ["web-fetch", "web-search", "outside-tool", "shell"] }"#,
    );
    let texts = |evidence| {
        [
            include_str!("../../../rules/place.toml"),
            evidence,
            include_str!("../../../rules/standing.toml"),
            include_str!("../../../rules/recall.toml"),
            include_str!("../../../rules/links.toml"),
            include_str!("../../../rules/decay.toml"),
        ]
    };
    assert!(pneuma_decide::load(texts(shipped)).is_ok());
    match pneuma_decide::load(texts(&changed)) {
        Err(pneuma_decide::DecideError::OtherHash { set, got }) => {
            assert_eq!(set, "evidence");
            assert_ne!(got, pneuma_decide::shipped().unwrap().evidence.hash());
        }
        _ => panic!("a changed list loads"),
    }
}

/// A model's flag of a turn of its own session writes a taint event naming
/// it; of another session's turn, `not-own-session`; of a record the fold
/// does not grade, `record`; a second flag is held (section 9.2).
#[test]
fn a_flag_names_a_turn_of_its_own_session() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(6));
    let mut c = capturer(&mut v);
    c.on_event(prompt("s1", "t1", b"Ask.")).unwrap();
    c.on_event(stop("s1", "t1", b"One.")).unwrap();
    let mine = RecordId::parse(&ids(&c.on_event(end("s1")).unwrap())[1]).unwrap();
    c.on_event(prompt("s2", "t1", b"Ask too.")).unwrap();
    c.on_event(stop("s2", "t1", b"Two.")).unwrap();
    let theirs = RecordId::parse(&ids(&c.on_event(end("s2")).unwrap())[1]).unwrap();
    let flag = |s: &str, record: &RecordId| {
        HookEvent::TurnFlagged(Flag {
            session: session(s),
            record: record.clone(),
        })
    };
    assert_eq!(
        c.on_event(flag("s1", &theirs)),
        Err(CaptureError::NotOwnSession)
    );
    assert_eq!(
        c.on_event(flag("s3", &mine)),
        Err(CaptureError::NotOwnSession)
    );
    let unknown = RecordId::parse(&format!("sha256:{}", "0".repeat(64))).unwrap();
    assert_eq!(c.on_event(flag("s1", &unknown)), Err(CaptureError::Record));
    let grade = c.view(&mine).unwrap().graded;
    let w = c.on_event(flag("s1", &mine)).unwrap();
    assert_eq!(kinds_of(c.vault(), &w), ["taint"]);
    assert_eq!(
        c.on_event(flag("s1", &mine)),
        Ok(Written::Already(w.receipts().to_vec()))
    );
    let view = c.view(&mine).unwrap();
    assert!(view.tainted);
    assert_eq!(view.graded, grade, "a flag writes no grade");
    assert!(!c.view(&theirs).unwrap().tainted);
}

/// The person's clearing lifts a turn's taint, as an act by the person;
/// with no person set, or with a record with it, `record` (section 9.3).
#[test]
fn a_clearing_is_the_person_s_act_alone() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(6));
    let mut c = capturer(&mut v);
    c.on_event(prompt("s1", "t1", b"Look it up.")).unwrap();
    c.on_event(tool("s1", "t1", "web-search", b"{}", b"results"))
        .unwrap();
    c.on_event(stop("s1", "t1", b"Found.")).unwrap();
    let reply = RecordId::parse(&ids(&c.on_event(end("s1")).unwrap())[1]).unwrap();
    assert!(c.view(&reply).unwrap().tainted);
    let head = c.vault().facts().items().len();
    assert_eq!(
        c.on_event(act("e1", ActKind::TaintCleared, &reply, &[])),
        Err(CaptureError::Record)
    );
    assert_eq!(c.vault().facts().items().len(), head, "no model act clears");
    drop(c);
    let mut c = person(&mut v);
    assert_eq!(
        c.on_event(act(
            "e1",
            ActKind::TaintCleared,
            &reply,
            std::slice::from_ref(&reply)
        )),
        Err(CaptureError::Record)
    );
    let w = c
        .on_event(act("e2", ActKind::TaintCleared, &reply, &[]))
        .unwrap();
    // The act, then the lineage event due for the record it names: its
    // `written`, which no act has yet written (section 8.5).
    assert_eq!(kinds_of(c.vault(), &w), ["act", "grade"]);
    assert!(!c.view(&reply).unwrap().tainted);
}

#[test]
fn an_attachment_is_never_stored() {
    let part = StoredPart {
        kind: PartKind::Attachment,
        form: Form::Text,
        bytes: Vec::new(),
    };
    assert_eq!(encode_body(&[part]), Err(CaptureError::Record));
}

#[test]
fn same_text_reads_utf8_through_the_witness_normalisation() {
    assert!(same_text(b"One answer.", b"One answer."));
    assert!(same_text(b"One  answer.\n", b"One answer."));
    assert!(!same_text(b"One answer.", b"Two answers."));
    assert!(same_text(&[0xff, 0x00], &[0xff, 0x00]));
    assert!(!same_text(&[0xff, 0x00], &[0xff, 0x01]));
    assert!(!same_text(&[0xff], b"x"));
}

#[test]
fn a_restarted_capturer_folds_the_log_it_finds() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(3));
    {
        let mut c = capturer(&mut v);
        for e in spine() {
            c.on_event(e).unwrap();
        }
    }
    let shipped = pneuma_decide::shipped().unwrap();
    let c = capturer(&mut v);
    let mut by_hand = State::new(shipped);
    for item in c.vault().facts().items() {
        by_hand.apply(item).unwrap();
    }
    assert_eq!(c.state(), &by_hand);
    assert_eq!(
        c.state().head(),
        c.vault().facts().items().last().unwrap().seq
    );
}

#[test]
fn the_clock_is_read_once_per_written_batch() {
    struct Counting(std::sync::Arc<std::sync::atomic::AtomicUsize>);
    impl Clock for Counting {
        fn now(&self) -> Timestamp {
            let n = self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            t(100 + i64::try_from(n).unwrap(), 0)
        }
    }
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(3));
    let reads = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let mut c = Capturer::new(
        &mut v,
        pneuma_decide::shipped().unwrap(),
        SCOPE,
        Box::new(SeededEntropy::new(b"clock")),
        Box::new(Counting(reads.clone())),
    )
    .unwrap();
    for e in spine() {
        c.on_event(e).unwrap();
    }
    assert_eq!(reads.load(std::sync::atomic::Ordering::SeqCst), 3);
    for e in spine() {
        c.on_event(e).unwrap();
    }
    assert_eq!(
        reads.load(std::sync::atomic::Ordering::SeqCst),
        3,
        "a held turn reads no clock"
    );
}

#[test]
fn close_cause_names_round_trip() {
    let names: Vec<&str> = CloseCause::ALL.iter().map(|c| c.name()).collect();
    assert_eq!(
        names,
        ["next-prompt", "session-end", "idle-timeout", "late"]
    );
    for c in CloseCause::ALL {
        assert_eq!(CloseCause::from_name(c.name()), Some(c));
    }
    assert_eq!(CloseCause::from_name("tick"), None);
}

#[test]
fn a_tick_without_an_idle_timeout_closes_nothing() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(2));
    let mut c = capturer(&mut v);
    let before = head(c.vault());
    c.on_event(prompt("s1", "t1", b"Ask.")).unwrap();
    c.on_event(stop("s1", "t1", b"One.")).unwrap();
    for hour in 1..4 {
        let w = c.on_event(HookEvent::Tick(t(9 * 3600 + hour * 3600, 0)));
        assert!(w.unwrap().receipts().is_empty());
    }
    assert_eq!(head(c.vault()), before, "no tick closed the turn");
    let w = c.on_event(end("s1")).unwrap();
    assert!(matches!(w, Written::New(ref r) if !r.is_empty()));
}

#[test]
fn a_tick_before_the_timeout_closes_nothing_and_at_it_closes() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(2));
    let mut c = capturer(&mut v)
        .with_settings(Settings {
            idle_ms: Some(1_000),
            person: None,
        })
        .unwrap();
    c.on_event(prompt("s1", "t1", b"Ask.")).unwrap();
    c.on_event(stop("s1", "t1", b"One.")).unwrap();
    let before = head(c.vault());
    let tick = |ms: i64| {
        HookEvent::Tick(t(
            9 * 3600 + 10 + ms / 1000,
            u32::try_from(ms % 1000).unwrap() * 1_000_000,
        ))
    };
    assert!(c.on_event(tick(500)).unwrap().receipts().is_empty());
    assert!(c.on_event(tick(1_499)).unwrap().receipts().is_empty());
    assert_eq!(head(c.vault()), before);
    let w = c.on_event(tick(1_500)).unwrap();
    assert!(matches!(w, Written::New(ref r) if !r.is_empty()));
    assert!(c.on_event(tick(5_000)).unwrap().receipts().is_empty());
}

#[test]
fn a_person_s_id_is_checked() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(2));
    for bad in [
        "human:ABCDEF0123456789abcdef0123456789",
        "human:0123456789abcdef0123456789abcde",
        "human:0123456789abcdef0123456789abcdef0",
        "human:0123456789abcdef0123456789abcdeg",
        "person:0123456789abcdef0123456789abcdef",
        "0123456789abcdef0123456789abcdef",
    ] {
        let got = capturer(&mut v).with_settings(Settings {
            idle_ms: None,
            person: Some(bad.to_string()),
        });
        assert_eq!(got.err(), Some(CaptureError::Record), "{bad}");
    }
    let mut c = capturer(&mut v)
        .with_settings(Settings {
            idle_ms: None,
            person: Some("human:0123456789abcdef0123456789abcdef".to_string()),
        })
        .unwrap();
    c.on_event(prompt("s1", "t1", b"Ask.")).unwrap();
    c.on_event(HookEvent::ReplyEdited(turn("s1", "t1", b"Edited.")))
        .unwrap();
    c.on_event(end("s1")).unwrap();
    let turn = c
        .vault()
        .facts()
        .items()
        .iter()
        .find(|i| i.record.kind == Kind::Turn)
        .unwrap();
    assert_eq!(
        turn.record.actor,
        pneuma_profile::Actor::Human {
            id: "human:0123456789abcdef0123456789abcdef".to_string()
        }
    );
}

#[test]
fn an_edit_with_no_person_is_refused() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(2));
    let mut c = capturer(&mut v);
    let got = c.on_event(HookEvent::ReplyEdited(turn("s1", "t1", b"Edited.")));
    assert_eq!(got, Err(CaptureError::Record));
}

#[test]
fn a_batch_s_copy_groups_are_read_from_the_log() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(3));
    let mut c = capturer(&mut v);
    c.on_event(prompt("s1", "t1", b"Name it.")).unwrap();
    c.on_event(stop("s1", "t1", b"Aster.")).unwrap();
    c.on_event(stop("s1", "t1", b"Birch.")).unwrap();
    c.on_event(stop("s1", "t1", b"Aster.\n")).unwrap();
    let w = c.on_event(end("s1")).unwrap();
    let batch: Vec<RecordId> = ids(&w)
        .iter()
        .map(|id| RecordId::parse(id).unwrap())
        .collect();
    let items = c.vault().facts().items();
    let turns: Vec<RecordId> = items
        .iter()
        .filter(|i| i.record.kind == Kind::Turn)
        .map(|i| i.id.clone())
        .collect();
    assert_eq!(turns.len(), 3);
    let groups = copy_groups(items, &batch).unwrap();
    assert_eq!(groups, vec![vec![turns[0].clone(), turns[2].clone()]]);
    assert_eq!(
        copy_groups(items, &[]).unwrap(),
        Vec::<Vec<RecordId>>::new()
    );
}

/// The witness of a display copy equal to two versions is the last of
/// them to arrive before it (contract section 4.2, reading 25).
#[test]
fn a_display_copy_witnesses_the_last_equal_version_before_it() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(2));
    let mut c = capturer(&mut v);
    c.on_event(prompt("s1", "t1", b"Name it.")).unwrap();
    c.on_event(stop("s1", "t1", b"Aster.")).unwrap();
    c.on_event(stop("s1", "t1", b"Aster.\n")).unwrap();
    c.on_event(display("s1", "t1", b"Aster.")).unwrap();
    c.on_event(end("s1")).unwrap();
    let items = c.vault().facts().items();
    let turns: Vec<&RecordId> = items
        .iter()
        .filter(|i| i.record.kind == Kind::Turn)
        .map(|i| &i.id)
        .collect();
    let shown: Vec<(&str, &str)> = items
        .iter()
        .filter(|i| i.record.kind == Kind::Witness)
        .map(|i| {
            let Content::Inline(d) = &i.record.content else {
                panic!("a witness is inline")
            };
            let copy = d.get("copy").and_then(|x| x.as_text()).unwrap();
            (i.record.subject.key.as_str(), copy)
        })
        .collect();
    assert_eq!(turns.len(), 2);
    let (a, b) = (turns[0].as_str(), turns[1].as_str());
    assert_eq!(shown, [(b, b), (b, a)], "the display and the twin");
}

/// A turn whose versions are all held but whose differing display copy is
/// new writes the copy, and the prompt that closes it waits for no
/// next-prompt event, which names a version of the batch's own.
#[test]
fn a_held_reply_with_a_new_copy_writes_the_copy_and_no_next_prompt() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(3));
    let mut c = capturer(&mut v);
    c.on_event(prompt("s1", "t1", b"Ask.")).unwrap();
    c.on_event(stop("s1", "t1", b"Answer.")).unwrap();
    c.on_event(end("s1")).unwrap();
    c.on_event(prompt("s1", "t1", b"Ask.")).unwrap();
    c.on_event(stop("s1", "t1", b"Answer.")).unwrap();
    c.on_event(display("s1", "t1", b"Another answer.")).unwrap();
    let w = c.on_event(prompt("s1", "t2", b"Next.")).unwrap();
    assert!(matches!(w, Written::New(ref r) if !r.is_empty()));
    let kinds: Vec<Kind> = c
        .vault()
        .facts()
        .items()
        .iter()
        .rev()
        .take(3)
        .map(|i| i.record.kind)
        .collect();
    assert_eq!(kinds, [Kind::Check, Kind::PlaceClaim, Kind::Turn]);
}

/// A prompt for a turn the session's end closed with no prompt is written
/// alone at once, flagged late; delivered again, it opens the turn again
/// and the end finds it held (contract section 4.5, reading 8).
#[test]
fn a_late_prompt_is_written_alone_and_flagged() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(3));
    let mut c = capturer(&mut v);
    c.on_event(stop("s1", "t1", b"Answer.")).unwrap();
    c.on_event(end("s1")).unwrap();
    let w = c.on_event(prompt("s1", "t1", b"Ask.")).unwrap();
    assert!(matches!(w, Written::New(ref r) if r.len() == 1));
    let last = c.vault().facts().items().last().unwrap().clone();
    assert_eq!(last.record.kind, Kind::Prompt);
    assert_eq!(
        last.record.data.get("flags"),
        Some(&pneuma_profile::Data::List(vec![
            pneuma_profile::Data::text("late")
        ]))
    );
    let before = head(c.vault());
    let again = c.on_event(prompt("s1", "t1", b"Ask.")).unwrap();
    assert!(again.receipts().is_empty(), "the turn opens again");
    let held = c.on_event(end("s1")).unwrap();
    assert!(matches!(held, Written::Already(_)));
    assert_eq!(ids(&held), ids(&w));
    assert_eq!(head(c.vault()), before);
}

/// A late display copy equal to the second of two versions is that
/// version's witness, written alone.
#[test]
fn a_late_display_copy_of_a_second_version_is_its_witness() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(3));
    let mut c = capturer(&mut v);
    c.on_event(prompt("s1", "t1", b"Name it.")).unwrap();
    c.on_event(stop("s1", "t1", b"Aster.")).unwrap();
    c.on_event(stop("s1", "t1", b"Birch.")).unwrap();
    c.on_event(end("s1")).unwrap();
    let w = c.on_event(display("s1", "t1", b"Birch.")).unwrap();
    assert!(matches!(w, Written::New(ref r) if r.len() == 1));
    let items = c.vault().facts().items();
    let birch = items
        .iter()
        .filter(|i| i.record.kind == Kind::Turn)
        .nth(1)
        .unwrap();
    let last = items.last().unwrap();
    assert_eq!(last.record.kind, Kind::Witness);
    assert_eq!(last.record.subject.key, birch.id.as_str());
}

/// A turn opened again by its own prompt and closed alone by the next
/// prompt keeps its reply carried forward: a later stop of it is a sibling
/// with no next-prompt event, which follows the reply (contract reading 23).
#[test]
fn a_rewind_of_a_turn_opened_again_writes_no_next_prompt() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(3));
    let mut c = capturer(&mut v);
    c.on_event(prompt("s1", "t1", b"Ask.")).unwrap();
    c.on_event(stop("s1", "t1", b"One.")).unwrap();
    c.on_event(end("s1")).unwrap();
    c.on_event(prompt("s1", "t1", b"Ask.")).unwrap();
    c.on_event(prompt("s1", "t2", b"Next.")).unwrap();
    let w = c.on_event(stop("s1", "t1", b"Two.")).unwrap();
    assert!(matches!(w, Written::New(_)));
    let kinds: Vec<Kind> = c
        .vault()
        .facts()
        .items()
        .iter()
        .rev()
        .take(ids(&w).len())
        .map(|i| i.record.kind)
        .collect();
    assert_eq!(kinds, [Kind::PlaceClaim, Kind::Turn]);
}

// -- Section 8: adaptation events

const PERSON: &str = "human:0123456789abcdef0123456789abcdef";

fn person<L: Ledger>(v: &mut Vault<L>) -> Capturer<'_, L> {
    capturer(v)
        .with_settings(Settings {
            idle_ms: None,
            person: Some(PERSON.to_string()),
        })
        .unwrap()
}

fn paste(s: &str, id: &str, bytes: &[u8]) -> HookEvent {
    HookEvent::PasteReceived(Paste {
        session: session(s),
        id: id.as_bytes().to_vec(),
        bytes: bytes.to_vec(),
    })
}

fn card(s: &str, bytes: &[u8]) -> HookEvent {
    HookEvent::CardCalled(Card {
        session: session(s),
        bytes: bytes.to_vec(),
    })
}

fn shown(s: &str, card: u64, bytes: &[u8]) -> HookEvent {
    HookEvent::CardShown(Shown {
        session: session(s),
        card,
        hash: pneuma_vault::content_hash(bytes),
    })
}

fn act(event: &str, kind: ActKind, record: &RecordId, with: &[RecordId]) -> HookEvent {
    HookEvent::ActTaken(Act {
        session: session("v1"),
        event: event.as_bytes().to_vec(),
        act: kind,
        record: record.clone(),
        with: with.to_vec(),
    })
}

/// The records a step wrote, by kind.
fn kinds_of<L: Ledger>(v: &Vault<L>, w: &Written) -> Vec<&'static str> {
    let wrote = ids(w);
    v.facts()
        .items()
        .iter()
        .filter(|i| wrote.contains(&i.id.as_str().to_string()))
        .map(|i| i.record.kind.name())
        .collect()
}

#[test]
fn a_shown_hash_of_no_card_writes_nothing() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(6));
    let mut c = capturer(&mut v);
    assert_eq!(
        c.on_event(shown("c1", 1, b"One.")),
        Ok(Written::New(Vec::new()))
    );
    c.on_event(card("c1", b"One.")).unwrap();
    for n in [0, 2, u64::MAX] {
        let w = c.on_event(shown("c1", n, b"One.")).unwrap();
        assert!(w.receipts().is_empty(), "card {n}");
    }
    let w = c.on_event(shown("c1", 1, b"One.")).unwrap();
    assert_eq!(kinds_of(c.vault(), &w), ["witness"]);
}

#[test]
fn a_card_is_written_by_the_service_with_no_provenance_item() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(6));
    let mut c = capturer(&mut v);
    let w = c.on_event(card("c1", b"Keep the second draft.")).unwrap();
    assert_eq!(kinds_of(c.vault(), &w), ["turn", "place-claim"]);
    let item = &c.vault().facts().items()[c.vault().facts().items().len() - 2];
    assert_eq!(item.record.actor, pneuma_profile::Actor::Service);
    assert_eq!(
        item.record.data.get("labels"),
        Some(&Data::List(Vec::new()))
    );
    assert_eq!(
        item.record.data.get("path").and_then(Data::as_text),
        Some("card")
    );
}

#[test]
fn a_paste_or_an_act_needs_the_person() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(6));
    let mut c = capturer(&mut v);
    assert_eq!(
        c.on_event(paste("p1", "x1", b"One.")),
        Err(CaptureError::Record)
    );
    let id = RecordId::parse(&format!("sha256:{}", "0".repeat(64))).unwrap();
    assert_eq!(
        c.on_event(act("e1", ActKind::Copy, &id, &[])),
        Err(CaptureError::Record)
    );
}

#[test]
fn an_act_and_its_lineage_event_read_at_cer_seqs() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(6));
    let mut c = person(&mut v);
    c.on_event(prompt("s1", "t1", b"Ask.")).unwrap();
    c.on_event(stop("s1", "t1", b"One.")).unwrap();
    let w = c.on_event(end("s1")).unwrap();
    let reply = RecordId::parse(&ids(&w)[1]).unwrap();
    let w = c.on_event(act("e1", ActKind::Copy, &reply, &[])).unwrap();
    assert_eq!(kinds_of(c.vault(), &w), ["act", "grade"]);
    let items = c.vault().facts().items();
    let [.., act_item, grade] = items else {
        panic!("two items");
    };
    assert_eq!(
        act_item.record.actor,
        pneuma_profile::Actor::Human {
            id: PERSON.to_string()
        }
    );
    assert_eq!(
        grade.record.data.get("read").and_then(Data::as_text),
        Some(act_item.seq.0.to_string().as_str()),
        "the lineage event reads at the act's CER seq"
    );
    assert_eq!(c.state().head(), grade.seq);
    let again = c.on_event(act("e1", ActKind::Copy, &reply, &[])).unwrap();
    assert_eq!(again, Written::Already(w.into_receipts()));
}

#[test]
fn a_restart_finds_a_paste_and_its_lineage_event_held() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(6));
    let first = {
        let mut c = person(&mut v);
        c.on_event(paste("p1", "x1", b"One.")).unwrap();
        c.on_event(prompt("s1", "t1", b"Ask.")).unwrap();
        c.on_event(stop("s1", "t1", b"One.")).unwrap();
        let w = c.on_event(end("s1")).unwrap();
        assert_eq!(
            kinds_of(c.vault(), &w),
            [
                "prompt",
                "turn",
                "witness",
                "place-claim",
                "session",
                "grade"
            ]
        );
        let again = c.on_event(paste("p1", "x1", b"One.")).unwrap();
        assert!(matches!(again, Written::Already(_)));
        w
    };
    let mut c = person(&mut v);
    c.on_event(prompt("s1", "t1", b"Ask.")).unwrap();
    c.on_event(stop("s1", "t1", b"One.")).unwrap();
    let again = c.on_event(end("s1")).unwrap();
    assert!(matches!(again, Written::Already(_)));
    assert_eq!(
        ids(&again)[..ids(&first).len() - 1],
        ids(&first)[..ids(&first).len() - 1]
    );
}

#[test]
fn capture_mode_mints_the_chat_s_session_id() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(6));
    let mut c = capturer(&mut v);
    let mode = |c: &mut Capturer<'_, MemLog>| {
        let w = c.on_event(HookEvent::CaptureMode(session("c1"))).unwrap();
        let item = c.vault().facts().items().last().unwrap().clone();
        assert_eq!(ids(&w), [item.id.as_str()]);
        assert_eq!(item.record.kind, Kind::Setting);
        let Content::Inline(inline) = &item.record.content else {
            panic!("inline");
        };
        let key = item.record.subject.key.clone();
        assert_eq!(
            inline.get("session"),
            Some(&Data::List(vec![Data::text(key.clone())]))
        );
        key
    };
    let first = mode(&mut c);
    let w = c.on_event(card("c1", b"One.")).unwrap();
    let card_item = |c: &Capturer<'_, MemLog>, w: &Written| {
        let id = ids(w)[0].clone();
        c.vault()
            .facts()
            .items()
            .iter()
            .find(|i| i.id.as_str() == id)
            .unwrap()
            .record
            .clone()
    };
    let one = card_item(&c, &w);
    assert_eq!(
        one.data.get("session").and_then(Data::as_text),
        Some(first.as_str())
    );
    let second = mode(&mut c);
    assert_ne!(first, second);
    let w = c.on_event(card("c1", b"Two.")).unwrap();
    let two = card_item(&c, &w);
    assert_eq!(
        two.data.get("session").and_then(Data::as_text),
        Some(second.as_str())
    );
    assert_eq!(
        two.data.get("previous"),
        Some(&Data::List(Vec::new())),
        "numbered again"
    );
}

/// A recovery seal for the erasure's key change: the order of the writes
/// is the vault's to test, so any bytes stand in.
struct AnySeal;

impl pneuma_vault::RecoverySeal for AnySeal {
    fn seal(
        &self,
        generation: u64,
        _kek: &pneuma_vault::Key,
        _public: &[u8; pneuma_vault::RECOVERY_LEN],
        _e: &mut dyn pneuma_vault::Entropy,
    ) -> Result<Vec<u8>, VaultError> {
        Ok(generation.to_be_bytes().to_vec())
    }
}

/// Question 26's default through the capturer (vault contract, reading
/// 56): a reply whose key was built from the client's event id, delivered
/// again after its record is erased, gives the original receipts marked
/// erased and writes nothing.
fn erased_redelivery<L: Ledger>() {
    let rig = Rig::new();
    let mut v = vault::<L>(&rig, &seconds(12));
    let with_event = |e: HookEvent, id: &[u8]| match e {
        HookEvent::PromptSubmitted(mut t) => {
            t.event = Some(id.to_vec());
            HookEvent::PromptSubmitted(t)
        }
        HookEvent::ReplyStopped(mut t) => {
            t.event = Some(id.to_vec());
            HookEvent::ReplyStopped(t)
        }
        other => other,
    };
    let reply = || with_event(stop("s1", "t1", b"By area, then by change."), b"ev-2");
    let events = [
        with_event(
            prompt("s1", "t1", b"How should the notes be grouped?"),
            b"ev-1",
        ),
        reply(),
        display("s1", "t1", b"By area, then by change."),
        end("s1"),
    ];
    let mut c = capturer(&mut v);
    let mut first = Vec::new();
    for e in events {
        first.extend(c.on_event(e).unwrap().into_receipts());
    }
    let memory = c.detach();
    let s = session("s1");
    let kept = v
        .idem_key(&pneuma_profile::IdemParts::Turn {
            client: s.client.name(),
            session: &s.id,
            turn: b"t1",
            path: CapturePath::HookStop.name(),
            delivery: pneuma_profile::Delivery::Event(b"ev-2"),
        })
        .unwrap();
    let record = v.holder(&kept).expect("the reply's key is held");
    let reason = pneuma_vault::ErasureReason {
        by: PERSON.to_string(),
        kept: Some(kept),
    };
    let erased = v.erase(&record, &reason, &AnySeal, &mut []);
    erased.result.unwrap();
    let mut v = erased.vault.unwrap();
    let before = head(&v);
    let mut c = Capturer::resume(&mut v, memory).unwrap();
    let again = c.on_event(reply()).unwrap();
    let Written::Erased(receipts) = &again else {
        panic!("marked erased: {again:?}");
    };
    let named: Vec<&str> = receipts.iter().map(|r| r.reference.as_str()).collect();
    assert!(named.contains(&record.as_str()), "{named:?}");
    assert!(receipts.iter().all(|r| r.duplicate));
    assert_eq!(head(c.vault()), before, "nothing written");
}

#[test]
fn an_erased_reply_delivered_again_is_marked_erased_in_memory() {
    erased_redelivery::<MemLog>();
}

#[test]
fn an_erased_reply_delivered_again_is_marked_erased_on_disk() {
    erased_redelivery::<SqliteLog>();
}

/// A session's start, with the parent its client names.
fn start(s: &str, parent: Option<(&str, How)>) -> HookEvent {
    HookEvent::SessionStarted(Start {
        session: session(s),
        parent: parent.map(|(p, how)| Parent {
            id: p.as_bytes().to_vec(),
            how,
        }),
    })
}

/// The log's session records: (subject key, inline `{how, parent,
/// why-not}`) each.
fn session_records<L: Ledger>(v: &Vault<L>) -> Vec<(String, [Vec<String>; 3])> {
    let texts = |inline: &Data, m: &str| -> Vec<String> {
        match inline.get(m) {
            Some(Data::List(l)) => l.iter().map(|d| d.as_text().unwrap().to_string()).collect(),
            Some(d) => vec![d.as_text().unwrap().to_string()],
            None => panic!("{m}"),
        }
    };
    v.facts()
        .items()
        .iter()
        .filter(|i| i.record.kind == Kind::Session)
        .map(|i| {
            let Content::Inline(inline) = &i.record.content else {
                panic!("inline");
            };
            (
                i.record.subject.key.clone(),
                [
                    texts(inline, "how"),
                    texts(inline, "parent"),
                    texts(inline, "why-not"),
                ],
            )
        })
        .collect()
}

fn texts(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| (*x).to_string()).collect()
}

/// Contract section 10: a session's first hook capture writes its record
/// last in its batch, the parent's key when the capturer wrote the
/// parent's record before; the first start holds; a start after the first
/// capture writes nothing; and a detached capturer keeps what it met.
#[test]
fn a_session_s_first_capture_writes_its_parent() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(6));
    let mut c = capturer(&mut v);
    assert!(c.on_event(start("s1", None)).unwrap().receipts().is_empty());
    c.on_event(prompt("s1", "t1", b"Plan.")).unwrap();
    c.on_event(stop("s1", "t1", b"Group them.")).unwrap();
    let w = c.on_event(end("s1")).unwrap();
    assert_eq!(kinds_of(c.vault(), &w).last(), Some(&"session"));
    // A start after the session's first capture changes nothing.
    c.on_event(start("s1", Some(("s0", How::Forked)))).unwrap();
    c.on_event(start("s2", Some(("s1", How::Resumed)))).unwrap();
    c.on_event(start("s2", Some(("s0", How::Forked)))).unwrap();
    let m = c.detach();
    let mut c = Capturer::resume(&mut v, m).unwrap();
    c.on_event(prompt("s2", "t1", b"Go on.")).unwrap();
    let w = c.on_event(end("s2")).unwrap();
    assert_eq!(kinds_of(c.vault(), &w), ["prompt", "session"]);
    c.on_event(prompt("s1", "t2", b"Again.")).unwrap();
    let w = c.on_event(end("s1")).unwrap();
    assert_eq!(
        kinds_of(c.vault(), &w),
        ["prompt"],
        "s1's record is written"
    );
    let rows = session_records(c.vault());
    assert_eq!(rows.len(), 2, "one record a session");
    assert_eq!(rows[0].1, [texts(&["not-given"]), vec![], vec![]]);
    assert_eq!(
        rows[1].1,
        [texts(&["resumed"]), vec![rows[0].0.clone()], vec![]]
    );
    assert_eq!(NotGiven::from_name("loop"), Some(NotGiven::Loop));
    for n in NotGiven::ALL {
        assert_eq!(NotGiven::from_name(n.name()), Some(n));
    }
    for h in How::ALL {
        assert_eq!(How::from_name(h.name()), Some(h));
    }
    assert_eq!(How::from_name("not-given"), None);
}

/// Contract section 10: without the `parent` rule every session's record
/// says `not-given`; a capture by a card or a paste writes no record.
#[test]
fn without_the_parent_rule_no_parent_is_given() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(4));
    let mut c = capturer(&mut v).without_rule(CaptureRule::Parent);
    c.on_event(prompt("s1", "t1", b"Plan.")).unwrap();
    c.on_event(end("s1")).unwrap();
    c.on_event(start("s2", Some(("s1", How::Forked)))).unwrap();
    c.on_event(prompt("s2", "t1", b"Fork.")).unwrap();
    c.on_event(end("s2")).unwrap();
    let rows = session_records(c.vault());
    assert_eq!(rows.len(), 2);
    for (_, row) in rows {
        assert_eq!(row, [texts(&["not-given"]), vec![], vec![]]);
    }
}

/// Contract section 10: a capture mode's new session id is a new session,
/// so the next hook capture under it, a late display copy here, writes its
/// record.
#[test]
fn a_capture_mode_s_new_session_id_gets_its_own_record() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(6));
    let mut c = capturer(&mut v);
    c.on_event(prompt("s1", "t1", b"Plan.")).unwrap();
    c.on_event(stop("s1", "t1", b"Group them.")).unwrap();
    c.on_event(end("s1")).unwrap();
    c.on_event(HookEvent::CaptureMode(session("s1"))).unwrap();
    let w = c
        .on_event(display("s1", "t1", b"Group them by area."))
        .unwrap();
    assert_eq!(kinds_of(c.vault(), &w).last(), Some(&"session"));
    let rows = session_records(c.vault());
    assert_eq!(rows.len(), 2);
    assert_ne!(rows[0].0, rows[1].0, "the new session id's own record");
}

// -- Withdrawal and restore (section 8.4; design 6, "Withdrawal and
// erasure")

/// Every file under the vault folder but the log's store, with its bytes:
/// the blobs, the key files and the sealed map, when there is one.
fn vault_files(rig: &Rig) -> Vec<(std::path::PathBuf, Vec<u8>)> {
    let mut out = Vec::new();
    let mut todo = vec![rig.dir()];
    while let Some(d) = todo.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.file_name().is_some_and(|n| n == pneuma_vault::STORE) {
                continue;
            }
            if p.is_dir() {
                todo.push(p);
            } else {
                let bytes = std::fs::read(&p).unwrap();
                out.push((p, bytes));
            }
        }
    }
    out.sort();
    out
}

/// Two turns of one session through a capturer with the person's id set,
/// closed by the session's end: their ids.
fn two_withdrawable<L: Ledger>(c: &mut Capturer<'_, L>) -> (RecordId, RecordId) {
    for e in [
        prompt("s1", "t1", b"Where are the notes kept?"),
        stop("s1", "t1", b"In the shared folder."),
        display("s1", "t1", b"In the shared folder."),
        prompt("s1", "t2", b"And the index?"),
        stop("s1", "t2", b"Beside them."),
        display("s1", "t2", b"Beside them."),
        end("s1"),
    ] {
        c.on_event(e).unwrap();
    }
    let turns: Vec<RecordId> = c
        .vault()
        .facts()
        .items()
        .iter()
        .filter(|i| i.record.kind == Kind::Turn)
        .map(|i| i.id.clone())
        .collect();
    (turns[0].clone(), turns[1].clone())
}

/// What a view holds besides `withdrawn`: its grades, counts, items,
/// score, history, place and taint.
fn written_part(c: &Capturer<'_, impl Ledger>, id: &RecordId) -> String {
    let v = c.view(id).unwrap();
    format!(
        "{:?} {:?} {:?} {} {:?} {:?} {:?} {:?} {}",
        v.graded, v.counts, v.items, v.score, v.history, v.standing, v.place, v.links, v.tainted
    )
}

/// A withdrawal is one act appended after every entry before it, by the
/// person, naming the record alone and written alone: no earlier line of
/// the log, blob, key file or map row changes, and neither record's grade,
/// counts or items move; recall's view of it says withdrawn. A restore is
/// the same, and serves it again.
fn withdrawal_appended<L: Ledger>() {
    let rig = Rig::new();
    let mut v = vault::<L>(&rig, &seconds(12));
    let mut c = person(&mut v);
    let (a, b) = two_withdrawable(&mut c);
    let parts = |c: &Capturer<'_, L>| (written_part(c, &a), written_part(c, &b));
    let witnesses = |c: &Capturer<'_, L>| (c.vault().witness_of(&a), c.vault().witness_of(&b));
    let was = parts(&c);
    let seen = witnesses(&c);
    for (n, (kind, withdrawn)) in [(ActKind::Withdraw, true), (ActKind::Restore, false)]
        .into_iter()
        .enumerate()
    {
        let lines = c.vault().log().lines(1, usize::MAX).unwrap();
        let files = vault_files(&rig);
        let w = c.on_event(act(&format!("w{n}"), kind, &a, &[])).unwrap();
        assert!(matches!(w, Written::New(_)), "{w:?}");
        assert_eq!(kinds_of(c.vault(), &w), ["act"], "written alone");
        let after = c.vault().log().lines(1, usize::MAX).unwrap();
        assert_eq!(after.len(), lines.len() + 1, "one entry appended");
        assert_eq!(after[..lines.len()], lines[..], "no earlier line changes");
        assert_eq!(vault_files(&rig), files, "no blob, key file or map changes");
        assert_eq!(witnesses(&c), seen, "no map row changes");
        let item = c.vault().facts().items().last().unwrap().clone();
        assert_eq!(item.record.subject.key, a.as_str());
        assert!(matches!(
            item.record.actor,
            pneuma_profile::Actor::Human { ref id } if id == PERSON
        ));
        let Content::Inline(d) = &item.record.content else {
            panic!("inline");
        };
        assert_eq!(d.get("act").and_then(Data::as_text), Some(kind.name()));
        assert_eq!(d.get("with").and_then(Data::as_list), Some(&[][..]));
        assert_eq!(parts(&c), was, "no grade, count or item moves");
        assert_eq!(c.view(&a).unwrap().withdrawn, withdrawn);
        assert!(!c.view(&b).unwrap().withdrawn);
        // The blob still opens, unchanged.
        let (state, bytes) = c.vault().open_blob(&a).unwrap();
        assert_eq!(state, BlobState::Live);
        assert!(bytes.is_some());
    }
}

#[test]
fn a_withdrawal_is_appended_and_changes_no_earlier_byte_in_memory() {
    withdrawal_appended::<MemLog>();
}

#[test]
fn a_withdrawal_is_appended_and_changes_no_earlier_byte_on_disk() {
    withdrawal_appended::<SqliteLog>();
}

/// Withdrawing and restoring are the person's acts alone, of a record the
/// fold grades that is not erased: with no person set, `record` and
/// nothing written, so no model act withdraws or restores; an unknown
/// record or one with a record `with` it, `record`; a second withdrawal,
/// `already-withdrawn`, unless it is the same act delivered again, which
/// is held; a restore of a record not withdrawn, `not-withdrawn`; either
/// of an erased record, `erased`.
#[test]
fn a_withdrawal_or_restore_is_the_person_s_alone_and_of_a_live_record() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(12));
    let mut c = capturer(&mut v);
    let (a, b) = two_withdrawable(&mut c);
    let before = head(c.vault());
    for kind in [ActKind::Withdraw, ActKind::Restore] {
        assert_eq!(
            c.on_event(act("m1", kind, &a, &[])),
            Err(CaptureError::Record)
        );
    }
    assert_eq!(
        head(c.vault()),
        before,
        "no model act withdraws or restores"
    );
    let memory = c.detach();
    let mut c = Capturer::resume(&mut v, memory)
        .unwrap()
        .with_settings(Settings {
            idle_ms: None,
            person: Some(PERSON.to_string()),
        })
        .unwrap();
    let unknown = RecordId::parse(&format!("sha256:{}", "0".repeat(64))).unwrap();
    let refusals = [
        (
            act("e1", ActKind::Withdraw, &unknown, &[]),
            CaptureError::Record,
        ),
        (
            act("e1", ActKind::Restore, &unknown, &[]),
            CaptureError::Record,
        ),
        (
            act("e1", ActKind::Withdraw, &a, std::slice::from_ref(&b)),
            CaptureError::Record,
        ),
        (
            act("e1", ActKind::Restore, &a, std::slice::from_ref(&b)),
            CaptureError::Record,
        ),
        (
            act("e1", ActKind::Restore, &a, &[]),
            CaptureError::NotWithdrawn,
        ),
    ];
    for (e, code) in refusals {
        assert_eq!(c.on_event(e), Err(code));
    }
    assert_eq!(head(c.vault()), before, "a refusal writes nothing");
    let w = c.on_event(act("e1", ActKind::Withdraw, &a, &[])).unwrap();
    assert_eq!(
        c.on_event(act("e1", ActKind::Withdraw, &a, &[])),
        Ok(Written::Already(w.receipts().to_vec()))
    );
    assert_eq!(
        c.on_event(act("e2", ActKind::Withdraw, &a, &[])),
        Err(CaptureError::AlreadyWithdrawn)
    );
    let memory = c.detach();
    let reason = pneuma_vault::ErasureReason {
        by: PERSON.to_string(),
        kept: None,
    };
    for erase in [&a, &b] {
        let erased = v.erase(erase, &reason, &AnySeal, &mut []);
        erased.result.unwrap();
        v = erased.vault.unwrap();
    }
    let mut c = Capturer::resume(&mut v, memory)
        .unwrap()
        .with_settings(Settings {
            idle_ms: None,
            person: Some(PERSON.to_string()),
        })
        .unwrap();
    let before = head(c.vault());
    for (record, kind) in [
        (&a, ActKind::Restore),
        (&a, ActKind::Withdraw),
        (&b, ActKind::Withdraw),
        (&b, ActKind::Restore),
    ] {
        assert_eq!(
            c.on_event(act("e3", kind, record, &[])),
            Err(CaptureError::Erased)
        );
    }
    assert_eq!(head(c.vault()), before);
}

/// A turn event that gives the turn before (contract section 11): `None`
/// for the session's first.
fn with_prior(e: HookEvent, before: Option<&str>) -> HookEvent {
    let prior = before.map_or(Prior::First, |b| Prior::Turn(b.as_bytes().to_vec()));
    match e {
        HookEvent::PromptSubmitted(t) => HookEvent::PromptSubmitted(Turn { prior, ..t }),
        HookEvent::ReplyStopped(t) => HookEvent::ReplyStopped(Turn { prior, ..t }),
        other => other,
    }
}

/// The log's `not-captured` records: (session key, cause, after, before).
fn gap_records<L: Ledger>(v: &Vault<L>) -> Vec<(String, String, Vec<String>, String)> {
    v.facts()
        .items()
        .iter()
        .filter(|i| i.record.kind == Kind::NotCaptured)
        .map(|i| {
            let Content::Inline(inline) = &i.record.content else {
                panic!("inline")
            };
            let text = |m: &str| inline.get(m).unwrap().as_text().unwrap().to_string();
            let Some(Data::List(after)) = inline.get("after") else {
                panic!("after")
            };
            (
                i.record.subject.key.clone(),
                text("cause"),
                after
                    .iter()
                    .map(|d| d.as_text().unwrap().to_string())
                    .collect(),
                text("before"),
            )
        })
        .collect()
}

/// The `data.turn` key of each turn record in the log, in log order.
fn turn_keys<L: Ledger>(v: &Vault<L>) -> Vec<String> {
    v.facts()
        .items()
        .iter()
        .filter(|i| i.record.kind == Kind::Turn)
        .map(|i| {
            let Data::Map(m) = &i.record.data else {
                panic!("data")
            };
            m.get("turn").unwrap().as_text().unwrap().to_string()
        })
        .collect()
}

/// Contract section 11: a capturer started again over the same log knows
/// none of the turn ids met before it, so a turn naming one it never met
/// is a gap of cause `unknown`, after no turn it met.
#[test]
fn a_restarted_capturer_writes_an_unknown_gap() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(4));
    {
        let mut c = capturer(&mut v);
        c.on_event(with_prior(prompt("s1", "t1", b"Plan."), None))
            .unwrap();
        c.on_event(with_prior(stop("s1", "t1", b"Group them."), None))
            .unwrap();
        c.on_event(end("s1")).unwrap();
    }
    let clock = ScriptClock::from_timestamps((0..20).map(|i| t(9 * 3600 + 200 + i, 0)));
    let mut c = Capturer::new(
        &mut v,
        pneuma_decide::shipped().unwrap(),
        SCOPE,
        Box::new(SeededEntropy::new(b"capture-test-again")),
        Box::new(clock),
    )
    .unwrap();
    c.on_event(with_prior(prompt("s1", "t3", b"Again."), Some("t2")))
        .unwrap();
    c.on_event(with_prior(stop("s1", "t3", b"Yes."), Some("t2")))
        .unwrap();
    let w = c.on_event(end("s1")).unwrap();
    assert_eq!(kinds_of(c.vault(), &w)[0], "not-captured");
    let gaps = gap_records(c.vault());
    let keys = turn_keys(c.vault());
    assert_eq!(gaps.len(), 1);
    assert_eq!(
        (gaps[0].1.as_str(), &gaps[0].2, &gaps[0].3),
        ("unknown", &Vec::new(), &keys[1])
    );
}

/// What a turn's view says of it apart from where it sits in the log: its
/// counts, levels, score and grades.
fn standing<L: Ledger>(c: &Capturer<'_, L>) -> Vec<String> {
    c.state()
        .records()
        .iter()
        .filter(|r| r.kind == Kind::Turn)
        .map(|r| {
            format!(
                "{} {:?} {:?} {} {:?} {:?}",
                r.record, r.counts, r.levels, r.score, r.graded, r.standing
            )
        })
        .collect()
}

/// A script with a skipped turn and a switch off and on, with or without
/// the turn before given.
fn gapped_script(given: bool) -> Vec<HookEvent> {
    let p = |e: HookEvent, before: Option<&str>| {
        if given {
            with_prior(e, before)
        } else {
            e
        }
    };
    let switch = |on: bool| {
        HookEvent::CaptureSwitched(Switch {
            applies: Applies::Project(Client::ClaudeCode),
            on,
        })
    };
    vec![
        p(prompt("s1", "t1", b"Plan the notes."), None),
        p(stop("s1", "t1", b"Group them by area."), None),
        p(prompt("s1", "t3", b"And the index?"), Some("t2")),
        p(stop("s1", "t3", b"Rebuild it."), Some("t2")),
        switch(false),
        p(prompt("s1", "t4", b"Off."), Some("t3")),
        p(stop("s1", "t4", b"Not kept."), Some("t3")),
        switch(true),
        p(prompt("s1", "t5", b"On again."), Some("t4")),
        p(stop("s1", "t5", b"Kept."), Some("t4")),
        end("s1"),
    ]
}

/// RULE-14-08 (contract section 11): a gap counts nothing and changes no
/// grade. The same script with and without the turn before given writes
/// the same turns, each with the same counts, levels, score and grades.
#[test]
fn a_gap_changes_no_grade_or_count() {
    let views = |given: bool| {
        let rig = Rig::new();
        let mut v = vault::<MemLog>(&rig, &seconds(8));
        let mut c = capturer(&mut v);
        for e in gapped_script(given) {
            c.on_event(e).unwrap();
        }
        (standing(&c), gap_records(c.vault()))
    };
    let (with, gaps) = views(true);
    let (without, none) = views(false);
    assert_eq!(with, without);
    assert_eq!(with.len(), 3);
    assert_eq!(
        gaps.iter().map(|g| g.1.as_str()).collect::<Vec<_>>(),
        ["hook-lost", "capture-off"]
    );
    assert!(none.is_empty());
}

/// Contract section 11: a switch to the state in force, and a chat's off
/// before its capture mode or after its off, write nothing; while the
/// project's capture is off, a turn's events write nothing and its card
/// is still a card, and the session's end still closes.
#[test]
fn a_switch_to_the_state_in_force_writes_nothing() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(8));
    let mut c = capturer(&mut v);
    let project = |on| {
        HookEvent::CaptureSwitched(Switch {
            applies: Applies::Project(Client::ClaudeCode),
            on,
        })
    };
    let chat = |on| {
        HookEvent::CaptureSwitched(Switch {
            applies: Applies::Chat(SessionRef {
                client: Client::Desktop,
                id: b"c1".to_vec(),
            }),
            on,
        })
    };
    assert!(ids(&c.on_event(project(true)).unwrap()).is_empty());
    assert!(ids(&c.on_event(chat(false)).unwrap()).is_empty());
    assert_eq!(ids(&c.on_event(chat(true)).unwrap()).len(), 1);
    assert_eq!(ids(&c.on_event(chat(false)).unwrap()).len(), 1);
    assert!(ids(&c.on_event(chat(false)).unwrap()).is_empty());
    assert_eq!(ids(&c.on_event(project(false)).unwrap()).len(), 1);
    assert!(ids(&c.on_event(project(false)).unwrap()).is_empty());
    assert!(ids(&c.on_event(prompt("s1", "t1", b"Off.")).unwrap()).is_empty());
    assert!(ids(&c.on_event(stop("s1", "t1", b"Not kept.")).unwrap()).is_empty());
    assert!(ids(&c.on_event(end("s1")).unwrap()).is_empty());
    assert_eq!(ids(&c.on_event(project(true)).unwrap()).len(), 1);
    let settings: Vec<(String, Vec<RecordId>)> = c
        .vault()
        .facts()
        .items()
        .iter()
        .filter(|i| i.record.kind == Kind::Setting)
        .map(|i| (i.id.as_str().to_string(), i.record.prev.clone()))
        .collect();
    assert_eq!(
        settings.len(),
        5,
        "the first, the chat's two and two switches"
    );
    assert_eq!(settings[2].1, [RecordId::parse(&settings[1].0).unwrap()]);
    assert_eq!(settings[3].1, [RecordId::parse(&settings[0].0).unwrap()]);
    assert_eq!(settings[4].1, [RecordId::parse(&settings[3].0).unwrap()]);
}

/// Contract section 11: without the `capture-off` rule a turn's events
/// while capture is off are captured; without the `gap` rule a skipped
/// turn writes no gap.
#[test]
fn without_the_gap_rules_nothing_is_dropped_or_recorded() {
    let run = |rule: CaptureRule| {
        let rig = Rig::new();
        let mut v = vault::<MemLog>(&rig, &seconds(8));
        let mut c = capturer(&mut v).without_rule(rule);
        for e in gapped_script(true) {
            c.on_event(e).unwrap();
        }
        (turn_keys(c.vault()).len(), gap_records(c.vault()))
    };
    let (turns, gaps) = run(CaptureRule::Gap);
    assert_eq!(turns, 3);
    assert!(gaps.is_empty());
    let (turns, gaps) = run(CaptureRule::CaptureOff);
    assert_eq!(turns, 4, "t4 is captured while off");
    assert_eq!(
        gaps.iter().map(|g| g.1.as_str()).collect::<Vec<_>>(),
        ["hook-lost"]
    );
}

#[test]
fn gap_cause_names_round_trip() {
    let names: Vec<&str> = GapCause::ALL.iter().map(|c| c.name()).collect();
    assert_eq!(
        names,
        ["app-not-running", "capture-off", "hook-lost", "unknown"]
    );
    for c in GapCause::ALL {
        assert_eq!(GapCause::from_name(c.name()), Some(c));
    }
    assert_eq!(GapCause::from_name("none"), None);
    assert!(!Prior::NotGiven.is_given());
    assert!(Prior::First.is_given());
    assert!(Prior::Turn(b"t1".to_vec()).is_given());
}

/// Contract section 11: the first event of a turn that gives the turn
/// before decides it, a prompt that gives none and its stop that does.
#[test]
fn the_first_event_that_gives_the_turn_before_decides_it() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(4));
    let mut c = capturer(&mut v);
    c.on_event(with_prior(prompt("s1", "t1", b"Plan."), None))
        .unwrap();
    c.on_event(with_prior(stop("s1", "t1", b"Group them."), None))
        .unwrap();
    c.on_event(prompt("s1", "t3", b"Again.")).unwrap();
    c.on_event(with_prior(stop("s1", "t3", b"Yes."), Some("t2")))
        .unwrap();
    c.on_event(with_prior(stop("s1", "t3", b"Yes, again."), Some("t1")))
        .unwrap();
    c.on_event(end("s1")).unwrap();
    let gaps = gap_records(c.vault());
    assert_eq!(gaps.len(), 1);
    assert_eq!(gaps[0].1, "hook-lost");
}

/// Contract section 11: without the `capture-off` rule a turn met while
/// capture is off is met after an off, so its gap says `capture-off`.
#[test]
fn a_gap_met_after_an_off_says_capture_off() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(6));
    let mut c = capturer(&mut v).without_rule(CaptureRule::CaptureOff);
    c.on_event(with_prior(prompt("s1", "t1", b"Plan."), None))
        .unwrap();
    c.on_event(HookEvent::CaptureSwitched(Switch {
        applies: Applies::Project(Client::ClaudeCode),
        on: false,
    }))
    .unwrap();
    c.on_event(with_prior(prompt("s1", "t3", b"Off."), Some("t2")))
        .unwrap();
    c.on_event(end("s1")).unwrap();
    let gaps = gap_records(c.vault());
    assert_eq!(gaps.len(), 1);
    assert_eq!(gaps[0].1, "capture-off");
}

/// The ids of the records `w` wrote whose record, as the log holds it,
/// names `erased` anywhere.
fn naming<L: Ledger>(v: &Vault<L>, w: &Written, erased: &RecordId) -> Vec<&'static str> {
    let wrote = ids(w);
    v.facts()
        .items()
        .iter()
        .filter(|i| wrote.contains(&i.id.as_str().to_string()))
        .filter(|i| format!("{:?}", i.record).contains(erased.as_str()))
        .map(|i| i.record.kind.name())
        .collect()
}

/// The first record of kind `kind` that `w` wrote.
fn first_of<L: Ledger>(v: &Vault<L>, w: &Written, kind: Kind) -> RecordId {
    let wrote = ids(w);
    v.facts()
        .items()
        .iter()
        .find(|i| i.record.kind == kind && wrote.contains(&i.id.as_str().to_string()))
        .unwrap()
        .id
        .clone()
}

/// Erase `record` from a detached capturer's vault, by the person.
fn erase_detached<L: Ledger>(v: Vault<L>, record: &RecordId) -> Vault<L> {
    let reason = pneuma_vault::ErasureReason {
        by: PERSON.to_string(),
        kept: None,
    };
    let erased = v.erase(record, &reason, &AnySeal, &mut []);
    erased.result.unwrap();
    erased.vault.unwrap()
}

/// Capture reading 57: a capturer kept across an erasure forgets the
/// erased records, so nothing it writes after names one: a paste of an
/// erased reply's text joins nothing, the turn after it names no
/// previous turn, and an erased card is no card's previous and takes no
/// witness.
fn kept_across_erasure<L: Ledger>() {
    let rig = Rig::new();
    let mut v = vault::<L>(&rig, &seconds(30));
    let mut c = person(&mut v);
    // Another session's two live versions, the second shown once.
    c.on_event(prompt("s3", "t1", b"Name it.")).unwrap();
    c.on_event(stop("s3", "t1", b"Aster.")).unwrap();
    c.on_event(stop("s3", "t1", b"Birch.")).unwrap();
    c.on_event(end("s3")).unwrap();
    let turns: Vec<RecordId> = c
        .vault()
        .facts()
        .items()
        .iter()
        .filter(|i| i.record.kind == Kind::Turn)
        .map(|i| i.id.clone())
        .collect();
    let [aster, birch] = &turns[..] else {
        panic!("two turns: {turns:?}");
    };
    let (aster, birch) = (aster.clone(), birch.clone());
    let w = c.on_event(display("s3", "t1", b"Birch.")).unwrap();
    assert_eq!(kinds_of(c.vault(), &w), ["witness"]);
    c.on_event(prompt("s1", "t1", b"How should the notes be grouped?"))
        .unwrap();
    c.on_event(stop("s1", "t1", b"By area, then by change."))
        .unwrap();
    let w = c
        .on_event(prompt("s1", "t2", b"And the old ones?"))
        .unwrap();
    let reply = first_of(c.vault(), &w, Kind::Turn);
    c.on_event(HookEvent::CaptureMode(session("c1"))).unwrap();
    let w = c.on_event(card("c1", b"One.")).unwrap();
    let one = first_of(c.vault(), &w, Kind::Turn);
    let memory = c.detach();
    let mut v = erase_detached(erase_detached(v, &reply), &one);
    let mut c = Capturer::resume(&mut v, memory).unwrap();
    // The turn after the erased reply closes naming no erased record.
    c.on_event(stop("s1", "t2", b"Archive them.")).unwrap();
    let w = c.on_event(end("s1")).unwrap();
    assert!(!ids(&w).is_empty());
    assert_eq!(naming(c.vault(), &w, &reply), Vec::<&str>::new());
    // A paste of the erased reply's text joins nothing.
    let w = c
        .on_event(paste("p1", "x1", b"By area, then by change."))
        .unwrap();
    assert!(!kinds_of(c.vault(), &w).contains(&"witness"));
    assert_eq!(naming(c.vault(), &w, &reply), Vec::<&str>::new());
    // The erased card takes no witness, and the next card's previous
    // names none.
    let w = c.on_event(shown("c1", 1, b"One.")).unwrap();
    assert!(ids(&w).is_empty());
    let w = c.on_event(card("c1", b"Two.")).unwrap();
    assert!(!ids(&w).is_empty());
    assert_eq!(naming(c.vault(), &w, &one), Vec::<&str>::new());
    // The live records are kept: the shown version is not witnessed
    // again, the other version takes its display copy's witness, and a
    // paste of its text joins it.
    let w = c.on_event(display("s3", "t1", b"Birch.")).unwrap();
    assert!(ids(&w).is_empty());
    let w = c.on_event(display("s3", "t1", b"Aster.")).unwrap();
    assert_eq!(kinds_of(c.vault(), &w), ["witness"]);
    assert_eq!(naming(c.vault(), &w, &aster), ["witness"]);
    let w = c.on_event(paste("p2", "x2", b"Aster.")).unwrap();
    assert!(kinds_of(c.vault(), &w).contains(&"witness"));
    assert!(naming(c.vault(), &w, &aster).contains(&"witness"));
    assert_ne!(aster, birch);
}

#[test]
fn a_capturer_kept_across_an_erasure_names_no_erased_record_in_memory() {
    kept_across_erasure::<MemLog>();
}

#[test]
fn a_capturer_kept_across_an_erasure_names_no_erased_record_on_disk() {
    kept_across_erasure::<SqliteLog>();
}

/// Capture reading 58: a withdrawal lists its record's matching copies the
/// fold still serves, a sibling version and a paste a witness joins, and
/// withdraws none of them; once the copies are withdrawn, it lists none;
/// any other act lists nothing.
#[test]
fn a_withdrawal_lists_its_matching_copies_and_withdraws_none() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(16));
    let mut c = person(&mut v);
    c.on_event(prompt("s1", "t1", b"Where are the notes kept?"))
        .unwrap();
    c.on_event(stop("s1", "t1", b"In the shared folder."))
        .unwrap();
    c.on_event(HookEvent::ReplyEdited(common::turn(
        "s1",
        "t1",
        b"In the shared folder, by area.",
    )))
    .unwrap();
    c.on_event(end("s1")).unwrap();
    c.on_event(paste("p1", "x1", b"In the shared folder."))
        .unwrap();
    let turns: Vec<RecordId> = c
        .vault()
        .facts()
        .items()
        .iter()
        .filter(|i| i.record.kind == Kind::Turn)
        .map(|i| i.id.clone())
        .collect();
    let [reply, edited, pasted] = &turns[..] else {
        panic!("three turns: {turns:?}");
    };
    let before = head(c.vault());
    let got = c
        .on_act(Act {
            session: session("v1"),
            event: b"e1".to_vec(),
            act: ActKind::Withdraw,
            record: reply.clone(),
            with: Vec::new(),
        })
        .unwrap();
    let mut want = vec![edited.clone(), pasted.clone()];
    want.sort();
    assert_eq!(got.copies, Some(want));
    assert_eq!(kinds_of(c.vault(), &got.written), ["act"]);
    assert_eq!(head(c.vault()), before + 1, "one act, no cascade");
    assert!(!c.view(edited).unwrap().withdrawn);
    assert!(!c.view(pasted).unwrap().withdrawn);
    let to_act = |event: &str, kind, record: &RecordId| Act {
        session: session("v1"),
        event: event.as_bytes().to_vec(),
        act: kind,
        record: record.clone(),
        with: Vec::new(),
    };
    for (n, record) in [edited, pasted].into_iter().enumerate() {
        let got = c
            .on_act(to_act(&format!("e{}", n + 2), ActKind::Withdraw, record))
            .unwrap();
        assert_eq!(got.copies, Some(Vec::new()), "the reply is withdrawn");
    }
    let got = c.on_act(to_act("e4", ActKind::Restore, reply)).unwrap();
    assert_eq!(got.copies, None);
}
