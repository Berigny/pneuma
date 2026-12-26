//! E50-T03: the page host on real pipes, with its vault in a throwaway
//! folder. Each test frames the messages the extension's background script
//! would write, runs the built host to its end, reads its framed answers,
//! and then opens the vault again to read what was stored. Every text is
//! made up.

mod common;

use common::{
    answers, frame, frames, id, lone_paste, of_kind, path, reopen, reply, run, stored, Scratch,
};
use pneuma_browser_capture::LIMIT;
use pneuma_capture::{Capturer, Client, HookEvent, Paste, SessionRef, Settings};
use pneuma_match::witness_equal;
use pneuma_profile::{Actor, FactLog, Kind, RecordId};
use pneuma_store::SystemClock;
use pneuma_vault::{HitCheck, OsEntropy};
use serde_json::{json, Value};

/// The scripted pairs: a name, the response's text, the rendered text, and
/// whether the design's comparison takes them as one text.
const PAIRS: [(&str, &str, &str, bool); 12] = [
    (
        "same",
        "The ferry leaves at nine.",
        "The ferry leaves at nine.",
        true,
    ),
    (
        "multibyte",
        "Café Zoë, 東京, 🐦.",
        "Café Zoë, 東京, 🐦.",
        true,
    ),
    (
        "crlf",
        "Fill the kettle.\r\n\r\nWait.\rPour.",
        "Fill the kettle.\n\nWait.\nPour.",
        true,
    ),
    (
        "ends",
        "\n  The tide turns at noon.   \n\n",
        "The tide turns at noon.",
        true,
    ),
    (
        "spaces",
        "Two  miles   by    the shore.",
        "Two miles by the shore.",
        true,
    ),
    ("empty", "", "", true),
    ("only-space", " \r\n ", "", true),
    (
        "marks",
        "The **north** gate is `closed`.",
        "The north gate is closed.",
        false,
    ),
    (
        "tab",
        "Berth\t7, by the crane.",
        "Berth 7, by the crane.",
        false,
    ),
    (
        "inner-space",
        "Rope, \ntar and lamp oil.",
        "Rope,\ntar and lamp oil.",
        false,
    ),
    (
        "no-break-space",
        "Nine\u{a0}o'clock.",
        "Nine o'clock.",
        false,
    ),
    ("case", "the gate is open.", "The gate is open.", false),
];

fn messages() -> Vec<Value> {
    PAIRS
        .iter()
        .enumerate()
        .map(|(i, (_, response, rendered, _))| {
            reply("scripted-chat-1", &(i + 1).to_string(), response, rendered)
        })
        .collect()
}

#[test]
fn the_two_copies_are_compared_as_the_design_compares_a_copy_with_its_reply() {
    let scratch = Scratch::new();
    let input = frames(&messages());
    let out = run(&scratch.args(), &input);
    assert!(out.status.success());
    assert!(out.stderr.is_empty());
    let got = answers(&out.stdout);
    assert_eq!(got.len(), PAIRS.len());
    for (i, ((name, response, rendered, agree), answer)) in PAIRS.iter().zip(&got).enumerate() {
        // The table's verdict is the witness comparison's own.
        assert_eq!(witness_equal(response, rendered), *agree, "{name}");
        assert_eq!(answer["kind"], "result", "{name}");
        assert_eq!(answer["turn"], (i + 1).to_string(), "{name}");
        assert_eq!(
            answer["compare"],
            if *agree { "agree" } else { "differ" },
            "{name}"
        );
        assert_eq!(answer["response_bytes"], response.len().to_string());
        assert_eq!(answer["rendered_bytes"], rendered.len().to_string());
        assert_eq!(answer["frame_limit"], LIMIT.to_string());
        let framed = reply("scripted-chat-1", &(i + 1).to_string(), response, rendered);
        assert_eq!(answer["frame_bytes"], framed.to_string().len().to_string());
        assert_eq!(answer["written"], "new", "{name}");
    }
}

#[test]
fn both_copies_reach_the_vault_as_pastes_and_read_back_byte_for_byte() {
    let scratch = Scratch::new();
    let out = run(&scratch.args(), &frames(&messages()));
    assert!(out.status.success());
    let got = answers(&out.stdout);
    let vault = reopen(&scratch);
    let mut written: Vec<RecordId> = Vec::new();
    for ((name, response, rendered, _), answer) in PAIRS.iter().zip(&got) {
        let (first, second) = (id(answer, "reply"), id(answer, "copy"));
        assert_ne!(first, second, "{name}");
        assert_eq!(stored(&vault, &first), *response, "{name}");
        assert_eq!(stored(&vault, &second), *rendered, "{name}");
        assert_eq!(vault.verify_hit(&first).unwrap(), HitCheck::Verified);
        assert_eq!(vault.verify_hit(&second).unwrap(), HitCheck::Verified);
        written.extend([first, second]);
    }
    // Two turns for each reply and no other: each by the paste path, by
    // the made-up person, with no prompt and no turn before it.
    let turns = of_kind(&vault, Kind::Turn);
    assert_eq!(turns.len(), 2 * PAIRS.len());
    for turn in &turns {
        assert!(written.contains(&turn.id));
        assert_eq!(path(turn), "paste");
        assert!(matches!(&turn.record.actor, Actor::Human { .. }));
    }
    // Nothing names one copy as the other's witness, no check marks a
    // difference, and no prompt, card or act was written.
    for kind in [
        Kind::Witness,
        Kind::Check,
        Kind::Prompt,
        Kind::NextPrompt,
        Kind::Act,
        Kind::Use,
    ] {
        assert!(of_kind(&vault, kind).is_empty(), "{}", kind.name());
    }
}

/// A capturer's own account of a record, in the host's words.
fn standing_of(capturer: &Capturer<'_, pneuma_store::SqliteLog>, id: &RecordId) -> Value {
    let view = capturer.view(id).unwrap();
    json!({
        "path": "paste",
        "grade": view.graded.grade.name(),
        "intact": view.counts.intact.to_string(),
        "linked": view.counts.linked.to_string(),
        "constraint": view.counts.constraint.to_string(),
        "adaptation": view.counts.adaptation.to_string(),
        "matched": view.matched,
    })
}

#[test]
fn a_capture_has_the_standing_of_one_paste_and_no_more() {
    // One paste, written here through the capturer with no host and no
    // second copy: the standing to hold every copy against.
    let alone = Scratch::new();
    assert!(run(&alone.args(), &[]).status.success());
    let mut vault = reopen(&alone);
    let shipped = pneuma_decide::shipped().unwrap();
    let mut capturer = Capturer::new(
        &mut vault,
        shipped,
        "e50e50e50e50e50e50e50e50e50e50e5",
        Box::new(OsEntropy),
        Box::new(SystemClock),
    )
    .unwrap()
    .with_settings(Settings {
        idle_ms: None,
        person: Some(format!("human:{}", "50".repeat(16))),
    })
    .unwrap();
    let written = capturer
        .on_event(HookEvent::PasteReceived(Paste {
            session: SessionRef {
                client: Client::Other,
                id: b"pasted-by-hand".to_vec(),
            },
            id: b"1".to_vec(),
            bytes: b"The ferry leaves at nine.".to_vec(),
        }))
        .unwrap();
    let paste = written
        .receipts()
        .iter()
        .filter_map(|r| RecordId::parse(&r.reference))
        .find(|id| {
            capturer
                .vault()
                .facts()
                .by_id(id)
                .is_some_and(|item| item.record.kind == Kind::Turn)
        })
        .unwrap();
    assert_eq!(standing_of(&capturer, &paste), lone_paste());

    // The host's answers, and then a fold of its vault's log from the
    // start: every copy, equal to its pair or not, stands as that paste.
    let scratch = Scratch::new();
    let out = run(&scratch.args(), &frames(&messages()));
    assert!(out.status.success());
    let got = answers(&out.stdout);
    let mut vault = reopen(&scratch);
    let capturer = Capturer::new(
        &mut vault,
        shipped,
        "e50e50e50e50e50e50e50e50e50e50e5",
        Box::new(OsEntropy),
        Box::new(SystemClock),
    )
    .unwrap();
    for ((name, ..), answer) in PAIRS.iter().zip(&got) {
        assert_eq!(answer["standing"], lone_paste(), "{name}");
        assert_eq!(answer["copy_standing"], lone_paste(), "{name}");
        for field in ["reply", "copy"] {
            assert_eq!(
                standing_of(&capturer, &id(answer, field)),
                lone_paste(),
                "{name}"
            );
        }
    }
}

#[test]
fn keeping_the_join_counts_one_adaptation_item_for_each_equal_copy() {
    // What the default leaves out, measured: with the capturer's join of a
    // repeated paste kept, each of two equal copies gains one adaptation
    // item, as the person's own second paste would give it. Still no
    // constraint item, and still unmatched.
    let scratch = Scratch::new();
    let mut args = scratch.args();
    args.push("--join-equal-copies".into());
    let pairs = [&PAIRS[0], &PAIRS[2], &PAIRS[7]];
    let input: Vec<Value> = pairs
        .iter()
        .enumerate()
        .map(|(i, (_, a, b, _))| reply("scripted-chat-1", &(i + 1).to_string(), a, b))
        .collect();
    let out = run(&args, &frames(&input));
    assert!(out.status.success());
    let got = answers(&out.stdout);
    let mut joined = lone_paste();
    joined["adaptation"] = json!("1");
    for ((name, _, _, agree), answer) in pairs.iter().zip(&got) {
        let expected = if *agree { &joined } else { &lone_paste() };
        assert_eq!(&answer["standing"], expected, "{name}");
        assert_eq!(&answer["copy_standing"], expected, "{name}");
    }
    let vault = reopen(&scratch);
    assert_eq!(of_kind(&vault, Kind::Turn).len(), 6);
    assert_eq!(of_kind(&vault, Kind::Witness).len(), 2);
}

#[test]
fn a_second_delivery_writes_nothing() {
    let scratch = Scratch::new();
    let pair = reply(
        "scripted-chat-1",
        "1",
        "The ferry leaves at nine.\r\n",
        "The ferry leaves at nine.",
    );
    let first = run(&scratch.args(), &frames(&[pair.clone(), pair.clone()]));
    assert!(first.status.success());
    let first = answers(&first.stdout);
    assert_eq!(first[0]["written"], "new");
    assert_eq!(first[1]["written"], "already");
    // The host again, on the same vault.
    let second = run(&scratch.args(), &frames(&[pair]));
    assert!(second.status.success());
    let second = answers(&second.stdout);
    assert_eq!(second[0]["written"], "already");
    for answer in [&first[1], &second[0]] {
        assert_eq!(answer["reply"], first[0]["reply"]);
        assert_eq!(answer["copy"], first[0]["copy"]);
        assert_eq!(answer["compare"], "agree");
    }
    assert_eq!(of_kind(&reopen(&scratch), Kind::Turn).len(), 2);
}

/// A reply whose message is exactly `size` bytes: `x` in both copies, and
/// when the room is odd one more space at the rendered copy's end, which
/// the comparison ignores.
fn sized(turn: &str, size: usize) -> (Value, String, String) {
    let room = size - reply("limit-probe", turn, "", "").to_string().len();
    let response = "x".repeat(room / 2);
    let rendered = format!("{response}{}", " ".repeat(room % 2));
    (
        reply("limit-probe", turn, &response, &rendered),
        response,
        rendered,
    )
}

#[test]
fn a_message_of_the_limit_is_written_and_one_byte_more_ends_the_host() {
    let scratch = Scratch::new();
    let (full, response, rendered) = sized("1", LIMIT);
    let (over, ..) = sized("2", LIMIT + 1);
    assert_eq!(full.to_string().len(), LIMIT);
    assert_eq!(over.to_string().len(), LIMIT + 1);
    let after = reply("limit-probe", "3", "never read", "never read");
    let out = run(&scratch.args(), &frames(&[full, over, after]));
    // The full message is answered. The next ends the host before it or
    // anything after it is read, and nothing of it is written or shown.
    assert!(!out.status.success());
    let got = answers(&out.stdout);
    assert_eq!(got.len(), 1);
    assert_eq!(got[0]["compare"], "agree");
    assert_eq!(got[0]["frame_bytes"], LIMIT.to_string());
    assert_eq!(got[0]["response_bytes"], response.len().to_string());
    assert_eq!(got[0]["rendered_bytes"], rendered.len().to_string());
    assert_eq!(
        String::from_utf8(out.stderr).unwrap(),
        "pneuma-page-host: invalid frame length\n"
    );
    let vault = reopen(&scratch);
    assert_eq!(of_kind(&vault, Kind::Turn).len(), 2);
    assert_eq!(stored(&vault, &id(&got[0], "reply")), response);
    assert_eq!(stored(&vault, &id(&got[0], "copy")), rendered);
}

#[test]
fn a_message_that_is_no_reply_is_refused_by_its_code_and_nothing_is_written() {
    let scratch = Scratch::new();
    let good = reply("scripted-chat-1", "1", "MARKER-TEXT", "MARKER-TEXT");
    let with = |field: &str, value: Value| {
        let mut message = good.clone();
        message[field] = value;
        message
    };
    let without = |field: &str| {
        let mut message = good.clone();
        message.as_object_mut().unwrap().remove(field);
        message
    };
    let cases = [
        (json!({"hello": "MARKER-TEXT"}), "unknown-kind"),
        (with("kind", json!("echo")), "unknown-kind"),
        (with("kind", json!(7)), "unknown-kind"),
        (without("response"), "bad-message"),
        (without("rendered"), "bad-message"),
        (with("rendered", json!(["MARKER-TEXT"])), "bad-message"),
        (with("turn", json!(1)), "bad-message"),
        (with("page", json!("another-page")), "unknown-page"),
        (without("page"), "unknown-page"),
        (with("chat", json!("")), "bad-id"),
        (with("chat", json!("a chat")), "bad-id"),
        (with("turn", json!("x".repeat(65))), "bad-id"),
        (with("turn", json!("1/../2")), "bad-id"),
    ];
    let input: Vec<Value> = cases.iter().map(|(message, _)| message.clone()).collect();
    let out = run(&scratch.args(), &frames(&input));
    assert!(out.status.success());
    assert!(out.stderr.is_empty());
    assert!(!String::from_utf8_lossy(&out.stdout).contains("MARKER-TEXT"));
    let got = answers(&out.stdout);
    assert_eq!(got.len(), cases.len());
    for ((message, why), answer) in cases.iter().zip(&got) {
        assert_eq!(answer, &json!({"kind": "refused", "why": why}), "{message}");
    }
    assert!(of_kind(&reopen(&scratch), Kind::Turn).is_empty());

    // Bytes that are no message end the host, as they end E50-T02's, with
    // no answer and none of the bytes shown.
    let out = run(&scratch.args(), &frame(b"MARKER-TEXT"));
    assert!(!out.status.success());
    assert!(out.stdout.is_empty());
    assert!(!String::from_utf8_lossy(&out.stderr).contains("MARKER-TEXT"));
    assert!(of_kind(&reopen(&scratch), Kind::Turn).is_empty());
}

#[test]
fn the_host_refuses_a_folder_inside_the_repository_and_arguments_it_does_not_know() {
    let scratch = Scratch::new();
    let inside = common::spike().join("tests").join("no-vault-is-made-here");
    let inside_text = inside.to_str().unwrap().to_string();
    let one = reply("scripted-chat-1", "1", "a", "a");
    for (vault, keys) in [
        (
            inside_text.clone(),
            scratch.keys.to_str().unwrap().to_string(),
        ),
        (
            scratch.vault.to_str().unwrap().to_string(),
            inside_text.clone(),
        ),
    ] {
        let out = run(
            &["--vault".into(), vault, "--keys".into(), keys],
            &frames(std::slice::from_ref(&one)),
        );
        assert!(!out.status.success());
        assert!(out.stdout.is_empty());
        assert_eq!(
            String::from_utf8(out.stderr).unwrap(),
            "pneuma-page-host: inside-repository\n"
        );
    }
    assert!(!inside.exists());
    assert!(!scratch.vault.exists());

    let good = scratch.args();
    let bad: [Vec<String>; 5] = [
        Vec::new(),
        good[..2].to_vec(),
        [&good[..], &["--port".into(), "8080".into()]].concat(),
        [&good[..], &good[..2]].concat(),
        [&good[..], &["chrome-extension://made-up/".into()]].concat(),
    ];
    for args in bad {
        let out = run(&args, &frames(std::slice::from_ref(&one)));
        assert!(!out.status.success(), "{args:?}");
        assert!(out.stdout.is_empty());
        assert_eq!(
            String::from_utf8(out.stderr).unwrap(),
            "pneuma-page-host: usage\n"
        );
    }
    assert!(!scratch.vault.exists());
}
