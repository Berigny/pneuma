//! E53-T03. Two offline devices provisioned with the same synthetic vault.
//! Only the opt-in folder contains exchanged data. All other folders are local.
#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used)]

#[path = "../../../crates/pneuma-verify/tests/common/mod.rs"]
mod fixture;

use fixture::{id, key32, of_record, seams, shipped, vault_dir, words, Session, Ticks};
use pneuma_log::{clock::format_millis, Body, VerifyOptions};
use pneuma_match::Form;
use pneuma_profile::{check_profile, Actor, Content, Data, FactLog, Kind, Record, RecordId, Seq};
use pneuma_recall::{recall, Caller, ExactIndex, MemTexts, Query, Reply};
use pneuma_state::State;
use pneuma_store::{LogRead, SeedSigner, SqliteLog, SqliteReader};
use pneuma_vault::{
    aead, ActsAgain, AnchorFile, BlobState, Entropy, ErasureReason, Key, OsEntropy, RestoreCheck,
    Vault, X25519Seal,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

type Device = Session<SqliteLog>;
const OWNER: &str = "human:adde4205c5ad931b6de19bac3d67701c";
const FILES: [&str; 3] = ["manifest.json", "000001.jsonl", "pneuma.json"];

// One vault identity, two separate, pre-paired routes. No route key
// is sent through the folder. No pairing or discovery protocol here.
struct Route {
    label: &'static str,
    key: Key,
    store_key: String,
    log_id: String,
}

impl Route {
    fn paired(label: &'static str, d: &Device) -> Self {
        Self {
            label,
            key: Key::draw(&mut OsEntropy).unwrap(),
            store_key: d.vault.log().genesis().key.clone(),
            log_id: d.vault.log().log_id().to_string(),
        }
    }

    fn seal(&self, package: &[u8]) -> Vec<u8> {
        let mut nonce = [0; aead::NONCE_LEN];
        OsEntropy.fill(&mut nonce).unwrap();
        let ciphertext = aead::seal(&self.key, &nonce, self.label.as_bytes(), package).unwrap();
        [nonce.to_vec(), ciphertext].concat()
    }

    fn send(&self, device: &mut Device, destination: Option<&Path>) -> Option<u64> {
        let path = destination?;
        let signer = SeedSigner::from_hex(&"5e".repeat(32)).unwrap();
        device.vault.checkpoint(&signer).unwrap();
        let out = tempfile::tempdir().unwrap();
        let local = out.path().join("checkable");
        device.export(&local);
        assert!(pneuma_verify::verify_export(&local).unwrap().passed());
        let files = FILES.map(|name| fs::read(local.join(name)).unwrap());
        let bytes = serde_json::to_vec(&files).unwrap();
        fs::write(path, self.seal(&bytes)).unwrap();
        Some(device.vault.anchor_file().unwrap().size)
    }

    fn open(&self, path: &Path) -> Option<[Vec<u8>; 3]> {
        let bytes = fs::read(path).ok()?;
        let (nonce, body) = bytes.split_at_checked(aead::NONCE_LEN)?;
        let plain = aead::open(
            &self.key,
            nonce.try_into().ok()?,
            self.label.as_bytes(),
            body,
        )
        .ok()?;
        serde_json::from_slice(&plain).ok()
    }

    // No member name comes from the sender. Derive the complete checkpoint
    // (including acts and erasures) from the verified log at the receiver.
    fn receive(&self, path: &Path) -> Option<Verified> {
        let files = self.open(path)?;
        let scratch = tempfile::tempdir().ok()?;
        let dir = scratch.path().join("private");
        fs::create_dir(&dir).ok()?;
        for (name, bytes) in FILES.into_iter().zip(files) {
            fs::write(dir.join(name), bytes).ok()?;
        }
        let report = pneuma_verify::verify_export(&dir).ok()?;
        if !report.passed() || report.unsigned_tail != 2 {
            return None;
        }
        if !pneuma_store::verify_export_dir(&dir, VerifyOptions::default())
            .ok()?
            .ok()
        {
            return None;
        }
        let store = scratch.path().join("checked");
        if !pneuma_store::import(&dir, &store).ok()?.ok() {
            return None;
        }
        let log = SqliteReader::open(&store).ok()?;
        let checkpoint = AnchorFile::of(&log).ok()?;
        if checkpoint.log_id != self.log_id
            || checkpoint.store_key != self.store_key
            || checkpoint.signed_by().is_none()
            || checkpoint.size + 2 != report.as_of.0
        {
            return None;
        }
        let lines = log.lines(1, usize::try_from(checkpoint.size).ok()?).ok()?;
        if lines.len() as u64 != checkpoint.size {
            return None;
        }
        let mut records = BTreeMap::new();
        for (_, line) in &lines {
            let parsed = pneuma_log::parse_line(line.as_bytes()).ok()?;
            if let Body::Object(value) = parsed.body {
                // Genesis and checkpoints live in the store, outside the
                // application's profile. They are verified by the store.
                if let Ok(r) = check_profile(&value) {
                    let rid = RecordId::parse(&parsed.entry.reference)?;
                    if id(&r) != rid {
                        return None;
                    }
                    records.insert(rid, r);
                }
            }
        }
        Some(Verified {
            checkpoint,
            lines,
            records,
        })
    }
}

struct Verified {
    checkpoint: AnchorFile,
    lines: Vec<(u64, String)>,
    records: BTreeMap<RecordId, Record>,
}

#[derive(Default)]
struct Receiver {
    latest: BTreeMap<&'static str, Verified>,
}

impl Receiver {
    fn deliver(&mut self, route: &Route, path: &Path) -> Result<u64, &'static str> {
        let incoming = route.receive(path).ok_or("unverified")?;
        if let Some(prior) = self.latest.get(route.label) {
            if prior.lines.starts_with(&incoming.lines) {
                return Ok(prior.checkpoint.size);
            }
            if !incoming.lines.starts_with(&prior.lines) {
                return Err("fork");
            }
        }
        let size = incoming.checkpoint.size;
        self.latest.insert(route.label, incoming);
        Ok(size)
    }

    // Choose only an extension of every accepted prefix. Two independent
    // branches still expose their conflict for inspection, never an
    // arbitrary winner to recall.
    fn serving_snapshot(&self) -> Option<&Verified> {
        let latest = self.latest.values().max_by_key(|v| v.checkpoint.size)?;
        self.latest
            .values()
            .all(|v| latest.lines.starts_with(&v.lines))
            .then_some(latest)
    }

    fn records(&self) -> BTreeMap<RecordId, &Record> {
        self.latest
            .values()
            .flat_map(|v| v.records.iter().map(|(id, r)| (id.clone(), r)))
            .collect()
    }

    fn place(&self, rid: &RecordId) -> Choice {
        let mut addresses = BTreeSet::new();
        for r in self.records().values() {
            if r.kind == Kind::PlaceClaim
                && r.subject.key == rid.as_str()
                && matches!(r.actor, Actor::Human { .. })
            {
                let Content::Inline(data) = &r.content else {
                    unreachable!()
                };
                if let Some(Data::List(address)) = data.get("address") {
                    if let [a] = address.as_slice() {
                        addresses.insert(a.as_text().unwrap().to_owned());
                    }
                }
            }
        }
        match addresses.len() {
            0 => Choice::Absent,
            1 => Choice::One(addresses.pop_first().unwrap()),
            _ => Choice::Undecided,
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
enum Choice {
    Absent,
    One(String),
    Undecided,
}

fn event(d: &mut Device, kind: Kind, body: Data) -> RecordId {
    let record = Record {
        kind,
        subject: of_record(&d.turns[1]),
        actor: Actor::Human { id: OWNER.into() },
        at: format_millis(d.vault.last_received()),
        prev: vec![],
        content: Content::Inline(body),
        data: Data::map(Vec::<(String, Data)>::new()),
    };
    let rid = id(&record);
    d.vault.append_events(&[record]).unwrap();
    d.grade();
    rid
}

fn claim(d: &mut Device, address: &str) -> RecordId {
    event(
        d,
        Kind::PlaceClaim,
        Data::map([
            ("address", Data::List(vec![Data::text(address)])),
            ("also", Data::List(vec![])),
        ]),
    )
}

#[test]
fn canonical_duplicates_and_conflicting_places_converge_in_both_orders() {
    let shared = tempfile::tempdir().unwrap();
    let mut left = Device::new();
    let mut right = Device::new();
    let target = left.turns[1].clone();
    assert_eq!(right.turns[1], target);
    let a = Route::paired("a", &left);
    let b = Route::paired("b", &right);
    let va = claim(&mut left, "b2");
    let vb = claim(&mut right, "b3");
    let path_a = shared.path().join("a");
    let path_b = shared.path().join("b");
    assert!(a.send(&mut left, None).is_none());
    assert_eq!(fs::read_dir(shared.path()).unwrap().count(), 0);
    a.send(&mut left, Some(&path_a)).unwrap();
    b.send(&mut right, Some(&path_b)).unwrap();
    let pair = [(&a, &path_a), (&b, &path_b)];
    let mut sets = Vec::new();
    for order in [[0, 1], [1, 0]] {
        let mut receiver = Receiver::default();
        for i in order {
            let (route, path) = pair[i];
            receiver.deliver(route, path).unwrap();
            let count = receiver.records().len();
            receiver.deliver(route, path).unwrap();
            assert_eq!(count, receiver.records().len());
        }
        let records = receiver.records();
        for id in [&target, &va, &vb] {
            assert!(records.contains_key(id))
        }
        assert_eq!(receiver.place(&target), Choice::Undecided);
        assert!(receiver.serving_snapshot().is_none());
        sets.push(records.into_keys().collect::<Vec<_>>());
    }
    assert_eq!(sets[0], sets[1]);
    // An authenticated but divergent branch is not a continuation.
    let mut single = Receiver::default();
    single.deliver(&a, &path_a).unwrap();
    let other = b.open(&path_b).unwrap();
    fs::write(&path_a, a.seal(&serde_json::to_vec(&other).unwrap())).unwrap();
    assert_eq!(single.deliver(&a, &path_a), Err("fork"));
    assert_eq!(single.place(&target), Choice::One("b2".into()));
}

enum Change {
    Withdraw,
    Erase,
}

struct View {
    position: u64,
    lookup: bool,
    indexed: bool,
    recalled: bool,
    erased: bool,
    withdrawn: bool,
    reapplied: bool,
    act_ids: Vec<RecordId>,
}

// The second device holds a private backup with its own content and key
// store. The shared folder never carries either. Reopen that same backup
// from scratch after every delivery to exercise rollback, not a warm cache.
fn view(receiver: &Receiver, backup: &Path, target: &RecordId) -> View {
    let snapshot = receiver
        .serving_snapshot()
        .expect("no verified linear history");
    // Check the backup's signed prefix before opening any content.
    {
        let log = SqliteReader::open(&vault_dir(backup).join(pneuma_vault::STORE)).unwrap();
        let checkpoint = AnchorFile::of(&log).unwrap();
        assert!(checkpoint.signed_by().is_some());
        assert_eq!(checkpoint.log_id, snapshot.checkpoint.log_id);
        assert_eq!(checkpoint.store_key, snapshot.checkpoint.store_key);
        let prefix = log
            .lines(1, usize::try_from(checkpoint.size).unwrap())
            .unwrap();
        assert!(snapshot.lines.starts_with(&prefix));
    }
    let private = tempfile::tempdir().unwrap();
    fixture::copy_dir(backup, private.path());
    let mut local = seams(private.path());
    local.entropy = Box::new(OsEntropy);
    let v = Vault::<SqliteLog>::open_with_anchor_file(
        &vault_dir(private.path()),
        local,
        Box::new(Ticks::from(2000)),
        &shipped,
        &snapshot.checkpoint,
        &X25519Seal,
        &mut [],
    )
    .unwrap();
    let (reapplied, act_ids) = match v.restore_check() {
        RestoreCheck::Checked(verdict) if verdict.holds() => (false, vec![]),
        RestoreCheck::Behind {
            reapplied,
            acts: ActsAgain::Written(ids),
            ..
        } => (!reapplied.is_empty(), ids.clone()),
        other => panic!("unverified restore {other:?}"),
    };
    let head = Seq(v.log().head().unwrap().seq);
    let state = State::as_of(v.facts(), head, pneuma_decide::shipped().unwrap()).unwrap();
    let row = state.record(target).unwrap();
    assert_eq!(v.facts().by_id(target).unwrap().id, *target);
    // Never pass withdrawn or erased bytes to a text reader or the index.
    let mut texts = MemTexts::new();
    let mut index = ExactIndex::new(v.term_key());
    let mut lookup = false;
    for item in v.facts().upto(head) {
        if item.record.kind == Kind::Turn {
            let flags = state.record(&item.id).unwrap();
            if flags.withdrawn || flags.erased || flags.tainted {
                continue;
            }
            let (status, text) = v.open_blob(&item.id).unwrap();
            assert_eq!(status, BlobState::Live);
            let text = String::from_utf8(text.unwrap().to_vec()).unwrap();
            if item.id == *target {
                assert_eq!(text, words(2, true));
                lookup = true;
            }
            texts.insert(item.id.clone(), vec![(Form::Text, text)]);
        }
        index.apply(item, &texts).unwrap();
    }
    let caller = Caller {
        client: "claude-code".into(),
        scope: key32(1),
        session: key32(2),
    };
    let Reply::Answered(answer) = recall(
        &index,
        &state,
        &v,
        &Query::new("quartz"),
        &caller,
        v.last_received(),
    )
    .unwrap() else {
        panic!("expected verified read")
    };
    let recalled = answer.answer.hits.iter().any(|h| h.record == *target);
    View {
        position: snapshot.checkpoint.size,
        lookup,
        indexed: index.doc(target).is_some(),
        recalled,
        erased: row.erased,
        withdrawn: row.withdrawn,
        reapplied,
        act_ids,
    }
}

fn exercise(change: Change) {
    let shared = tempfile::tempdir().unwrap();
    let old = shared.path().join("earlier");
    let latest = shared.path().join("later");
    let mut owner = Device::new();
    let target = owner.turns[1].clone();
    let channel = Route::paired("owner", &owner);
    let first = channel.send(&mut owner, Some(&old)).unwrap();
    let mut second = Device::new();
    assert_eq!(second.turns[1], target);
    second
        .vault
        .checkpoint(&SeedSigner::from_hex(&"5e".repeat(32)).unwrap())
        .unwrap();
    assert_eq!(
        second.vault.anchor_file().unwrap().to_bytes(),
        owner.vault.anchor_file().unwrap().to_bytes()
    );
    let Session {
        root: backup,
        vault,
        ..
    } = second;
    drop(vault);
    let act = match change {
        Change::Withdraw => Some(event(
            &mut owner,
            Kind::Act,
            Data::map([("act", Data::text("withdraw")), ("with", Data::set([]))]),
        )),
        Change::Erase => {
            let erasure = owner.vault.erase(
                &target,
                &ErasureReason {
                    by: OWNER.into(),
                    kept: None,
                },
                &X25519Seal,
                &mut [],
            );
            erasure.result.unwrap();
            owner.vault = erasure.vault.unwrap();
            None
        }
    };
    let last = channel.send(&mut owner, Some(&latest)).unwrap();
    assert!(last > first);
    eprintln!(
        "{} verified positions {first} then {last}",
        if act.is_some() {
            "withdrawal"
        } else {
            "erasure"
        }
    );
    let other_route = Route::paired("backup", &owner);
    let copy = shared.path().join("copy");
    let old_files = channel.open(&old).unwrap();
    fs::write(
        &copy,
        other_route.seal(&serde_json::to_vec(&old_files).unwrap()),
    )
    .unwrap();
    for old_first in [true, false] {
        let mut receiver = Receiver::default();
        if old_first {
            assert_eq!(receiver.deliver(&channel, &old), Ok(first));
            let v = view(&receiver, backup.path(), &target);
            assert_eq!(v.position, first);
            assert!(v.lookup && v.indexed && v.recalled);
        }
        for delivered in [&latest, &old] {
            assert_eq!(receiver.deliver(&channel, delivered), Ok(last));
            receiver.deliver(&other_route, &copy).unwrap();
            let v = view(&receiver, backup.path(), &target);
            assert_eq!(v.position, last);
            assert!(!v.lookup && !v.indexed && !v.recalled);
            assert!(receiver.records().contains_key(&target));
            if let Some(rid) = &act {
                assert!(v.withdrawn && !v.erased);
                assert_eq!(&v.act_ids, std::slice::from_ref(rid));
            } else {
                assert!(v.erased && v.reapplied);
            }
        }
    }
}

#[test]
fn withdrawal_preserves_identity_and_replay_cannot_restore_a_hit() {
    exercise(Change::Withdraw);
}

#[test]
fn erasure_is_reapplied_before_indexing_an_old_backup_in_both_orders() {
    exercise(Change::Erase);
}

#[test]
fn only_verified_updates_can_advance_the_receiver() {
    let mut d = Device::new();
    let route = Route::paired("one", &d);
    let shared = tempfile::tempdir().unwrap();
    let file = shared.path().join("export");
    let size = route.send(&mut d, Some(&file)).unwrap();
    let mut receiver = Receiver::default();
    receiver.deliver(&route, &file).unwrap();
    let raw = fs::read(&file).unwrap();
    for forbidden in [
        words(2, true),
        d.turns[1].to_string(),
        "manifest.json".into(),
        "pneuma/0".into(),
    ] {
        assert!(!fixture::contains(&raw, forbidden.as_bytes()));
    }
    assert!(!fixture::contains(&raw, route.key.as_bytes()));
    let mut files = route.open(&file).unwrap();
    // Even an authenticated package must pass the existing store checks.
    files[1][10] ^= 1;
    fs::write(&file, route.seal(&serde_json::to_vec(&files).unwrap())).unwrap();
    assert_eq!(receiver.deliver(&route, &file), Err("unverified"));
    fs::write(&file, &raw[..raw.len() - 1]).unwrap();
    assert_eq!(receiver.deliver(&route, &file), Err("unverified"));
    assert_eq!(receiver.latest["one"].checkpoint.size, size);
}
