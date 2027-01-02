//! The vault's reads (contract sections 9 to 12): the idempotency map and
//! its crash cases, the fact log, blob states, hit verification with
//! edited rows and entries, and export. Every test that names no log runs
//! on `MemLog` and on `SqliteLog`.

// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::BTreeMap;
use std::fs;

use common::reads::*;
use common::writes::*;
use common::{bytes, files_under};
use pneuma_log::VerifyOptions;
use pneuma_profile::{FactLog, Kind, RecordId, Seq};
use pneuma_store::{verify_export_dir, CheckpointInfo, LogRead, MemLog, Receipt, SqliteLog};
use pneuma_vault::{
    aead, blob_folder, witness_hash, BatchStep, BlobDetail, BlobState, CaptureBatch, HitCheck,
    IdemKey, Key, Ledger, OpenCheck, RecordCodes, Vault, VaultError, Written, BLOBS, BLOB_FORMAT,
    EXPORT_FILE, IDEM_FILE, PIECE_LEN, PIECE_PREFIX_LEN, STORE,
};

/// 2^1024, in decimal.
const LIMIT: &str = "179769313486231590772930519078902473361797697894230657273430081157732675805500963132708477322407536021120113879871393357658789768814416622492847430639474124377767893424865485276302219601246094119453082952085005768838150682342462881473913110540827237163350510684586298239947245938479716304835356329624224137216";

/// The receipts as a hit returns them: each a duplicate.
fn dup(receipts: &[Receipt]) -> Vec<Receipt> {
    receipts
        .iter()
        .cloned()
        .map(|mut r| {
            r.duplicate = true;
            r
        })
        .collect()
}

/// The receipts of the log's entries from `first` to `last`, as a hit
/// returns them.
fn receipts_of(log: &dyn LogRead, first: u64, last: u64) -> Vec<Receipt> {
    log.lines(first, usize::try_from(last - first + 1).unwrap())
        .unwrap()
        .into_iter()
        .map(|(seq, line)| {
            let entry = pneuma_log::Entry::parse(entry_of(&line).as_bytes()).unwrap();
            Receipt {
                kind: entry.kind,
                entry_hash: entry.hash(),
                reference: entry.reference,
                seq,
                received_at: entry.received_at,
                duplicate: true,
            }
        })
        .collect()
}

/// A record's seq in the log.
fn seq_of(log: &dyn LogRead, id: &RecordId) -> u64 {
    log.object(id.as_str()).unwrap().unwrap().seq
}

/// The line at `seq`.
fn line_at(log: &dyn LogRead, seq: u64) -> String {
    log.lines(seq, 1).unwrap().pop().unwrap().1
}

/// Every record id the fact log holds.
fn records<L: Ledger>(v: &Vault<L>) -> Vec<RecordId> {
    v.facts()
        .upto(Seq(u64::MAX))
        .iter()
        .map(|i| i.id.clone())
        .collect()
}

/// The turn records of capture `n`'s subject.
fn turns<L: Ledger>(v: &Vault<L>, n: u64) -> usize {
    v.facts()
        .upto(Seq(u64::MAX))
        .iter()
        .filter(|i| i.record.kind == Kind::Turn && i.record.subject.key == key32(n))
        .count()
}

fn part(prompt: bool, n: u64, i: usize, words: &str) -> Part<'_> {
    Part {
        prompt,
        n,
        key: idem(n, i),
        words,
    }
}

fn redelivery_on<L: Ledger>() {
    let rig = Rig::new();
    let mut v = rig.init::<L>(Ticks::default());
    let first = capture(&mut v, 1);
    let original = v.write_capture(&first).unwrap();
    assert!(matches!(original, Written::New(_)));
    let original = original.into_receipts();
    let files = files_under(&rig.dir().join(BLOBS));
    let at = head(v.log());
    rig.syncs.take();

    // The same batch again, and the same delivery sealed again with fresh
    // salts: the original receipts, no blob file, the head unchanged and
    // nothing synced.
    let again = capture(&mut v, 1);
    assert_ne!(again.records[1], first.records[1]);
    for batch in [&first, &again] {
        let got = v.write_capture(batch).unwrap();
        assert_eq!(got, Written::Already(dup(&original)));
        assert_eq!(got.receipts(), dup(&original).as_slice());
    }
    assert_eq!(head(v.log()), at);
    assert_eq!(files_under(&rig.dir().join(BLOBS)), files);
    assert!(rig.syncs.take().is_empty());

    // A prompt delivered twice.
    let p = delivery(&mut v, &[part(true, 2, 0, "a prompt")]);
    let written = v.write_capture(&p).unwrap().into_receipts();
    let p = delivery(&mut v, &[part(true, 2, 0, "a prompt")]);
    assert_eq!(
        v.write_capture(&p).unwrap(),
        Written::Already(dup(&written))
    );
    assert_eq!(v.lookup(&[idem(2, 0)]).unwrap(), Some(dup(&written)));
    assert_eq!(v.lookup(&[idem(9, 9)]).unwrap(), None);
    assert_eq!(v.lookup(&[]).unwrap(), None);
    assert_eq!(
        v.lookup(&[idem(9, 9), idem(1, 1)]).unwrap(),
        Some(dup(&original))
    );

    // Two stops of one turn with different bytes: two records. The prompt
    // is held, so the second delivery leaves it out.
    let one = delivery(&mut v, &[part(false, 2, 1, "one reply")]);
    let two = delivery(&mut v, &[part(false, 2, 2, "another reply")]);
    let r1 = v.write_capture(&one).unwrap();
    let r2 = v.write_capture(&two).unwrap();
    assert!(matches!(r1, Written::New(_)) && matches!(r2, Written::New(_)));
    assert_ne!(r1.receipts()[0].reference, r2.receipts()[0].reference);
    assert_eq!(turns(&v, 2), 2);

    // A batch whose prompt is held and whose turn is new: partly-held,
    // with nothing written.
    let at = head(v.log());
    let files = files_under(&rig.dir().join(BLOBS));
    let mixed = delivery(
        &mut v,
        &[part(true, 2, 0, "a prompt"), part(false, 2, 3, "a third")],
    );
    assert_eq!(v.write_capture(&mixed).err(), Some(VaultError::PartlyHeld));
    let mixed = delivery(
        &mut v,
        &[part(false, 2, 3, "a third"), part(true, 2, 0, "a prompt")],
    );
    assert_eq!(v.write_capture(&mixed).err(), Some(VaultError::PartlyHeld));
    assert_eq!(head(v.log()), at);
    assert_eq!(files_under(&rig.dir().join(BLOBS)), files);

    // The map holds each live record's keyed witness hash.
    let witness = rig.keys().witness;
    assert_eq!(
        v.witness_of(&one.blobs[0].0),
        Some(witness_hash(&witness, b"one reply"))
    );
    assert_eq!(v.witness_of(&mixed.blobs[0].0), None);

    // The capturer's reads (section 9.2): the record a key names, a key
    // under the key file's id key, and the witness hash under its witness
    // key.
    assert_eq!(
        v.holder(&idem(2, 0)).map(|r| r.as_str().to_string()),
        Some(written[0].reference.clone())
    );
    assert_eq!(v.holder(&idem(2, 1)), Some(one.blobs[0].0.clone()));
    assert_eq!(v.holder(&idem(9, 9)), None);
    assert_eq!(
        v.witness_hash(b"one reply"),
        witness_hash(&witness, b"one reply")
    );
    let parts = pneuma_profile::IdemParts::Prompt {
        client: "claude-code",
        session: b"s1",
        prompt: b"t1",
    };
    let text = pneuma_profile::idem_key(rig.keys().id.as_bytes(), &parts).unwrap();
    assert_eq!(v.idem_key(&parts).unwrap(), IdemKey::parse(&text).unwrap());
    let empty = pneuma_profile::IdemParts::Turn {
        client: "claude-code",
        session: b"s1",
        turn: b"t1",
        path: "hook-stop",
        delivery: pneuma_profile::Delivery::Witness(b"short"),
    };
    assert_eq!(v.idem_key(&empty).err(), Some(VaultError::Record));
}

#[test]
fn a_second_delivery_returns_the_original_receipts_and_writes_nothing() {
    redelivery_on::<MemLog>();
    redelivery_on::<SqliteLog>();
}

fn before_commit_on<L: Ledger>() {
    let rig = Rig::new();
    let mut v = rig.init::<L>(Ticks::default());
    let batch = capture(&mut v, 1);
    rig.stop.at(BatchStep::KeysWritten);
    assert!(v.write_capture(&batch).is_err());
    assert_eq!(v.lookup(&[idem(1, 1)]).unwrap(), None);
    let mut v = v.reopen(&shipped).unwrap();
    assert!(blob_files(&rig.dir()).is_empty());
    // The same delivery again: one record, and no orphan.
    let again = capture(&mut v, 1);
    let written = v.write_capture(&again).unwrap();
    assert!(matches!(written, Written::New(_)));
    assert_eq!(written.receipts().len(), 3);
    assert_eq!(blob_files(&rig.dir()).len(), 2);
    assert_eq!(turns(&v, 1001), 1);
    assert_eq!(
        v.write_capture(&batch).unwrap(),
        Written::Already(dup(written.receipts()))
    );
}

#[test]
fn a_crash_between_the_blob_s_sync_and_commit_leaves_one_record() {
    before_commit_on::<MemLog>();
    before_commit_on::<SqliteLog>();
}

fn after_commit_on<L: Ledger>() {
    let rig = Rig::new();
    let mut v = rig.init::<L>(Ticks::default());
    let one = capture(&mut v, 1);
    let r1 = v.write_capture(&one).unwrap().into_receipts();
    rig.syncs.take();
    v.seal_map().unwrap();
    let file = rig.dir().join(IDEM_FILE);
    assert_eq!(
        rig.syncs.take(),
        vec![
            Synced::File(rig.dir().join(format!(".{IDEM_FILE}.tmp"))),
            Synced::File(rig.dir()),
        ]
    );
    assert!(file.is_file());
    let two = capture(&mut v, 2);
    rig.stop.at(BatchStep::Committed);
    assert!(v.write_capture(&two).is_err());
    let at = head(v.log());
    let r2 = receipts_of(v.log(), at - 2, at);

    // The map's file lost: the map is rebuilt from the blobs.
    fs::remove_file(&file).unwrap();
    let mut v = v.reopen(&shipped).unwrap();
    assert_eq!(v.write_capture(&two).unwrap(), Written::Already(r2.clone()));
    let again = capture(&mut v, 2);
    assert_eq!(
        v.write_capture(&again).unwrap(),
        Written::Already(r2.clone())
    );
    assert_eq!(v.write_capture(&one).unwrap(), Written::Already(dup(&r1)));
    assert_eq!(head(v.log()), at);
    assert_eq!(turns(&v, 2001), 1);

    // The map's file kept, from before capture 2: what it holds is read,
    // and the rest is rebuilt past its seq. Capture 1's turn has lost its
    // blob, so only the file holds its row.
    v.seal_map().unwrap();
    let sealed = fs::read(&file).unwrap();
    fs::remove_dir_all(blob_folder(&rig.dir(), &one.blobs[1].0)).unwrap(); // DELETE-OK(test: a lost blob)
    let v = v.reopen(&shipped).unwrap();
    assert_eq!(v.lookup(&[idem(1, 1)]).unwrap(), Some(dup(&r1)));
    assert_eq!(v.lookup(&[idem(2, 1)]).unwrap(), Some(r2.clone()));
    // Without the file, the turn's row is gone with its blob; its prompt's
    // is rebuilt.
    fs::remove_file(&file).unwrap();
    let v = v.reopen(&shipped).unwrap();
    assert_eq!(v.lookup(&[idem(1, 1)]).unwrap(), None);
    assert_eq!(v.lookup(&[idem(1, 0)]).unwrap(), Some(dup(&r1)));
    assert_eq!(v.witness_of(&one.blobs[1].0), None);
    fs::write(&file, sealed).unwrap();
    let v = v.reopen(&shipped).unwrap();
    assert_eq!(v.lookup(&[idem(1, 1)]).unwrap(), Some(dup(&r1)));
}

#[test]
fn a_crash_after_commit_with_the_map_s_file_lost_returns_the_original_receipts() {
    after_commit_on::<MemLog>();
    after_commit_on::<SqliteLog>();
}

/// A map file: a snapshot of `role` at `seq` holding `body`, sealed under
/// `key`.
fn map_file(role: &str, seq: u64, body: &[u8], key: &Key) -> Vec<u8> {
    let mut header = b"pneuma-snapshot/0\0".to_vec();
    header.extend_from_slice(role.as_bytes());
    header.push(0);
    header.extend_from_slice(&seq.to_be_bytes());
    let nonce = [3; 24];
    let mut file = header.clone();
    file.extend_from_slice(&nonce);
    file.extend_from_slice(&aead::seal(key, &nonce, &header, body).unwrap());
    file
}

/// A map body: one key row naming `record`, then `rest`.
fn map_body(key: IdemKey, record: &RecordId, rest: &[u8]) -> Vec<u8> {
    let mut body = 1u32.to_be_bytes().to_vec();
    body.extend_from_slice(&key.0);
    let digest = record.as_str().strip_prefix("sha256:").unwrap();
    body.extend_from_slice(&bytes(&serde_json::Value::String(digest.into())));
    body.extend_from_slice(rest);
    body
}

fn map_file_on<L: Ledger>() {
    let rig = Rig::new();
    let mut v = rig.init::<L>(Ticks::default());
    let one = capture(&mut v, 1);
    let r1 = v.write_capture(&one).unwrap().into_receipts();
    let turn = one.blobs[1].0.clone();
    let turn_seq = seq_of(v.log(), &turn);
    let at = head(v.log());
    let keys = rig.keys();
    let fake = idem(7, 7);
    let good = map_body(fake, &turn, &0u32.to_be_bytes());
    let mut trailing = good.clone();
    trailing.push(0);
    // A witness count of one, with no row.
    let short = map_body(fake, &turn, &1u32.to_be_bytes());
    let file = rig.dir().join(IDEM_FILE);
    for (role, seq, body, key, read) in [
        // Read: nothing at or before its seq is rebuilt.
        ("idem", turn_seq, &good, &keys.snapshot, true),
        ("idem", at, &good, &keys.snapshot, true),
        // Rebuilt: a seq the log has not reached, a trailing byte, a body
        // cut short, another role, another key.
        ("idem", at + 1, &good, &keys.snapshot, false),
        ("idem", at, &trailing, &keys.snapshot, false),
        ("idem", at, &short, &keys.snapshot, false),
        ("index", at, &good, &keys.snapshot, false),
        ("idem", at, &good, &keys.witness, false),
    ] {
        fs::write(&file, map_file(role, seq, body, key)).unwrap();
        v = v.reopen(&shipped).unwrap();
        let fake_hit = v.lookup(&[fake]).unwrap();
        let real_hit = v.lookup(&[idem(1, 1)]).unwrap();
        let what = format!("{role} {seq} {}", body.len());
        if read {
            assert_eq!(fake_hit, Some(dup(&r1)), "{what}");
            assert_eq!(real_hit, None, "{what}");
        } else {
            assert_eq!(fake_hit, None, "{what}");
            assert_eq!(real_hit, Some(dup(&r1)), "{what}");
        }
    }
}

#[test]
fn a_map_file_that_does_not_open_at_a_seq_the_log_holds_is_rebuilt() {
    map_file_on::<MemLog>();
    map_file_on::<SqliteLog>();
}

fn facts_on<L: Ledger>() {
    let rig = Rig::new();
    let mut v = rig.init::<L>(Ticks::default());
    assert_eq!(v.facts().upto(Seq(u64::MAX)).len(), 6);
    let batch = capture(&mut v, 1);
    v.write_capture(&batch).unwrap();
    v.append_events(&[setting(1, "on", &[])]).unwrap();
    // Every pneuma record the log holds, with its seq and received_at; no
    // record of CER's own.
    let expected: Vec<(u64, String, String)> = lines(v.log())
        .into_iter()
        .filter(|(_, line)| line.contains("\"pneuma/0\"") && line.starts_with("{\"entry\":"))
        .map(|(seq, line)| {
            let entry = pneuma_log::Entry::parse(entry_of(&line).as_bytes()).unwrap();
            (seq, entry.reference, entry.received_at)
        })
        .collect();
    assert_eq!(expected.len(), 10);
    let got: Vec<(u64, String, String)> = v
        .facts()
        .upto(Seq(u64::MAX))
        .iter()
        .map(|i| {
            (
                i.seq.0,
                i.id.to_string(),
                pneuma_log::clock::format_millis(i.received_at),
            )
        })
        .collect();
    assert_eq!(got, expected);
    let turn = &batch.blobs[1].0;
    assert_eq!(v.facts().by_id(turn).unwrap().record, batch.records[1]);
    let log_id = RecordId::parse(v.log().log_id()).unwrap();
    assert!(v.facts().by_id(&log_id).is_none());
    // The same after a reopen.
    let before = v.facts().items().to_vec();
    let v = v.reopen(&shipped).unwrap();
    assert_eq!(v.facts().items(), before.as_slice());
}

#[test]
fn the_fact_log_holds_every_pneuma_record_with_its_seq_and_time() {
    facts_on::<MemLog>();
    facts_on::<SqliteLog>();
}

fn blob_states_on<L: Ledger>() {
    let rig = Rig::new();
    let mut v = rig.init::<L>(Ticks::default());
    let batch = capture(&mut v, 1);
    v.write_capture(&batch).unwrap();
    let (prompt, prompt_blob) = &batch.blobs[0];
    let (turn, blob) = &batch.blobs[1];
    let (state, bytes) = v.open_blob(turn).unwrap();
    assert_eq!(state, BlobState::Live);
    assert_eq!(v.blob_detail(turn).unwrap(), BlobDetail::Live);
    assert_eq!(
        v.verified_body(turn).unwrap(),
        (HitCheck::Verified, bytes.clone())
    );
    assert_eq!(bytes.unwrap().as_slice(), b"synthetic text 1.1");
    // Not a blob record, or not held.
    let witness = id(&batch.records[2]);
    assert_eq!(v.open_blob(&witness).err(), Some(VaultError::UnknownRecord));
    assert_eq!(
        v.blob_detail(&witness).err(),
        Some(VaultError::UnknownRecord)
    );
    let unknown = RecordId::parse(&format!("sha256:{}", "ab".repeat(32))).unwrap();
    assert_eq!(v.open_blob(&unknown).err(), Some(VaultError::UnknownRecord));
    assert_eq!(
        v.blob_detail(&unknown).err(),
        Some(VaultError::UnknownRecord)
    );
    assert_eq!(
        v.verify_hit(&unknown).err(),
        Some(VaultError::UnknownRecord)
    );

    let folder = blob_folder(&rig.dir(), turn);
    let path = folder.join(blob.id.to_hex());
    let file = fs::read(&path).unwrap();
    let altered = |v: &Vault<L>, detail: BlobDetail| {
        assert_eq!(v.blob_detail(turn).unwrap(), detail);
        assert_eq!(v.open_blob(turn).unwrap(), (BlobState::Altered, None));
        assert_eq!(
            v.verified_body(turn).unwrap(),
            (HitCheck::Blob(BlobState::Altered), None)
        );
        assert_eq!(
            v.verify_hit(turn).unwrap(),
            HitCheck::Blob(BlobState::Altered)
        );
    };
    // A byte of the file changed.
    let mut changed = file.clone();
    *changed.last_mut().unwrap() ^= 1;
    fs::write(&path, &changed).unwrap();
    altered(&v, BlobDetail::Unopened);
    // Another record's blob under this one's name.
    let other = fs::read(blob_folder(&rig.dir(), prompt).join(prompt_blob.id.to_hex())).unwrap();
    fs::write(&path, &other).unwrap();
    altered(&v, BlobDetail::Unopened);
    // Another plaintext sealed as this record's, under its blob id and data
    // key: it opens, but does not hash to the record's content.
    let plain = v
        .plain(b"other words", vec![idem(9, 9)], b"other words")
        .unwrap();
    let mut aad = BLOB_FORMAT.as_bytes().to_vec();
    aad.push(0);
    aad.extend_from_slice(blob.id.as_bytes());
    aad.extend_from_slice(turn.as_str().as_bytes());
    let nonce = [7; 24];
    let mut forged = aad[..BLOB_FORMAT.len() + 1 + 16].to_vec();
    forged.extend_from_slice(&nonce);
    forged
        .extend_from_slice(&aead::seal(&blob.key, &nonce, &aad, &plain.encode().unwrap()).unwrap());
    assert!(pneuma_vault::open_blob(&forged, &blob.id, turn, &blob.key).is_ok());
    fs::write(&path, &forged).unwrap();
    altered(&v, BlobDetail::OtherContent);
    fs::write(&path, &file).unwrap();
    // A second blob file beside it.
    let second = folder.join(prompt_blob.id.to_hex());
    fs::write(&second, &file).unwrap();
    altered(&v, BlobDetail::Several);
    fs::remove_file(&second).unwrap(); // DELETE-OK(test: undo)
                                       // A file that is not a blob file is not one.
    fs::write(folder.join("notes"), b"x").unwrap();
    assert_eq!(v.verify_hit(turn).unwrap(), HitCheck::Verified);
    fs::remove_file(folder.join("notes")).unwrap(); // DELETE-OK(test: undo)
                                                    // The file under a name whose data key the key file does not hold.
    let renamed = folder.join("00".repeat(16));
    fs::rename(&path, &renamed).unwrap();
    assert_eq!(v.open_blob(turn).unwrap(), (BlobState::Missing, None));
    assert_eq!(
        v.verified_body(turn).unwrap(),
        (HitCheck::Blob(BlobState::Missing), None)
    );
    assert_eq!(v.blob_detail(turn).unwrap(), BlobDetail::NoKey);
    fs::rename(&renamed, &path).unwrap();
    assert_eq!(v.open_blob(turn).unwrap().0, BlobState::Live);
    // No blob file, then no folder.
    fs::remove_file(blob_folder(&rig.dir(), prompt).join(prompt_blob.id.to_hex())).unwrap(); // DELETE-OK(test: a lost blob)
    assert_eq!(v.open_blob(prompt).unwrap(), (BlobState::Missing, None));
    assert_eq!(v.blob_detail(prompt).unwrap(), BlobDetail::NoFile);
    fs::remove_dir_all(blob_folder(&rig.dir(), prompt)).unwrap(); // DELETE-OK(test: a lost blob)
    assert_eq!(v.open_blob(prompt).unwrap(), (BlobState::Missing, None));
    assert_eq!(v.blob_detail(prompt).unwrap(), BlobDetail::NoFile);
    assert_eq!(
        v.verify_hit(prompt).unwrap(),
        HitCheck::Blob(BlobState::Missing)
    );
    // A file where its folder should be: the system's refusal, not a state.
    fs::write(blob_folder(&rig.dir(), prompt), b"x").unwrap();
    assert_eq!(
        v.open_blob(prompt).err(),
        Some(VaultError::Io(std::io::ErrorKind::NotADirectory))
    );
    assert_eq!(
        v.verify_hit(prompt).err(),
        Some(VaultError::Io(std::io::ErrorKind::NotADirectory))
    );
    fs::remove_file(blob_folder(&rig.dir(), prompt)).unwrap(); // DELETE-OK(test: undo)
                                                               // A tombstone names it: erased, though its blob is still there, also
                                                               // after a reopen.
    v.append_events(&[erasure(turn)]).unwrap();
    assert_eq!(v.open_blob(turn).unwrap(), (BlobState::Erased, None));
    assert_eq!(
        v.verified_body(turn).unwrap(),
        (HitCheck::Blob(BlobState::Erased), None)
    );
    assert_eq!(v.blob_detail(turn).unwrap(), BlobDetail::Erased);
    assert_eq!(
        v.verify_hit(turn).unwrap(),
        HitCheck::Blob(BlobState::Erased)
    );
    let v = v.reopen(&shipped).unwrap();
    assert_eq!(v.open_blob(turn).unwrap(), (BlobState::Erased, None));
    assert_eq!(
        v.verified_body(turn).unwrap(),
        (HitCheck::Blob(BlobState::Erased), None)
    );
    assert_eq!(v.verify_hit(&witness).unwrap(), HitCheck::Verified);
}

#[test]
fn a_blob_is_live_erased_missing_or_altered() {
    blob_states_on::<MemLog>();
    blob_states_on::<SqliteLog>();
}

/// Each record's hit check, against what is expected of its seq.
fn check_hits<L: Ledger>(
    v: &Vault<L>,
    ids: &[RecordId],
    expect: impl Fn(&RecordId, u64) -> HitCheck,
) {
    for id in ids {
        let seq = seq_of(v.log(), id);
        assert_eq!(v.verify_hit(id).unwrap(), expect(id, seq), "seq {seq}");
    }
}

/// A vault on an edited log with captures 1 and 2, a checkpoint, then
/// capture 3.
fn checked<L: Ledger>(rig: &Rig) -> (Vault<Edited<L>>, CheckpointInfo, Vec<CaptureBatch>) {
    let mut v = rig.init::<Edited<L>>(Ticks::default());
    let mut batches = Vec::new();
    for n in [1, 2] {
        let batch = capture(&mut v, n);
        v.write_capture(&batch).unwrap();
        batches.push(batch);
    }
    let cp = v.log().handle().checkpoint();
    let batch = capture(&mut v, 3);
    v.write_capture(&batch).unwrap();
    batches.push(batch);
    (v.reopen(&shipped).unwrap(), cp, batches)
}

fn hits_on<L: Ledger>() {
    let rig = Rig::new();
    let (mut v, cp, batches) = checked::<L>(&rig);
    let h = v.log().handle();
    let at = head(v.log());
    assert_eq!(
        v.open_check(),
        &OpenCheck {
            checkpoint: Some(cp.size),
            root: true,
            broken: None,
            tail: at - cp.size,
        }
    );
    let ids = records(&v);
    assert_eq!(ids.len(), 6 + 9);
    check_hits(&v, &ids, |_, _| HitCheck::Verified);

    // An edited object: only its own hit fails, read again at each hit,
    // and after a reopen it is left out of the fact log.
    let turn2 = batches[1].blobs[1].0.clone();
    let line = line_at(v.log(), seq_of(v.log(), &turn2));
    let object = object_of(&line).to_string();
    h.edit(&object, &bump_after(&object, "\"hash\":\"sha256:"));
    let only = |bad: &RecordId, verdict: HitCheck| {
        let bad = bad.clone();
        move |id: &RecordId, _| {
            if *id == bad {
                verdict
            } else {
                HitCheck::Verified
            }
        }
    };
    check_hits(&v, &ids, only(&turn2, HitCheck::ObjectAltered));
    v = v.reopen(&shipped).unwrap();
    check_hits(&v, &ids, only(&turn2, HitCheck::ObjectAltered));
    assert!(v.facts().by_id(&turn2).is_none());
    assert!(v.open_check().root);
    h.clear();

    // An edited entry the checkpoint covers: every record it covers is
    // unverified, and the tail verifies.
    let turn1 = &batches[0].blobs[1].0;
    let entry = entry_of(&line_at(v.log(), seq_of(v.log(), turn1))).to_string();
    h.edit(&entry, &bump_after(&entry, "\"received_at\":\""));
    v = v.reopen(&shipped).unwrap();
    assert!(!v.open_check().root);
    assert_eq!(v.open_check().broken, None);
    check_hits(&v, &ids, |_, seq| {
        if seq <= cp.size {
            HitCheck::Unverified
        } else {
            HitCheck::Verified
        }
    });
    h.clear();

    // An edited entry in the tail: from it on, nothing is verified.
    let prompt3 = seq_of(v.log(), &batches[2].blobs[0].0);
    let entry = entry_of(&line_at(v.log(), prompt3)).to_string();
    h.edit(&entry, &bump_after(&entry, "\"received_at\":\""));
    v = v.reopen(&shipped).unwrap();
    assert!(v.open_check().root);
    assert_eq!(v.open_check().broken, Some(prompt3 + 1));
    check_hits(&v, &ids, |_, seq| {
        if seq >= prompt3 {
            HitCheck::Unverified
        } else {
            HitCheck::Verified
        }
    });
    h.clear();

    // The checkpoint's own entry, the first of the tail, with its prev
    // edited: the entry before it is covered, and stays verified.
    let entry = entry_of(&line_at(v.log(), cp.seq)).to_string();
    h.edit(&entry, &bump_after(&entry, "\"prev\":\""));
    v = v.reopen(&shipped).unwrap();
    assert_eq!(v.open_check().broken, Some(cp.seq));
    check_hits(&v, &ids, |_, seq| {
        if seq > cp.seq {
            HitCheck::Unverified
        } else {
            HitCheck::Verified
        }
    });
    h.clear();

    // The last entry edited: its hash is not the head's.
    let entry = entry_of(&line_at(v.log(), at)).to_string();
    h.edit(&entry, &bump_after(&entry, "\"received_at\":\""));
    v = v.reopen(&shipped).unwrap();
    assert_eq!(v.open_check().broken, Some(at));
    check_hits(&v, &ids, |_, seq| {
        if seq == at {
            HitCheck::Unverified
        } else {
            HitCheck::Verified
        }
    });
    h.clear();

    // An entry that does not parse: the link to it fails, and its record
    // is unknown to the check.
    let turn3 = batches[2].blobs[1].0.clone();
    let seq3 = seq_of(v.log(), &turn3);
    let entry = entry_of(&line_at(v.log(), seq3)).to_string();
    h.edit(
        &entry,
        &entry.replace("\"kind\":\"object\"", "\"kind\":\"objekt\""),
    );
    v = v.reopen(&shipped).unwrap();
    assert_eq!(v.open_check().broken, Some(seq3));
    assert_eq!(v.verify_hit(&turn3).err(), Some(VaultError::UnknownRecord));
    let rest: Vec<RecordId> = ids.iter().filter(|id| **id != turn3).cloned().collect();
    check_hits(&v, &rest, |_, seq| {
        if seq >= seq3 - 1 {
            HitCheck::Unverified
        } else {
            HitCheck::Verified
        }
    });
    h.clear();

    // Unedited again, every hit verifies; a batch written after the open
    // is checked along the chain.
    v = v.reopen(&shipped).unwrap();
    let batch = capture(&mut v, 4);
    v.write_capture(&batch).unwrap();
    assert_eq!(v.open_check().tail, head(v.log()) - cp.size);
    check_hits(&v, &records(&v), |_, _| HitCheck::Verified);
}

#[test]
fn an_edited_object_fails_only_its_own_hit_and_an_edited_entry_the_open_time_check() {
    hits_on::<MemLog>();
    hits_on::<SqliteLog>();
}

fn snapshot_on<L: Ledger>() {
    let rig = Rig::new();
    let (mut v, cp, batches) = checked::<L>(&rig);
    let h = v.log().handle();
    let rules = ["shipped-rule-hash"];
    let body = b"synthetic index bytes";
    let seq = v.facts().items().last().unwrap().seq;
    let file = v.dir().join("exact-index");
    assert!(v.open_index_snapshot(&rules).unwrap().is_none());
    assert_eq!(
        v.seal_index_snapshot(Seq(seq.0 - 1), &rules, body.to_vec()),
        Err(VaultError::BadLayout)
    );
    v.seal_index_snapshot(seq, &rules, body.to_vec()).unwrap();
    let original = fs::read(&file).unwrap();
    v = v.reopen(&shipped).unwrap();
    let loaded = v.open_index_snapshot(&rules).unwrap().unwrap();
    assert_eq!(loaded.as_slice(), body);
    assert!(v
        .open_index_snapshot(&["changed-rule-hash"])
        .unwrap()
        .is_none());

    let mut corrupt = original.clone();
    *corrupt.last_mut().unwrap() ^= 1;
    fs::write(&file, corrupt).unwrap();
    assert!(v.open_index_snapshot(&rules).unwrap().is_none());
    fs::write(&file, &original).unwrap();

    // One edit before the signed root, one in the checked tail, and
    // one missing object whose intact entry still gives the signed root.
    let covered = seq_of(v.log(), &batches[0].blobs[1].0);
    let tail = seq_of(v.log(), &batches[2].blobs[0].0);
    assert!(covered <= cp.size && tail > cp.size);
    for at in [covered, tail] {
        let entry = entry_of(&line_at(v.log(), at)).to_string();
        h.edit(&entry, &bump_after(&entry, "\"received_at\":\""));
        v = v.reopen(&shipped).unwrap();
        assert_eq!(
            v.open_index_snapshot(&rules).err(),
            Some(VaultError::DamagedLog)
        );
        h.clear();
        v = v.reopen(&shipped).unwrap();
    }
    h.hide(batches[0].blobs[1].0.as_str());
    v = v.reopen(&shipped).unwrap();
    assert!(v.open_check().root);
    assert_eq!(
        v.open_index_snapshot(&rules).err(),
        Some(VaultError::DamagedLog)
    );
    h.clear();
    v = v.reopen(&shipped).unwrap();

    let batch = capture(&mut v, 4);
    v.write_capture(&batch).unwrap();
    let seq = v.facts().items().last().unwrap().seq;
    assert!(v.open_index_snapshot(&rules).unwrap().is_none());
    v.seal_index_snapshot(seq, &rules, body.to_vec()).unwrap();
    v.checkpoint(&signer()).unwrap();
    assert!(v.open_index_snapshot(&rules).unwrap().is_none());
    v = v.reopen(&shipped).unwrap();
    assert_eq!(v.facts().items().last().unwrap().seq, seq);
    assert!(v.open_index_snapshot(&rules).unwrap().is_none());

    // Rotation leaves the applied seq, rules and checked log unchanged.
    // Only the key that authenticated this file is now different.
    v.seal_index_snapshot(seq, &rules, body.to_vec()).unwrap();
    assert!(v.open_index_snapshot(&rules).unwrap().is_some());
    let before = v.log().head().unwrap();
    v.rotate(&pneuma_vault::X25519Seal).unwrap();
    assert_eq!(v.log().head().unwrap(), before);
    assert!(v.open_index_snapshot(&rules).unwrap().is_none());
    v = v.reopen(&shipped).unwrap();
    assert!(v.open_index_snapshot(&rules).unwrap().is_none());
}

#[test]
fn an_index_snapshot_binds_the_checked_root_tail_rules_and_current_key() {
    snapshot_on::<MemLog>();
    snapshot_on::<SqliteLog>();
}

/// The saved index is sealed in pieces (section 11.4): a load reads it a
/// piece at a time, and a file with a piece missing, moved, repeated,
/// taken from another snapshot or cut off gives no snapshot.
fn pieces_on<L: Ledger>() {
    let rig = Rig::new();
    let (mut v, _, _) = checked::<L>(&rig);
    let rules = ["shipped-rule-hash"];
    let body: Vec<u8> = (0..2 * PIECE_LEN + 5)
        .map(|i| u8::try_from(i % 251).unwrap())
        .collect();
    let seq = v.facts().items().last().unwrap().seq;
    let file = v.dir().join("exact-index");
    v.seal_index_snapshot(seq, &rules, body.clone()).unwrap();
    let original = fs::read(&file).unwrap();
    // The header, the 19 bytes drawn for this snapshot, then three pieces
    // with a 16-byte tag each.
    let start = "pneuma-snapshot/1".len() + 1 + "exact-index".len() + 1 + 8 + PIECE_PREFIX_LEN;
    let sealed = PIECE_LEN + 16;
    assert_eq!(original.len(), start + body.len() + 3 * 16);
    assert!(original.starts_with(b"pneuma-snapshot/1\0exact-index\0"));

    let mut pieces = v.open_index_pieces(&rules).unwrap().unwrap();
    let mut lens = Vec::new();
    let mut read = Vec::new();
    while let Some(piece) = pieces.next_piece().unwrap() {
        lens.push(piece.len());
        read.extend_from_slice(&piece);
    }
    assert_eq!(lens, [PIECE_LEN, PIECE_LEN, 5]);
    assert_eq!(read, body);
    drop(pieces);
    assert_eq!(
        v.open_index_snapshot(&rules).unwrap().unwrap().as_slice(),
        body
    );

    // Another snapshot of the same body, seq and rules: only the bytes
    // drawn for it differ.
    v.seal_index_snapshot(seq, &rules, body.clone()).unwrap();
    let other = fs::read(&file).unwrap();
    assert_ne!(other[..start], original[..start]);

    let piece = |of: &[u8], i: usize| {
        of[start + i * sealed..(start + (i + 1) * sealed).min(of.len())].to_vec()
    };
    let build = |parts: &[Vec<u8>]| [original[..start].to_vec(), parts.concat()].concat();
    let own = |i: usize| piece(&original, i);
    for (what, damaged) in [
        ("the first piece missing", build(&[own(1), own(2)])),
        ("a middle piece missing", build(&[own(0), own(2)])),
        ("two pieces swapped", build(&[own(1), own(0), own(2)])),
        ("a piece repeated", build(&[own(0), own(1), own(1), own(2)])),
        ("cut off after a whole piece", build(&[own(0), own(1)])),
        (
            "cut off inside the last piece",
            original[..original.len() - 1].to_vec(),
        ),
        (
            "another snapshot's piece",
            build(&[own(0), piece(&other, 1), own(2)]),
        ),
        ("only its header", original[..start].to_vec()),
        ("less than its header", original[..start - 1].to_vec()),
        (
            "the first format's bytes",
            map_file("exact-index", seq.0, &body, &rig.keys().snapshot),
        ),
    ] {
        fs::write(&file, &damaged).unwrap();
        assert!(v.open_index_snapshot(&rules).unwrap().is_none(), "{what}");
    }

    // The pieces before a wrong one are given, so a reader must keep
    // nothing of them: here the first opens and the second is refused.
    fs::write(&file, build(&[own(0), own(2)])).unwrap();
    let mut pieces = v.open_index_pieces(&rules).unwrap().unwrap();
    assert_eq!(pieces.next_piece().unwrap().unwrap().len(), PIECE_LEN);
    assert_eq!(pieces.next_piece().err(), Some(VaultError::OpenFailed));
    assert_eq!(pieces.next_piece().err(), Some(VaultError::OpenFailed));
    drop(pieces);

    fs::write(&file, &original).unwrap();
    assert!(v.open_index_snapshot(&rules).unwrap().is_some());
}

#[test]
fn an_index_snapshot_is_read_in_pieces_and_a_wrong_piece_gives_none() {
    pieces_on::<MemLog>();
    pieces_on::<SqliteLog>();
}

#[test]
fn the_index_check_refuses_entries_with_the_wrong_seq_or_log_id() {
    let rig = Rig::new();
    let (mut v, cp, batches) = checked::<MemLog>(&rig);
    let h = v.log().handle();
    let record = &batches[2].blobs[0].0;
    let at = seq_of(v.log(), record);
    assert!(at > cp.size);
    assert_eq!(v.check_index_log(), Ok(()));
    assert!(v.facts().by_id(record).is_some());

    let line = line_at(v.log(), at);
    let entry = entry_of(&line);
    let mut wrong_seq = pneuma_log::Entry::parse(entry.as_bytes()).unwrap();
    wrong_seq.seq = if at.is_multiple_of(10) {
        at + 1
    } else {
        at - 1
    };
    let wrong_log = bump_after(entry, "\"log\":\"sha256:");
    for (field, edited) in [("seq", wrong_seq.canonical()), ("log id", wrong_log)] {
        h.edit(entry, &edited);
        v = v.reopen(&shipped).unwrap();
        assert!(v.open_check().root, "{field}");
        assert!(v.facts().by_id(record).is_none(), "{field}");
        assert_eq!(v.check_index_log(), Err(VaultError::DamagedLog), "{field}");
        h.clear();
    }
}

fn hidden_row_on<L: Ledger>() {
    let rig = Rig::new();
    let mut v = rig.init::<Edited<L>>(Ticks::default());
    let h = v.log().handle();
    let batch = capture(&mut v, 1);
    v.write_capture(&batch).unwrap();
    let (turn, blob) = &batch.blobs[1];
    let file = blob_folder(&rig.dir(), turn).join(blob.id.to_hex());
    // A committed record whose object row is gone: the start-up keeps its
    // blob and its data key, and its hit fails.
    h.hide(turn.as_str());
    v = v.reopen(&shipped).unwrap();
    assert!(file.exists());
    assert!(rig.keys().data.contains_key(&blob.id));
    assert_ne!(v.verify_hit(turn), Ok(HitCheck::Verified));
    // With the row back, the blob verifies.
    h.clear();
    v = v.reopen(&shipped).unwrap();
    assert_eq!(v.verify_hit(turn), Ok(HitCheck::Verified));
    assert_eq!(v.open_blob(turn).unwrap().0, BlobState::Live);
}

#[test]
fn a_record_whose_object_row_is_gone_keeps_its_blob_and_data_key() {
    hidden_row_on::<MemLog>();
    hidden_row_on::<SqliteLog>();
}

fn damage_on<L: Ledger>() {
    let rig = Rig::new();
    let mut v = rig.init::<Edited<L>>(Ticks::default());
    let h = v.log().handle();
    let kept = capture(&mut v, 1);
    v.write_capture(&kept).unwrap();
    // A blob left by a crash before commit, with its data key.
    let orphan = capture(&mut v, 2);
    rig.stop.at(BatchStep::KeysWritten);
    assert!(v.write_capture(&orphan).is_err());
    let (record, blob) = &orphan.blobs[0];
    let folder = blob_folder(&rig.dir(), record);
    // While the open-time check finds damage, the sweep removes nothing.
    let at = seq_of(v.log(), &kept.blobs[0].0);
    let entry = entry_of(&line_at(v.log(), at)).to_string();
    h.edit(&entry, &bump_after(&entry, "\"received_at\":\""));
    v = v.reopen(&shipped).unwrap();
    assert!(v.open_check().broken.is_some());
    assert!(folder.exists());
    assert!(rig.keys().data.contains_key(&blob.id));
    // An object that fails its check is damage too.
    h.clear();
    let line = line_at(v.log(), seq_of(v.log(), &kept.blobs[1].0));
    let object = object_of(&line).to_string();
    h.edit(&object, &bump_after(&object, "\"hash\":\"sha256:"));
    v = v.reopen(&shipped).unwrap();
    assert_eq!(v.open_check().broken, None);
    assert!(folder.exists());
    // Undamaged, the next start-up sweeps the orphan.
    h.clear();
    v = v.reopen(&shipped).unwrap();
    assert!(!folder.exists());
    assert!(!rig.keys().data.contains_key(&blob.id));
    drop(v);
}

#[test]
fn the_sweep_removes_nothing_while_the_open_time_check_finds_damage() {
    damage_on::<MemLog>();
    damage_on::<SqliteLog>();
}

fn chain_on<L: Ledger>() {
    let rig = Rig::new();
    let mut v = rig.init::<Edited<L>>(Ticks::default());
    let h = v.log().handle();
    let batch = capture(&mut v, 1);
    v.write_capture(&batch).unwrap();
    let at = head(v.log());
    assert_eq!(
        v.open_check(),
        &OpenCheck {
            checkpoint: None,
            root: true,
            broken: None,
            tail: at,
        }
    );
    let ids = records(&v);
    check_hits(&v, &ids, |_, _| HitCheck::Verified);
    // With no checkpoint, the chain is checked from the first entry, whose
    // prev is the log id.
    let entry = entry_of(&line_at(v.log(), 1)).to_string();
    h.edit(&entry, &bump_after(&entry, "\"prev\":\""));
    v = v.reopen(&shipped).unwrap();
    assert_eq!(v.open_check().broken, Some(1));
    check_hits(&v, &ids, |_, _| HitCheck::Unverified);
    h.clear();
    let turn = seq_of(v.log(), &batch.blobs[1].0);
    let entry = entry_of(&line_at(v.log(), turn)).to_string();
    h.edit(&entry, &bump_after(&entry, "\"received_at\":\""));
    v = v.reopen(&shipped).unwrap();
    assert_eq!(v.open_check().broken, Some(turn + 1));
    check_hits(&v, &ids, |_, seq| {
        if seq >= turn {
            HitCheck::Unverified
        } else {
            HitCheck::Verified
        }
    });
}

#[test]
fn with_no_checkpoint_entries_are_checked_along_the_chain_from_the_first() {
    chain_on::<MemLog>();
    chain_on::<SqliteLog>();
}

/// A SQLite vault with captures 1 and 2, a checkpoint, then capture 3,
/// closed; its records and the checkpoint.
fn closed_sqlite_vault(rig: &Rig) -> (Vec<CaptureBatch>, CheckpointInfo) {
    let mut v = rig.init::<SqliteLog>(Ticks::default());
    let mut batches = Vec::new();
    for n in [1, 2] {
        let batch = capture(&mut v, n);
        v.write_capture(&batch).unwrap();
        batches.push(batch);
    }
    drop(v);
    let clock = Ticks::default();
    clock.now_from(100);
    let mut log = SqliteLog::open(&rig.dir().join(STORE), Box::new(clock.clone())).unwrap();
    let cp = pneuma_store::LogWrite::checkpoint(&mut log, &signer()).unwrap();
    drop(log);
    let mut v =
        Vault::<SqliteLog>::open(&rig.dir(), rig.seams(b"after"), Box::new(clock), &shipped)
            .unwrap();
    let batch = capture(&mut v, 3);
    v.write_capture(&batch).unwrap();
    batches.push(batch);
    drop(v);
    (batches, cp)
}

/// Every pneuma record's id, from the log's lines.
fn record_ids(log: &dyn LogRead) -> Vec<RecordId> {
    lines(log)
        .into_iter()
        .filter(|(_, line)| line.contains("\"pneuma/0\"") && line.starts_with("{\"entry\":"))
        .map(|(_, line)| {
            let entry = pneuma_log::Entry::parse(entry_of(&line).as_bytes()).unwrap();
            RecordId::parse(&entry.reference).unwrap()
        })
        .collect()
}

/// Copy the vault folder, replace `from` with `to` in the copy's
/// `log.db`, and open the copy.
fn edited_copy(rig: &Rig, name: &str, from: &str, to: &str) -> Vault<SqliteLog> {
    let copy = rig.root.path().join(name);
    copy_dir(&rig.dir(), &copy);
    let wal = copy.join(STORE).join("log.db-wal");
    assert!(!wal.exists() || fs::metadata(&wal).unwrap().len() == 0);
    let found = edit_file(
        &copy.join(STORE).join("log.db"),
        from.as_bytes(),
        to.as_bytes(),
    );
    assert!(found >= 1, "{from}");
    let clock = Ticks::default();
    clock.now_from(500);
    Vault::<SqliteLog>::open(&copy, rig.seams(name.as_bytes()), Box::new(clock), &shipped).unwrap()
}

#[test]
fn an_edited_object_row_in_a_copy_of_log_db_fails_only_its_own_hit() {
    let rig = Rig::new();
    let (batches, _) = closed_sqlite_vault(&rig);
    let reader = pneuma_store::SqliteReader::open(&rig.dir().join(STORE)).unwrap();
    let turn2 = batches[1].blobs[1].0.clone();
    let line = line_at(&reader, seq_of(&reader, &turn2));
    let ids = record_ids(&reader);
    drop(reader);
    let object = object_of(&line);
    let v = edited_copy(
        &rig,
        "copy",
        object,
        &bump_after(object, "\"hash\":\"sha256:"),
    );
    assert!(v.open_check().root);
    assert!(v.facts().by_id(&turn2).is_none());
    check_hits(&v, &ids, |id, _| {
        if *id == turn2 {
            HitCheck::ObjectAltered
        } else {
            HitCheck::Verified
        }
    });
}

#[test]
fn an_edited_entry_in_a_copy_of_log_db_fails_the_open_time_check() {
    let rig = Rig::new();
    let (batches, cp) = closed_sqlite_vault(&rig);
    let reader = pneuma_store::SqliteReader::open(&rig.dir().join(STORE)).unwrap();
    let turn1 = &batches[0].blobs[1].0;
    let entry = entry_of(&line_at(&reader, seq_of(&reader, turn1))).to_string();
    let ids = record_ids(&reader);
    assert_eq!(ids.len(), 6 + 9);
    drop(reader);
    let v = edited_copy(
        &rig,
        "copy",
        &entry,
        &bump_after(&entry, "\"received_at\":\""),
    );
    assert!(!v.open_check().root);
    check_hits(&v, &ids, |_, seq| {
        if seq <= cp.size {
            HitCheck::Unverified
        } else {
            HitCheck::Verified
        }
    });
}

fn export_on<L: Ledger>() {
    let rig = Rig::new();
    let mut v = rig.init::<L>(Ticks::default());
    let batch = capture(&mut v, 1);
    v.write_capture(&batch).unwrap();
    let turn = batch.blobs[1].0.clone();
    let below = format!("{}5", &LIMIT[..LIMIT.len() - 1]);
    let codes: RecordCodes = BTreeMap::from([
        (
            turn.clone(),
            BTreeMap::from([
                ("text".to_string(), "18340530".to_string()),
                ("largest".to_string(), below.clone()),
                ("none".to_string(), "0".to_string()),
            ]),
        ),
        (batch.blobs[0].0.clone(), BTreeMap::new()),
    ]);
    let out = rig.root.path().join("export");
    rig.syncs.take();
    let info = v.export(&out, &codes).unwrap();
    assert_eq!(info.manifest.size, head(v.log()));
    assert_eq!((info.codes, info.rules), (2, 6));
    let report = verify_export_dir(&out, VerifyOptions::default()).unwrap();
    assert!(report.findings.is_empty(), "{:?}", report.findings);
    let syncs = rig.syncs.take();
    assert_eq!(
        syncs[syncs.len() - 2..],
        [
            Synced::File(out.join(format!(".{EXPORT_FILE}.tmp"))),
            Synced::File(out.clone()),
        ]
    );
    let text = fs::read_to_string(out.join(EXPORT_FILE)).unwrap();
    let file: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(file["profile"], "pneuma/0");
    assert_eq!(file["size"], head(v.log()).to_string());
    // The records come in id order, so the turn's place is its id's.
    let at = usize::from(turn > batch.blobs[0].0);
    assert_eq!(file["codes"][at]["record"], turn.as_str());
    assert_eq!(file["codes"][at]["codes"]["text"], "18340530");
    assert_eq!(file["codes"][at]["codes"]["largest"], below.as_str());
    assert_eq!(file["codes"][at]["codes"]["none"], "0");
    assert_eq!(file["codes"][1 - at]["codes"], serde_json::json!({}));
    let rules: Vec<serde_json::Value> = v
        .facts()
        .upto(Seq(u64::MAX))
        .iter()
        .filter(|i| i.record.kind == Kind::Rules)
        .map(|i| {
            serde_json::json!({
                "record": i.id.as_str(),
                "seq": i.seq.0.to_string(),
                "set": i.record.subject.key,
                "hash": i.record.data.get("hash").unwrap().as_text().unwrap(),
            })
        })
        .collect();
    assert_eq!(file["rules"], serde_json::Value::Array(rules));
    // Canonical: the bytes are the canonical form of what they hold.
    assert!(!text.contains(' ') && !text.ends_with('\n'));

    // Refusals, before anything is written.
    let unknown = RecordId::parse(&format!("sha256:{}", "cd".repeat(32))).unwrap();
    let bad = |record: &RecordId, name: &str, code: &str| -> RecordCodes {
        BTreeMap::from([(
            record.clone(),
            BTreeMap::from([(name.to_string(), code.to_string())]),
        )])
    };
    let refused = rig.root.path().join("refused");
    let too_long = format!("{LIMIT}0");
    for codes in [
        bad(&turn, "text", ""),
        bad(&turn, "text", "01"),
        bad(&turn, "text", "00"),
        bad(&turn, "text", "1a"),
        bad(&turn, "text", "-1"),
        bad(&turn, "text", LIMIT),
        bad(&turn, "text", &too_long),
        bad(&turn, "", "1"),
        bad(&unknown, "text", "1"),
    ] {
        assert_eq!(v.export(&refused, &codes).err(), Some(VaultError::BadCode));
        assert!(!refused.exists());
    }
    // An export to a path that exists: CER's refusal.
    assert_eq!(
        v.export(&out, &BTreeMap::new()).err(),
        Some(VaultError::Store("S_EXISTS"))
    );
}

#[test]
fn an_export_is_cer_s_with_codes_and_rule_sets_beside_it() {
    export_on::<MemLog>();
    export_on::<SqliteLog>();
}

#[test]
fn a_log_longer_than_two_chunks_is_read_whole_and_in_order() {
    // The open reads the log in chunks of 1,024 lines, each read while the
    // one before is checked and applied while the next is: a log of more
    // than two chunks takes every path.
    let rig = Rig::new();
    let mut v = rig.init::<SqliteLog>(Ticks::default());
    for batch in 0..23_u64 {
        let events: Vec<_> = (0..100)
            .map(|n| setting(1_000 + batch * 100 + n, "on", &[]))
            .collect();
        v.append_events(&events).unwrap();
    }
    let held = |v: &Vault<SqliteLog>| -> Vec<(u64, RecordId)> {
        v.facts()
            .upto(Seq(u64::MAX))
            .iter()
            .map(|i| (i.seq.0, i.id.clone()))
            .collect()
    };
    let before = held(&v);
    assert!(LogRead::head(v.log()).unwrap().seq > 2 * 1024);
    assert_eq!(
        before.iter().map(|(_, id)| id.clone()).collect::<Vec<_>>(),
        record_ids(v.log())
    );
    assert!(before.windows(2).all(|w| w[0].0 < w[1].0));
    drop(v);
    let clock = Ticks::default();
    clock.now_from(100_000);
    let v = Vault::<SqliteLog>::open(&rig.dir(), rig.seams(b"again"), Box::new(clock), &shipped)
        .unwrap();
    assert_eq!(held(&v), before);
    // The chain holds across every chunk: each record checks as verified.
    for (_, id) in &before {
        assert_eq!(v.verify_hit(id).unwrap(), HitCheck::Verified, "{id}");
    }
}
