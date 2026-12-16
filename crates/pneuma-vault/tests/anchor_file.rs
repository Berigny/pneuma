//! Checkpoints, the anchor file and export retries (contract section 14):
//! a checkpoint through the store key's signer, the anchor file of the
//! newest checkpoint, its check after growth and at equal size, each
//! mismatch, a fault at each step of its write, and retries that succeed
//! only on identical bytes. Every test that names no log runs on `MemLog`
//! and on `SqliteLog`.

// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

mod common;

use std::cell::Cell;
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use common::reads::Edited;
use common::writes::*;
use pneuma_log::VerifyOptions;
use pneuma_profile::{FactLog, Seq};
use pneuma_store::{verify_log, verify_store, LogRead, MemLog, SeedSigner, Signer, SqliteLog};
use pneuma_vault::{
    check_anchor_file, AnchorFile, AnchorMismatch, AnchorStep, AnchorVerdict, BatchStep,
    FaultPoint, Ledger, RecordCodes, Seams, SeededEntropy, Step, Vault, VaultError, EXPORT_FILE,
    STORE,
};

/// A fault point that stops once at an anchor step, or at a batch step.
#[derive(Clone, Default)]
struct Stop {
    anchor_file: Rc<Cell<Option<AnchorStep>>>,
    batch: Rc<Cell<Option<BatchStep>>>,
}

impl FaultPoint for Stop {
    fn at(&mut self, _step: Step) -> Result<(), VaultError> {
        Ok(())
    }

    fn batch(&mut self, step: BatchStep) -> Result<(), VaultError> {
        if self.batch.get() == Some(step) {
            self.batch.set(None);
            return Err(VaultError::Io(io::ErrorKind::Interrupted));
        }
        Ok(())
    }

    fn anchor_file(&mut self, step: AnchorStep) -> Result<(), VaultError> {
        if self.anchor_file.get() == Some(step) {
            self.anchor_file.set(None);
            return Err(VaultError::Io(io::ErrorKind::Interrupted));
        }
        Ok(())
    }
}

/// A vault in `rig` on log `L`, with `stop` as its fault point and the
/// seams `Rig::init` gives, so two rigs given the same calls write the
/// same log byte for byte.
fn vault<L: Ledger>(rig: &Rig, stop: &Stop) -> Vault<L> {
    let seams = Seams {
        keys: Box::new(rig.store()),
        entropy: Box::new(SeededEntropy::new(b"writes")),
        durable: Box::new(rig.syncs.clone()),
        faults: Box::new(stop.clone()),
    };
    Vault::init(
        &rig.dir(),
        seams,
        Box::new(Ticks::default()),
        NAME,
        &store_seed(),
        RECOVERY,
        &shipped,
    )
    .unwrap()
}

/// Write capture `n`.
fn write<L: Ledger>(v: &mut Vault<L>, n: u64) {
    let batch = capture(v, n);
    v.write_capture(&batch).unwrap();
}

/// The anchor file's path, beside the vault folder: the person keeps it
/// off the machine.
fn anchor_file_path(rig: &Rig) -> PathBuf {
    rig.root.path().join("anchor")
}

/// A store key that is not the vault's.
fn other_signer() -> SeedSigner {
    SeedSigner::from_hex(&"a7".repeat(32)).unwrap()
}

/// CER's report and, on `SqliteLog`, the store's, both clean.
fn verifies<L: Ledger>(rig: &Rig, v: &Vault<L>) {
    let report = verify_log(v.log(), VerifyOptions::default()).unwrap();
    assert!(report.findings.is_empty(), "{:?}", report.findings);
    if v.log().wal().is_some() {
        let report = verify_store(&rig.dir().join(STORE), VerifyOptions::default()).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);
    }
}

fn checkpoint_on<L: Ledger>() {
    let rig = Rig::new();
    let mut v = rig.init::<L>(Ticks::default());
    write(&mut v, 1);
    let before = head(v.log());
    let tip = v.log().head().unwrap().entry_hash;
    let last = v.last_received();

    // A signer that is not the store key's: nothing read or written.
    rig.syncs.take();
    assert_eq!(
        v.checkpoint(&other_signer()).err(),
        Some(VaultError::Store("S_STORE_KEY"))
    );
    assert_eq!((head(v.log()), v.last_received()), (before, last));
    assert!(rig.syncs.take().is_empty());

    // Through the store key's: its object and witness after every entry so
    // far, at one received_at past the last batch's, synced before it is
    // returned.
    let info = v.checkpoint(&signer()).unwrap();
    assert_eq!(
        (info.size, info.seq, head(v.log())),
        (before, before + 1, before + 2)
    );
    assert_eq!(info.head, tip);
    let times = received(v.log());
    let (one, two) = (&times[before as usize].1, &times[before as usize + 1].1);
    assert_eq!(one, two);
    assert!(*one > text(last), "{one}");
    assert_eq!(
        v.last_received(),
        pneuma_evidence::time::parse(one).unwrap()
    );
    let syncs = rig.syncs.take();
    if v.log().wal().is_some() {
        assert_eq!(syncs, [Synced::Wal(before + 2)]);
    } else {
        assert!(syncs.is_empty(), "{syncs:?}");
    }
    assert_eq!(v.log().checkpoints().unwrap(), std::slice::from_ref(&info));
    verifies(&rig, &v);

    // The next batch is past it, and a reopened vault checks against it.
    write(&mut v, 2);
    let times = received(v.log());
    assert!(times[before as usize + 2].1 > *two);
    let v = v.reopen(&shipped).unwrap();
    assert_eq!(v.open_check().checkpoint, Some(info.size));
    assert!(v.open_check().root);
}

#[test]
fn a_checkpoint_goes_through_the_store_key_s_signer_as_a_batch_of_its_own() {
    checkpoint_on::<MemLog>();
    checkpoint_on::<SqliteLog>();
}

fn stopped_checkpoint_on<L: Ledger>() {
    for step in [BatchStep::Committed, BatchStep::Synced] {
        let rig = Rig::new();
        let stop = Stop::default();
        let mut v = vault::<L>(&rig, &stop);
        write(&mut v, 1);
        stop.batch.set(Some(step));
        assert!(v.checkpoint(&signer()).is_err(), "{step:?}");
        // The checkpoint was committed; the vault opens and verifies.
        let v = v.reopen(&shipped).unwrap();
        assert_eq!(v.log().checkpoints().unwrap().len(), 1, "{step:?}");
        assert!(v.open_check().root, "{step:?}");
        verifies(&rig, &v);
        assert_eq!(
            v.check_anchor_file(&v.anchor_file().unwrap()),
            AnchorVerdict::Equal
        );
    }
}

#[test]
fn a_checkpoint_stopped_after_its_commit_leaves_a_vault_that_opens_and_verifies() {
    stopped_checkpoint_on::<MemLog>();
    stopped_checkpoint_on::<SqliteLog>();
}

fn anchor_file_on<L: Ledger>() {
    let rig = Rig::new();
    let mut v = rig.init::<L>(Ticks::default());
    assert_eq!(v.anchor_file().err(), Some(VaultError::NoCheckpoint));
    assert_eq!(
        v.write_anchor_file(&anchor_file_path(&rig)).err(),
        Some(VaultError::NoCheckpoint)
    );
    assert!(!anchor_file_path(&rig).exists());
    write(&mut v, 1);
    let first = v.checkpoint(&signer()).unwrap();
    write(&mut v, 2);
    let info = v.checkpoint(&signer()).unwrap();
    assert_ne!(first.id, info.id);

    // The newest checkpoint, its stored object and its witness line.
    let a = v.anchor_file().unwrap();
    let log = v.log();
    assert_eq!(a.log_id, log.log_id());
    assert_eq!(a.store_key, signer().public_key());
    assert_eq!(a.checkpoint, log.object(&info.id).unwrap().unwrap().bytes);
    assert_eq!(
        a.signature,
        log.attestations(&info.id).unwrap()[0].line.clone()
    );
    assert_eq!(
        (a.size, a.head.as_str(), a.root.as_str()),
        (info.size, info.head.as_str(), info.root.as_str())
    );
    assert_eq!(
        a.signed_by().as_deref(),
        Some("service:evidence-store/test-vault")
    );

    // Canonical JSON, every member a string but the tombstone and act
    // lists, which are empty with no erasure and no act, read back as
    // written.
    let bytes = a.to_bytes();
    let text = String::from_utf8(bytes.clone()).unwrap();
    assert!(
        text.starts_with("{\"acts\":[],\"checkpoint\":\"{"),
        "{text}"
    );
    assert!(text.contains(&format!("\"size\":\"{}\"", info.size)));
    assert!(text.ends_with("\"tombstones\":[],\"v\":\"pneuma-anchor/2\"}"));
    assert_eq!(a.tombstones, Some(Vec::new()));
    assert_eq!(a.acts, Some(Vec::new()));
    assert_eq!(AnchorFile::parse(&bytes).unwrap(), a);

    // Written where the caller says, synced: the file, then its folder.
    rig.syncs.take();
    assert_eq!(v.write_anchor_file(&anchor_file_path(&rig)).unwrap(), a);
    assert_eq!(fs::read(anchor_file_path(&rig)).unwrap(), bytes);
    assert_eq!(
        rig.syncs.take(),
        [
            Synced::File(rig.root.path().join(".anchor.tmp")),
            Synced::File(rig.root.path().to_path_buf()),
        ]
    );
    assert!(!rig.root.path().join(".anchor.tmp").exists());
}

#[test]
fn the_anchor_file_is_the_newest_checkpoint_with_its_signature_line() {
    anchor_file_on::<MemLog>();
    anchor_file_on::<SqliteLog>();
}

fn growth_on<L: Ledger>() {
    let rig = Rig::new();
    let mut v = rig.init::<L>(Ticks::default());
    write(&mut v, 1);
    v.checkpoint(&signer()).unwrap();
    let a = v.write_anchor_file(&anchor_file_path(&rig)).unwrap();
    let kept = AnchorFile::parse(&fs::read(anchor_file_path(&rig)).unwrap()).unwrap();
    assert_eq!(kept, a);

    // At equal size: the roots compared.
    assert_eq!(v.check_anchor_file(&kept), AnchorVerdict::Equal);
    // Entries after it with no newer checkpoint: still the same size.
    write(&mut v, 2);
    assert_eq!(v.check_anchor_file(&kept), AnchorVerdict::Equal);
    // After growth: a consistency proof to the newest checkpoint.
    let second = v.checkpoint(&signer()).unwrap();
    assert!(second.size > kept.size);
    assert_eq!(
        v.check_anchor_file(&kept),
        AnchorVerdict::Grown(second.size)
    );
    write(&mut v, 3);
    let third = v.checkpoint(&signer()).unwrap();
    assert_eq!(v.check_anchor_file(&kept), AnchorVerdict::Grown(third.size));
    // The newest anchor at equal size; the same after a reopen.
    let newest = v.anchor_file().unwrap();
    assert_eq!(v.check_anchor_file(&newest), AnchorVerdict::Equal);
    let v = v.reopen(&shipped).unwrap();
    assert_eq!(v.check_anchor_file(&kept), AnchorVerdict::Grown(third.size));
    assert_eq!(check_anchor_file(v.log(), &newest), AnchorVerdict::Equal);
    assert!(AnchorVerdict::Grown(third.size).holds() && AnchorVerdict::Equal.holds());
}

#[test]
fn the_anchor_file_is_checked_after_growth_and_at_equal_size() {
    growth_on::<MemLog>();
    growth_on::<SqliteLog>();
}

#[test]
fn a_sqlite_vault_opened_from_its_folder_checks_the_anchor_file_it_wrote() {
    let rig = Rig::new();
    let mut v = rig.init::<SqliteLog>(Ticks::default());
    write(&mut v, 1);
    v.checkpoint(&signer()).unwrap();
    let a = v.write_anchor_file(&anchor_file_path(&rig)).unwrap();
    write(&mut v, 2);
    let grown = v.checkpoint(&signer()).unwrap();
    drop(v);
    let v = Vault::<SqliteLog>::open(
        &rig.dir(),
        rig.seams(b"again"),
        Box::new(Ticks::default()),
        &shipped,
    )
    .unwrap();
    let kept = AnchorFile::parse(&fs::read(anchor_file_path(&rig)).unwrap()).unwrap();
    assert_eq!(kept, a);
    assert_eq!(v.check_anchor_file(&kept), AnchorVerdict::Grown(grown.size));
}

/// Two vaults that write the same calls hold the same log, byte for byte.
fn twins_on<L: Ledger>() -> (Rig, Vault<L>, Rig, Vault<L>) {
    let (rig_a, rig_b) = (Rig::new(), Rig::new());
    let stop = Stop::default();
    let (mut a, mut b) = (vault::<L>(&rig_a, &stop), vault::<L>(&rig_b, &stop));
    for v in [&mut a, &mut b] {
        write(v, 1);
        v.checkpoint(&signer()).unwrap();
    }
    assert_eq!(lines(a.log()), lines(b.log()));
    (rig_a, a, rig_b, b)
}

fn flip(text: &str, at: usize) -> String {
    let mut bytes = text.as_bytes().to_vec();
    bytes[at] = if bytes[at] == b'A' { b'B' } else { b'A' };
    String::from_utf8(bytes).unwrap()
}

fn mismatch_on<L: Ledger>() {
    use AnchorMismatch::{LogId, Root, Signature, Size};
    let mismatch = AnchorVerdict::Mismatch;
    let (_rig_a, mut a, _rig_b, mut b) = twins_on::<L>();
    let first = a.anchor_file().unwrap();
    assert_eq!(b.check_anchor_file(&first), AnchorVerdict::Equal);

    // The log is behind the anchor: its newest checkpoint covers fewer
    // entries.
    write(&mut a, 2);
    let grown = a.checkpoint(&signer()).unwrap();
    let second = a.anchor_file().unwrap();
    assert_eq!(b.check_anchor_file(&second), mismatch(Size));
    assert!(!mismatch(Size).holds());
    // A log with no checkpoint is behind every anchor.
    let rig_c = Rig::new();
    let c = vault::<L>(&rig_c, &Stop::default());
    assert_eq!(c.check_anchor_file(&first), mismatch(Size));

    // The same genesis with other entries: the roots differ at equal size,
    // and the proof fails after growth.
    write(&mut b, 3);
    let other = b.checkpoint(&signer()).unwrap();
    assert_eq!(other.size, grown.size);
    assert_eq!(b.check_anchor_file(&second), mismatch(Root));
    assert_eq!(
        b.check_anchor_file(&first),
        AnchorVerdict::Grown(other.size)
    );
    write(&mut b, 4);
    b.checkpoint(&signer()).unwrap();
    assert_eq!(b.check_anchor_file(&second), mismatch(Root));

    // Another log: another log id, before anything else is checked.
    let rig_d = Rig::new();
    let mut d = Vault::<L>::init(
        &rig_d.dir(),
        rig_d.seams(b"writes"),
        Box::new(Ticks::default()),
        "other-vault",
        &store_seed(),
        RECOVERY,
        &shipped,
    )
    .unwrap();
    write(&mut d, 1);
    d.checkpoint(&signer()).unwrap();
    assert_eq!(d.check_anchor_file(&first), mismatch(LogId));
    let mut renamed = d.anchor_file().unwrap();
    renamed.log_id = first.log_id.clone();
    assert_eq!(a.check_anchor_file(&renamed), mismatch(Signature));

    // The signature line: a byte of its signature, its key, its purpose;
    // a store key that is not the log's; the checkpoint's own bytes; and
    // each of the size, head and root the checkpoint names.
    let at = second.signature.find("\"sig\":\"").unwrap() + 10;
    let mut edits: Vec<AnchorFile> = Vec::new();
    let mut with = |f: &dyn Fn(&mut AnchorFile)| {
        let mut e = second.clone();
        f(&mut e);
        edits.push(e);
    };
    with(&|e| e.signature = flip(&e.signature, at));
    with(&|e| e.signature = e.signature.replace("\"witness\"", "\"approve\""));
    with(&|e| e.signature = "{}".into());
    with(&|e| e.store_key = other_signer().public_key());
    with(&|e| e.checkpoint = e.checkpoint.replace("\"assert\"", "\"assert\" "));
    with(&|e| e.checkpoint = "{}".into());
    with(&|e| e.size -= 1);
    with(&|e| e.head = first.head.clone());
    with(&|e| e.root = first.root.clone());
    with(&|e| e.checkpoint = first.checkpoint.clone());
    for (i, e) in edits.iter().enumerate() {
        assert_eq!(e.signed_by(), None, "edit {i}");
        assert_eq!(a.check_anchor_file(e), mismatch(Signature), "edit {i}");
    }
    // Signed by another key over the same checkpoint: the file holds, but
    // not for this log.
    let mut foreign = second.clone();
    foreign.store_key = other_signer().public_key();
    let id = foreign_id(&second);
    foreign.signature = other_signer()
        .sign(
            &id,
            "witness",
            "service:evidence-store/test-vault",
            at_of(&second),
        )
        .unwrap();
    assert!(foreign.signed_by().is_some());
    assert_eq!(a.check_anchor_file(&foreign), mismatch(Signature));
    // By another signer name over the same checkpoint and key.
    let mut renamed = second.clone();
    renamed.signature = signer()
        .sign(
            &id,
            "witness",
            "service:evidence-store/other-vault",
            at_of(&second),
        )
        .unwrap();
    assert_eq!(a.check_anchor_file(&renamed), mismatch(Signature));
    // Unedited, the anchor holds.
    assert_eq!(a.check_anchor_file(&second), AnchorVerdict::Equal);
    assert_eq!(grown.size, second.size);
}

/// The checkpoint object's id, as its witness line names it.
fn foreign_id(a: &AnchorFile) -> String {
    let v: serde_json::Value = serde_json::from_str(&a.signature).unwrap();
    v["object"].as_str().unwrap().to_string()
}

/// The checkpoint's `at`.
fn at_of(a: &AnchorFile) -> &str {
    let at = a.checkpoint.find("\"at\":\"").unwrap() + 6;
    &a.checkpoint[at..at + 24]
}

#[test]
fn a_mismatched_log_id_signature_root_or_size_gives_its_mismatch() {
    mismatch_on::<MemLog>();
    mismatch_on::<SqliteLog>();
}

fn edited_on<L: Ledger>() {
    let rig = Rig::new();
    let mut v = rig.init::<Edited<L>>(Ticks::default());
    write(&mut v, 1);
    v.checkpoint(&signer()).unwrap();
    let a = v.anchor_file().unwrap();
    write(&mut v, 2);
    let lines = lines(v.log());
    // A covered entry's received_at, edited in the store: the entries no
    // longer give the anchor's root, at equal size and after growth.
    let line = &lines[3].1;
    let at = line.find("\"received_at\":\"").unwrap() + 15;
    let from = &line[at..at + 24];
    let to = from.replace(".000Z", ".001Z");
    let h = v.log().handle();
    h.edit(from, &to);
    assert_eq!(
        v.check_anchor_file(&a),
        AnchorVerdict::Mismatch(AnchorMismatch::Root)
    );
    h.clear();
    v.checkpoint(&signer()).unwrap();
    let grown = v.log().checkpoints().unwrap().pop().unwrap();
    assert_eq!(v.check_anchor_file(&a), AnchorVerdict::Grown(grown.size));
    h.edit(from, &to);
    assert_eq!(
        v.check_anchor_file(&a),
        AnchorVerdict::Mismatch(AnchorMismatch::Root)
    );
    h.clear();
    assert_eq!(v.check_anchor_file(&a), AnchorVerdict::Grown(grown.size));
}

#[test]
fn an_edited_entry_the_anchor_file_covers_gives_a_root_mismatch() {
    edited_on::<MemLog>();
    edited_on::<SqliteLog>();
}

fn fault_on<L: Ledger>() {
    for step in AnchorStep::ALL {
        let rig = Rig::new();
        let stop = Stop::default();
        let mut v = vault::<L>(&rig, &stop);
        write(&mut v, 1);
        v.checkpoint(&signer()).unwrap();
        let path = anchor_file_path(&rig);
        stop.anchor_file.set(Some(step));
        assert_eq!(
            v.write_anchor_file(&path).err(),
            Some(VaultError::Io(io::ErrorKind::Interrupted)),
            "{step:?}"
        );
        // Before the rename no file is there; from it on, the whole file.
        let want = v.anchor_file().unwrap().to_bytes();
        match step {
            AnchorStep::Written => assert!(!path.exists(), "{step:?}"),
            _ => assert_eq!(fs::read(&path).unwrap(), want, "{step:?}"),
        }
        // The vault opens and verifies, and the same write again succeeds.
        let mut v = v.reopen(&shipped).unwrap();
        verifies(&rig, &v);
        rig.syncs.take();
        let a = v.write_anchor_file(&path).unwrap();
        assert_eq!(fs::read(&path).unwrap(), want, "{step:?}");
        let dir = rig.root.path().to_path_buf();
        let syncs = rig.syncs.take();
        match step {
            // Written again from the start.
            AnchorStep::Written => assert_eq!(
                syncs,
                [Synced::File(dir.join(".anchor.tmp")), Synced::File(dir)],
                "{step:?}"
            ),
            // Found with identical bytes: its folder synced once.
            _ => assert_eq!(syncs, [Synced::File(dir)], "{step:?}"),
        }
        assert!(!rig.root.path().join(".anchor.tmp").exists(), "{step:?}");
        assert_eq!(v.check_anchor_file(&a), AnchorVerdict::Equal);
    }
}

#[test]
fn a_fault_at_each_step_of_an_anchor_file_write_leaves_a_vault_that_opens_and_verifies() {
    fault_on::<MemLog>();
    fault_on::<SqliteLog>();
}

#[test]
fn a_crash_at_each_step_of_an_anchor_file_write_leaves_a_sqlite_vault_that_opens_from_its_folder() {
    for step in AnchorStep::ALL {
        let rig = Rig::new();
        let stop = Stop::default();
        let mut v = vault::<SqliteLog>(&rig, &stop);
        write(&mut v, 1);
        v.checkpoint(&signer()).unwrap();
        stop.anchor_file.set(Some(step));
        assert!(v.write_anchor_file(&anchor_file_path(&rig)).is_err());
        drop(v);
        let mut v = Vault::<SqliteLog>::open(
            &rig.dir(),
            rig.seams(b"again"),
            Box::new(Ticks::default()),
            &shipped,
        )
        .unwrap();
        verifies(&rig, &v);
        let a = v.write_anchor_file(&anchor_file_path(&rig)).unwrap();
        assert_eq!(v.check_anchor_file(&a), AnchorVerdict::Equal, "{step:?}");
    }
}

fn retries_on<L: Ledger>() {
    let rig = Rig::new();
    let mut v = rig.init::<L>(Ticks::default());
    write(&mut v, 1);
    v.checkpoint(&signer()).unwrap();
    let path = anchor_file_path(&rig);
    let first = v.write_anchor_file(&path).unwrap();

    // The same anchor again: identical bytes, nothing written.
    assert_eq!(v.write_anchor_file(&path).unwrap(), first);
    assert_eq!(fs::read(&path).unwrap(), first.to_bytes());
    // Another anchor over it: `exists`, the file kept.
    write(&mut v, 2);
    v.checkpoint(&signer()).unwrap();
    assert_eq!(v.write_anchor_file(&path).err(), Some(VaultError::Exists));
    assert_eq!(fs::read(&path).unwrap(), first.to_bytes());
    // A file cut short is not this anchor either.
    fs::write(&path, &first.to_bytes()[..10]).unwrap();
    assert_eq!(v.write_anchor_file(&path).err(), Some(VaultError::Exists));
    // A path with no file name.
    assert_eq!(
        v.write_anchor_file(Path::new("/")).err(),
        Some(VaultError::Io(io::ErrorKind::InvalidInput))
    );

    // Exports: the same export again succeeds, writing nothing.
    let held = v.facts().upto(Seq(u64::MAX))[0].id.clone();
    let codes: RecordCodes = BTreeMap::from([(
        held,
        BTreeMap::from([("place".to_string(), "7".to_string())]),
    )]);
    let out = rig.root.path().join("export");
    let info = v.export(&out, &codes).unwrap();
    let files = common::files_under(&out);
    rig.syncs.take();
    assert_eq!(v.export(&out, &codes).unwrap(), info);
    assert!(rig.syncs.take().is_empty());
    assert_eq!(common::files_under(&out), files);
    // Cut short before its `pneuma.json`: the retry writes it alone.
    fs::remove_file(out.join(EXPORT_FILE)).unwrap();
    fs::write(out.join(format!(".{EXPORT_FILE}.tmp")), b"cut").unwrap();
    assert_eq!(v.export(&out, &codes).unwrap(), info);
    assert_eq!(common::files_under(&out), files);
    assert_eq!(
        rig.syncs.take(),
        [
            Synced::File(out.join(format!(".{EXPORT_FILE}.tmp"))),
            Synced::File(out.clone()),
        ]
    );
    // Anything else there: CER's refusal of a path that exists, and
    // nothing written.
    let exists = Some(VaultError::Store("S_EXISTS"));
    assert_eq!(v.export(&out, &BTreeMap::new()).err(), exists);
    let segment = files[0].0.clone();
    let kept = fs::read(&segment).unwrap();
    fs::write(&segment, b"{}\n").unwrap();
    assert_eq!(v.export(&out, &codes).err(), exists);
    fs::remove_file(&segment).unwrap();
    assert_eq!(v.export(&out, &codes).err(), exists);
    fs::write(&segment, &kept).unwrap();
    fs::write(out.join("stray"), b"").unwrap();
    assert_eq!(v.export(&out, &codes).err(), exists);
    fs::remove_file(out.join("stray")).unwrap();
    fs::write(out.join(EXPORT_FILE), b"{}").unwrap();
    assert_eq!(v.export(&out, &codes).err(), exists);
    let file = rig.root.path().join("a-file");
    fs::write(&file, b"").unwrap();
    assert_eq!(v.export(&file, &codes).err(), exists);
    // The log grown since: another export.
    let fresh = rig.root.path().join("fresh");
    v.export(&fresh, &codes).unwrap();
    write(&mut v, 3);
    assert_eq!(v.export(&fresh, &codes).err(), exists);
    assert!(common::files_under(&out).len() == files.len());
}

#[test]
fn retries_of_anchor_files_and_exports_succeed_only_on_identical_bytes() {
    retries_on::<MemLog>();
    retries_on::<SqliteLog>();
}

#[test]
fn an_anchor_file_s_size_is_a_decimal_from_1_to_2_to_the_53_less_1() {
    let rig = Rig::new();
    let mut v = rig.init::<MemLog>(Ticks::default());
    write(&mut v, 1);
    v.checkpoint(&signer()).unwrap();
    let a = v.anchor_file().unwrap();
    let text = String::from_utf8(a.to_bytes()).unwrap();
    let with = |size: &str| {
        text.replace(
            &format!("\"size\":\"{}\"", a.size),
            &format!("\"size\":\"{size}\""),
        )
    };
    let read = |size: &str| AnchorFile::parse(with(size).as_bytes()).map(|f| f.size);
    assert_eq!(read("9007199254740991"), Ok((1 << 53) - 1));
    assert_eq!(read("1"), Ok(1));
    for bad in [
        "9007199254740992",
        "0",
        "01",
        "+4",
        "-4",
        "4 ",
        "",
        "18446744073709551616",
    ] {
        assert_eq!(read(bad), Err(VaultError::BadLayout), "{bad:?}");
    }
    // A size that is a JSON number.
    let number = text.replace(
        &format!("\"size\":\"{}\"", a.size),
        &format!("\"size\":{}", a.size),
    );
    assert_eq!(
        AnchorFile::parse(number.as_bytes()),
        Err(VaultError::BadLayout)
    );
    // Not an object, and an object of another format.
    assert_eq!(AnchorFile::parse(b"[]"), Err(VaultError::BadFormat));
    assert_eq!(AnchorFile::parse(b"\"x\""), Err(VaultError::BadFormat));
    let other = text.replace("pneuma-anchor/2", "pneuma-anchor/3");
    assert_eq!(
        AnchorFile::parse(other.as_bytes()),
        Err(VaultError::BadFormat)
    );
    // The second format, with no act list, is read, and only with its
    // nine members.
    let one = AnchorFile {
        acts: None,
        ..a.clone()
    };
    let one_text = String::from_utf8(one.to_bytes()).unwrap();
    assert!(one_text.starts_with("{\"checkpoint\":"));
    assert!(one_text.ends_with("\"tombstones\":[],\"v\":\"pneuma-anchor/1\"}"));
    assert_eq!(AnchorFile::parse(one_text.as_bytes()), Ok(one));
    let acted = text.replace("pneuma-anchor/2", "pneuma-anchor/1");
    assert_eq!(
        AnchorFile::parse(acted.as_bytes()),
        Err(VaultError::BadLayout)
    );
    let unacted = text.replace("\"acts\":[],", "");
    assert_eq!(
        AnchorFile::parse(unacted.as_bytes()),
        Err(VaultError::BadLayout)
    );
    // The first format, with no tombstone list, is read, and only with its
    // eight members.
    let old = AnchorFile {
        tombstones: None,
        acts: None,
        ..a.clone()
    };
    let old_text = String::from_utf8(old.to_bytes()).unwrap();
    assert!(old_text.ends_with("\"v\":\"pneuma-anchor/0\"}"));
    assert_eq!(AnchorFile::parse(old_text.as_bytes()), Ok(old));
    let listed = old_text.replace(
        "\"v\":\"pneuma-anchor/0\"",
        "\"tombstones\":[],\"v\":\"pneuma-anchor/0\"",
    );
    assert_eq!(
        AnchorFile::parse(listed.as_bytes()),
        Err(VaultError::BadLayout)
    );
    let unlisted = text.replace("\"tombstones\":[],", "");
    assert_eq!(
        AnchorFile::parse(unlisted.as_bytes()),
        Err(VaultError::BadLayout)
    );
}
