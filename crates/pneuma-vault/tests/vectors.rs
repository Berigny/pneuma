//! Every case of `spikes/vectors/vault/` through the crate: the published
//! AEAD vectors, the seeded blob and key-file vectors reproduced byte for
//! byte from their seeds (contract sections 1, 3 and 4), and the anchor
//! file's scripted logs played on CER's own MemLog (section 14), the
//! tombstones an erasure appends (section 15.3), and the recovery copies
//! sealed from their seeds (section 16).

// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

mod common;

use chacha20poly1305::aead::AeadInOut;
use chacha20poly1305::{ChaCha20Poly1305, KeyInit, Nonce};
use common::rotation::TestSeal;
use common::writes::store_seed;
use common::*;
use pneuma_profile::RecordId;
use pneuma_store::{prove, Item, LogRead, LogWrite, MemLog, ScriptClock, SeedSigner};
use pneuma_vault::{
    aead, check_anchor_file, create_keys, open_blob, open_pieces, open_recovery, rotate, seal_blob,
    seal_pieces, seal_recovery, witness_hash, AnchorFile, AnchorVerdict, BlobId, BlobPlain,
    Entropy, Found, IdemKey, Key, KeyFile, KeyStore, MemKeyStore, NoFaults, RecoverySeal,
    RecoverySecret, Remains, SeededEntropy, SyncDurable, Tombstone, VaultError, X25519Seal, KEYS,
    KEYS_HEADER, KEYS_RECOVERY, PIECES_FORMAT, PIECE_LEN, PIECE_PREFIX_LEN, RECOVERY_HEADER,
};
use serde_json::Value;
use sha2::{Digest, Sha256};

fn key(v: &Value) -> Result<Key, VaultError> {
    Key::new(&bytes(v))
}

fn record(v: &Value) -> RecordId {
    RecordId::parse(v.as_str().expect("record id")).expect("a record id")
}

#[test]
fn v1_rfc8439_2_8_2_through_the_dependency() {
    let case = &cases("aead.json")[0];
    assert!(name(case).starts_with("V1-"));
    let input = &case["input"];
    assert_eq!(input["aead"], "chacha20-poly1305");
    let cipher = ChaCha20Poly1305::new_from_slice(&bytes(&input["key"])).unwrap();
    let nonce = Nonce::try_from(bytes(&input["nonce"]).as_slice()).unwrap();
    let mut buf = bytes(&input["plaintext"]);
    cipher
        .encrypt_in_place(&nonce, &bytes(&input["aad"]), &mut buf)
        .unwrap();
    let mut want = bytes(&case["expect"]["ciphertext"]);
    want.extend(bytes(&case["expect"]["tag"]));
    assert_eq!(buf, want);
}

#[test]
fn xchacha_vectors_through_the_crate() {
    let mut seen = 0;
    for case in cases("aead.json") {
        let input = &case["input"];
        if input["aead"] != "xchacha20-poly1305" {
            continue;
        }
        seen += 1;
        let n = name(&case);
        let nonce: [u8; 24] = array(&input["nonce"]);
        let aad = bytes(&input["aad"]);
        match error(&case) {
            None => {
                let k = key(&input["key"]).unwrap();
                let mut want = bytes(&case["expect"]["ciphertext"]);
                want.extend(bytes(&case["expect"]["tag"]));
                let plain = bytes(&input["plaintext"]);
                assert_eq!(aead::seal(&k, &nonce, &aad, &plain).unwrap(), want, "{n}");
                assert_eq!(*aead::open(&k, &nonce, &aad, &want).unwrap(), plain, "{n}");
            }
            Some(want) => {
                let got = key(&input["key"])
                    .and_then(|k| aead::open(&k, &nonce, &aad, &bytes(&input["sealed"])));
                assert_eq!(code(&got), want, "{n}");
            }
        }
    }
    assert_eq!(seen, 5);
}

#[test]
fn blob_vectors_reproduce_from_their_seed() {
    let mut seen = 0;
    for case in cases("blob.json")
        .iter()
        .filter(|c| c.get("expect").is_some())
    {
        seen += 1;
        let n = name(case);
        let (input, expect) = (&case["input"], &case["expect"]);
        let mut e = SeededEntropy::new(&bytes(&input["seed"]));
        let witness_key = key(&input["witness_key"]).unwrap();
        let idem: Vec<IdemKey> = input["idem_keys"]
            .as_array()
            .unwrap()
            .iter()
            .map(|k| IdemKey::parse(k.as_str().unwrap()).unwrap())
            .collect();
        let witness = bytes(&input["witness"]);
        let plain = BlobPlain::new(
            &mut e,
            &witness_key,
            &witness,
            idem.clone(),
            &bytes(&input["redacted"]),
        )
        .unwrap();
        assert_eq!(plain.salt, array::<32>(&expect["salt"]), "{n}");
        assert_eq!(plain.witness, array::<32>(&expect["witness_hash"]), "{n}");
        assert_eq!(witness_hash(&witness_key, &witness), plain.witness, "{n}");
        assert_eq!(*plain.encode().unwrap(), bytes(&expect["plaintext"]), "{n}");
        assert_eq!(plain.content_hash().unwrap(), expect["content_hash"], "{n}");
        let rec = record(&input["record"]);
        let sealed = seal_blob(&mut e, &plain, &rec).unwrap();
        assert_eq!(
            sealed.id.as_bytes(),
            &array::<16>(&expect["blob_id"]),
            "{n}"
        );
        assert_eq!(sealed.id.to_hex(), expect["blob_id"], "{n}");
        assert_eq!(
            sealed.key.as_bytes(),
            &array::<32>(&expect["data_key"]),
            "{n}"
        );
        assert_eq!(sealed.file, bytes(&expect["file"]), "{n}");
        let opened = open_blob(&sealed.file, &sealed.id, &rec, &sealed.key).unwrap();
        assert_eq!(opened.salt, plain.salt, "{n}");
        assert_eq!(opened.witness, plain.witness, "{n}");
        assert_eq!(opened.idem, idem, "{n}");
        assert_eq!(*opened.bytes, bytes(&input["redacted"]), "{n}");
    }
    assert_eq!(seen, 3);
}

#[test]
fn blob_refusals_give_their_codes() {
    let mut seen = 0;
    for case in cases("blob.json") {
        let Some(want) = error(&case) else { continue };
        seen += 1;
        let input = &case["input"];
        let got = if input.get("file").is_some() {
            let id = BlobId::from_bytes(array(&input["blob_id"]));
            key(&input["data_key"])
                .and_then(|k| open_blob(&bytes(&input["file"]), &id, &record(&input["record"]), &k))
                .map(|_| ())
        } else {
            key(&input["witness_key"]).map(|k| {
                witness_hash(&k, &bytes(&input["witness"]));
            })
        };
        assert_eq!(code(&got), want, "{}", name(&case));
    }
    assert_eq!(seen, 12);
}

/// A key file from the vector's expect, compared field by field.
fn assert_key_file(n: &str, kf: &KeyFile, expect: &Value) {
    assert_eq!(kf.generation, decimal(&expect["generation"]), "{n}");
    assert_eq!(
        kf.witness.as_bytes(),
        &array::<32>(&expect["witness_key"]),
        "{n}"
    );
    assert_eq!(kf.id.as_bytes(), &array::<32>(&expect["id_key"]), "{n}");
    assert_eq!(kf.term.as_bytes(), &array::<32>(&expect["term_key"]), "{n}");
    assert_eq!(
        kf.snapshot.as_bytes(),
        &array::<32>(&expect["snapshot_key"]),
        "{n}"
    );
    assert_eq!(kf.recovery, array::<32>(&expect["recovery"]), "{n}");
    // A pneuma-keys/1 file's store key seed; none in a /0 file (reading 80).
    assert_eq!(
        kf.store.as_ref().map(|k| *k.as_bytes()),
        expect.get("store_seed").map(array::<32>),
        "{n}"
    );
    let data: Vec<(String, [u8; 32])> = kf
        .data
        .iter()
        .map(|(id, k)| (id.to_hex(), *k.as_bytes()))
        .collect();
    let want: Vec<(String, [u8; 32])> = expect["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| (d["blob_id"].as_str().unwrap().to_string(), array(&d["key"])))
        .collect();
    assert_eq!(data, want, "{n}");
}

/// The file opens under its KEK, and its body is the vector's.
fn assert_opens(n: &str, expect: &Value) {
    let file = bytes(&expect["file"]);
    let kek = key(&expect["kek"]).unwrap();
    let g = decimal(&expect["generation"]);
    assert_eq!(KeyFile::generation_of(&file).unwrap(), g, "{n}");
    assert_key_file(n, &KeyFile::open(&file, g, &kek).unwrap(), expect);
    let head = &file[..KEYS_HEADER];
    let body = aead::open(
        &kek,
        head[KEYS_HEADER - 24..].try_into().unwrap(),
        &head[..KEYS_HEADER - 24],
        &file[KEYS_HEADER..],
    )
    .unwrap();
    assert_eq!(*body, bytes(&expect["body"]), "{n}");
}

#[test]
fn new_key_files_reproduce_from_their_seed() {
    let all = cases("keys.json");
    let new = all.iter().filter(|c| {
        ["V21-", "V22-", "V40-"]
            .iter()
            .any(|p| name(c).starts_with(p))
    });
    assert_eq!(new.clone().count(), 3);
    for case in new {
        let n = name(case);
        let (input, expect) = (&case["input"], &case["expect"]);
        let mut e = SeededEntropy::new(&bytes(&input["seed"]));
        let kek = Key::draw(&mut e).unwrap();
        assert_eq!(kek.as_bytes(), &array::<32>(&expect["kek"]), "{n}");
        let mut kf = KeyFile::create(&mut e, array(&input["recovery"])).unwrap();
        kf.store = input.get("store_seed").map(|s| key(s).unwrap());
        for d in input["data"].as_array().unwrap() {
            kf.data.insert(
                BlobId::from_bytes(array(&d["blob_id"])),
                key(&d["key"]).unwrap(),
            );
        }
        assert_key_file(n, &kf, expect);
        assert_eq!(
            kf.seal(&kek, &mut e).unwrap(),
            bytes(&expect["file"]),
            "{n}"
        );
        assert_opens(n, expect);
    }
}

/// The case of `keys.json` whose name starts with `prefix`.
fn keys_case(prefix: &str) -> Value {
    cases("keys.json")
        .into_iter()
        .find(|c| name(c).starts_with(prefix))
        .unwrap()
}

#[test]
fn v40_is_what_create_keys_writes() {
    let case = &keys_case("V40-");
    let dir = tempfile::tempdir().unwrap();
    let mut store = MemKeyStore::new();
    let mut e = SeededEntropy::new(&bytes(&case["input"]["seed"]));
    let kf = create_keys(
        dir.path(),
        &mut store,
        &mut e,
        &SyncDurable,
        array(&case["input"]["recovery"]),
        &key(&case["input"]["store_seed"]).unwrap(),
    )
    .unwrap();
    assert_key_file("V40", &kf, &case["expect"]);
    assert_eq!(
        std::fs::read(dir.path().join(KEYS)).unwrap(),
        bytes(&case["expect"]["file"])
    );
    let (g, kek) = store.current().unwrap();
    assert_eq!(
        (g, *kek.as_bytes()),
        (1, array::<32>(&case["expect"]["kek"]))
    );
}

#[test]
fn v23_and_v41_are_the_next_generation_and_what_rotate_writes() {
    next_generation(&keys_case("V23-"));
    next_generation(&keys_case("V41-"));
}

/// A next-generation case: the old file opened, its next generation less
/// the dropped key, sealed and written by `rotate`.
fn next_generation(case: &Value) {
    let n = name(case);
    let (input, expect) = (&case["input"], &case["expect"]);
    let old = KeyFile::open(
        &bytes(&input["file"]),
        decimal(&input["generation"]),
        &key(&input["kek"]).unwrap(),
    )
    .unwrap();
    let drop = BlobId::from_bytes(array(&input["drop"]));

    let mut e = SeededEntropy::new(&bytes(&input["seed"]));
    let kek = Key::draw(&mut e).unwrap();
    let mut next = old.next(&mut e).unwrap();
    assert!(next.data.remove(&drop).is_some(), "{n}");
    assert_key_file(n, &next, expect);
    assert_eq!(
        next.seal(&kek, &mut e).unwrap(),
        bytes(&expect["file"]),
        "{n}"
    );
    assert_opens(n, expect);

    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(KEYS), bytes(&input["file"])).unwrap();
    let mut store = MemKeyStore::new();
    store.put(1, key(&input["kek"]).unwrap()).unwrap();
    let mut e = SeededEntropy::new(&bytes(&input["seed"]));
    let rotated = rotate(
        dir.path(),
        &mut store,
        &mut e,
        &SyncDurable,
        &mut NoFaults,
        &TestSeal,
        |data| {
            data.remove(&drop);
        },
    )
    .unwrap();
    assert_key_file(n, &rotated, expect);
    assert_eq!(
        std::fs::read(dir.path().join(KEYS)).unwrap(),
        bytes(&expect["file"]),
        "{n}"
    );
    assert_eq!(store.generations().unwrap(), vec![2], "{n}");
}

#[test]
fn key_file_refusals_give_their_codes() {
    let mut seen = 0;
    for case in cases("keys.json") {
        let Some(want) = error(&case) else { continue };
        seen += 1;
        let input = &case["input"];
        let got = key(&input["kek"])
            .and_then(|k| KeyFile::open(&bytes(&input["file"]), decimal(&input["generation"]), &k));
        assert_eq!(code(&got), want, "{}", name(&case));
    }
    assert_eq!(seen, 18);
}

/// Lowercase hex.
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A carried text as a string.
fn carried(v: &Value) -> String {
    String::from_utf8(bytes(v)).unwrap()
}

/// Entropy that gives these bytes, in order, and then fails.
struct Given(Vec<u8>);

impl Entropy for Given {
    fn fill(&mut self, buf: &mut [u8]) -> Result<(), VaultError> {
        if buf.len() > self.0.len() {
            return Err(VaultError::Entropy);
        }
        let rest = self.0.split_off(buf.len());
        buf.copy_from_slice(&self.0);
        self.0 = rest;
        Ok(())
    }
}

/// A snapshot case's body, from its seed.
fn pieces_body(case: &Value) -> Vec<u8> {
    let body = &case["input"]["body"];
    let mut out = vec![0; usize::try_from(decimal(&body["length"])).unwrap()];
    SeededEntropy::new(&bytes(&body["seed"]))
        .fill(&mut out)
        .unwrap();
    out
}

/// A snapshot case's file, sealed in pieces from its seeds, or with the
/// prefix given.
fn pieces_file(case: &Value, prefix: Option<Vec<u8>>) -> Vec<u8> {
    let input = &case["input"];
    let mut seeded = SeededEntropy::new(&bytes(&input["prefix_seed"]));
    let mut given = Given(prefix.clone().unwrap_or_default());
    let e: &mut dyn Entropy = if prefix.is_some() {
        &mut given
    } else {
        &mut seeded
    };
    seal_pieces(
        &carried(&input["role"]),
        decimal(&input["seq"]),
        &bytes(&input["context"]),
        &pieces_body(case),
        &key(&input["key"]).unwrap(),
        e,
    )
    .unwrap()
}

/// Where a snapshot's pieces begin: after its header and its prefix.
fn pieces_start(case: &Value) -> usize {
    PIECES_FORMAT.len() + 1 + carried(&case["input"]["role"]).len() + 1 + 8 + PIECE_PREFIX_LEN
}

/// A file's sealed pieces, in order.
fn pieces_of(file: &[u8], start: usize) -> Vec<Vec<u8>> {
    file[start..]
        .chunks(PIECE_LEN + aead::TAG_LEN)
        .map(<[u8]>::to_vec)
        .collect()
}

#[test]
fn snapshots_in_pieces_reproduce_from_their_seeds() {
    let mut seen = 0;
    for case in cases("snapshot.json") {
        if error(&case).is_some() {
            continue;
        }
        seen += 1;
        let n = name(&case);
        let (input, expect) = (&case["input"], &case["expect"]);
        let file = pieces_file(&case, None);
        let start = pieces_start(&case);
        let pieces = pieces_of(&file, start);
        assert_eq!(file.len().to_string(), expect["length"], "{n}");
        assert_eq!(hex(&Sha256::digest(&file)), expect["sha256"], "{n}");
        assert_eq!(
            hex(&file[..start - PIECE_PREFIX_LEN]),
            expect["header"],
            "{n}"
        );
        assert_eq!(
            hex(&file[start - PIECE_PREFIX_LEN..start]),
            expect["prefix"],
            "{n}"
        );
        assert_eq!(pieces.len().to_string(), expect["pieces"], "{n}");
        let tags: Vec<String> = pieces
            .iter()
            .map(|p| hex(&p[p.len() - aead::TAG_LEN..]))
            .collect();
        assert_eq!(serde_json::json!(tags), expect["tags"], "{n}");
        if let Some(whole) = expect.get("file") {
            assert_eq!(file, bytes(whole), "{n}");
        }
        let (seq, body) = open_pieces(
            &file,
            &carried(&input["role"]),
            &bytes(&input["context"]),
            &key(&input["key"]).unwrap(),
        )
        .unwrap();
        assert_eq!(seq, decimal(&input["seq"]), "{n}");
        assert_eq!(body.as_slice(), pieces_body(&case), "{n}");
    }
    assert_eq!(seen, 4);
}

/// The file a refusal case opens: the case it names, edited as it says.
fn edited_pieces(of: &Value, edit: &Value) -> Vec<u8> {
    let base = pieces_file(of, None);
    let start = pieces_start(of);
    let own = pieces_of(&base, start);
    let number = |v: &Value| usize::try_from(decimal(v)).unwrap();
    let mut file = base.clone();
    if let Some(order) = edit.get("pieces") {
        file.truncate(start);
        for i in order.as_array().unwrap() {
            file.extend_from_slice(&own[number(i)]);
        }
    }
    if let Some(cut) = edit.get("cut") {
        file.truncate(number(cut));
    }
    if let Some(at) = edit.get("flip") {
        file[number(at)] ^= 1;
    }
    if let Some(prefix) = edit.get("prefix") {
        // The same body sealed again with another prefix gives the piece.
        let other = pieces_file(of, Some(bytes(prefix)));
        let at = start + number(&edit["piece"]) * (PIECE_LEN + aead::TAG_LEN);
        let end = (at + PIECE_LEN + aead::TAG_LEN).min(file.len());
        file[at..end].copy_from_slice(&other[at..end]);
    }
    if edit.get("empty_last").is_some() {
        // The whole piece sealed as one that is not the last, then an
        // empty last piece, as the format would seal them.
        let input = &of["input"];
        let k = key(&input["key"]).unwrap();
        let mut aad = base[..start - PIECE_PREFIX_LEN].to_vec();
        aad.extend(bytes(&input["context"]));
        let nonce = |number: u8, last: u8| {
            let mut out = [0; aead::NONCE_LEN];
            out[..PIECE_PREFIX_LEN].copy_from_slice(&base[start - PIECE_PREFIX_LEN..start]);
            out[aead::NONCE_LEN - 2] = number;
            out[aead::NONCE_LEN - 1] = last;
            out
        };
        file.truncate(start);
        file.extend(aead::seal(&k, &nonce(0, 0), &aad, &pieces_body(of)).unwrap());
        file.extend(aead::seal(&k, &nonce(1, 1), &aad, &[]).unwrap());
    }
    file
}

#[test]
fn snapshot_refusals_give_their_codes() {
    let all = cases("snapshot.json");
    let mut seen = 0;
    for case in &all {
        let Some(want) = error(case) else { continue };
        seen += 1;
        let n = name(case);
        let input = &case["input"];
        let of = all.iter().find(|c| c["name"] == input["of"]).expect(n);
        let file = edited_pieces(of, &input["edit"]);
        assert_eq!(hex(&Sha256::digest(&file)), input["sha256"], "{n}");
        let asked = |member: &str| input["open"].get(member).unwrap_or(&of["input"][member]);
        let got = match key(asked("key")) {
            Ok(k) => open_pieces(&file, &carried(asked("role")), &bytes(asked("context")), &k)
                .map(|_| ()),
            Err(e) => Err(e),
        };
        assert_eq!(code(&got), want, "{n}");
    }
    assert_eq!(seen, 15);
}

#[test]
fn every_vector_error_is_a_code_of_the_crate() {
    let codes: Vec<&str> = VaultError::ALL.iter().map(VaultError::code).collect();
    for file in [
        "aead.json",
        "blob.json",
        "keys.json",
        "snapshot.json",
        "anchor-file.json",
        "recovery.json",
    ] {
        for case in cases(file) {
            if let Some(e) = error(&case) {
                assert!(codes.contains(&e), "{}: {e}", name(&case));
            }
        }
    }
}

#[test]
fn the_error_codes_are_the_contracts_in_order() {
    let contract = std::fs::read_to_string(root().join("docs/contracts/vault.md")).unwrap();
    let prefix = "- **Error codes.** `VaultError::ALL`, in this order: ";
    let line = contract
        .lines()
        .find_map(|l| l.strip_prefix(prefix))
        .expect("the contract's error-code line");
    let listed: Vec<&str> = line.split('`').skip(1).step_by(2).collect();
    let codes: Vec<&str> = VaultError::ALL.iter().map(VaultError::code).collect();
    assert_eq!(listed, codes);
}

#[test]
fn seeded_draws_do_not_depend_on_how_they_are_cut() {
    let mut whole = [0u8; 100];
    SeededEntropy::new(b"seed").fill(&mut whole).unwrap();
    let mut e = SeededEntropy::new(b"seed");
    let mut parts = Vec::new();
    for n in [1usize, 31, 32, 7, 29] {
        let mut b = vec![0; n];
        e.fill(&mut b).unwrap();
        parts.extend(b);
    }
    assert_eq!(parts, whole);
    // Block 0 is SHA-256 of the seed and eight zero bytes.
    let mut want = b"seed".to_vec();
    want.extend([0; 8]);
    use sha2::Digest;
    assert_eq!(&whole[..32], sha2::Sha256::digest(&want).as_slice());
}

/// A case's log, played on CER's MemLog: the genesis at the first clock
/// reading, then one batch or checkpoint per step at the next.
fn play(script: &Value) -> MemLog {
    let text = |v: &Value| v.as_str().expect("text").to_string();
    let signer = SeedSigner::from_hex(&text(&script["seed"])).unwrap();
    let clock: Vec<String> = script["clock"]
        .as_array()
        .unwrap()
        .iter()
        .map(text)
        .collect();
    let readings: Vec<&str> = clock.iter().map(String::as_str).collect();
    let mut log = MemLog::init(
        &text(&script["name"]),
        &signer,
        Box::new(ScriptClock::new(&readings)),
    )
    .unwrap();
    for step in script["steps"].as_array().unwrap() {
        match step.get("append") {
            Some(object) => {
                let bytes = text(object).into_bytes();
                log.commit(&[Item::Object {
                    bytes: &bytes,
                    if_heads: None,
                }])
                .unwrap();
            }
            None => {
                assert_eq!(step["checkpoint"], "1");
                log.checkpoint(&signer).unwrap();
            }
        }
    }
    log
}

fn file(v: &Value) -> Vec<u8> {
    v.as_str().expect("file text").as_bytes().to_vec()
}

#[test]
fn anchor_files_reproduce_from_their_scripted_logs() {
    let cases = cases("anchor-file.json");
    let a1 = &cases[0];
    assert!(name(a1).starts_with("A1-"));
    let log = play(&a1["input"]["log"]);
    let a = AnchorFile::of(&log).unwrap();
    let expect = &a1["expect"];
    assert_eq!(a.to_bytes(), file(&expect["file"]));
    assert_eq!(a.log_id, expect["log_id"].as_str().unwrap());
    assert_eq!(a.store_key, expect["store_key"].as_str().unwrap());
    assert_eq!(a.size, decimal(&expect["size"]));
    assert_eq!(a.head, expect["head"].as_str().unwrap());
    assert_eq!(a.root, expect["root"].as_str().unwrap());
    assert_eq!(a.signed_by().as_deref(), expect["signer"].as_str());
    assert_eq!(AnchorFile::parse(&a.to_bytes()).unwrap(), a);

    let a2 = &cases[1];
    assert!(name(a2).starts_with("A2-"));
    let got = AnchorFile::of(&play(&a2["input"]["log"]));
    assert_eq!(code(&got), error(a2).unwrap());

    // A26: the tombstones a pneuma-anchor/1 file lists, each with its
    // entry and the inclusion proof of that entry.
    let a26 = cases.iter().find(|c| name(c).starts_with("A26-")).unwrap();
    let log = play(&a26["input"]["log"]);
    let a = AnchorFile::of(&log).unwrap();
    let expect = &a26["expect"];
    assert_eq!(a.to_bytes(), file(&expect["file"]));
    assert_eq!(a.signed_by().as_deref(), expect["signer"].as_str());
    let listed: Vec<(String, &str)> = a
        .tombstones
        .as_ref()
        .unwrap()
        .iter()
        .map(|t| (t.seq.to_string(), t.id.as_str()))
        .collect();
    let want: Vec<(String, &str)> = expect["tombstones"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| {
            (
                t["seq"].as_str().unwrap().to_string(),
                t["id"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(listed, want);
    for t in a.tombstones.as_ref().unwrap() {
        let erased = t.erases().unwrap();
        assert!(log.object(erased.as_str()).unwrap().is_some());
    }
    assert_eq!(AnchorFile::parse(&a.to_bytes()).unwrap(), a);

    // A44: the person's withdrawals and restores a pneuma-anchor/2 file
    // lists, and not their copy (reading 81).
    let a44 = cases.iter().find(|c| name(c).starts_with("A44-")).unwrap();
    let log = play(&a44["input"]["log"]);
    let a = AnchorFile::of(&log).unwrap();
    let expect = &a44["expect"];
    assert_eq!(a.to_bytes(), file(&expect["file"]));
    assert_eq!(a.signed_by().as_deref(), expect["signer"].as_str());
    let listed: Vec<(String, &str)> = a
        .acts
        .as_ref()
        .unwrap()
        .iter()
        .map(|t| (t.seq.to_string(), t.id.as_str()))
        .collect();
    let want: Vec<(String, &str)> = expect["acts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| {
            (
                t["seq"].as_str().unwrap().to_string(),
                t["id"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(listed, want);
    assert!(a.acts.as_ref().unwrap().iter().all(|t| t.act().is_some()));
    assert_eq!(AnchorFile::parse(&a.to_bytes()).unwrap(), a);
}

#[test]
fn anchor_file_checks_give_each_vector_s_verdict() {
    let mut seen = 0;
    for case in cases("anchor-file.json") {
        let input = &case["input"];
        let Some(anchor) = input.get("anchor_file") else {
            continue;
        };
        seen += 1;
        let n = name(&case);
        let log = play(&input["log"]);
        let a = AnchorFile::parse(&file(anchor)).unwrap();
        let expect = &case["expect"];
        let got = check_anchor_file(&log, &a);
        match expect["verdict"].as_str().unwrap() {
            "equal" => assert_eq!(got, AnchorVerdict::Equal, "{n}"),
            "grown" => {
                let size = decimal(&expect["size"]);
                assert_eq!(got, AnchorVerdict::Grown(size), "{n}");
                let p = prove::consistency(&log, a.size, size).unwrap();
                let texts: Vec<String> = p.proof.iter().map(pneuma_log::merkle::to_text).collect();
                let want: Vec<&str> = expect["proof"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_str().unwrap())
                    .collect();
                assert_eq!(texts, want, "{n}");
            }
            _ => {
                let AnchorVerdict::Mismatch(m) = got else {
                    panic!("{n}: {got:?}");
                };
                assert_eq!(Some(m.code()), expect["mismatch"].as_str(), "{n}");
            }
        }
        if expect["verdict"] == "equal" {
            let size = log.checkpoints().unwrap().last().unwrap().size;
            assert_eq!(decimal(&expect["size"]), size, "{n}");
        }
    }
    assert_eq!(seen, 28);
}

#[test]
fn anchor_file_refusals_give_their_codes() {
    let mut seen = 0;
    for case in cases("anchor-file.json") {
        let Some(f) = case["input"].get("file") else {
            continue;
        };
        seen += 1;
        let want = error(&case).unwrap();
        assert_eq!(code(&AnchorFile::parse(&file(f))), want, "{}", name(&case));
    }
    assert_eq!(seen, 23);
}

/// A list of strings.
fn texts(v: &Value) -> Vec<&str> {
    v.as_array()
        .expect("a list")
        .iter()
        .map(|t| t.as_str().expect("text"))
        .collect()
}

#[test]
fn tombstones_seal_as_their_vectors_say() {
    let cases = cases("tombstone.json");
    assert_eq!(cases.len(), 7);
    for case in cases {
        let n = name(&case);
        let input = &case["input"];
        let found = texts(&input["found"]);
        let kept = texts(&input["kept"]);
        let t = Tombstone::new(
            record(&input["record"]),
            input["by"].as_str().unwrap(),
            input["at"].as_str().unwrap(),
            decimal(&input["generation"]),
            Found {
                attestations: found.contains(&"attestations"),
                checkpoints: found.contains(&"checkpoints"),
                events: found.contains(&"events"),
                copies: input["copies"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(record)
                    .collect(),
                kept: kept.first().map(|k| IdemKey::parse(k).unwrap()),
            },
        );
        let sealed = t.seal();
        if let Some(code) = error(&case) {
            assert_eq!(common::code(&sealed), code, "{n}");
            continue;
        }
        let (id, canonical) = sealed.unwrap();
        let expect = &case["expect"];
        assert_eq!(id.as_str(), expect["id"].as_str().unwrap(), "{n}");
        assert_eq!(
            String::from_utf8(canonical).unwrap(),
            expect["canonical"].as_str().unwrap(),
            "{n}"
        );
        let remains: Vec<&str> = t.remains.iter().map(|r| r.name()).collect();
        assert_eq!(remains, texts(&expect["remains"]), "{n}");
        // The tombstone's classes are the schema's, in its order.
        let all: Vec<&str> = Remains::ALL.iter().map(|r| r.name()).collect();
        let mut sorted = all.clone();
        sorted.sort_unstable();
        assert_eq!(all, sorted, "{n}");
    }
}

#[test]
fn recovery_copies_reproduce_from_their_seed() {
    let mut seen = 0;
    for case in cases("recovery.json") {
        let Some(expect) = case.get("expect") else {
            continue;
        };
        seen += 1;
        let n = name(&case);
        let input = &case["input"];
        let secret = RecoverySecret::new(&bytes(&input["recovery_secret"])).unwrap();
        let public = secret.public();
        assert_eq!(public, array::<32>(&expect["recovery_public"]), "{n}");
        let generation = decimal(&input["generation"]);
        let kek = key(&input["kek"]).unwrap();
        let seed = bytes(&input["seed"]);
        let file =
            seal_recovery(generation, &kek, &public, &mut SeededEntropy::new(&seed)).unwrap();
        assert_eq!(file, bytes(&expect["file"]), "{n}");
        // The vault's seal gives the same bytes from the same draws.
        let sealed = X25519Seal
            .seal(generation, &kek, &public, &mut SeededEntropy::new(&seed))
            .unwrap();
        assert_eq!(sealed, file, "{n}");
        // The ephemeral key is the first draw's public key, and the nonce
        // the second draw, each where the layout puts it.
        let ephemeral = RecoverySecret::new(&bytes(&expect["ephemeral_secret"])).unwrap();
        assert_eq!(
            ephemeral.public(),
            array::<32>(&expect["ephemeral_public"]),
            "{n}"
        );
        assert_eq!(
            file[RECOVERY_HEADER - 32..RECOVERY_HEADER],
            ephemeral.public(),
            "{n}"
        );
        assert_eq!(
            file[RECOVERY_HEADER..RECOVERY_HEADER + 24],
            bytes(&expect["nonce"]),
            "{n}"
        );
        let mut drawn = [0; 56];
        SeededEntropy::new(&seed).fill(&mut drawn).unwrap();
        assert_eq!(drawn[..32], bytes(&expect["ephemeral_secret"]), "{n}");
        // The copy is the key sealed under the wrap key, as the vectors say.
        let wrap = key(&expect["wrap_key"]).unwrap();
        let nonce: [u8; 24] = array(&expect["nonce"]);
        let opened = aead::open(
            &wrap,
            &nonce,
            &file[..RECOVERY_HEADER],
            &file[RECOVERY_HEADER + 24..],
        )
        .unwrap();
        assert_eq!(opened.as_slice(), kek.as_bytes(), "{n}");
        let (g, back) = open_recovery(&file, &secret).unwrap();
        assert_eq!((g, back.as_bytes()), (generation, kek.as_bytes()), "{n}");
    }
    assert_eq!(seen, 3);
}

#[test]
fn recovery_refusals_give_their_codes() {
    let mut seen = 0;
    for case in cases("recovery.json") {
        let Some(want) = error(&case) else { continue };
        seen += 1;
        let input = &case["input"];
        let got = if input.get("file").is_some() {
            RecoverySecret::new(&bytes(&input["recovery_secret"]))
                .and_then(|s| open_recovery(&bytes(&input["file"]), &s))
                .map(|_| ())
        } else {
            seal_recovery(
                decimal(&input["generation"]),
                &key(&input["kek"]).unwrap(),
                &array(&input["recovery_public"]),
                &mut SeededEntropy::new(&bytes(&input["seed"])),
            )
            .map(|_| ())
        };
        assert_eq!(code(&got), want, "{}", name(&case));
    }
    assert_eq!(seen, 12);
}

#[test]
fn create_keys_writes_generation_1s_copy() {
    let case = &cases("recovery.json")[0];
    let dir = tempfile::tempdir().unwrap();
    let mut store = MemKeyStore::new();
    let secret = RecoverySecret::new(&bytes(&case["input"]["recovery_secret"])).unwrap();
    create_keys(
        dir.path(),
        &mut store,
        &mut SeededEntropy::new(b"copy at create"),
        &SyncDurable,
        secret.public(),
        &store_seed(),
    )
    .unwrap();
    let copy = std::fs::read(dir.path().join(KEYS_RECOVERY)).unwrap();
    let (g, kek) = open_recovery(&copy, &secret).unwrap();
    assert_eq!(g, 1);
    assert_eq!(kek.as_bytes(), store.current().unwrap().1.as_bytes());
}
