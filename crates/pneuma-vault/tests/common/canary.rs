//! Shared by the canary tests (contract section 15.8): a vault holding a
//! hook capture of a canary text and a paste copy of it, what the capture's
//! blob was sealed with, and the search of every file under the test's
//! temporary folder, each hit placed in the class of what remains that
//! holds it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use pneuma_evidence::canon::canonicalize;
use pneuma_log::{parse_line, Body, STORE_SYSTEM};
use pneuma_profile::{check_profile, Actor, Data, Kind, RecordId};
use pneuma_store::LogRead;
use pneuma_vault::{
    aead, open_snapshot, AnchorFile, BlobId, CaptureBatch, IdemKey, Key, KeyFile, KeyStore, Ledger,
    RecordCodes, Remains, Vault, EXPORT_FILE, IDEM_FILE, IDEM_ROLE, KEYS, KEYS_HEADER, STORE,
};

use super::erasure::{Ids, PERSON, ROLE};
use super::writes::{
    id, idem, lines, prompt, shipped, signer, store_seed, turn, witness, Rig, Ticks, NAME, RECOVERY,
};
use super::{contains, files_under};

/// The canary text: synthetic words that no other text in a test holds.
pub const CANARY: &str = "quokka marmalade zephyrine ochreous vellumcraft";

/// The export made before the erasure, under the test's folder.
pub const BEFORE: &str = "export-before";

/// The export made after it.
pub const AFTER: &str = "export-after";

/// The anchor file written after it.
pub const ANCHOR: &str = "anchor";

/// A code the exports give the hook capture, so that `pneuma.json` names
/// it: a place's code, as a decimal string.
pub const CODE: &str = "18340530";

/// What a hit lies in: a class the tombstone may list, or the tombstone
/// itself, which names its record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    Listed(Remains),
    Tombstone,
}

/// One thing the search looks for: its name, whether any hit at all is a
/// failure, every form of its bytes, and the text a log line would hold.
#[derive(Clone, Debug)]
pub struct Needle {
    pub name: &'static str,
    pub forbidden: bool,
    pub forms: Vec<Vec<u8>>,
    pub text: Option<String>,
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

impl Needle {
    /// Bytes that no file may hold, raw or as lowercase hex.
    pub fn secret(name: &'static str, bytes: &[u8]) -> Needle {
        Needle {
            name,
            forbidden: true,
            forms: vec![bytes.to_vec(), hex(bytes).into_bytes()],
            text: None,
        }
    }

    /// An id whose hits must lie in a listed class: its digest's raw bytes
    /// and its lowercase hex, which is also the text a log line holds.
    pub fn listed(name: &'static str, digest: &[u8]) -> Needle {
        let text = hex(digest);
        Needle {
            name,
            forbidden: false,
            forms: vec![digest.to_vec(), text.clone().into_bytes()],
            text: Some(text),
        }
    }
}

/// One hit: the needle, where it lies (a path under the folder searched,
/// with `(opened)` for a sealed file's body), and its class, if any.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Hit {
    pub needle: &'static str,
    pub forbidden: bool,
    pub place: String,
    pub class: Option<Class>,
}

/// The hook capture's secrets, read before the erasure.
#[derive(Clone, Debug)]
pub struct Secrets {
    pub salt: [u8; 32],
    pub content_hash: String,
    pub blob: BlobId,
    pub data_key: Vec<u8>,
    /// The data key's wrap in the key file's body: its nonce, then the key
    /// sealed with its tag.
    pub wrap: Vec<u8>,
    /// Generation n: its number, its key-encryption key and its key file.
    pub generation: u64,
    pub kek: Key,
    pub keys_file: Vec<u8>,
}

/// The vault a canary test starts from.
pub struct Canary {
    /// The hook capture of the canary text, the record the tests erase.
    pub turn: RecordId,
    /// Its prompt.
    pub prompt: RecordId,
    /// The person's paste of the same text, saved before the capture: a
    /// copy by its witness event and by its keyed witness hash.
    pub paste: RecordId,
    /// The capture's key built as from a client event id, kept.
    pub event: IdemKey,
    pub secrets: Secrets,
}

/// A paste of `words` by the person: a turn on the paste path.
fn paste_record(hash: &str, n: u64) -> pneuma_profile::Record {
    let mut r = turn(hash, n);
    r.actor = Actor::Human { id: PERSON.into() };
    if let Data::Map(fields) = &mut r.data {
        fields.insert("path".into(), Data::text("paste"));
    }
    r
}

/// Seal one blob record of `words` with these keys into a batch, and give
/// its id and what it was sealed with.
fn sealed<L: Ledger>(
    v: &mut Vault<L>,
    batch: &mut CaptureBatch,
    words: &str,
    keys: Vec<IdemKey>,
    make: impl FnOnce(&str) -> pneuma_profile::Record,
) -> (RecordId, [u8; 32], String, BlobId, Vec<u8>) {
    let plain = v.plain(words.as_bytes(), keys, words.as_bytes()).unwrap();
    let hash = plain.content_hash().unwrap();
    let record = make(&hash);
    let rid = id(&record);
    let blob = v.seal_blob(&plain, &rid).unwrap();
    let out = (
        rid.clone(),
        plain.salt,
        hash,
        blob.id,
        blob.key.as_bytes().to_vec(),
    );
    batch.blobs.push((rid, blob));
    batch.records.push(record);
    out
}

/// The body of a key file, opened under its key-encryption key.
pub fn key_body(file: &[u8], kek: &Key) -> Vec<u8> {
    let head = &file[..KEYS_HEADER - aead::NONCE_LEN];
    let nonce: [u8; aead::NONCE_LEN] = file[head.len()..KEYS_HEADER].try_into().unwrap();
    aead::open(kek, &nonce, head, &file[KEYS_HEADER..])
        .unwrap()
        .to_vec()
}

/// The wrap of one data key in a `pneuma-keys/1` file's body, after the
/// four named wraps and the store key seed's.
fn wrap_of(body: &[u8], blob: &BlobId) -> Vec<u8> {
    let named = pneuma_vault::RECOVERY_LEN + 5 * pneuma_vault::WRAP_LEN + 4;
    body[named..]
        .chunks(pneuma_vault::ENTRY_LEN)
        .find(|e| &e[..pneuma_vault::BLOB_ID_LEN] == blob.as_bytes())
        .map(|e| e[pneuma_vault::BLOB_ID_LEN..].to_vec())
        .unwrap()
}

/// A vault on log `L` in the rig: the person's paste of the canary text;
/// then the hook capture of the same text with its prompt, keyed by an
/// event key and a witness key, and the witness event that joins the
/// capture to the paste; a checkpoint; the map sealed; and an export made
/// before any erasure, under the rig's folder.
pub fn canary<L: Ledger>(rig: &Rig) -> (Vault<L>, Canary) {
    let mut v = Vault::<L>::init(
        &rig.dir(),
        rig.seams(b"canary"),
        Box::new(Ticks::default()),
        NAME,
        &store_seed(),
        RECOVERY,
        &shipped,
    )
    .unwrap();
    let mut a = CaptureBatch::default();
    let (paste, ..) = sealed(&mut v, &mut a, CANARY, vec![idem(3, 0)], |h| {
        paste_record(h, 3000)
    });
    v.write_capture(&a).unwrap();

    let event = idem(1, 1);
    let mut b = CaptureBatch::default();
    let (p, ..) = sealed(&mut v, &mut b, "its prompt", vec![idem(1, 0)], |h| {
        prompt(h, 1000)
    });
    let (t, salt, content_hash, blob, data_key) =
        sealed(&mut v, &mut b, CANARY, vec![event, idem(1, 2)], |h| {
            turn(h, 1001)
        });
    b.records.push(witness(&t, &paste));
    v.write_capture(&b).unwrap();
    v.checkpoint(&signer()).unwrap();
    v.seal_map().unwrap();
    v.export(&rig.root.path().join(BEFORE), &codes(&t)).unwrap();

    let store = rig.store();
    let generation = rig.keys().generation;
    let kek = store.get(generation).unwrap().unwrap();
    let keys_file = std::fs::read(rig.dir().join(KEYS)).unwrap();
    let wrap = wrap_of(&key_body(&keys_file, &kek), &blob);
    let secrets = Secrets {
        salt,
        content_hash,
        blob,
        data_key,
        wrap,
        generation,
        kek,
        keys_file,
    };
    let scene = Canary {
        turn: t,
        prompt: p,
        paste,
        event,
        secrets,
    };
    (v, scene)
}

/// The codes an export gives the hook capture.
pub fn codes(record: &RecordId) -> RecordCodes {
    let named = BTreeMap::from([("place".to_string(), CODE.to_string())]);
    BTreeMap::from([(record.clone(), named)])
}

/// The derived store the erasure is given: the three records.
pub fn derived(c: &Canary) -> Ids {
    Ids::of(ROLE, &[&c.turn, &c.prompt, &c.paste])
}

/// The 32 bytes a record id's or content hash's 64 hex digits spell.
pub fn digest(id: &str) -> Vec<u8> {
    let h = id.strip_prefix("sha256:").unwrap();
    (0..h.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap())
        .collect()
}

/// What the search looks for (foundation 5.8, "Erasure canary"): the
/// canary text whole and each of its words, the salt, the data key, its
/// wrap and the sealed key inside it, and generation n's key-encryption
/// key, none of which any file may hold; and the record id, the content
/// hash and the blob id, each of whose hits must lie in a listed class.
pub fn needles(c: &Canary) -> Vec<Needle> {
    let s = &c.secrets;
    let mut out = vec![Needle::secret("canary text", CANARY.as_bytes())];
    for word in CANARY.split(' ') {
        out.push(Needle::secret("canary word", word.as_bytes()));
    }
    out.extend([
        Needle::secret("salt", &s.salt),
        Needle::secret("data key", &s.data_key),
        Needle::secret("wrapped data key", &s.wrap),
        Needle::secret("sealed data key", &s.wrap[aead::NONCE_LEN..]),
        Needle::secret("previous key-encryption key", s.kek.as_bytes()),
        Needle::listed("record id", &digest(c.turn.as_str())),
        Needle::listed("content hash", &digest(&s.content_hash)),
        Needle::listed("blob id", s.blob.as_bytes()),
    ]);
    out
}

/// The classes of a log line that holds `text` (reading 58): the
/// record's own entry and object; a checkpoint; an attestation; the
/// tombstone of the record; any other record that names it, an event.
/// A hit in an entry that is not the record's has no class.
fn line_classes(line: &str, text: &str, record: &RecordId) -> Vec<Option<Class>> {
    let mut out = Vec::new();
    if !line.contains(text) {
        return out;
    }
    let Ok(parsed) = parse_line(line.as_bytes()) else {
        return vec![None];
    };
    let own = parsed.entry.reference == record.as_str();
    if parsed.entry_canonical.contains(text) {
        out.push(own.then_some(Class::Listed(Remains::Entry)));
    }
    let (body, attestation) = match &parsed.body {
        Body::Object(v) => (v, false),
        Body::Attestation(v) => (v, true),
    };
    if !canonicalize(body).contains(text) {
        return out;
    }
    let system = body
        .get("subject")
        .and_then(|s| s.get("system"))
        .and_then(|s| s.as_str());
    let class = if attestation {
        Class::Listed(Remains::Attestations)
    } else if system == Some(STORE_SYSTEM) {
        Class::Listed(Remains::Checkpoints)
    } else if own {
        Class::Listed(Remains::Object)
    } else {
        match check_profile(body) {
            Ok(r) if r.kind == Kind::Erasure && r.subject.key == record.as_str() => {
                Class::Tombstone
            }
            _ => Class::Listed(Remains::Events),
        }
    };
    out.push(Some(class));
    out
}

/// Whether an object's text is a tombstone of the record.
fn is_tombstone_of(object: &str, record: &RecordId) -> bool {
    let value = pneuma_evidence::json::parse(object.as_bytes()).unwrap();
    matches!(check_profile(&value), Ok(r) if r.kind == Kind::Erasure && r.subject.key == record.as_str())
}

/// The lines of an export's segment files.
fn export_lines(dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for (path, bytes) in files_under(dir) {
        if path.extension().is_some_and(|x| x == "jsonl") {
            let text = String::from_utf8(bytes).unwrap();
            out.extend(text.lines().map(str::to_string));
        }
    }
    out
}

/// Where a file lies, which decides the class of its hits (reading 58).
enum Place {
    /// CER's files of the log, or of an export made after the erasure:
    /// each hit lies in the classes of the lines that hold it.
    Log(Vec<String>),
    /// An export made before the erasure: `exports`.
    Before,
    /// The codes of an export made after: the record object's.
    Codes,
    /// An anchor file: the tombstones it lists (contract section 14.2), so
    /// a hit in a listed tombstone's object is the tombstone's.
    Anchor(Vec<String>),
    /// Anything else: no class.
    Other,
}

fn place_of(path: &Path, root: &Path, vault: &Path, log: &[String]) -> Place {
    if path.starts_with(vault.join(STORE)) {
        Place::Log(log.to_vec())
    } else if path.starts_with(root.join(BEFORE)) {
        Place::Before
    } else if path == root.join(ANCHOR) {
        let file = AnchorFile::parse(&std::fs::read(path).unwrap()).unwrap();
        Place::Anchor(
            file.tombstones
                .unwrap_or_default()
                .into_iter()
                .map(|t| t.object)
                .collect(),
        )
    } else if path.starts_with(root.join(AFTER)) {
        if path.file_name().is_some_and(|n| n == EXPORT_FILE) {
            Place::Codes
        } else {
            Place::Log(export_lines(&root.join(AFTER)))
        }
    } else {
        Place::Other
    }
}

/// The hits of the needles in `hay`, which lies at `place`.
fn hits_in(
    hay: &[u8],
    shown: &str,
    place: &Place,
    needles: &[Needle],
    record: &RecordId,
    out: &mut Vec<Hit>,
) {
    for n in needles {
        if !n.forms.iter().any(|f| contains(hay, f)) {
            continue;
        }
        let classes: Vec<Option<Class>> = match (place, &n.text) {
            (Place::Log(lines), Some(text)) => {
                let found: BTreeSet<Option<Class>> = lines
                    .iter()
                    .flat_map(|l| line_classes(l, text, record))
                    .collect();
                // A hit in the log's files that no line holds lies in no
                // class: a stale page.
                if found.is_empty() {
                    vec![None]
                } else {
                    found.into_iter().collect()
                }
            }
            (Place::Before, _) => vec![Some(Class::Listed(Remains::Exports))],
            (Place::Codes, Some(_)) => vec![Some(Class::Listed(Remains::Object))],
            (Place::Anchor(objects), Some(text)) => {
                let tombstone = objects
                    .iter()
                    .any(|o| o.contains(text.as_str()) && is_tombstone_of(o, record));
                vec![tombstone.then_some(Class::Tombstone)]
            }
            _ => vec![None],
        };
        for class in classes {
            out.push(Hit {
                needle: n.name,
                forbidden: n.forbidden,
                place: shown.to_string(),
                class,
            });
        }
    }
}

/// Search every file under the rig's folder, and every path's name, for
/// each needle, and the bodies of the key file, the map and the derived
/// store's snapshot opened under the keys the vault holds now. Each hit
/// gets its class (reading 58). `log` holds the vault's log's lines.
pub fn search(rig: &Rig, needles: &[Needle], record: &RecordId, log: &[String]) -> Vec<Hit> {
    let root = rig.root.path();
    let vault = rig.dir();
    let mut out = Vec::new();
    for (path, bytes) in files_under(root) {
        let shown = path
            .strip_prefix(root)
            .unwrap()
            .iter()
            .map(|part| part.to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
        // A path that names a needle, such as a record's blob folder.
        for n in needles {
            if n.forms.iter().any(|f| contains(shown.as_bytes(), f)) {
                out.push(Hit {
                    needle: n.name,
                    forbidden: n.forbidden,
                    place: format!("{shown} (name)"),
                    class: None,
                });
            }
        }
        let place = place_of(&path, root, &vault, log);
        hits_in(&bytes, &shown, &place, needles, record, &mut out);
    }
    // The sealed files' bodies, as the vault's keys open them now.
    let store = rig.store();
    let file = std::fs::read(vault.join(KEYS)).unwrap();
    let generation = KeyFile::generation_of(&file).unwrap();
    let kek = store.get(generation).unwrap().unwrap();
    let snapshot_key = rig.keys().snapshot;
    hits_in(
        &key_body(&file, &kek),
        "vault/keys (opened)",
        &Place::Other,
        needles,
        record,
        &mut out,
    );
    let body = snapshot(&vault, IDEM_FILE, IDEM_ROLE, &snapshot_key);
    map_hits(&body, needles, &mut out);
    let body = snapshot(&vault, ROLE, ROLE, &snapshot_key);
    let shown = format!("vault/{ROLE} (opened)");
    hits_in(&body, &shown, &Place::Other, needles, record, &mut out);
    out.sort();
    out.dedup();
    out
}

/// The hits in the map's body (contract section 9.3), read by its rows:
/// a record's digest in a key row is a kept key's erased row,
/// `idem-key`; anything else the body holds lies in no class.
fn map_hits(body: &[u8], needles: &[Needle], out: &mut Vec<Hit>) {
    let mut fields: Vec<(&[u8], bool)> = Vec::new();
    let mut rest = body;
    for key_rows in [true, false] {
        let Some((count, after)) = rest.split_first_chunk::<4>() else {
            break;
        };
        let n = u32::from_be_bytes(*count) as usize;
        for row in after[..n * 64].chunks(64) {
            fields.push((&row[..32], false));
            fields.push((&row[32..], false));
            if key_rows {
                fields.last_mut().unwrap().1 = true;
            }
        }
        rest = &after[n * 64..];
    }
    for n in needles {
        let mut classes = BTreeSet::new();
        for (field, key_row) in &fields {
            if n.forms.iter().any(|f| f.as_slice() == *field) {
                let erased_row = *key_row && n.name == "record id";
                classes.insert(erased_row.then_some(Class::Listed(Remains::IdemKey)));
            }
        }
        if classes.is_empty() && n.forms.iter().any(|f| contains(body, f)) {
            classes.insert(None);
        }
        for class in classes {
            out.push(Hit {
                needle: n.name,
                forbidden: n.forbidden,
                place: "vault/idem (opened)".to_string(),
                class,
            });
        }
    }
}

/// A snapshot file's body under this key, or nothing when it is not there
/// or does not open.
fn snapshot(dir: &Path, name: &str, role: &str, key: &Key) -> Vec<u8> {
    std::fs::read(dir.join(name))
        .ok()
        .and_then(|f| open_snapshot(&f, role, key).ok())
        .map(|(_, body)| body)
        .unwrap_or_default()
}

/// The hits the tombstone's `remains` does not explain (contract section
/// 15.8): every hit of a needle no file may hold, and each hit of an id
/// that lies in no class, or in a class the tombstone does not list. The
/// tombstone's own line is always explained.
pub fn unlisted<'h>(hits: &'h [Hit], remains: &BTreeSet<Remains>) -> Vec<&'h Hit> {
    hits.iter()
        .filter(|h| {
            if h.forbidden {
                return true;
            }
            match h.class {
                None => true,
                Some(Class::Tombstone) => false,
                Some(Class::Listed(c)) => !remains.contains(&c),
            }
        })
        .collect()
}

/// The log's lines, as text.
pub fn log_lines(log: &dyn LogRead) -> Vec<String> {
    lines(log).into_iter().map(|(_, l)| l).collect()
}
