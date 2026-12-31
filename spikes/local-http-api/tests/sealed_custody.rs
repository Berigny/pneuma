//! Synthetic custody trial using the vault's existing blob record and erasure paths.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use pneuma_profile::{
    seal, Actor, Content, Data, FactLog, Kind, Record, RecordId, Seq, Subject, SubjectType,
};
use pneuma_state::State;
use pneuma_store::{
    open_for_sync, verify_store, Item, LogRead, LogWrite, Signer, SqliteLog, SystemClock,
};
use pneuma_vault::{
    blob_folder, content_hash, open_blob, open_keys, open_snapshot, restore, sync_durable,
    AnchorFile, BlobId, BlobState, CaptureBatch, Derived, ErasureReason, FileKeyStore, HitCheck,
    Key, KeyStore, NoFaults, OsEntropy, RecordCodes, RecoverySecret, RestoreCheck, Seams,
    SyncDurable, Vault, VaultError, X25519Seal, STORE,
};
use serde_json::{json, Value};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;
type DiskVault = Vault<SqliteLog>;

const PERSON: &str = "human:1234567890abcdef1234567890abcdef";
const INSTANCE: &str = "did:pneuma:local:19aab42c97db49088fb1397aac027951";
const AT: &str = "2025-06-01T00:00:00.000Z";
const SCHEMA: &str = "trial/sealed-payload@1";
const INDEX: &str = "custody-refs";
const CANARIES: [&str; 5] = [
    "Custody canary attics use a chalk compass.",
    "Custody canary aprons point to the lantern shelf.",
    "Custody canary folding spoons stay under the tram map.",
    "Custody canary violet rulers wait beside the easel.",
    "Custody canary paper pedals stay in the green case.",
];

fn key_store(vault: &Path, keys: &Path) -> TestResult<FileKeyStore<SyncDurable>> {
    Ok(FileKeyStore::open(keys, &[vault], SyncDurable)?)
}

fn seams(vault: &Path, keys: &Path) -> TestResult<Seams> {
    Ok(Seams {
        keys: Box::new(key_store(vault, keys)?),
        entropy: Box::new(OsEntropy),
        durable: Box::new(SyncDurable),
        faults: Box::new(NoFaults),
    })
}

fn rules(seq: Seq, time: pneuma_profile::Timestamp) -> Vec<Record> {
    pneuma_decide::shipped()
        .expect("shipped rules")
        .records(seq, time)
}

fn open(vault: &Path, keys: &Path) -> TestResult<DiskVault> {
    Ok(Vault::open(
        vault,
        seams(vault, keys)?,
        Box::new(SystemClock),
        &rules,
    )?)
}

struct Payload {
    record: RecordId,
    blob: BlobId,
    ciphertext: Vec<u8>,
    digest: String,
}

fn capture(vault: &mut DiskVault, n: usize, text: &str) -> TestResult<Payload> {
    let plain = vault.plain(text.as_bytes(), Vec::new(), text.as_bytes())?;
    let digest = plain.content_hash()?;
    let key = format!("{n:032x}");
    let counts = || {
        Data::map(
            [
                "bearer",
                "jwt",
                "private-key",
                "provider-key",
                "secret-assign",
                "url-userinfo",
            ]
            .map(|name| (name, Data::text("0"))),
        )
    };
    let record = Record {
        kind: Kind::Turn,
        subject: Subject {
            kind: SubjectType::SelfKey,
            key: key.clone(),
        },
        actor: Actor::Service,
        at: AT.into(),
        prev: Vec::new(),
        content: Content::Blob {
            hash: digest.clone(),
        },
        data: Data::map([
            ("client", Data::text("other")),
            ("scope", Data::text("11111111111111111111111111111111")),
            ("session", Data::text("22222222222222222222222222222222")),
            ("turn", Data::text(key)),
            ("path", Data::text("hook-stop")),
            ("prompt", Data::set([])),
            ("previous", Data::set([])),
            ("labels", Data::set([Data::text("client")])),
            (
                "screen",
                Data::map([
                    ("version", Data::text("1")),
                    ("redacted", counts()),
                    ("leftovers", counts()),
                ]),
            ),
            ("flags", Data::set([])),
        ]),
    };
    let (id, _) = seal(&record)?;
    let sealed = vault.seal_blob(&plain, &id)?;
    let blob = sealed.id;
    let written = vault.write_capture(&CaptureBatch {
        records: vec![record],
        blobs: vec![(id.clone(), sealed)],
    })?;
    assert_eq!(written.receipts()[0].reference, id.as_str());
    let ciphertext = fs::read(blob_folder(vault.dir(), &id).join(blob.to_hex()))?;
    Ok(Payload {
        record: id,
        blob,
        ciphertext,
        digest,
    })
}

// The existing custody API needs a recognised blob profile. These signed
// application objects link to it using only identifiers and a salted digest.
// The fixed JSON envelope uses ASCII member names and has no JSON numbers.
fn descriptor(
    log: &mut SqliteLog,
    signer: &dyn Signer,
    slot: &str,
    payload: &Payload,
    prev: &[String],
) -> TestResult<String> {
    let mut fields = json!({
        "format": "1", "instance": INSTANCE, "log": log.log_id(), "payload": payload.record.as_str(),
        "digest": payload.digest,
    });
    fields.sort_all_objects();
    let mut object = json!({
        "v": "evidence/0", "op": "assert", "at": AT, "prev": prev,
        "actor": {"kind": "human", "id": PERSON},
        "subject": {"system": "trial", "type": "custody", "key": slot},
        "schema": {"ref": SCHEMA, "hash": content_hash(SCHEMA.as_bytes())},
        "content": {
            "media_type": "application/json",
            "hash": content_hash(fields.to_string().as_bytes()), "inline": fields,
        },
    });
    object.sort_all_objects();
    let id = content_hash(object.to_string().as_bytes());
    object["id"] = json!(id);
    let raw = object.to_string();
    let author = signer.sign(&id, "author", &log.genesis().signer, AT)?;
    log.commit(&[
        Item::Object {
            bytes: raw.as_bytes(),
            if_heads: Some(prev),
        },
        Item::Attestation {
            line: author.as_bytes(),
        },
    ])?;
    Ok(id)
}

fn withdraw(vault: &mut DiskVault, id: &RecordId) -> TestResult {
    vault.append_events(&[Record {
        kind: Kind::Act,
        subject: Subject {
            kind: SubjectType::Record,
            key: id.to_string(),
        },
        actor: Actor::Human { id: PERSON.into() },
        at: AT.into(),
        prev: Vec::new(),
        content: Content::Inline(Data::map([
            ("act", Data::text("withdraw")),
            ("with", Data::set([])),
        ])),
        data: Data::map(Vec::<(String, Data)>::new()),
    }])?;
    Ok(())
}

fn body(vault: &DiskVault, descriptor: &str) -> TestResult<Option<Vec<u8>>> {
    let log = vault.log();
    assert!(verify_store(log.dir(), Default::default())?.ok());
    let signer = vault.store_signer()?.expect("vault sponsor");
    assert_eq!(signer.public_key(), log.genesis().key);
    let held = log.object(descriptor)?.expect("held application record");
    let object: Value = serde_json::from_str(&held.bytes)?;
    assert_eq!(object["schema"]["ref"], SCHEMA);
    let inline = &object["content"]["inline"];
    assert_eq!(inline["instance"], INSTANCE);
    assert_eq!(inline["log"], log.log_id());
    assert!(log.attestations(descriptor)?.iter().any(|line| {
        serde_json::from_str::<Value>(&line.line).is_ok_and(|a| {
            a["object"] == descriptor
                && a["key"] == signer.public_key()
                && a["signer"] == log.genesis().signer
                && a["purpose"] == "author"
        })
    }));
    let id = RecordId::parse(inline["payload"].as_str().expect("carrier id")).expect("record id");
    let carrier = vault.facts().by_id(&id).expect("recognised carrier");
    let Content::Blob { hash } = &carrier.record.content else {
        panic!("carrier has no sealed body");
    };
    assert_eq!(inline["digest"], *hash);
    let state = State::as_of(
        vault.facts(),
        Seq(log.head()?.seq),
        pneuma_decide::shipped()?,
    )?;
    let view = state.record(&id).expect("carrier state");
    if view.withdrawn || view.erased || view.tainted || vault.verify_hit(&id)? != HitCheck::Verified
    {
        return Ok(None);
    }
    let (status, bytes) = vault.open_blob(&id)?;
    assert_eq!(status, BlobState::Live);
    Ok(bytes.map(|bytes| bytes.to_vec()))
}

#[derive(Clone)]
struct Index {
    seq: u64,
    ids: BTreeSet<RecordId>,
}

impl Derived for Index {
    fn role(&self) -> &str {
        INDEX
    }
    fn drop_record(&mut self, id: &RecordId) {
        self.ids.remove(id);
    }
    fn snapshot(&self) -> (u64, Vec<u8>) {
        let ids: Vec<_> = self.ids.iter().map(RecordId::as_str).collect();
        (
            self.seq,
            serde_json::to_vec(&ids).expect("record ids encode"),
        )
    }
}

fn erase(vault: DiskVault, id: &RecordId, index: &mut Index) -> TestResult<DiskVault> {
    let result = vault.erase(
        id,
        &ErasureReason {
            by: PERSON.into(),
            kept: None,
        },
        &X25519Seal,
        &mut [index],
    );
    result.result?;
    Ok(result.vault.expect("erasure reopened the vault"))
}

fn copy_tree(from: &Path, to: &Path) -> TestResult {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

fn no_plaintext(bytes: &[u8]) {
    for (n, canary) in CANARIES.iter().enumerate() {
        assert!(
            !bytes.windows(canary.len()).any(|w| w == canary.as_bytes()),
            "plaintext canary {n}"
        );
    }
}

fn scan(path: &Path) -> TestResult {
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            scan(&entry.path())?;
        } else {
            no_plaintext(&fs::read(entry.path())?);
        }
    }
    Ok(())
}

fn check_suppression(vault: &DiskVault, ids: &[String], payloads: &[Payload]) -> TestResult {
    for n in [0, 2, 3] {
        assert!(body(vault, &ids[n])?.is_none());
    }
    for n in [0, 2] {
        assert!(vault.is_erased(&payloads[n].record));
        assert_eq!(
            vault.open_blob(&payloads[n].record)?,
            (BlobState::Erased, None)
        );
        assert!(!blob_folder(vault.dir(), &payloads[n].record).exists());
    }
    // The withdrawn anchor still has ciphertext. The verified read excludes it.
    assert_eq!(vault.open_blob(&payloads[3].record)?.0, BlobState::Live);
    for n in [1, 4] {
        assert_eq!(
            body(vault, &ids[n])?.as_deref(),
            Some(CANARIES[n].as_bytes())
        );
    }
    Ok(())
}

fn check_keys(vault: &Path, keys: &Path, payloads: &[Payload]) -> TestResult {
    let store = key_store(vault, keys)?;
    let held = open_keys(vault, &store)?;
    assert_eq!(store.generations()?, vec![held.generation]);
    assert_eq!(held.data.len(), 3);
    for n in [0, 2] {
        let payload = &payloads[n];
        assert!(!held.data.contains_key(&payload.blob));
        for key in held.data.values() {
            assert!(open_blob(&payload.ciphertext, &payload.blob, &payload.record, key).is_err());
        }
    }
    let (_, snapshot) = open_snapshot(&fs::read(vault.join(INDEX))?, INDEX, &held.snapshot)?;
    no_plaintext(&snapshot);
    let ids: Vec<String> = serde_json::from_slice(&snapshot)?;
    assert_eq!(
        ids,
        [1, 3, 4]
            .into_iter()
            .map(|n| payloads[n].record.to_string())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>()
    );
    Ok(())
}

#[test]
fn sealed_payloads_follow_suppression_during_witnessed_restore() -> TestResult {
    let root = tempfile::tempdir()?;
    let vault_dir = root.path().join("vault");
    let keys = root.path().join("keys");
    let secret = RecoverySecret::new(&[73; 32])?;
    let missing = root.path().join("missing-copy");
    fs::create_dir(&missing)?;
    let mut empty = key_store(&missing, &root.path().join("empty-keys"))?;
    assert_eq!(
        restore(&missing, &secret, &mut empty),
        Err(VaultError::Missing)
    );
    assert!(empty.generations()?.is_empty());
    fs::create_dir(&vault_dir)?;
    let mut vault = DiskVault::init(
        &vault_dir,
        seams(&vault_dir, &keys)?,
        Box::new(SystemClock),
        "custody-trial",
        &Key::new(&[29; 32])?,
        secret.public(),
        &rules,
    )?;
    let payloads = CANARIES
        .iter()
        .enumerate()
        .map(|(n, text)| capture(&mut vault, n + 1, text))
        .collect::<TestResult<Vec<_>>>()?;
    for (canary, payload) in CANARIES.iter().zip(&payloads) {
        assert_ne!(payload.digest, content_hash(canary.as_bytes()));
        no_plaintext(&payload.ciphertext);
    }
    let sponsor = vault.store_signer()?.expect("signer");
    drop(vault);

    let mut log = SqliteLog::open(&vault_dir.join(STORE), Box::new(SystemClock))?;
    let mut ids = Vec::new();
    for (n, slot) in [
        "identity",
        "identity",
        "anchor-remove",
        "anchor-close",
        "anchor-keep",
    ]
    .into_iter()
    .enumerate()
    {
        ids.push(descriptor(
            &mut log,
            &sponsor,
            slot,
            &payloads[n],
            if n == 1 { &ids[..1] } else { &[] },
        )?);
    }
    sync_durable(&open_for_sync(&log.dir().join("log.db-wal"))?)?;
    drop(log);

    let mut vault = open(&vault_dir, &keys)?;
    for (id, canary) in ids.iter().zip(CANARIES) {
        assert_eq!(body(&vault, id)?.as_deref(), Some(canary.as_bytes()));
    }
    let entries = usize::try_from(vault.log().head()?.seq)?;
    for (_, line) in vault.log().lines(1, entries)? {
        no_plaintext(line.as_bytes());
    }
    let direct = RecordId::parse(&ids[0]).expect("application record id");
    let refused = vault.erase(
        &direct,
        &ErasureReason {
            by: PERSON.into(),
            kept: None,
        },
        &X25519Seal,
        &mut [],
    );
    assert!(matches!(refused.result, Err(VaultError::UnknownRecord)));
    vault = refused.vault.expect("refusal kept the vault");
    vault.checkpoint(&sponsor)?;
    vault.seal_map()?;
    no_plaintext(&fs::read(vault.log().dir().join("log.db-wal"))?);
    drop(vault);

    let mut vault = open(&vault_dir, &keys)?;
    let seq = vault.facts().items().last().expect("carrier fact").seq;
    let initial = Index {
        seq: seq.0,
        ids: payloads.iter().map(|p| p.record.clone()).collect(),
    };
    vault.seal_index_snapshot(seq, &[], initial.snapshot().1)?;
    let before_index = vault.open_index_snapshot(&[])?.expect("checked index");
    no_plaintext(&before_index);
    vault.export(&root.path().join("before-export"), &RecordCodes::new())?;
    drop(vault);
    scan(&vault_dir)?;
    scan(&keys)?;
    scan(&root.path().join("before-export"))?;

    let stale = root.path().join("stale-copy");
    copy_tree(&vault_dir, &stale)?;
    let mut original_index = initial.clone();
    let mut vault = open(&vault_dir, &keys)?;
    withdraw(&mut vault, &payloads[3].record)?;
    vault = erase(vault, &payloads[0].record, &mut original_index)?;
    vault = erase(vault, &payloads[2].record, &mut original_index)?;
    vault.checkpoint(&sponsor)?;
    no_plaintext(&fs::read(vault.log().dir().join("log.db-wal"))?);
    let witness = root.path().join("current-witness");
    vault.write_anchor_file(&witness)?;
    let witness_bytes = fs::read(&witness)?;
    no_plaintext(&witness_bytes);
    let anchor = AnchorFile::parse(&witness_bytes)?;
    drop(vault);

    let vault = open(&vault_dir, &keys)?;
    assert!(vault.open_index_snapshot(&[])?.is_none());
    check_suppression(&vault, &ids, &payloads)?;
    vault.export(&root.path().join("after-export"), &RecordCodes::new())?;
    drop(vault);
    scan(&vault_dir)?;
    scan(&keys)?;
    scan(&root.path().join("after-export"))?;
    check_keys(&vault_dir, &keys, &payloads)?;

    let current = root.path().join("current-copy");
    let current_keys = root.path().join("current-keys");
    copy_tree(&vault_dir, &current)?;
    let mut store = key_store(&current, &current_keys)?;
    assert!(store.generations()?.is_empty());
    assert_eq!(restore(&current, &secret, &mut store)?.generation, 3);
    let vault = DiskVault::open_with_anchor_file(
        &current,
        seams(&current, &current_keys)?,
        Box::new(SystemClock),
        &rules,
        &anchor,
        &X25519Seal,
        &mut [],
    )?;
    assert!(matches!(vault.restore_check(), RestoreCheck::Checked(verdict) if verdict.holds()));
    assert_eq!(
        vault
            .store_signer()?
            .expect("restored sponsor")
            .public_key(),
        sponsor.public_key()
    );
    check_suppression(&vault, &ids, &payloads)?;
    drop(vault);
    check_keys(&current, &current_keys, &payloads)?;
    scan(&current)?;
    scan(&current_keys)?;

    let stale_keys = root.path().join("stale-keys");
    let mut store = key_store(&stale, &stale_keys)?;
    assert!(store.generations()?.is_empty());
    assert_eq!(restore(&stale, &secret, &mut store)?.generation, 1);
    let unchecked = open(&stale, &stale_keys)?;
    assert!(matches!(
        unchecked.restore_check(),
        RestoreCheck::Unchecked(_)
    ));
    for n in [0, 2, 3] {
        assert_eq!(
            body(&unchecked, &ids[n])?.as_deref(),
            Some(CANARIES[n].as_bytes())
        );
    }
    drop(unchecked);

    let mut restored_index = initial;
    let restored = DiskVault::open_with_anchor_file(
        &stale,
        seams(&stale, &stale_keys)?,
        Box::new(SystemClock),
        &rules,
        &anchor,
        &X25519Seal,
        &mut [&mut restored_index],
    )?;
    assert!(matches!(restored.restore_check(), RestoreCheck::Behind {
        reapplied, acts: pneuma_vault::ActsAgain::Written(acts), ..
    } if reapplied.len() == 2 && acts.len() == 1));
    check_suppression(&restored, &ids, &payloads)?;
    drop(restored);
    let restored = open(&stale, &stale_keys)?;
    assert!(restored.open_index_snapshot(&[])?.is_none());
    check_suppression(&restored, &ids, &payloads)?;
    drop(restored);
    check_keys(&stale, &stale_keys, &payloads)?;
    scan(&stale)?;
    scan(&stale_keys)?;
    Ok(())
}
