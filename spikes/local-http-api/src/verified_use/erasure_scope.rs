//! E94-T03 shadow reader. Run the erasure_scope filter with --nocapture.
//!
//! Fixture interface for independent controls: each "E94_ERASURE_SCOPE " line
//! contains JSON with "case", "affected", "preserved" and "unknown". The three
//! sets are lexically sorted arrays of stable synthetic claim IDs. Affected and
//! preserved partition the pre-loss current claims; unknown is a subset of
//! affected. Superseded claims never enter either set. No values or live IDs are
//! emitted. There is one result each for "captured-gap", "unknown-reachability",
//! and "identity-change".
//!
//! Captured-gap loses a managed correction and its signed version, with two dependants of
//! a shared source, a linked chain, an objection and unrelated narration. The
//! recovery replay must agree with the cold open. Unknown-reachability includes
//! a missing edge, a cycle and propagation between scopes. Identity-change
//! removes the authority for a formerly current claim.

use super::*;
use pneuma_profile::{Content, Data};
use pneuma_vault::{BlobState, HitCheck};
use std::collections::BTreeMap;

type Tag = &'static str;
type Checks = BTreeMap<Tag, Check>;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Check {
    Live,
    Lost,
    Unknown,
}

struct Node<'a> {
    id: Tag,
    scope: Tag,
    needs: &'a [Tag],
    current: bool,
}

const fn claim(id: Tag, scope: Tag, needs: &'static [Tag]) -> Node<'static> {
    Node {
        id,
        scope,
        needs,
        current: true,
    }
}

const fn support(id: Tag, scope: Tag, needs: &'static [Tag]) -> Node<'static> {
    Node {
        id,
        scope,
        needs,
        current: false,
    }
}

#[derive(Debug, Default, Eq, PartialEq)]
struct Projection {
    affected: BTreeSet<Tag>,
    preserved: BTreeSet<Tag>,
    unknown: BTreeSet<Tag>,
}

impl Projection {
    fn report(&self, case: Tag) {
        eprintln!(
            "E94_ERASURE_SCOPE {}",
            serde_json::json!({
                "case": case,
                "affected": self.affected,
                "preserved": self.preserved,
                "unknown": self.unknown,
            }),
        );
    }
}

struct Replay<'a> {
    graph: BTreeMap<Tag, &'a Node<'a>>,
    checks: &'a Checks,
}

impl Replay<'_> {
    fn visit(
        &self,
        id: Tag,
        closed: &BTreeSet<Tag>,
        trail: &mut BTreeSet<Tag>,
        holds: &mut BTreeSet<Tag>,
    ) -> Check {
        let Some(node) = self.graph.get(id) else {
            return Check::Unknown;
        };
        if closed.contains(node.scope) || !trail.insert(id) {
            return Check::Unknown;
        }
        let mut outcome = self.checks.get(id).copied().unwrap_or(Check::Unknown);
        for dependency in node.needs {
            outcome = outcome.max(self.visit(dependency, closed, trail, holds));
        }
        trail.remove(id);
        if outcome == Check::Unknown {
            holds.insert(node.scope);
        }
        outcome
    }

    fn project(nodes: &[Node<'_>], checks: &Checks) -> Projection {
        let graph: BTreeMap<_, _> = nodes.iter().map(|node| (node.id, node)).collect();
        assert_eq!(graph.len(), nodes.len(), "unique fixture claim identities");
        let replay = Replay { graph, checks };
        // Closing one scope can make an obligation in another scope unknown.
        // Repeat until there is no new closure. The trial uses finite fixtures.
        let mut closed = BTreeSet::new();
        loop {
            let mut holds = closed.clone();
            let mut projected = Projection::default();
            for node in nodes.iter().filter(|node| node.current) {
                let status = replay.visit(node.id, &closed, &mut BTreeSet::new(), &mut holds);
                if status == Check::Live {
                    projected.preserved.insert(node.id);
                } else {
                    projected.affected.insert(node.id);
                    if status == Check::Unknown {
                        projected.unknown.insert(node.id);
                    }
                }
            }
            if holds == closed {
                return projected;
            }
            closed = holds;
        }
    }
}

fn record_check(c: &Capturer<'_, SqliteLog>, id: &RecordId) -> Check {
    let Some(item) = c.vault().facts().by_id(id) else {
        return Check::Unknown;
    };
    if item.record.kind == Kind::Turn {
        let Some(view) = c.view(id) else {
            return Check::Unknown;
        };
        if view.erased || view.withdrawn || view.tainted {
            return Check::Lost;
        }
    }
    match c.vault().verify_hit(id) {
        Ok(HitCheck::Verified) => Check::Live,
        Ok(HitCheck::Blob(BlobState::Erased)) => Check::Lost,
        _ => Check::Unknown,
    }
}

fn captured_checks(root: &TempDir, items: &[(Tag, &RecordId)]) -> Checks {
    in_vault(root, |c| {
        items
            .iter()
            .map(|(claim, id)| (*claim, record_check(c, id)))
            .collect()
    })
}

async fn capture(b: &CaptureBridge, session: &str, body: &str) -> (RecordId, RecordId) {
    let cut = b.chat_session(session.into()).expect("managed read");
    let receipt = b
        .capture_at(
            request(session, &cut.next_turn, body),
            None,
            Some(cut.read_position),
        )
        .await
        .expect("managed capture");
    (
        RecordId::parse(&receipt.prompt_id.expect("prompt")).expect("prompt id"),
        RecordId::parse(&receipt.reply_id.expect("reply")).expect("reply id"),
    )
}

fn linked(
    c: &mut Capturer<'_, SqliteLog>,
    session: &str,
    source: &RecordId,
    body: &str,
    shown: &str,
) -> RecordId {
    let r = record_turn_inner(
        c,
        request(session, "turn-1", body),
        &[(source.clone(), shown.into())],
    )
    .expect("capture linked turn");
    let reply = RecordId::parse(&r.reply_id.expect("linked reply")).expect("reply id");
    assert!(
        c.vault().facts().items().iter().any(|item| {
            let record = &item.record;
            record.kind == Kind::Check
                && record.subject.key == reply.as_str()
                && matches!(&record.content, Content::Inline(details)
                    if details.get("check").and_then(Data::as_text) == Some("id-match")
                && details.get("record") == Some(&Data::List(vec![Data::text(source.as_str())])))
        }),
        "{session}: the physical source link must appear in the log"
    );
    reply
}

fn declare(
    b: &CaptureBridge,
    session: &str,
    operation: Operation,
    value: &str,
) -> (RecordId, RecordId) {
    let cut = b.chat_session(session.into()).expect("anchor position");
    b.change_declaration(AnchorRequest {
        session_id: session.into(),
        read_position: cut.read_position,
        operation,
        kind: "fact".into(),
        key: "trial-setting".into(),
        value: Some(value.into()),
    })
    .expect("seal declaration");
    let cut = b.chat_session(session.into()).expect("current anchor");
    assert_eq!(cut.anchors.len(), 1);
    (
        RecordId::parse(&cut.anchors[0].record_id).expect("descriptor id"),
        RecordId::parse(&cut.anchors[0].source_id).expect("payload carrier id"),
    )
}

fn copy_directory(source: &Path, target: &Path) {
    std::fs::create_dir(target).expect("create scratch copy");
    for entry in std::fs::read_dir(source).expect("read fixture directory") {
        let entry = entry.expect("fixture entry");
        let next = target.join(entry.file_name());
        let kind = entry.file_type().expect("fixture kind");
        if kind.is_dir() {
            copy_directory(&entry.path(), &next);
        } else {
            assert!(kind.is_file(), "fixture copy holds regular files");
            std::fs::copy(entry.path(), next).expect("copy fixture file");
        }
    }
}

#[tokio::test]
async fn captured_gap_keeps_independent_claim_ids_after_cold_and_witnessed_replay() {
    const SESSION: &str = "managed";
    const OLD: &str = "The lantern setting is Ferncoil.";
    const CORRECTION: &str = "The lantern setting is now Riverhorn.";
    const NODES: &[Node<'static>] = &[
        support("superseded", "main", &[]),
        support("closed-prompt", "main", &[]),
        support("signed-correction", "main", &[]),
        claim(
            "correction",
            "main",
            &["closed-prompt", "signed-correction"],
        ),
        claim("linked", "main", &["correction"]),
        claim("linked-twice", "main", &["linked"]),
        claim("shared-first", "main", &["correction"]),
        claim("shared-second", "main", &["correction"]),
        support("objection", "main", &["linked-twice"]),
        claim("objection-dependent", "main", &["objection"]),
        claim("unlinked-narration", "main", &[]),
        claim("independent", "separate", &[]),
    ];
    let root = TempDir::new().expect("scratch vault");
    let b = start(&root);
    b.identity().expect("local identity");
    let (_, old_carrier) = declare(&b, SESSION, Operation::Remember, OLD);
    capture(&b, SESSION, OLD).await;
    let (signed, signed_carrier) = declare(&b, SESSION, Operation::Correct, CORRECTION);
    let (prompt, correction) = capture(&b, SESSION, CORRECTION).await;
    let (_, narration) = capture(&b, SESSION, "The tray was packed at sunrise.").await;
    // An independent captured turn starts at the same grade as the linked ones.
    let (_, independent) = capture(&b, "separate", "The bench has four legs.").await;
    b.shutdown().expect("close for linked capture");

    let (first, second, shared_first, shared_second, objection, dependant) = in_vault(&root, |c| {
        let first_text = format!("First review record://{}", correction.as_str());
        let first = linked(c, "first", &correction, &first_text, CORRECTION);
        let second_text = format!("Second review record://{}", first.as_str());
        let second = linked(c, "second", &first, &second_text, &first_text);
        let shared_first = linked(
            c,
            "shared-first",
            &correction,
            &format!("One view record://{}", correction.as_str()),
            CORRECTION,
        );
        let shared_second = linked(
            c,
            "shared-second",
            &correction,
            &format!("Another view record://{}", correction.as_str()),
            CORRECTION,
        );
        let objection_text = format!(
            "Do not act on the second review record://{}",
            second.as_str()
        );
        let objection = linked(c, "objection", &second, &objection_text, &second_text);
        let dependant = linked(
            c,
            "dependant",
            &objection,
            &format!("Hold the draft record://{}", objection.as_str()),
            &objection_text,
        );
        (
            first,
            second,
            shared_first,
            shared_second,
            objection,
            dependant,
        )
    });

    let items = [
        ("superseded", &old_carrier),
        ("closed-prompt", &prompt),
        ("signed-correction", &signed_carrier),
        ("correction", &correction),
        ("linked", &first),
        ("linked-twice", &second),
        ("shared-first", &shared_first),
        ("shared-second", &shared_second),
        ("objection", &objection),
        ("objection-dependent", &dependant),
        ("unlinked-narration", &narration),
        ("independent", &independent),
    ];
    let before = captured_checks(&root, &items);
    assert!(before.values().all(|status| *status == Check::Live));
    assert_eq!(Replay::project(NODES, &before).preserved.len(), 8);
    let pre_grade = in_vault(&root, |c| {
        let a = c.view(&shared_first).expect("shared claim").graded.grade;
        assert_eq!(
            a,
            c.view(&independent)
                .expect("independent claim")
                .graded
                .grade
        );
        a
    });

    let vault = root.path().join("vault");
    let keys = root.path().join("keys");
    let backup = TempDir::new().expect("scratch backup");
    let backup_vault = backup.path().join("vault");
    let backup_keys = backup.path().join("keys");
    copy_directory(&vault, &backup_vault);
    copy_directory(&keys, &backup_keys);
    let stale = root.path().join("before-loss");
    restore::save_position(&vault, &keys, &stale).expect("pre-erasure witness");

    erase_source(&root, &correction);
    erase_payload(&vault, &keys, signed.as_str()).expect("erase signed correction");
    let current = root.path().join("after-loss");
    restore::save_position(&vault, &keys, &current).expect("post-erasure witness");
    let trusted = restore::read_position(&current).expect("current position");
    assert!(CaptureBridge::start_restored(backup_vault, backup_keys, trusted.clone()).is_err());
    assert!(CaptureBridge::start_restored(
        vault.clone(),
        keys.clone(),
        restore::read_position(&stale).expect("old position"),
    )
    .is_err());

    let expected = Projection {
        affected: [
            "correction",
            "linked",
            "linked-twice",
            "objection-dependent",
            "shared-first",
            "shared-second",
        ]
        .into(),
        preserved: ["independent", "unlinked-narration"].into(),
        unknown: BTreeSet::new(),
    };
    let after = captured_checks(&root, &items);
    assert_eq!(after["correction"], Check::Lost);
    assert_eq!(after["signed-correction"], Check::Lost);
    assert_eq!(after["superseded"], Check::Live);
    assert_eq!(Replay::project(NODES, &after), expected);
    in_vault(&root, |c| {
        assert_eq!(
            c.view(&shared_first).expect("shared claim").graded.grade,
            pre_grade
        );
        assert_eq!(
            c.view(&independent)
                .expect("independent claim")
                .graded
                .grade,
            pre_grade
        );
        let (_, rows) =
            identity::anchors::session(c.vault(), SESSION).expect("verified declarations");
        assert!(
            rows.is_empty(),
            "a physically live predecessor cannot take over"
        );
    });

    let b = start(&root);
    assert!(b.chat_session(SESSION.into()).is_err());
    let separate = b
        .chat_session("separate".into())
        .expect("independent production session");
    assert_eq!(separate.recent[0].reply_id, independent.as_str());
    b.shutdown().expect("close cold bridge");
    let b = CaptureBridge::start_restored(vault.clone(), keys.clone(), trusted)
        .expect("witnessed open");
    assert!(b.chat_session(SESSION.into()).is_err());
    b.shutdown().expect("close restored bridge");
    erase_payload(&vault, &keys, signed.as_str()).expect("idempotent re-erasure");
    assert_eq!(
        Replay::project(NODES, &captured_checks(&root, &items)),
        expected
    );
    // This copy has its own cut. Removing the middle citation leaves the
    // original correction and both other citations to it intact.
    erase_source(&backup, &first);
    let intermediate = Replay::project(NODES, &captured_checks(&backup, &items));
    assert_eq!(
        intermediate.affected,
        ["linked", "linked-twice", "objection-dependent"].into()
    );
    assert_eq!(
        intermediate.preserved,
        [
            "correction",
            "independent",
            "shared-first",
            "shared-second",
            "unlinked-narration",
        ]
        .into()
    );
    assert!(intermediate.unknown.is_empty());

    // If an erased edge cannot be re-established from the remaining source
    // identities, also withhold the otherwise unrelated same-scope narration.
    let mut without_edge = after;
    without_edge.remove("correction");
    let uncertain = Replay::project(NODES, &without_edge);
    assert_eq!(uncertain.preserved, ["independent"].into());
    assert_eq!(uncertain.unknown, uncertain.affected);
    expected.report("captured-gap");
}

#[test]
fn unknown_links_close_same_and_dependent_scopes() {
    let nodes = [
        claim("cycle-a", "cycle", &["cycle-b"]),
        claim("cycle-b", "cycle", &["cycle-a"]),
        claim("unclassified", "missing", &["missing-intermediate"]),
        claim("same-scope", "missing", &[]),
        claim("cross-scope", "second", &["same-scope"]),
        claim("other-in-cross-scope", "second", &[]),
        support("authority-check", "authority", &[]),
        claim("authority-unknown", "authority", &["authority-check"]),
        claim("independent", "outside", &[]),
    ];
    let checks = nodes
        .iter()
        .filter(|node| node.id != "authority-check")
        .map(|node| (node.id, Check::Live))
        .collect();
    let expected = Projection {
        affected: [
            "authority-unknown",
            "cross-scope",
            "cycle-a",
            "cycle-b",
            "other-in-cross-scope",
            "same-scope",
            "unclassified",
        ]
        .into(),
        preserved: ["independent"].into(),
        unknown: [
            "authority-unknown",
            "cross-scope",
            "cycle-a",
            "cycle-b",
            "other-in-cross-scope",
            "same-scope",
            "unclassified",
        ]
        .into(),
    };
    assert_eq!(Replay::project(&nodes, &checks), expected);
    expected.report("unknown-reachability");
}

fn authority_check(root: &TempDir, expected: &VerifiedIdentity) -> Check {
    in_vault(root, |c| match identity::current(c.vault()) {
        Ok(Some(active)) if active == *expected => Check::Live,
        Ok(Some(_)) => Check::Lost,
        _ => Check::Unknown,
    })
}

#[tokio::test]
async fn changing_identity_defeats_authority_even_when_the_claim_body_survives() {
    let root = TempDir::new().expect("first vault");
    let independent = TempDir::new().expect("independent vault");
    let b = start(&root);
    let old = b.identity().expect("original authority");
    let (_, body) = capture(&b, "original", "A brass hinge fits the test box.").await;
    let outside = start(&independent);
    let independent_identity = outside.identity().expect("other authority");
    let (_, outside_body) = capture(&outside, "unrelated", "The clay tile is dry.").await;
    outside.shutdown().expect("close independent bridge");

    let nodes = [
        support("old-identity", "original", &[]),
        support("independent-identity", "unrelated", &[]),
        claim("prior-authority", "original", &["old-identity"]),
        claim(
            "independent-authority",
            "unrelated",
            &["independent-identity"],
        ),
    ];
    let replacement = b
        .update_identity(
            IdentityRecord {
                name: "Brindle".into(),
                purpose: "Record the trial".into(),
                personality: "Brief".into(),
            }
            .into(),
        )
        .expect("new signed identity");
    assert_eq!(
        replacement.supersedes.as_deref(),
        Some(old.record_id.as_str())
    );
    b.shutdown().expect("close after replacement");

    let b = start(&root);
    assert_eq!(b.identity().expect("reopened identity"), replacement);
    b.shutdown().expect("close reopened bridge");
    let outside = start(&independent);
    assert_eq!(
        outside.identity().expect("unchanged authority"),
        independent_identity
    );
    outside
        .shutdown()
        .expect("close reopened independent bridge");

    let mut checks = captured_checks(&root, &[("prior-authority", &body)]);
    checks.extend(captured_checks(
        &independent,
        &[("independent-authority", &outside_body)],
    ));
    assert!(checks.values().all(|status| *status == Check::Live));
    checks.insert("old-identity", Check::Live);
    checks.insert("independent-identity", Check::Live);
    assert_eq!(Replay::project(&nodes, &checks).preserved.len(), 2);
    checks.insert("old-identity", authority_check(&root, &old));
    checks.insert(
        "independent-identity",
        authority_check(&independent, &independent_identity),
    );
    let expected = Projection {
        affected: ["prior-authority"].into(),
        preserved: ["independent-authority"].into(),
        unknown: BTreeSet::new(),
    };
    assert_eq!(Replay::project(&nodes, &checks), expected);

    erase_payload(
        &root.path().join("vault"),
        &root.path().join("keys"),
        &replacement.record_id,
    )
    .expect("erase current authority");
    let b = start(&root);
    assert!(b.chat_session("original".into()).is_err());
    assert!(b.identity().is_err());
    b.shutdown().expect("close without authority");
    checks.insert("old-identity", authority_check(&root, &old));
    let unknown = Replay::project(&nodes, &checks);
    assert_eq!(unknown.preserved, expected.preserved);
    assert_eq!(unknown.unknown, expected.affected);
    expected.report("identity-change");
}

mod holdouts;
