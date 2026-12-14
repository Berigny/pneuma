//! Every case of `spikes/vectors/vault/` through the crate: the published
//! AEAD vectors, and the seeded blob and key-file vectors reproduced byte
//! for byte from their seeds (contract sections 1, 3 and 4).

// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

mod common;

use chacha20poly1305::aead::AeadInOut;
use chacha20poly1305::{ChaCha20Poly1305, KeyInit, Nonce};
use common::rotation::TestSeal;
use common::*;
use pneuma_profile::RecordId;
use pneuma_vault::{
    aead, create_keys, open_blob, rotate, seal_blob, witness_hash, BlobId, BlobPlain, Entropy,
    IdemKey, Key, KeyFile, KeyStore, MemKeyStore, NoFaults, SeededEntropy, SyncDurable, VaultError,
    KEYS, KEYS_HEADER,
};
use serde_json::Value;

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
    for case in &cases("keys.json")[..2] {
        let n = name(case);
        let (input, expect) = (&case["input"], &case["expect"]);
        let mut e = SeededEntropy::new(&bytes(&input["seed"]));
        let kek = Key::draw(&mut e).unwrap();
        assert_eq!(kek.as_bytes(), &array::<32>(&expect["kek"]), "{n}");
        let mut kf = KeyFile::create(&mut e, array(&input["recovery"])).unwrap();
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

#[test]
fn v21_is_what_create_keys_writes() {
    let case = &cases("keys.json")[0];
    assert!(name(case).starts_with("V21-"));
    let dir = tempfile::tempdir().unwrap();
    let mut store = MemKeyStore::new();
    let mut e = SeededEntropy::new(&bytes(&case["input"]["seed"]));
    let kf = create_keys(
        dir.path(),
        &mut store,
        &mut e,
        &SyncDurable,
        array(&case["input"]["recovery"]),
    )
    .unwrap();
    assert_key_file("V21", &kf, &case["expect"]);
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
fn v23_is_the_next_generation_and_what_rotate_writes() {
    let case = &cases("keys.json")[2];
    let n = name(case);
    assert!(n.starts_with("V23-"));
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
    assert_eq!(seen, 15);
}

#[test]
fn every_vector_error_is_a_code_of_the_crate() {
    let codes: Vec<&str> = VaultError::ALL.iter().map(VaultError::code).collect();
    for file in ["aead.json", "blob.json", "keys.json"] {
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
