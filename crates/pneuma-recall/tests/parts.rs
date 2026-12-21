//! The parts the vectors do not reach (docs/contracts/recall.md): text
//! outside ASCII, the filters against the codes' divisibility tests, the
//! vault as the verifier and the text source, the Unicode version beside
//! the pinned toolchain, and the error codes.

// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions.
#![allow(clippy::unwrap_used)]

mod common;

use pneuma_codes::Query as CodeQuery;
use pneuma_decide::AbstainReason;
use pneuma_grade::Grade;
use pneuma_lattice::{Category, Dictionaries, Mode, Place};
use pneuma_match::Form;
use pneuma_profile::{
    seal, Actor, Content, Data, Kind, Period, Record, RecordId, Seq, Subject, SubjectType,
};
use pneuma_recall::{
    answer, terms, Candidate, ExactIndex, Filter, Query, RecallError, Refusal, Scope, Search,
    TermId, TextSource, Verifier,
};
use pneuma_store::{MemLog, SystemClock};
use pneuma_vault::{
    blob_folder, BlobState, CaptureBatch, IdemKey, MemKeyStore, NoFaults, SeededEntropy,
    SyncDurable, Vault, VaultError,
};

#[test]
fn terms_outside_ascii() {
    assert_eq!(
        terms("\u{dc}ber \u{c9}T\u{c9}"),
        ["\u{fc}ber", "\u{e9}t\u{e9}"]
    );
    // A final capital sigma lowercases to the final form.
    assert_eq!(
        terms("\u{3a3}\u{39f}\u{3a6}\u{39f}\u{3a3}"),
        ["\u{3c3}\u{3bf}\u{3c6}\u{3bf}\u{3c2}"]
    );
    // Each ideograph is a word; a run of katakana is one.
    assert_eq!(
        terms("\u{65e5}\u{672c}\u{8a9e}"),
        ["\u{65e5}", "\u{672c}", "\u{8a9e}"]
    );
    assert_eq!(
        terms("\u{30ab}\u{30bf}\u{30ab}\u{30ca}"),
        ["\u{30ab}\u{30bf}\u{30ab}\u{30ca}"]
    );
    // No NFC: a composed and a decomposed letter are two terms.
    assert_ne!(terms("\u{e9}"), terms("e\u{301}"));
}

#[test]
fn a_term_id_shows_its_hex_and_never_its_word() {
    let k = pneuma_vault::Key::new(&[1; 32]).unwrap();
    let t = TermId::of(&k, "secretword");
    let shown = format!("{t:?}");
    assert_eq!(shown, format!("TermId({})", t.to_hex()));
    assert!(!shown.contains("secretword"));
    let hex: String = t.as_bytes().iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hex, t.to_hex());
    assert_ne!(t.as_bytes(), TermId::of(&k, "other").as_bytes());
}

/// The value recorded beside the pinned toolchain.
fn recorded_unicode() -> String {
    // The test reads the repository's own file, as tools/toolchain.py does.
    #[allow(clippy::disallowed_methods)]
    let text = std::fs::read_to_string(common::root().join("rust-toolchain.toml")).unwrap();
    let line = text
        .lines()
        .find(|l| l.starts_with("char-unicode-version"))
        .expect("char-unicode-version recorded in rust-toolchain.toml");
    line.split('"').nth(1).unwrap().to_string()
}

#[test]
fn lowercasing_reads_the_recorded_unicode_version() {
    let (major, minor, update) = char::UNICODE_VERSION;
    let found = format!("{major}.{minor}.{update}");
    let recorded = recorded_unicode();
    assert_eq!(
        found, recorded,
        "char::UNICODE_VERSION is {found}, but rust-toolchain.toml records {recorded}: \
         term normaliser v1 lowercases by std's tables, so the exact index must be rebuilt \
         under the new version"
    );
    let ix = ExactIndex::new(&pneuma_vault::Key::new(&[1; 32]).unwrap());
    let bytes = String::from_utf8(ix.bytes()).unwrap();
    assert!(bytes.contains(&format!("\nlowercase {recorded}\n")));
}

#[test]
fn error_and_refusal_codes() {
    let errors = [
        RecallError::SeqOrder,
        RecallError::NotInStep,
        RecallError::BadCaller,
        RecallError::Batch("x".into()),
        RecallError::Decide("run"),
        RecallError::Vault(VaultError::UnknownRecord),
        RecallError::Texts,
    ];
    let codes: Vec<&str> = errors.iter().map(RecallError::code).collect();
    assert_eq!(codes, RecallError::CODES);
    for e in &errors {
        assert!(e.to_string().starts_with(e.code()));
    }
    assert_eq!(
        RecallError::from(VaultError::UnknownRecord),
        RecallError::Vault(VaultError::UnknownRecord)
    );
    let codes: Vec<&str> = Refusal::ALL.iter().map(|r| r.code()).collect();
    assert_eq!(
        codes,
        [
            "limit-zero",
            "limit-above-20",
            "bad-cites",
            "cites-above-16"
        ]
    );
}

// ---------------------------------------------------------------------------
// The filters against design 3's divisibility tests

const PLACES: [&str; 10] = [
    "b1", "b2", "b6", "b7", "b12", "b19", "b26", "b1-s1", "b12-s2", "b2-s1-s3",
];

#[test]
fn the_filters_agree_with_the_codes_divisibility_tests() {
    let d = Dictionaries::load().unwrap();
    let alsos: [&[&str]; 4] = [&[], &["b6"], &["b12"], &["b19", "b2"]];
    let mut compared = 0;
    for p in PLACES {
        for also in alsos {
            for citations in [0u32, 1, 3, 16] {
                let r = pneuma_codes::Record {
                    place: Place::parse(p).unwrap(),
                    citations,
                    constraint: true,
                    adaptation: true,
                    also: also.iter().map(|a| Place::parse(a).unwrap()).collect(),
                };
                let Ok(codes) = r.codes(&d) else {
                    continue;
                };
                let also: Vec<String> = also.iter().map(|a| a.to_string()).collect();
                let base = Filter {
                    unknown: false,
                    place: None,
                    includes: None,
                    cites: 0,
                };
                for block in 1..=6u8 {
                    let x = Category::block(block).unwrap();
                    let f = Filter {
                        place: Some(x),
                        ..base.clone()
                    };
                    let holds = CodeQuery::Under(x).holds(&d, &codes).unwrap();
                    assert_eq!(
                        f.matches(Some(p), &also, u64::from(citations)),
                        holds,
                        "under {x} at {p}"
                    );
                    let m = Mode::from_block(block).unwrap();
                    let f = Filter {
                        includes: Some(m),
                        ..base.clone()
                    };
                    let holds = CodeQuery::Includes(m).holds(&d, &codes).unwrap();
                    assert_eq!(
                        f.matches(Some(p), &also, u64::from(citations)),
                        holds,
                        "includes {} at {p} also {also:?}",
                        m.name()
                    );
                }
                for k in 0..=16u32 {
                    let f = Filter {
                        cites: u64::from(k),
                        ..base.clone()
                    };
                    let holds = CodeQuery::CitesAtLeast(k).holds(&d, &codes).unwrap();
                    assert_eq!(
                        f.matches(Some(p), &also, u64::from(citations)),
                        holds,
                        "cites {k} with {citations}"
                    );
                }
                compared += 1;
            }
        }
    }
    assert!(compared >= 100, "{compared} records compared");
}

#[test]
fn a_known_place_is_a_mode() {
    for (address, known) in [
        ("b1", true),
        ("b6", true),
        ("b0", false),
        ("b7", false),
        ("b26", false),
        ("b1-s3", false),
        ("b27", false),
        ("B1", false),
        ("b01", false),
        ("", false),
    ] {
        let q = Query {
            place: Some(address.into()),
            ..Query::new("x")
        };
        assert_eq!(!q.filter().unknown, known, "place {address}");
        let q = Query {
            includes: Some(address.into()),
            ..Query::new("x")
        };
        assert_eq!(!q.filter().unknown, known, "includes {address}");
    }
    let f = Query::new("x").filter();
    assert!(!f.unknown && f.place.is_none() && f.includes.is_none() && f.cites == 0);
    let f = Query {
        cites: Some("7".into()),
        ..Query::new("x")
    }
    .filter();
    assert_eq!(f.cites, 7);
    // An unknown filter matches nothing, a record with no place passes
    // only a query with no place or includes.
    let unknown = Query {
        place: Some("b0".into()),
        ..Query::new("x")
    }
    .filter();
    assert!(!unknown.matches(Some("b1"), &[], 0));
    assert!(Query::new("x").filter().matches(None, &[], 0));
    let includes = Query {
        includes: Some("b6".into()),
        ..Query::new("x")
    }
    .filter();
    assert!(!includes.matches(None, &["b6".into()], 0));
}

// ---------------------------------------------------------------------------
// The vault as the verifier and the text source

fn key32(n: u64) -> String {
    format!("{n:032x}")
}

fn screen() -> Data {
    let zeros = || {
        Data::map(
            [
                "bearer",
                "jwt",
                "private-key",
                "provider-key",
                "secret-assign",
                "url-userinfo",
            ]
            .map(|k| (k, Data::text("0"))),
        )
    };
    Data::map([
        ("version", Data::text("1")),
        ("redacted", zeros()),
        ("leftovers", zeros()),
    ])
}

/// A turn whose blob's plaintext hashes to `hash`.
fn turn(hash: &str, n: u64) -> Record {
    Record {
        kind: Kind::Turn,
        subject: Subject {
            kind: SubjectType::SelfKey,
            key: key32(n),
        },
        actor: Actor::Service,
        at: "2026-12-05T00:00:00.000Z".to_string(),
        prev: Vec::new(),
        content: Content::Blob {
            hash: hash.to_string(),
        },
        data: Data::map([
            ("client", Data::text("claude-code")),
            ("scope", Data::text(key32(1))),
            ("session", Data::text(key32(2))),
            ("turn", Data::text(key32(n))),
            ("path", Data::text("hook-stop")),
            ("prompt", Data::set([])),
            ("previous", Data::set([])),
            ("labels", Data::set([Data::text("client")])),
            ("screen", screen()),
            ("flags", Data::set([])),
        ]),
    }
}

/// Each live blob's redacted bytes as one text part.
struct VaultTexts<'a>(&'a Vault<MemLog>);

impl TextSource for VaultTexts<'_> {
    fn parts(&self, record: &RecordId) -> Result<Option<Vec<(Form, String)>>, RecallError> {
        match self.0.open_blob(record)? {
            (BlobState::Live, Some(bytes)) => Ok(Some(vec![(
                Form::Text,
                String::from_utf8(bytes.to_vec()).map_err(|_| RecallError::Texts)?,
            )])),
            _ => Ok(None),
        }
    }
}

fn candidate(record: &RecordId, seq: Seq) -> Candidate {
    Candidate {
        record: record.clone(),
        seq,
        kind: Kind::Turn,
        path: Some("hook-stop".into()),
        matched: None,
        written: Period(5198),
        grade: Grade::Established,
        score: 120,
        ticks: 0,
        erased: false,
        withdrawn: false,
        place: Some("b1".into()),
        also: Vec::new(),
        citations: 0,
        terms: 1,
    }
}

#[test]
fn the_vault_checks_each_hit_and_gives_the_term_key_and_texts() {
    let dir = tempfile::tempdir().unwrap();
    let shipped = pneuma_decide::shipped().unwrap();
    let rules = |s, t| shipped.records(s, t);
    let seams = pneuma_vault::Seams {
        keys: Box::new(MemKeyStore::new()),
        entropy: Box::new(SeededEntropy::new(b"recall")),
        durable: Box::new(SyncDurable),
        faults: Box::new(NoFaults),
    };
    let mut v: Vault<MemLog> = Vault::init(
        &dir.path().join("vault"),
        seams,
        Box::new(SystemClock),
        "recall-test",
        &pneuma_vault::Key::new(&[0x5e; 32]).unwrap(),
        [7; 32],
        &rules,
    )
    .unwrap();
    let mut batch = CaptureBatch::default();
    let mut ids = Vec::new();
    for (n, words) in [(3u64, "kilo lima"), (4, "lima mike")] {
        let mut idem = [0; 32];
        idem[0] = u8::try_from(n).unwrap();
        let plain = v
            .plain(words.as_bytes(), vec![IdemKey(idem)], words.as_bytes())
            .unwrap();
        let record = turn(&plain.content_hash().unwrap(), n);
        let (rid, _) = seal(&record).unwrap();
        batch
            .blobs
            .push((rid.clone(), v.seal_blob(&plain, &rid).unwrap()));
        batch.records.push(record);
        ids.push(rid);
    }
    v.write_capture(&batch).unwrap();
    // The index under the vault's term key, from the blobs' redacted text.
    let ix = ExactIndex::rebuild(v.facts(), Seq(u64::MAX), &VaultTexts(&v), v.term_key()).unwrap();
    let scope = Scope {
        client: "claude-code".into(),
        scope: key32(1),
    };
    let found = |t: &str| {
        ix.lookup(&scope, &ix.term_id(t)).map(|ids| {
            ids.into_iter()
                .cloned()
                .collect::<std::collections::BTreeSet<RecordId>>()
        })
    };
    assert_eq!(found("kilo"), Some([ids[0].clone()].into()));
    assert_eq!(found("lima"), Some(ids.iter().cloned().collect()));
    assert_eq!(found("november"), None);
    assert_eq!(ix.term_id("kilo"), TermId::of(v.term_key(), "kilo"));
    assert!(!String::from_utf8(ix.bytes()).unwrap().contains("kilo"));
    // Both verify, and a hit is returned through the vault's check.
    for id in &ids {
        assert!(v.verified(id).unwrap());
    }
    let q = Query::new("mike");
    let s = Search {
        read: ix.seq(),
        now: Period(5198),
        place: None,
        includes: None,
        filter: q.filter(),
        limit: 20,
        of: 1,
        unknown: 0,
    };
    let cands = [candidate(&ids[1], ix.doc(&ids[1]).unwrap().seq)];
    let a = answer(shipped, &s, &cands, &mut |r| v.verified(r)).unwrap();
    assert_eq!(a.hits.len(), 1);
    // One byte of the second turn's blob changes on disk.
    #[allow(clippy::disallowed_methods)]
    {
        let folder = blob_folder(v.dir(), &ids[1]);
        let file = std::fs::read_dir(&folder)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let mut bytes = std::fs::read(&file).unwrap();
        let last = bytes.len() - 1;
        bytes[last] ^= 1;
        std::fs::write(&file, bytes).unwrap();
    }
    assert!(v.verified(&ids[0]).unwrap());
    assert!(!v.verified(&ids[1]).unwrap());
    let a = answer(shipped, &s, &cands, &mut |r| v.verified(r)).unwrap();
    assert!(a.hits.is_empty());
    assert_eq!(a.abstain, Some(AbstainReason::NoneVerified));
    // A record the vault does not hold is the vault's error.
    let unknown = RecordId::parse(&format!("sha256:{}", "0".repeat(64))).unwrap();
    assert_eq!(
        v.verified(&unknown),
        Err(RecallError::Vault(VaultError::UnknownRecord))
    );
}

#[test]
fn an_index_compares_and_shows_by_its_bytes_never_its_words() {
    let k = pneuma_vault::Key::new(&[2; 32]).unwrap();
    let empty = ExactIndex::new(&k);
    let mut texts = pneuma_recall::MemTexts::new();
    let id = RecordId::parse(&format!("sha256:{}", "1".repeat(64))).unwrap();
    texts.insert(id.clone(), vec![(Form::Text, "hidden phrase".into())]);
    let item = pneuma_profile::LogItem {
        seq: Seq(1),
        received_at: pneuma_evidence::time::parse("2026-12-14T10:00:00Z").unwrap(),
        id,
        record: turn(&format!("sha256:{}", "0".repeat(64)), 5),
    };
    let mut held = ExactIndex::new(&k);
    held.apply(&item, &texts).unwrap();
    assert_ne!(empty, held);
    assert_eq!(held, held.clone());
    let shown = format!("{held:?}");
    assert!(shown.starts_with("ExactIndex"), "{shown}");
    assert!(
        shown.contains("seq: Seq(1)") && shown.contains("docs: 1"),
        "{shown}"
    );
    assert!(!shown.contains("hidden") && !shown.contains("phrase"));
}
