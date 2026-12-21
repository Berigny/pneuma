//! Erasure of a vault's record (contract section 15, step F5.1b): the seven
//! steps and what each leaves, a crash after each, each step left out, the
//! matching copies, a re-delivery after erasure (question 26) and the
//! refusals, on `MemLog` and on `SqliteLog`.

// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::BTreeSet;

use common::erasure::*;
use common::reads::{delivery, Edited, Part};
use common::rotation::TestSeal;
use common::writes::*;
use pneuma_log::VerifyOptions;
use pneuma_profile::RecordId;
use pneuma_store::{
    verify_log, verify_store, LogRead, LogWrite, MemLog, Receipt, Signer, SqliteLog,
};
use pneuma_vault::{
    blob_folder, BlobState, Derived, Erased, Erasure, ErasureStep, HitCheck, IdemKey, Ledger,
    Remains, Removed, Vault, VaultError, Written, BLOBS, IDEM_FILE, STORE,
};

const STOPPED: VaultError = VaultError::Io(std::io::ErrorKind::Interrupted);

/// The vault an erasure gives back, which no test here loses, and its
/// result.
fn done<L: Ledger>(e: Erased<L>) -> (Vault<L>, Result<Erasure, VaultError>) {
    (e.vault.unwrap(), e.result)
}

/// Erase the scene's turn, keeping its event key, with one derived store,
/// leaving out `without` if it names a step.
fn erase_turn<L: Ledger>(
    v: Vault<L>,
    s: &Scene,
    ids: &mut Ids,
    without: Option<ErasureStep>,
) -> (Vault<L>, Result<Erasure, VaultError>) {
    let mut derived: [&mut dyn Derived; 1] = [ids];
    done(v.erase_without(
        &s.turn,
        &reason(Some(s.event)),
        &TestSeal,
        &mut derived,
        without,
    ))
}

/// Erase a record with no key kept and no derived store.
fn erase<L: Ledger>(v: Vault<L>, record: &RecordId) -> (Vault<L>, Result<Erasure, VaultError>) {
    done(v.erase(record, &reason(None), &TestSeal, &mut []))
}

/// The derived store each test starts with: the turn, its prompt and an
/// unrelated prompt.
fn ids_of(s: &Scene) -> Ids {
    Ids::of(ROLE, &[&s.turn, &s.prompt, &s.other])
}

/// What an erasure of the scene's turn left that it should have removed.
fn turn_problems<L: Ledger>(rig: &Rig, v: &Vault<L>, s: &Scene, ids: &Ids) -> Vec<String> {
    problems(
        rig,
        v,
        &s.turn,
        &[s.event, s.witnessed],
        Some(s.event),
        &s.before,
        ids,
    )
}

/// Every blob that stays is live, opens to its words and verifies as a
/// hit; the log and, on disk, the store verify with no finding.
fn check_vault<L: Ledger>(rig: &Rig, v: &Vault<L>, kept: &[(RecordId, Vec<u8>)]) {
    for (record, words) in kept {
        let (state, bytes) = v.open_blob(record).unwrap();
        assert_eq!(state, BlobState::Live, "{record:?}");
        assert_eq!(bytes.unwrap().as_slice(), words.as_slice(), "{record:?}");
        assert_eq!(v.verify_hit(record).unwrap(), HitCheck::Verified);
    }
    let report = verify_log(v.log(), VerifyOptions::default()).unwrap();
    assert!(report.findings.is_empty(), "{:?}", report.findings);
    if v.log().wal().is_some() {
        let report = verify_store(&rig.dir().join(STORE), VerifyOptions::default()).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);
    }
}

/// Open the vault again as after a crash: a vault on disk dropped and
/// opened from its folder, one in memory reopened.
fn restart<L: Ledger>(rig: &Rig, halt: &Halt, v: Vault<L>) -> Vault<L> {
    if v.log().wal().is_none() {
        return v.reopen(&shipped).unwrap();
    }
    drop(v);
    let clock = Ticks::default();
    clock.now_from(1000);
    Vault::open(
        &rig.dir(),
        halt_seams(rig, halt, b"after"),
        Box::new(clock),
        &shipped,
    )
    .unwrap()
}

fn set<T: Ord + Clone>(items: &[&T]) -> BTreeSet<T> {
    items.iter().map(|&t| t.clone()).collect()
}

fn erases_and_lists_copies<L: Ledger>() {
    let rig = Rig::new();
    let (v, s) = scene::<L>(&rig);
    let mut ids = ids_of(&s);
    let epoch = v.log().epoch();
    let (v, result) = erase_turn(v, &s, &mut ids, None);
    let erasure = result.unwrap();
    assert_eq!(s.halt.take(), ErasureStep::ALL.to_vec());

    let t = &erasure.tombstone;
    // Its siblings, the records witness events join to it either way, its
    // same-hash copy and the turn a fold names with it; not the prompt a
    // turn's data names, nor that turn.
    assert_eq!(
        t.copies,
        set(&[&s.prompt, &s.sibling, &s.paste, &s.quote, &s.folded])
    );
    assert_eq!(t.record, s.turn);
    assert_eq!(t.by, PERSON);
    assert_eq!(t.generation, s.before.generation + 1);
    assert_eq!(t.kept, Some(s.event));
    assert_eq!(
        t.remains,
        set(&[
            &Remains::Checkpoints,
            &Remains::Copies,
            &Remains::Entry,
            &Remains::Events,
            &Remains::Exports,
            &Remains::IdemKey,
            &Remains::Object,
        ])
    );
    assert_eq!(t.removed, Removed::ALL.into_iter().collect());
    let receipt = erasure.receipt.unwrap();
    assert_eq!(receipt.seq, s.before.head + 1);
    assert_eq!(receipt.reference, t.seal().unwrap().0.as_str());
    // Its time is its batch's.
    assert_eq!(t.at[..19], receipt.received_at[..19]);
    assert!(t.at.as_str() > "2026-12-05");
    assert_eq!(v.log().head().unwrap().seq, s.before.head + 1);
    // Step 6: the writer was dropped and opened once.
    assert_eq!(v.log().epoch(), epoch + 1);

    let problems = turn_problems(&rig, &v, &s, &ids);
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(v.open_blob(&s.turn).unwrap().0, BlobState::Erased);
    assert_eq!(ids.ids, set(&[&s.prompt, &s.other]));
    check_vault(&rig, &v, &s.kept);
    // Every other record keeps its rows.
    let others = |v: &Vault<L>| {
        assert_eq!(v.holder(&idem(1, 0)), Some(s.prompt.clone()));
        assert_eq!(v.holder(&idem(3, 0)), Some(s.paste.clone()));
        assert!(v.witness_of(&s.paste).is_some());
    };
    others(&v);

    // The vault opened again from its folder holds the same.
    let v = restart(&rig, &s.halt, v);
    assert!(v.is_erased(&s.turn));
    assert_eq!(v.holder(&s.event), Some(s.turn.clone()));
    assert_eq!(v.holder(&s.witnessed), None);
    assert_eq!(v.witness_of(&s.turn), None);
    others(&v);
    check_vault(&rig, &v, &s.kept);
}

#[test]
fn an_erasure_removes_the_content_and_lists_the_copies_in_memory() {
    erases_and_lists_copies::<MemLog>();
}

#[test]
fn an_erasure_removes_the_content_and_lists_the_copies_on_disk() {
    erases_and_lists_copies::<SqliteLog>();
}

fn crash_on<L: Ledger>() {
    for (i, &step) in ErasureStep::ALL.iter().enumerate() {
        let rig = Rig::new();
        let (mut v, s) = scene::<L>(&rig);
        v.checkpoint(&signer()).unwrap();
        let anchor = v.anchor_file().unwrap();
        let before = lines(v.log());
        let mut ids = ids_of(&s);
        s.halt.at(step);
        let (v, result) = erase_turn(v, &s, &mut ids, None);
        assert_eq!(result.unwrap_err(), STOPPED, "{step:?}");
        assert_eq!(s.halt.take(), ErasureStep::ALL[..=i].to_vec(), "{step:?}");

        let interrupted = lines(v.log());
        let tombstoned = step == ErasureStep::Tombstoned;
        assert_eq!(&interrupted[..before.len()], before.as_slice());
        assert_eq!(interrupted.len(), before.len() + usize::from(tombstoned));
        let mut v = v;
        for _ in 0..2 {
            v = restart(&rig, &s.halt, v);
            check_vault(&rig, &v, &s.kept);
            assert_eq!(v.is_erased(&s.turn), tombstoned, "{step:?}");
            let state = if tombstoned {
                BlobState::Erased
            } else {
                BlobState::Missing
            };
            assert_eq!(v.open_blob(&s.turn).unwrap(), (state, None), "{step:?}");
            assert_eq!(lines(v.log()), interrupted, "{step:?}");
            assert_eq!(v.anchor_file().unwrap(), anchor, "{step:?}");
        }

        // Erasing again finishes the erasure, or is refused once it is
        // done.
        let (v, result) = erase_turn(v, &s, &mut ids, None);
        if tombstoned {
            assert_eq!(result.unwrap_err(), VaultError::AlreadyErased);
        } else {
            let t = result.unwrap().tombstone;
            // A same-hash copy is found while the map still holds the
            // turn's witness row: before the change of key (reading 53).
            let mut copies = set(&[&s.prompt, &s.sibling, &s.quote, &s.folded]);
            if step < ErasureStep::KeyChanged {
                copies.insert(s.paste.clone());
            }
            assert_eq!(t.copies, copies, "{step:?}");
            assert_eq!(t.kept, Some(s.event), "{step:?}");
        }
        let problems = turn_problems(&rig, &v, &s, &ids);
        assert!(problems.is_empty(), "{step:?}: {problems:?}");
        check_vault(&rig, &v, &s.kept);
        let v = restart(&rig, &s.halt, v);
        assert_eq!(v.holder(&s.event), Some(s.turn.clone()), "{step:?}");
        check_vault(&rig, &v, &s.kept);
    }
}

#[test]
fn a_crash_at_each_erasure_step_leaves_a_vault_that_verifies_in_memory() {
    crash_on::<MemLog>();
}

#[test]
fn a_crash_at_each_erasure_step_leaves_a_vault_that_verifies_on_disk() {
    crash_on::<SqliteLog>();
}

fn each_step_left_out<L: Ledger>() {
    let found = |step| match step {
        ErasureStep::DataKeyDeleted => "a data key remains",
        ErasureStep::NextWritten => "the key file did not change",
        ErasureStep::KeyChanged => "a next key file remains",
        ErasureStep::Removed => "the blob remains",
        ErasureStep::Resealed => "the map is not sealed under the new key",
        ErasureStep::LogReopened => "the writer was not opened again",
        ErasureStep::Tombstoned => "no tombstone",
    };
    for step in ErasureStep::ALL {
        let rig = Rig::new();
        let (v, s) = scene::<L>(&rig);
        let mut ids = ids_of(&s);
        let (v, result) = erase_turn(v, &s, &mut ids, Some(step));
        result.unwrap();
        let mut seen = ErasureStep::ALL.to_vec();
        seen.retain(|&st| {
            st != step && !(step == ErasureStep::NextWritten && st == ErasureStep::KeyChanged)
        });
        if step == ErasureStep::KeyChanged {
            seen.retain(|&st| st != ErasureStep::KeyChanged);
        }
        assert_eq!(s.halt.take(), seen, "{step:?}");
        let problems = turn_problems(&rig, &v, &s, &ids);
        assert!(
            problems.iter().any(|p| p == found(step)),
            "{step:?}: {problems:?}"
        );
    }
}

#[test]
fn leaving_out_any_erasure_step_fails_in_memory() {
    each_step_left_out::<MemLog>();
}

#[test]
fn leaving_out_any_erasure_step_fails_on_disk() {
    each_step_left_out::<SqliteLog>();
}

/// A delivery of one turn whose blob carries this key.
fn again<L: Ledger>(v: &mut Vault<L>, key: IdemKey, n: u64) -> Written {
    let batch = delivery(
        v,
        &[Part {
            prompt: false,
            n,
            key,
            words: WORDS,
        }],
    );
    v.write_capture(&batch).unwrap()
}

/// Receipts as a second delivery returns them.
fn duplicates(receipts: &[Receipt]) -> Vec<Receipt> {
    receipts
        .iter()
        .map(|r| Receipt {
            duplicate: true,
            ..r.clone()
        })
        .collect()
}

fn redelivery<L: Ledger>() {
    let rig = Rig::new();
    let (v, s) = scene::<L>(&rig);
    let mut ids = ids_of(&s);
    let (mut v, result) = erase_turn(v, &s, &mut ids, None);
    result.unwrap();
    let head = v.log().head().unwrap().seq;

    // A key built from the client's event id: the original receipts,
    // marked erased, and nothing written.
    let written = again(&mut v, s.event, 1001);
    assert_eq!(written, Written::Erased(duplicates(&s.receipts)));
    assert_eq!(v.log().head().unwrap().seq, head);
    assert_eq!(v.lookup(&[s.event]).unwrap(), Some(duplicates(&s.receipts)));

    // The same once the map is rebuilt from the log alone.
    std::fs::remove_file(rig.dir().join(IDEM_FILE)).unwrap();
    let mut v = restart(&rig, &s.halt, v);
    let written = again(&mut v, s.event, 1001);
    assert_eq!(written, Written::Erased(duplicates(&s.receipts)));
    assert_eq!(v.log().head().unwrap().seq, head);

    // A key built from the witness hash was dropped: a new record.
    let written = again(&mut v, s.witnessed, 1001);
    assert!(
        matches!(&written, Written::New(r) if r.len() == 1),
        "{written:?}"
    );
    assert_eq!(v.log().head().unwrap().seq, head + 1);
    check_vault(&rig, &v, &s.kept);
}

#[test]
fn a_redelivery_after_erasure_keeps_question_26s_default_in_memory() {
    redelivery::<MemLog>();
}

#[test]
fn a_redelivery_after_erasure_keeps_question_26s_default_on_disk() {
    redelivery::<SqliteLog>();
}

/// An erasure that must be refused, and its code.
struct Refused {
    record: RecordId,
    kept: Option<IdemKey>,
    stores: Vec<Ids>,
    by: String,
    want: VaultError,
}

#[test]
fn an_erasure_is_refused_before_its_first_step() {
    let rig = Rig::new();
    let (mut v, s) = scene::<MemLog>(&rig);
    let head = v.log().head().unwrap().seq;
    let witness = v
        .facts()
        .items()
        .iter()
        .find(|i| i.record.kind == pneuma_profile::Kind::Witness)
        .unwrap()
        .id
        .clone();
    let unknown = RecordId::parse(&format!("sha256:{}", "0".repeat(64))).unwrap();
    let role = |r: &str| Ids::of(r, &[]);
    let case = |record: &RecordId, kept, stores, by: &str, want| Refused {
        record: record.clone(),
        kept,
        stores,
        by: by.to_string(),
        want,
    };
    let agent = "agent:5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e";
    let mut cases = vec![
        case(&unknown, None, vec![], PERSON, VaultError::UnknownRecord),
        case(&witness, None, vec![], PERSON, VaultError::UnknownRecord),
        // The prompt's key, and a key nothing holds.
        case(
            &s.turn,
            Some(idem(1, 0)),
            vec![],
            PERSON,
            VaultError::WrongKey,
        ),
        case(
            &s.turn,
            Some(idem(9, 9)),
            vec![],
            PERSON,
            VaultError::WrongKey,
        ),
        // An actor that is not a person: the tombstone's profile refusal.
        case(&s.turn, None, vec![], agent, VaultError::Record),
        case(&s.turn, None, vec![], "human:5e", VaultError::Record),
    ];
    for bad in [
        "",
        "Exact",
        "ex act",
        "ex.act",
        "ex_act",
        "idem",
        "keys",
        "store",
        "blobs",
        "similarity",
        "exact-index",
        &"a".repeat(33),
    ] {
        cases.push(case(
            &s.turn,
            None,
            vec![role(bad)],
            PERSON,
            VaultError::BadRole,
        ));
    }
    let twice = vec![role("exact"), role("exact")];
    cases.push(case(&s.turn, None, twice, PERSON, VaultError::BadRole));
    for mut c in cases {
        let mut derived: Vec<&mut dyn Derived> =
            c.stores.iter_mut().map(|d| d as &mut dyn Derived).collect();
        let why = pneuma_vault::ErasureReason {
            by: c.by.clone(),
            kept: c.kept,
        };
        let (back, result) = done(v.erase(&c.record, &why, &TestSeal, &mut derived));
        v = back;
        assert_eq!(
            result.unwrap_err(),
            c.want,
            "{:?} {} {:?}",
            c.kept,
            c.by,
            c.record
        );
        assert_eq!(s.halt.take(), Vec::new());
    }
    // Nothing was changed.
    assert_eq!(v.log().head().unwrap().seq, head);
    assert_eq!(rig.keys().generation, s.before.generation);
    assert!(blob_folder(&rig.dir(), &s.turn).exists());

    // Roles at the edges are taken, and a second erasure is refused.
    let mut a = role(&"a".repeat(32));
    let mut b = role("0-9");
    let (v, result) = done(v.erase(
        &s.turn,
        &reason(Some(s.event)),
        &TestSeal,
        &mut [&mut a, &mut b],
    ));
    result.unwrap();
    let (_, result) = erase(v, &s.turn);
    assert_eq!(result.unwrap_err(), VaultError::AlreadyErased);
}

#[test]
fn a_kept_key_is_checked_against_the_map_once_the_blob_is_gone() {
    // After a crash at step 3 the start-up rebuilds the map, and the
    // turn's blob no longer opens: no key names the turn.
    let rig = Rig::new();
    let (v, s) = scene::<MemLog>(&rig);
    let mut ids = ids_of(&s);
    s.halt.at(ErasureStep::KeyChanged);
    let (v, _) = erase_turn(v, &s, &mut ids, None);
    let v = restart(&rig, &s.halt, v);
    assert_eq!(v.holder(&s.event), None);
    // A key that names another record is refused; one nothing names is
    // kept.
    let why = reason(Some(idem(1, 0)));
    let (v, result) = done(v.erase(&s.turn, &why, &TestSeal, &mut []));
    assert_eq!(result.unwrap_err(), VaultError::WrongKey);
    let (v, result) = done(v.erase(&s.turn, &reason(Some(s.event)), &TestSeal, &mut []));
    result.unwrap();
    assert_eq!(v.holder(&s.event), Some(s.turn.clone()));

    // After a crash at step 1 the map still names the turn by its keys,
    // and only those are kept.
    let rig = Rig::new();
    let (v, s) = scene::<MemLog>(&rig);
    s.halt.at(ErasureStep::DataKeyDeleted);
    let (v, _) = erase_turn(v, &s, &mut ids_of(&s), None);
    let v = restart(&rig, &s.halt, v);
    assert_eq!(v.open_blob(&s.turn).unwrap().0, BlobState::Missing);
    let (v, result) = done(v.erase(&s.turn, &reason(Some(idem(9, 9))), &TestSeal, &mut []));
    assert_eq!(result.unwrap_err(), VaultError::WrongKey);
    let (_, result) = done(v.erase(&s.turn, &reason(Some(s.witnessed)), &TestSeal, &mut []));
    assert_eq!(result.unwrap().tombstone.kept, Some(s.witnessed));
}

#[test]
fn each_tombstone_lists_what_names_its_record() {
    let rig = Rig::new();
    let (v, s) = scene::<MemLog>(&rig);
    let always = [Remains::Entry, Remains::Exports, Remains::Object];
    let remains =
        |more: &[Remains]| -> BTreeSet<Remains> { always.iter().chain(more).copied().collect() };
    // The paste: nothing names it, and its one copy is the turn, by its
    // keyed witness hash. Written after the checkpoint.
    let (v, result) = erase(v, &s.paste);
    let t = result.unwrap().tombstone;
    assert_eq!(t.copies, set(&[&s.turn]));
    assert_eq!(t.remains, remains(&[Remains::Copies]));
    assert_eq!(t.kept, None);
    // The prompt a turn's profile data names, which has no copy.
    let (v, result) = erase(v, &s.named);
    let t = result.unwrap().tombstone;
    assert_eq!(t.copies, BTreeSet::new());
    assert_eq!(t.remains, remains(&[Remains::Events]));
    // The quote, the subject of a witness event whose copy is the turn.
    let (v, result) = erase(v, &s.quote);
    let t = result.unwrap().tombstone;
    assert_eq!(t.copies, set(&[&s.turn]));
    assert_eq!(t.remains, remains(&[Remains::Copies, Remains::Events]));
    // The turn: the copies erased already are not listed.
    let (v, result) = erase(v, &s.turn);
    let t = result.unwrap().tombstone;
    assert_eq!(t.copies, set(&[&s.prompt, &s.sibling, &s.folded]));
    assert_eq!(
        t.remains,
        remains(&[Remains::Checkpoints, Remains::Copies, Remains::Events])
    );
    // The unrelated turn, whose data names the erased prompt, which is no
    // longer a copy, and whose blob carried no witness bytes of another.
    let (_, result) = erase(v, &s.unrelated);
    let t = result.unwrap().tombstone;
    assert_eq!(t.copies, BTreeSet::new());
    assert_eq!(t.remains, remains(&[]));
}

#[test]
fn an_attestation_of_the_record_is_listed_as_remaining() {
    let rig = Rig::new();
    let (v, s) = scene::<Edited<MemLog>>(&rig);
    let handle = v.log().handle();
    let line = signer()
        .sign(
            s.turn.as_str(),
            "author",
            &v.log().genesis().signer,
            "2026-12-05T00:00:00.000Z",
        )
        .unwrap();
    handle
        .log
        .borrow_mut()
        .as_mut()
        .unwrap()
        .attest(line.as_bytes())
        .unwrap();
    let v = v.reopen(&shipped).unwrap();
    let (_, result) = erase(v, &s.turn);
    assert!(result
        .unwrap()
        .tombstone
        .remains
        .contains(&Remains::Attestations));
}

#[test]
fn a_data_key_another_record_folder_holds_stays() {
    let rig = Rig::new();
    let (v, s) = scene::<MemLog>(&rig);
    let dir = rig.dir();
    let blob = s.before.blobs[0];
    // A copy of the turn's blob in the paste's folder, and a file named as
    // a record folder, which is not a folder.
    let from = blob_folder(&dir, &s.turn).join(blob.to_hex());
    std::fs::copy(&from, blob_folder(&dir, &s.paste).join(blob.to_hex())).unwrap();
    std::fs::write(dir.join(BLOBS).join("ab".repeat(32)), b"").unwrap();
    let (_, result) = erase(v, &s.turn);
    result.unwrap();
    assert!(rig.keys().data.contains_key(&blob));
    assert!(!blob_folder(&dir, &s.turn).exists());
}

#[test]
fn a_foreign_file_in_the_store_stops_the_erasure_before_the_writer_is_dropped() {
    let rig = Rig::new();
    let (v, s) = scene::<MemLog>(&rig);
    std::fs::write(rig.dir().join(STORE).join("stray"), b"").unwrap();
    let epoch = v.log().epoch();
    let (v, result) = erase(v, &s.turn);
    assert_eq!(result.unwrap_err(), VaultError::ForeignFile);
    assert_eq!(v.log().epoch(), epoch);
    assert!(!v.is_erased(&s.turn));
}

#[test]
fn a_record_folder_that_is_not_a_folder_stops_the_erasure_before_its_first_step() {
    let rig = Rig::new();
    let (v, s) = scene::<MemLog>(&rig);
    let folder = blob_folder(&rig.dir(), &s.turn);
    std::fs::remove_dir_all(&folder).unwrap();
    std::fs::write(&folder, b"").unwrap();
    let (_, result) = erase(v, &s.turn);
    assert!(matches!(result, Err(VaultError::Io(_))), "{result:?}");
    assert_eq!(s.halt.take(), Vec::new());
    assert_eq!(rig.keys().generation, s.before.generation);
    assert!(rig.keys().data.contains_key(&s.before.blobs[0]));
}

#[cfg(unix)]
#[test]
fn a_blob_folder_the_system_will_not_remove_stops_the_erasure_at_step_4() {
    use std::os::unix::fs::PermissionsExt;
    let rig = Rig::new();
    let (v, s) = scene::<MemLog>(&rig);
    let blobs = rig.dir().join(BLOBS);
    let mode = |m: u32| std::fs::set_permissions(&blobs, std::fs::Permissions::from_mode(m));
    mode(0o555).unwrap();
    let held = std::fs::write(blobs.join("probe"), b"").is_err();
    let (_, result) = erase(v, &s.turn);
    mode(0o755).unwrap();
    if held {
        assert_eq!(
            result.unwrap_err(),
            VaultError::Io(std::io::ErrorKind::PermissionDenied)
        );
        assert_eq!(
            s.halt.take(),
            vec![
                ErasureStep::DataKeyDeleted,
                ErasureStep::NextWritten,
                ErasureStep::KeyChanged
            ]
        );
    }
}
