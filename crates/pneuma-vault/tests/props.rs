//! Round trips of both formats over random contents (contract sections 3
//! and 4), and the small types around them.

// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

use pneuma_profile::RecordId;
use pneuma_vault::{
    content_hash, open_blob, seal_blob, BlobId, BlobPlain, Entropy, IdemKey, Key, KeyFile,
    OsEntropy, SeededEntropy, VaultError, BLOB_HEADER, PLAIN_MIN,
};
use proptest::prelude::*;

fn record(n: u8) -> RecordId {
    RecordId::parse(&format!("sha256:{}", format!("{n:02x}").repeat(32))).unwrap()
}

proptest! {
    #[test]
    fn a_blob_opens_only_as_its_own(
        seed in proptest::collection::vec(any::<u8>(), 0..40),
        idem in proptest::collection::vec(any::<[u8; 32]>(), 0..4),
        witness in proptest::collection::vec(any::<u8>(), 0..64),
        redacted in proptest::collection::vec(any::<u8>(), 0..200),
    ) {
        let mut e = SeededEntropy::new(&seed);
        let wk = Key::new(&[9; 32]).unwrap();
        let idem: Vec<IdemKey> = idem.into_iter().map(IdemKey).collect();
        let plain = BlobPlain::new(&mut e, &wk, &witness, idem.clone(), &redacted).unwrap();
        let encoded = plain.encode().unwrap();
        prop_assert_eq!(encoded.len(), PLAIN_MIN + 32 * idem.len() + redacted.len());
        let back = BlobPlain::decode(&encoded).unwrap();
        prop_assert_eq!(&**back.encode().unwrap(), &**encoded);
        prop_assert_eq!(plain.content_hash().unwrap(), content_hash(&encoded));

        let sealed = seal_blob(&mut e, &plain, &record(1)).unwrap();
        prop_assert_eq!(sealed.file.len(), BLOB_HEADER + encoded.len() + 16);
        let opened = open_blob(&sealed.file, &sealed.id, &record(1), &sealed.key).unwrap();
        prop_assert_eq!(opened.salt, plain.salt);
        prop_assert_eq!(opened.witness, plain.witness);
        prop_assert_eq!(&opened.idem, &idem);
        prop_assert_eq!(&*opened.bytes, &redacted);
        prop_assert_eq!(
            open_blob(&sealed.file, &sealed.id, &record(2), &sealed.key).map(|_| ()),
            Err(VaultError::OpenFailed)
        );
        let mut other = *sealed.id.as_bytes();
        other[0] ^= 1;
        prop_assert_eq!(
            open_blob(&sealed.file, &BlobId::from_bytes(other), &record(1), &sealed.key).map(|_| ()),
            Err(VaultError::WrongBlob)
        );
    }

    #[test]
    fn a_key_file_opens_under_its_kek_and_generation(
        seed in proptest::collection::vec(any::<u8>(), 0..40),
        data in proptest::collection::btree_map(any::<[u8; 16]>(), any::<[u8; 32]>(), 0..6),
        generation in 1u64..u64::MAX,
    ) {
        let mut e = SeededEntropy::new(&seed);
        let kek = Key::draw(&mut e).unwrap();
        let mut kf = KeyFile::create(&mut e, [3; 32]).unwrap();
        kf.generation = generation;
        for (id, k) in &data {
            kf.data.insert(BlobId::from_bytes(*id), Key::new(k).unwrap());
        }
        let file = kf.seal(&kek, &mut e).unwrap();
        prop_assert_eq!(KeyFile::generation_of(&file).unwrap(), generation);
        let back = KeyFile::open(&file, generation, &kek).unwrap();
        prop_assert_eq!(back.generation, generation);
        prop_assert_eq!(back.recovery, [3; 32]);
        for (a, b) in [(&back.witness, &kf.witness), (&back.id, &kf.id), (&back.term, &kf.term), (&back.snapshot, &kf.snapshot)] {
            prop_assert_eq!(a.as_bytes(), b.as_bytes());
        }
        let got: Vec<([u8; 16], [u8; 32])> = back.data.iter().map(|(id, k)| (*id.as_bytes(), *k.as_bytes())).collect();
        let want: Vec<([u8; 16], [u8; 32])> = data.into_iter().collect();
        prop_assert_eq!(got, want);
        prop_assert_eq!(
            KeyFile::open(&file, generation - 1, &kek).map(|_| ()),
            Err(VaultError::WrongGeneration)
        );
    }
}

#[test]
fn the_shortest_plaintext_is_68_bytes() {
    let plain = BlobPlain::decode(&[0; PLAIN_MIN]).unwrap();
    assert!(plain.idem.is_empty() && plain.bytes.is_empty());
    assert_eq!(
        BlobPlain::decode(&[0; PLAIN_MIN - 1]).map(|_| ()),
        Err(VaultError::BadLayout)
    );
    let mut one = vec![0u8; PLAIN_MIN + 32];
    one[67] = 1;
    assert_eq!(
        BlobPlain::decode(&one).unwrap().idem,
        vec![IdemKey([0; 32])]
    );
    one.pop();
    assert_eq!(
        BlobPlain::decode(&one).map(|_| ()),
        Err(VaultError::BadLayout)
    );
}

#[test]
fn ids_and_keys_read_only_lowercase_hex_of_their_length() {
    let id = BlobId::from_bytes([0xab; 16]);
    assert_eq!(id.to_hex(), "ab".repeat(16));
    assert_eq!(BlobId::parse(&"ab".repeat(16)), Some(id));
    assert_eq!(format!("{id:?}"), format!("BlobId({})", "ab".repeat(16)));
    let digits = "0123456789abcdef".repeat(2);
    let parsed = BlobId::parse(&digits).unwrap();
    assert_eq!(parsed.to_hex(), digits);
    for bad in [
        "AB".repeat(16),
        "ab".repeat(15),
        "ab".repeat(17),
        format!("{}a", "ab".repeat(15)),
        "g0".repeat(16),
        "/0".repeat(16),
        ":0".repeat(16),
        "`0".repeat(16),
    ] {
        assert_eq!(BlobId::parse(&bad), None, "{bad}");
    }
    assert_eq!(IdemKey::parse(&"0f".repeat(32)), Some(IdemKey([0x0f; 32])));
    assert_eq!(IdemKey::parse(&"0f".repeat(16)), None);
}

#[test]
fn keys_are_never_formatted() {
    let k = Key::new(&[0x41; 32]).unwrap();
    assert_eq!(format!("{k:?}"), "Key(..)");
}

#[test]
fn every_error_shows_its_code() {
    for e in VaultError::ALL {
        assert!(e.to_string().starts_with(e.code()), "{e:?}");
    }
    let io: VaultError = std::io::Error::from(std::io::ErrorKind::NotFound).into();
    assert_eq!(io, VaultError::Io(std::io::ErrorKind::NotFound));
    assert_eq!(io.to_string(), "io: NotFound");
}

#[test]
fn the_system_gives_fresh_bytes() {
    let (mut a, mut b) = ([0u8; 32], [0u8; 32]);
    OsEntropy.fill(&mut a).unwrap();
    OsEntropy.fill(&mut b).unwrap();
    assert_ne!(a, b);
    assert_ne!(a, [0; 32]);
}
