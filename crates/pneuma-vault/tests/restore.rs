//! Erasure across a restore (contract section 17, E08-T07): a backup made
//! before an erasure, restored from the recovery secret and opened with
//! the newest anchor file, has the erasure re-applied from the file's
//! tombstone before anything is read, and the canary search finds nothing
//! it should not; opened with no anchor file, or one that cannot show what
//! the log lacks, the vault reads and says its restore cannot be checked.
//! On `SqliteLog`, since a restored vault opens from its folder; the
//! canary and anchor tests run on both logs.

// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

mod common;

use std::path::Path;

use common::canary::{
    canary, derived, log_lines, needles, search, unlisted, Canary, ANCHOR, CANARY,
};
use common::erasure::{halt_seams, reason, Halt, Ids, PERSON, ROLE};
use common::writes::*;
use pneuma_log::VerifyOptions;
use pneuma_profile::{check_profile, Content, Data, Kind, Record, RecordId};
use pneuma_store::{verify_store, LogRead, SqliteLog};
use pneuma_vault::{
    open_snapshot, restore, ActsAgain, AnchorFile, AnchorMismatch, AnchorVerdict, BlobState,
    Derived, ErasureReason, ErasureStep, HitCheck, KeyStore, Reapplied, RestoreCheck, Tombstone,
    Unchecked, Vault, VaultError, X25519Seal, STORE,
};

type V = Vault<SqliteLog>;

/// Copy a folder and everything in it.
fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).unwrap();
        }
    }
}

/// A clock whose next reading is `secs` past `T0`.
fn clock_from(secs: i64) -> Box<Ticks> {
    let clock = Ticks::default();
    clock.now_from(secs);
    Box::new(clock)
}

/// The machine is lost: the vault folder is replaced by the backup and
/// the key store is empty; the recovery secret alone puts the backup's
/// key-encryption key back.
fn restore_backup(rig: &Rig, backup: &Path) {
    for dir in [rig.dir(), rig.kek()] {
        if dir.exists() {
            std::fs::remove_dir_all(dir).unwrap();
        }
    }
    copy_dir(backup, &rig.dir());
    let mut store = rig.store();
    restore(&rig.dir(), &recovery_secret(), &mut store).unwrap();
}

/// Open the vault with an anchor file, through a halt, with the derived
/// store given.
fn open_anchored(
    rig: &Rig,
    halt: &Halt,
    anchor: &AnchorFile,
    secs: i64,
    ids: &mut Ids,
) -> Result<V, VaultError> {
    let mut stores: [&mut dyn Derived; 1] = [ids];
    Vault::open_with_anchor_file(
        &rig.dir(),
        halt_seams(rig, halt, b"restored"),
        clock_from(secs),
        &shipped,
        anchor,
        &X25519Seal,
        &mut stores,
    )
}

/// Open the vault with no anchor file.
fn open_plain(rig: &Rig, secs: i64) -> V {
    Vault::open(&rig.dir(), rig.seams(b"plain"), clock_from(secs), &shipped).unwrap()
}

/// The records of the log, each with its seq.
fn records(log: &dyn LogRead) -> Vec<(u64, RecordId, Record)> {
    let mut out = Vec::new();
    for (seq, line) in lines(log) {
        let Ok(parsed) = pneuma_log::parse_line(line.as_bytes()) else {
            continue;
        };
        let pneuma_log::Body::Object(value) = &parsed.body else {
            continue;
        };
        if let (Ok(record), Some(id)) = (
            check_profile(value),
            RecordId::parse(&parsed.entry.reference),
        ) {
            out.push((seq, id, record));
        }
    }
    out
}

/// The log's records of a kind.
fn of_kind(log: &dyn LogRead, kind: Kind) -> Vec<(u64, RecordId, Record)> {
    records(log)
        .into_iter()
        .filter(|(_, _, r)| r.kind == kind)
        .collect()
}

/// An inline field of a record, as text.
fn inline(r: &Record, field: &str) -> String {
    let Content::Inline(data) = &r.content else {
        panic!("{r:?}");
    };
    data.get(field).and_then(Data::as_text).unwrap().to_string()
}

/// The canary vault, a backup of its folder made with the vault closed,
/// then the capture erased with its derived store, a checkpoint, and the
/// anchor file written at the rig's `anchor`. The vault is closed.
struct Scene {
    canary: Canary,
    backup: tempfile::TempDir,
    erased: Tombstone,
    tombstone: RecordId,
    /// The anchor file written after the erasure.
    after: AnchorFile,
    /// The anchor file of the canary's own checkpoint, before the erasure.
    before: AnchorFile,
}

fn scene(rig: &Rig) -> Scene {
    let (v, c) = canary::<SqliteLog>(rig);
    let before = v.anchor_file().unwrap();
    drop(v);
    let backup = tempfile::tempdir().unwrap();
    copy_dir(&rig.dir(), backup.path());
    let v = open_plain(rig, 1000);
    let mut ids = derived(&c);
    let mut stores: [&mut dyn Derived; 1] = [&mut ids];
    let e = v.erase(&c.turn, &reason(Some(c.event)), &X25519Seal, &mut stores);
    let mut v = e.vault.unwrap();
    let erasure = e.result.unwrap();
    v.checkpoint(&signer()).unwrap();
    let anchor = v.write_anchor_file(&rig.root.path().join(ANCHOR)).unwrap();
    let tombstone = RecordId::parse(&erasure.receipt.unwrap().reference).unwrap();
    drop(v);
    Scene {
        canary: c,
        backup,
        erased: erasure.tombstone,
        tombstone,
        after: anchor,
        before,
    }
}

#[test]
fn the_anchor_file_lists_each_erasure_tombstone_by_seq_and_id() {
    let rig = Rig::new();
    let s = scene(&rig);
    let listed = s.after.tombstones.as_ref().unwrap();
    assert_eq!(listed.len(), 1);
    let t = &listed[0];
    assert_eq!(t.id, s.tombstone.as_str());
    assert_eq!(t.erases().as_ref(), Some(&s.canary.turn));
    assert_eq!(t.record().unwrap(), s.erased.to_record());
    assert!(t.seq <= s.after.size);
    assert_eq!(s.before.tombstones, Some(Vec::new()));
    // The file alone shows the tombstone is in the anchored log: an edit
    // of its object, entry, seq or proof and the file no longer holds.
    assert!(s.after.signed_by().is_some());
    let edit = |f: &dyn Fn(&mut pneuma_vault::AnchorTombstone)| {
        let mut file = s.after.clone();
        f(&mut file.tombstones.as_mut().unwrap()[0]);
        file.signed_by()
    };
    assert_eq!(edit(&|t| t.seq -= 1), None);
    assert_eq!(edit(&|t| t.proof.reverse()), None);
    assert_eq!(edit(&|t| t.proof.clear()), None);
    assert_eq!(
        edit(&|t| t.object = t.object.replace("\"entry\"", "\"Entry\"")),
        None
    );
    assert_eq!(
        edit(&|t| t.entry = t.entry.replace("\"object\"", "\"attestation\"")),
        None
    );
    // Leaving the tombstone out is not seen offline (reading 73): a file
    // that lists none still holds; the log shows it is not complete.
    let mut unlisted = s.after.clone();
    unlisted.tombstones = Some(Vec::new());
    assert!(unlisted.signed_by().is_some());
}

#[test]
fn an_erasure_undone_by_a_restore_is_reapplied_before_any_read() {
    let rig = Rig::new();
    let s = scene(&rig);
    let c = &s.canary;
    restore_backup(&rig, s.backup.path());

    // The restored log lacks the tombstone: the capture is back.
    let plain = open_plain(&rig, 2000);
    assert_eq!(plain.open_blob(&c.turn).unwrap().0, BlobState::Live);
    let backup_head = head(plain.log());
    assert!(backup_head < s.after.size);
    let backup_log = log_lines(plain.log());
    drop(plain);
    restore_backup(&rig, s.backup.path());
    // The search finds what the restore brought back: the data key's wrap
    // in the key file, and the backup's key-encryption key in the store.
    let hits = search(&rig, &needles(c), &c.turn, &backup_log);
    for want in ["wrapped data key", "previous key-encryption key"] {
        assert!(
            hits.iter().any(|h| h.forbidden && h.needle == want),
            "{want}"
        );
    }

    let halt = Halt::default();
    let mut ids = derived(c);
    rig.syncs.take();
    let v = open_anchored(&rig, &halt, &s.after, 3000, &mut ids).unwrap();
    assert_eq!(halt.take(), ErasureStep::ALL);

    // One `erasure-reapplied` event per listed tombstone, in the batch of
    // the tombstone written again byte for byte.
    let listed = &s.after.tombstones.as_ref().unwrap()[0];
    let tombstones = of_kind(v.log(), Kind::Erasure);
    let events = of_kind(v.log(), Kind::ErasureReapplied);
    assert_eq!(tombstones.len(), 1);
    assert_eq!(events.len(), 1);
    let (t_seq, t_id, _) = &tombstones[0];
    let (e_seq, e_id, event) = &events[0];
    assert_eq!(t_id, &s.tombstone);
    assert_eq!(
        v.log().object(t_id.as_str()).unwrap().unwrap().bytes,
        listed.object
    );
    assert_eq!((*t_seq, *e_seq), (backup_head + 1, backup_head + 2));
    assert_eq!(
        received(v.log())[*t_seq as usize - 1].1,
        received(v.log())[*e_seq as usize - 1].1
    );
    assert_eq!(event.subject.key, s.tombstone.as_str());
    assert_eq!(inline(event, "seq"), listed.seq.to_string());
    assert_eq!(inline(event, "size"), s.after.size.to_string());
    assert_eq!(
        v.restore_check(),
        &RestoreCheck::Behind {
            verdict: AnchorVerdict::Mismatch(AnchorMismatch::Size),
            reapplied: vec![Reapplied {
                tombstone: s.tombstone.clone(),
                record: c.turn.clone(),
                anchored: listed.seq,
                seq: *t_seq,
                event: e_id.clone(),
            }],
            acts: ActsAgain::Written(Vec::new()),
        }
    );
    // The batch was synced before the vault was given back: the log's
    // write-ahead log, with the event in it, is the last sync but the
    // map's and the derived store's files.
    let syncs = rig.syncs.take();
    assert!(syncs.contains(&Synced::Wal(*e_seq)), "{syncs:?}");
    assert!(!syncs
        .iter()
        .any(|s| matches!(s, Synced::Wal(seq) if *seq < *e_seq && *seq > backup_head)));

    // Read after: the capture is erased, its key kept as an erased row,
    // the paste opens to the canary text, and the derived store was
    // dropped from and sealed again under the new snapshot key.
    assert!(v.is_erased(&c.turn));
    assert_eq!(v.open_blob(&c.turn).unwrap(), (BlobState::Erased, None));
    assert_eq!(v.holder(&c.event), Some(c.turn.clone()));
    let (state, bytes) = v.open_blob(&c.paste).unwrap();
    assert_eq!(state, BlobState::Live);
    assert_eq!(bytes.unwrap().as_slice(), CANARY.as_bytes());
    assert_eq!(v.verify_hit(&c.paste).unwrap(), HitCheck::Verified);
    let file = std::fs::read(rig.dir().join(ROLE)).unwrap();
    let (_, body) = open_snapshot(&file, ROLE, &rig.keys().snapshot).unwrap();
    assert!(!String::from_utf8(body).unwrap().contains(c.turn.as_str()));
    assert!(!ids.ids.contains(&c.turn));

    // No file under the test's folder holds the canary text, the salt,
    // the data key, its wrap or the backup's key-encryption key; every
    // hit of the record id lies in a class the tombstone lists. The
    // backup itself lies outside, as the person's copy does.
    // Windows holds a mandatory byte-range lock on the writer lease.
    // The closed-vault scan below covers its files on every platform.
    if cfg!(not(windows)) {
        let hits = search(&rig, &needles(c), &c.turn, &log_lines(v.log()));
        assert!(hits.iter().all(|h| !h.forbidden), "{hits:#?}");
        let left = unlisted(&hits, &s.erased.remains);
        assert!(left.is_empty(), "{left:#?}");
    }
    assert_eq!(
        KeyStore::generations(&rig.store()).unwrap(),
        vec![c.secrets.generation + 1]
    );
    let report = verify_store(&rig.dir().join(STORE), VerifyOptions::default()).unwrap();
    assert!(report.findings.is_empty(), "{:?}", report.findings);

    // Closed and opened again, the canary search still finds nothing, and
    // the same file, which the log now holds every tombstone of and is as
    // long as, still does not match it: the notice stays, and nothing is
    // re-applied.
    let log = log_lines(v.log());
    drop(v);
    let hits = search(&rig, &needles(c), &c.turn, &log);
    assert!(hits.iter().all(|h| !h.forbidden), "{hits:#?}");
    assert!(unlisted(&hits, &s.erased.remains).is_empty());
    let mut ids = derived(c);
    let v = open_anchored(&rig, &halt, &s.after, 4000, &mut ids).unwrap();
    assert_eq!(halt.take(), []);
    assert_eq!(
        v.restore_check(),
        &RestoreCheck::Checked(AnchorVerdict::Mismatch(AnchorMismatch::Size))
    );
    assert_eq!(of_kind(v.log(), Kind::ErasureReapplied).len(), 1);
}

#[test]
fn a_restore_opened_without_an_anchor_file_reads_and_says_it_cannot_be_checked() {
    let rig = Rig::new();
    let s = scene(&rig);
    let c = &s.canary;
    restore_backup(&rig, s.backup.path());
    let v = open_plain(&rig, 2000);
    assert_eq!(
        v.restore_check(),
        &RestoreCheck::Unchecked(Unchecked::NoAnchor)
    );
    assert!(!v.restore_check().checked());
    // It reads: the restore undid the erasure, and nothing here can tell.
    let (state, bytes) = v.open_blob(&c.turn).unwrap();
    assert_eq!(state, BlobState::Live);
    assert_eq!(bytes.unwrap().as_slice(), CANARY.as_bytes());
    assert_eq!(v.verify_hit(&c.turn).unwrap(), HitCheck::Verified);
    assert!(of_kind(v.log(), Kind::Erasure).is_empty());
    drop(v);

    // An anchor file older than the erasure holds against the restored
    // log, which it covers: checked, and it shows nothing undone.
    let halt = Halt::default();
    let mut ids = derived(c);
    let v = open_anchored(&rig, &halt, &s.before, 3000, &mut ids).unwrap();
    assert!(matches!(
        v.restore_check(),
        RestoreCheck::Checked(AnchorVerdict::Equal | AnchorVerdict::Grown(_))
    ));
    assert_eq!(v.open_blob(&c.turn).unwrap().0, BlobState::Live);
}

#[test]
fn an_anchor_file_older_than_the_last_erasure_or_of_the_first_format_says_unchecked() {
    let rig = Rig::new();
    let s = scene(&rig);
    let c = &s.canary;
    let halt = Halt::default();
    let mut ids = derived(c);

    // The vault itself, never restored: its last tombstone lies past the
    // older file's size, which holds against the log.
    let v = open_anchored(&rig, &halt, &s.before, 2000, &mut ids).unwrap();
    let erasure = of_kind(v.log(), Kind::Erasure)[0].0;
    assert!(erasure > s.before.size);
    let RestoreCheck::Unchecked(Unchecked::Older {
        verdict,
        erasure: at,
    }) = v.restore_check()
    else {
        panic!("{:?}", v.restore_check());
    };
    assert!(verdict.holds());
    assert_eq!(*at, erasure);
    drop(v);

    // The newest file: checked, it holds.
    let v = open_anchored(&rig, &halt, &s.after, 3000, &mut ids).unwrap();
    assert!(matches!(
        v.restore_check(),
        RestoreCheck::Checked(AnchorVerdict::Equal | AnchorVerdict::Grown(_))
    ));
    assert!(v.restore_check().checked());
    drop(v);

    // A `pneuma-anchor/0` file lists no tombstones: unlisted, with its
    // verdict, on the vault and on the restored log alike.
    let old = AnchorFile {
        tombstones: None,
        acts: None,
        ..s.after.clone()
    };
    assert!(String::from_utf8(old.to_bytes())
        .unwrap()
        .contains("pneuma-anchor/0"));
    let v = open_anchored(&rig, &halt, &old, 4000, &mut ids).unwrap();
    assert!(matches!(
        v.restore_check(),
        RestoreCheck::Unchecked(Unchecked::Unlisted(
            AnchorVerdict::Equal | AnchorVerdict::Grown(_)
        ))
    ));
    drop(v);
    restore_backup(&rig, s.backup.path());
    let v = open_anchored(&rig, &halt, &old, 5000, &mut ids).unwrap();
    assert_eq!(
        v.restore_check(),
        &RestoreCheck::Unchecked(Unchecked::Unlisted(AnchorVerdict::Mismatch(
            AnchorMismatch::Size
        )))
    );
    assert_eq!(v.open_blob(&c.turn).unwrap().0, BlobState::Live);
    assert_eq!(halt.take(), []);
}

#[test]
fn a_foreign_or_edited_anchor_file_is_not_used() {
    let rig = Rig::new();
    let s = scene(&rig);
    let halt = Halt::default();
    let mut ids = derived(&s.canary);
    restore_backup(&rig, s.backup.path());

    // Another vault's file.
    let other = Rig::new();
    let mut w = Vault::<SqliteLog>::init(
        &other.dir(),
        other.seams(b"other"),
        Box::new(Ticks::default()),
        "other-vault",
        &store_seed(),
        RECOVERY,
        &shipped,
    )
    .unwrap();
    let batch = capture(&mut w, 1);
    w.write_capture(&batch).unwrap();
    w.checkpoint(&signer()).unwrap();
    let foreign = w.anchor_file().unwrap();
    drop(w);
    let v = open_anchored(&rig, &halt, &foreign, 2000, &mut ids).unwrap();
    assert_eq!(
        v.restore_check(),
        &RestoreCheck::Unchecked(Unchecked::Foreign(AnchorMismatch::LogId))
    );
    drop(v);

    // This vault's file with its tombstone's object edited: the
    // signature check fails, so its tombstone is not re-applied.
    let mut edited = s.after.clone();
    let t = &mut edited.tombstones.as_mut().unwrap()[0];
    t.object = t.object.replace("\"idem-key\"", "\"idem-keys\"");
    let v = open_anchored(&rig, &halt, &edited, 3000, &mut ids).unwrap();
    assert_eq!(
        v.restore_check(),
        &RestoreCheck::Unchecked(Unchecked::Foreign(AnchorMismatch::Signature))
    );
    assert_eq!(v.open_blob(&s.canary.turn).unwrap().0, BlobState::Live);
    assert_eq!(halt.take(), []);

    // A derived store's role is checked before anything is opened.
    drop(v);
    let mut bad = Ids::of("keys", &[]);
    assert_eq!(
        open_anchored(&rig, &halt, &s.after, 4000, &mut bad).err(),
        Some(VaultError::BadRole)
    );
}

#[test]
fn a_reapplication_stopped_at_each_step_finishes_when_opened_again_with_the_anchor_file() {
    for step in ErasureStep::ALL {
        let rig = Rig::new();
        let s = scene(&rig);
        let c = &s.canary;
        restore_backup(&rig, s.backup.path());
        let halt = Halt::default();
        halt.at(step);
        let mut ids = derived(c);
        // Stopped: no vault is given back, so nothing can be read.
        assert!(
            open_anchored(&rig, &halt, &s.after, 2000, &mut ids).is_err(),
            "{step:?}"
        );
        let seen = halt.take();
        assert_eq!(seen.last(), Some(&step), "{step:?}");

        let v = open_anchored(&rig, &halt, &s.after, 3000, &mut ids).unwrap();
        let again = halt.take();
        match step {
            ErasureStep::Tombstoned => {
                assert_eq!(again, [], "{step:?}");
                assert_eq!(
                    v.restore_check(),
                    &RestoreCheck::Checked(AnchorVerdict::Mismatch(AnchorMismatch::Size))
                );
            }
            _ => {
                assert_eq!(again, ErasureStep::ALL, "{step:?}");
                assert!(
                    matches!(v.restore_check(), RestoreCheck::Behind { reapplied, .. } if reapplied.len() == 1)
                );
            }
        }
        assert_eq!(of_kind(v.log(), Kind::Erasure).len(), 1, "{step:?}");
        assert_eq!(
            of_kind(v.log(), Kind::ErasureReapplied).len(),
            1,
            "{step:?}"
        );
        assert_eq!(v.open_blob(&c.turn).unwrap(), (BlobState::Erased, None));
        let interrupted = log_lines(v.log());
        let anchor = v.anchor_file().unwrap();
        let verdict = v.check_anchor_file(&s.after);
        let generation = v.generation();
        drop(v);

        let v = open_anchored(&rig, &halt, &s.after, 4000, &mut ids).unwrap();
        assert!(halt.take().is_empty(), "{step:?}");
        assert_eq!(v.generation(), generation, "{step:?}");
        assert_eq!(v.open_blob(&c.turn).unwrap(), (BlobState::Erased, None));
        for record in [&c.prompt, &c.paste] {
            assert_eq!(v.open_blob(record).unwrap().0, BlobState::Live, "{step:?}");
            assert_eq!(
                v.verify_hit(record).unwrap(),
                HitCheck::Verified,
                "{step:?}"
            );
        }
        assert_eq!(log_lines(v.log()), interrupted, "{step:?}");
        assert_eq!(v.anchor_file().unwrap(), anchor, "{step:?}");
        assert_eq!(v.check_anchor_file(&s.after), verdict, "{step:?}");
        if cfg!(windows) {
            drop(v);
        }
        let hits = search(&rig, &needles(c), &c.turn, &interrupted);
        assert!(hits.iter().all(|h| !h.forbidden), "{step:?}: {hits:#?}");
        assert!(unlisted(&hits, &s.erased.remains).is_empty(), "{step:?}");
        let report = verify_store(&rig.dir().join(STORE), VerifyOptions::default()).unwrap();
        assert!(
            report.findings.is_empty(),
            "{step:?}: {:?}",
            report.findings
        );
    }
}

#[test]
fn only_erasures_whose_record_the_restored_log_holds_are_reapplied_in_seq_order() {
    let rig = Rig::new();
    let mut v = rig.init::<SqliteLog>(Ticks::default());
    let mut batches = Vec::new();
    for n in 1..=2 {
        let batch = capture(&mut v, n);
        v.write_capture(&batch).unwrap();
        batches.push(batch);
    }
    drop(v);
    let backup = tempfile::tempdir().unwrap();
    copy_dir(&rig.dir(), backup.path());
    let mut v = open_plain(&rig, 1000);
    let third = capture(&mut v, 3);
    v.write_capture(&third).unwrap();
    batches.push(third);
    let blob = |n: usize, i: usize| batches[n].blobs[i].0.clone();
    // Capture 2's prompt, then capture 3's turn, then capture 1's turn.
    let why = ErasureReason {
        by: common::erasure::PERSON.into(),
        kept: None,
    };
    let mut tombstones = Vec::new();
    for record in [blob(1, 0), blob(2, 1), blob(0, 1)] {
        let e = v.erase(&record, &why, &X25519Seal, &mut []);
        let id = e.result.unwrap().receipt.unwrap().reference;
        tombstones.push(RecordId::parse(&id).unwrap());
        v = e.vault.unwrap();
    }
    v.checkpoint(&signer()).unwrap();
    let anchor = v.anchor_file().unwrap();
    let listed: Vec<String> = anchor
        .tombstones
        .as_ref()
        .unwrap()
        .iter()
        .map(|t| t.id.clone())
        .collect();
    assert_eq!(
        listed,
        tombstones
            .iter()
            .map(|t| t.as_str().to_string())
            .collect::<Vec<_>>()
    );
    drop(v);

    restore_backup(&rig, backup.path());
    let halt = Halt::default();
    let mut ids = Ids::of(ROLE, &[]);
    let v = open_anchored(&rig, &halt, &anchor, 2000, &mut ids).unwrap();
    let RestoreCheck::Behind {
        verdict, reapplied, ..
    } = v.restore_check()
    else {
        panic!("{:?}", v.restore_check());
    };
    assert!(!verdict.holds());
    // Capture 3's turn is not in the restored log: nothing to remove, so
    // its tombstone is not written.
    let done: Vec<(&RecordId, &RecordId)> = reapplied
        .iter()
        .map(|r| (&r.tombstone, &r.record))
        .collect();
    assert_eq!(
        done,
        [(&tombstones[0], &blob(1, 0)), (&tombstones[2], &blob(0, 1))]
    );
    assert!(reapplied[0].anchored < reapplied[1].anchored);
    assert!(reapplied[0].seq < reapplied[1].seq);
    assert_eq!(halt.take().len(), 2 * ErasureStep::ALL.len());
    assert_eq!(of_kind(v.log(), Kind::ErasureReapplied).len(), 2);
    for record in [blob(1, 0), blob(0, 1)] {
        assert_eq!(v.open_blob(&record).unwrap().0, BlobState::Erased);
    }
    assert_eq!(v.open_blob(&blob(0, 0)).unwrap().0, BlobState::Live);
    assert_eq!(v.open_blob(&blob(1, 1)).unwrap().0, BlobState::Live);
    // Two changes of generation from the backup's.
    assert_eq!(v.generation(), 3);
}

#[test]
fn a_restored_log_holding_every_listed_tombstone_is_behind_only_while_it_ends_before_the_file_s_size(
) {
    let rig = Rig::new();
    let mut v = rig.init::<SqliteLog>(Ticks::default());
    let batch = capture(&mut v, 1);
    v.write_capture(&batch).unwrap();
    let why = ErasureReason {
        by: common::erasure::PERSON.into(),
        kept: None,
    };
    let e = v.erase(&batch.blobs[0].0, &why, &X25519Seal, &mut []);
    e.result.unwrap();
    let v = e.vault.unwrap();
    let head = v.log().head().unwrap().seq;
    drop(v);
    let backup = tempfile::tempdir().unwrap();
    copy_dir(&rig.dir(), backup.path());
    let mut v = open_plain(&rig, 1000);
    v.checkpoint(&signer()).unwrap();
    // The file covers the backup's log exactly, its one tombstone held.
    let at = v.anchor_file().unwrap();
    assert_eq!(at.size, head);
    assert_eq!(at.tombstones.as_ref().unwrap().len(), 1);
    let more = capture(&mut v, 2);
    v.write_capture(&more).unwrap();
    v.checkpoint(&signer()).unwrap();
    let later = v.anchor_file().unwrap();
    assert!(later.size > head);
    let ids = |a: &AnchorFile| -> Vec<(u64, String)> {
        a.tombstones
            .iter()
            .flatten()
            .map(|t| (t.seq, t.id.clone()))
            .collect()
    };
    assert_eq!(ids(&later), ids(&at));
    drop(v);

    // Ending at the file's size: checked, with no checkpoint to match.
    restore_backup(&rig, backup.path());
    let halt = Halt::default();
    let mut ids = Ids::of(ROLE, &[]);
    let v = open_anchored(&rig, &halt, &at, 2000, &mut ids).unwrap();
    assert_eq!(
        v.restore_check(),
        &RestoreCheck::Checked(AnchorVerdict::Mismatch(AnchorMismatch::Size))
    );
    assert!(halt.take().is_empty());
    drop(v);

    // Ending before it: behind, with nothing to re-apply.
    restore_backup(&rig, backup.path());
    let v = open_anchored(&rig, &halt, &later, 2000, &mut ids).unwrap();
    let RestoreCheck::Behind {
        verdict, reapplied, ..
    } = v.restore_check()
    else {
        panic!("{:?}", v.restore_check());
    };
    assert!(!verdict.holds());
    assert!(reapplied.is_empty());
    assert!(halt.take().is_empty());
    assert!(of_kind(v.log(), Kind::ErasureReapplied).is_empty());
    assert_eq!(v.open_blob(&batch.blobs[1].0).unwrap().0, BlobState::Live);
}

/// The person's withdrawal or restore of `record`, at `secs` past the
/// canary's clock.
fn act(record: &RecordId, name: &str, secs: u64) -> Record {
    Record {
        kind: Kind::Act,
        subject: pneuma_profile::Subject {
            kind: pneuma_profile::SubjectType::Record,
            key: record.as_str().to_string(),
        },
        actor: pneuma_profile::Actor::Human { id: PERSON.into() },
        at: format!("2026-12-15T10:00:{secs:02}.000Z"),
        prev: Vec::new(),
        content: Content::Inline(Data::map([
            ("act", Data::text(name)),
            ("with", Data::set(Vec::<Data>::new())),
        ])),
        data: Data::map(Vec::<(String, Data)>::new()),
    }
}

#[test]
fn a_restore_writes_again_each_withdrawal_and_restore_the_anchor_file_lists() {
    let rig = Rig::new();
    let (v, c) = canary::<SqliteLog>(&rig);
    drop(v);
    let backup = tempfile::tempdir().unwrap();
    copy_dir(&rig.dir(), backup.path());

    // After the backup, the person withdraws the paste, withdraws and
    // restores the prompt, and withdraws the capture, which is then
    // erased; then a checkpoint and the anchor file.
    let mut v = open_plain(&rig, 1000);
    let acts = [
        act(&c.paste, "withdraw", 1),
        act(&c.prompt, "withdraw", 2),
        act(&c.prompt, "restore", 3),
        act(&c.turn, "withdraw", 4),
    ];
    let mut ids = Vec::new();
    for a in &acts {
        let receipt = &v.append_events(std::slice::from_ref(a)).unwrap()[0];
        ids.push(RecordId::parse(&receipt.reference).unwrap());
    }
    let mut d = derived(&c);
    let mut stores: [&mut dyn Derived; 1] = [&mut d];
    let e = v.erase(&c.turn, &reason(Some(c.event)), &X25519Seal, &mut stores);
    let mut v = e.vault.unwrap();
    e.result.unwrap();
    v.checkpoint(&signer()).unwrap();
    let anchor = v.write_anchor_file(&rig.root.path().join(ANCHOR)).unwrap();
    drop(v);

    // The file lists the four acts, by seq and id, in a `pneuma-anchor/2`
    // file that reads back as itself.
    let listed = anchor.acts.clone().unwrap();
    assert_eq!(
        listed.iter().map(|a| a.id.clone()).collect::<Vec<_>>(),
        ids.iter()
            .map(|id| id.as_str().to_string())
            .collect::<Vec<_>>()
    );
    assert!(listed.windows(2).all(|w| w[0].seq < w[1].seq));
    let bytes = anchor.to_bytes();
    assert!(String::from_utf8(bytes.clone())
        .unwrap()
        .starts_with("{\"acts\":["));
    assert_eq!(AnchorFile::parse(&bytes).unwrap(), anchor);

    // Restored and opened with the file: the erasure is re-applied, then
    // the paste's withdrawal and the prompt's withdrawal and restore are
    // written again byte for byte, in their order, as one batch; the
    // capture's withdrawal is not, as its record is erased.
    restore_backup(&rig, backup.path());
    let halt = Halt::default();
    let mut d = derived(&c);
    let v = open_anchored(&rig, &halt, &anchor, 2000, &mut d).unwrap();
    let RestoreCheck::Behind {
        reapplied,
        acts: ActsAgain::Written(again),
        ..
    } = v.restore_check()
    else {
        panic!("{:?}", v.restore_check());
    };
    assert_eq!(reapplied.len(), 1);
    assert_eq!(again, &ids[..3]);
    let written = of_kind(v.log(), Kind::Act);
    assert_eq!(
        written
            .iter()
            .map(|(_, id, _)| id.clone())
            .collect::<Vec<_>>(),
        ids[..3]
    );
    for (seq, id, _) in &written {
        let line = listed.iter().find(|a| a.id == id.as_str()).unwrap();
        assert_eq!(
            v.log().object(id.as_str()).unwrap().unwrap().bytes,
            line.object
        );
        assert!(*seq > of_kind(v.log(), Kind::ErasureReapplied)[0].0);
        assert_eq!(
            received(v.log())[*seq as usize - 1].1,
            received(v.log())[written[0].0 as usize - 1].1
        );
    }
    let report = verify_store(&rig.dir().join(STORE), VerifyOptions::default()).unwrap();
    assert!(report.findings.is_empty(), "{:?}", report.findings);
    let after_replay = lines(v.log());
    let replayed_anchor = v.anchor_file().unwrap();
    let replayed_generation = v.generation();
    drop(v);

    // Opened again with the same file, nothing more is written.
    let mut d = derived(&c);
    let v = open_anchored(&rig, &halt, &anchor, 3000, &mut d).unwrap();
    assert_eq!(lines(v.log()), after_replay);
    assert_eq!(v.anchor_file().unwrap(), replayed_anchor);
    assert_eq!(v.generation(), replayed_generation);
    assert_eq!(of_kind(v.log(), Kind::Act).len(), 3);
    assert!(!matches!(
        v.restore_check(),
        RestoreCheck::Behind { acts: ActsAgain::Written(w), .. } if !w.is_empty()
    ));
    drop(v);

    // A `pneuma-anchor/1` file lists no acts: the erasure is re-applied
    // and the check says the acts after the backup cannot be restored.
    let older = AnchorFile {
        acts: None,
        ..anchor.clone()
    };
    assert!(String::from_utf8(older.to_bytes())
        .unwrap()
        .contains("pneuma-anchor/1"));
    restore_backup(&rig, backup.path());
    let mut d = derived(&c);
    let v = open_anchored(&rig, &halt, &older, 4000, &mut d).unwrap();
    assert!(matches!(
        v.restore_check(),
        RestoreCheck::Behind { reapplied, acts: ActsAgain::Unlisted, .. } if reapplied.len() == 1
    ));
    assert!(of_kind(v.log(), Kind::Act).is_empty());
}
