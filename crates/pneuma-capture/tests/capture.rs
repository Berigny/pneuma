//! The capturer through a real vault (contract sections 4, 6, 7 and 8):
//! re-ingest, the screen on every sealed stream, two write batches under a
//! clock that repeats or stays in one millisecond, the idle timeout, the
//! settings, copy groups from the log, and the refusals.

// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

mod common;

use common::*;
use evidence_store::{Clock, MemLog, ScriptClock, SqliteLog};
use pneuma_capture::{
    copy_groups, decode_body, encode_body, same_text, CaptureError, CapturePath, Capturer, Client,
    CloseCause, HookEvent, Label, Origin, Settings, StoredPart, KEY_BYTES, PART_HEADER,
};
use pneuma_match::Form;
use pneuma_place::PartKind;
use pneuma_profile::{Content, FactLog, Kind, RecordId, Timestamp};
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
        HookEvent::PasteReceived(pneuma_capture::Paste {
            session: session("s1"),
            bytes: [SECRET_ASSIGN, BEARER].concat(),
        }),
        HookEvent::CardCalled(pneuma_capture::Card {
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
        // The shipped sets, the setting and the two captures.
        let sizes: Vec<usize> = runs.iter().map(|(_, n)| *n).collect();
        assert_eq!(sizes, [6, 1, 6, 3], "two write batches to the fold");
        assert!(runs.windows(2).all(|w| w[0].0 < w[1].0));
        assert_eq!(folded.unwrap().0, 16, "the fold takes every item");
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
    assert_eq!(w.receipts().len(), 1);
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
    assert_eq!(head(c.vault()), before + 1, "only the prompt");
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
    for p in [CapturePath::HookStop, CapturePath::DisplayHook] {
        assert_eq!(CapturePath::from_name(p.name()), Some(p));
    }
    assert_eq!(CapturePath::from_name("paste"), None);
    let errors = [
        CaptureError::LaterStep("paste"),
        CaptureError::UnknownTool,
        CaptureError::Record,
        CaptureError::BadBody,
        CaptureError::Vault("store"),
        CaptureError::Fold("seq-order"),
        CaptureError::CopyGroup,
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
    assert_eq!(
        CaptureError::LaterStep("paste").to_string(),
        "later-step: paste"
    );
    assert_eq!(KEY_BYTES * 2, 32);
    assert_eq!(PART_HEADER, 6);
}

#[test]
fn each_later_step_names_its_step() {
    let rig = Rig::new();
    let mut v = vault::<MemLog>(&rig, &seconds(2));
    let mut c = capturer(&mut v);
    c.on_event(prompt("s1", "t1", b"Ask.")).unwrap();
    c.on_event(stop("s1", "t1", b"One.")).unwrap();
    c.on_event(display("s1", "t1", b"One.")).unwrap();
    let paste = HookEvent::PasteReceived(pneuma_capture::Paste {
        session: session("s1"),
        bytes: b"pasted".to_vec(),
    });
    let card = HookEvent::CardCalled(pneuma_capture::Card {
        session: session("s1"),
        bytes: b"card".to_vec(),
    });
    let act = HookEvent::ActTaken(pneuma_capture::Act {
        session: session("s1"),
        act: "copy".to_string(),
        record: RecordId::parse(&format!("sha256:{}", "0".repeat(64))).unwrap(),
    });
    let cases = [
        (
            tool("s1", "t1", "web-search", b"{}", b"page"),
            "taint-source",
        ),
        (paste, "paste"),
        (card, "card"),
        (act, "act"),
    ];
    for (e, step) in cases {
        let err = c.on_event(e).unwrap_err();
        assert_eq!(err, CaptureError::LaterStep(step));
        assert_eq!(err.to_string(), format!("later-step: {step}"));
    }
    assert_eq!(
        c.on_event(tool("s1", "t1", "calendar", b"{}", b"ok")),
        Err(CaptureError::UnknownTool)
    );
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
    let numbered: Vec<_> = c
        .vault()
        .facts()
        .items()
        .iter()
        .enumerate()
        .map(|(n, i)| pneuma_profile::LogItem {
            seq: pneuma_profile::Seq(n as u64 + 1),
            ..i.clone()
        })
        .collect();
    let mut by_hand = State::new(shipped);
    for item in &numbered {
        by_hand.apply(item).unwrap();
    }
    assert_eq!(c.state(), &by_hand);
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
