//! The vault the server holds, and the fold and exact index it keeps in
//! step with the vault's log, as the synth runner keeps them; each tool is
//! one call into the workspace crates, and its result a JSON value whose
//! codes, counts and seqs are decimal strings. Before each call, and once
//! at start, it drains the hooks' spool into the vault through one
//! capturer kept across calls.

use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use evidence_store::{LogRead, SqliteLog, SystemClock};
use pneuma_capture::{
    decode_body, CaptureError, Capturer, Client, HookEvent, Memory, Origin, Prior, SessionRef, Turn,
};
use pneuma_decide::{skip_states, Shipped};
use pneuma_match::Form;
use pneuma_profile::{
    deterministic_at, period_of, seal, Actor, Content, Data, FactLog, Kind, LogItem, Record,
    RecordId, Seq, Subject, SubjectType, Timestamp,
};
use pneuma_recall::{recall, Caller, ExactIndex, Query, RecallError, Reply, TextSource, LIMIT};
use pneuma_state::{RecordView, State};
use pneuma_vault::{
    BlobState, Durable, Entropy, FileKeyStore, HitCheck, Key, Ledger, NoFaults, OsEntropy,
    RecoverySecret, Seams, SyncDurable, Vault, VaultError, Written, KEYS, KEYS_NEXT,
};
use pneuma_verify::{codes_as_of, verify_vault};
use serde_json::{json, Map, Value};

use crate::args::Paths;
use crate::spool::{self, spool_of, Entry, Turns, REJECTED};

/// The client the server names when `--client` is not given: design 6's
/// row for a desktop chat through a local server. The host is not asked.
pub const CLIENT: Client = Client::Desktop;

/// The project scope key of every record the server writes and every
/// recall it runs: the first 16 bytes of SHA-256 of
/// `pneuma-mcp-thin/0 project`, as 32 lowercase hex. One per vault.
pub const SCOPE: &str = "dc6bff215b1ae5f1f9a49bee09c8e7d4";

/// The name the vault's log is made with.
pub const NAME: &str = "pneuma-mcp-thin";

/// The store key's seed file in the key store's folder: 64 hex digits, as
/// CER's `SeedSigner::from_file` reads it. It signs the log's genesis now
/// and its checkpoints once an idle pass makes them; the vault's key file
/// seals the same seed (vault contract, reading 80).
pub const STORE_KEY: &str = "store-key";

/// The names a vault folder may hold before a new vault is made in it:
/// what an init cut short leaves.
pub const INIT_NAMES: [&str; 4] = [KEYS, KEYS_NEXT, "store", "blobs"];

/// The notice every quote and recall carries (design 7).
pub const VERIFIED: &str = "verified means unaltered since recording, not correct";

/// Why the vault was not opened: a code and what it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// The code.
    pub code: String,
    /// What it names: a path or a library's own message, never captured
    /// text.
    pub detail: String,
}

impl Refusal {
    fn new(code: &str, detail: impl Into<String>) -> Refusal {
        Refusal {
            code: code.to_string(),
            detail: detail.into(),
        }
    }
}

impl From<VaultError> for Refusal {
    fn from(e: VaultError) -> Refusal {
        Refusal::new(&format!("vault: {}", e.code()), e.to_string())
    }
}

impl From<io::Error> for Refusal {
    fn from(e: io::Error) -> Refusal {
        Refusal::new("io", e.kind().to_string())
    }
}

/// A tool's result: its JSON value, and whether it is a refusal.
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    /// A refusal: the tool did nothing it was asked.
    pub refused: bool,
    /// The value, with `why` and, when refused, abstained or not counted,
    /// `why_not`.
    pub body: Value,
}

impl Outcome {
    /// A refusal with its reason and codes.
    pub fn refused(why: &str, why_not: &[&str]) -> Outcome {
        Outcome {
            refused: true,
            body: json!({ "why": why, "why_not": why_not }),
        }
    }

    fn done(mut body: Value, why: String, why_not: Vec<String>) -> Outcome {
        body["why"] = Value::String(why);
        if !why_not.is_empty() {
            body["why_not"] = json!(why_not);
        }
        Outcome {
            refused: false,
            body,
        }
    }
}

/// A tool call, as the server's thread takes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Call {
    /// `capture_answer {session_id, text}`.
    Capture {
        /// The chat's session id, as the model passed it.
        session_id: String,
        /// The answer.
        text: String,
    },
    /// `recall {query, place?, includes?, cites?, limit?}`.
    Recall {
        /// The words.
        query: String,
        /// "Under X", an address.
        place: Option<String>,
        /// "Includes mode M", a mode's address.
        includes: Option<String>,
        /// "Cites at least k", k as a decimal string.
        cites: Option<String>,
        /// At most this many hits, 1 to 20.
        limit: Option<u64>,
    },
    /// `get {record}`.
    Get {
        /// The record's id.
        record: String,
    },
    /// `verify {}`.
    Verify,
}

/// A path with its folders resolved: the nearest folder above it that
/// exists, through its symbolic links, then the rest as written.
pub fn resolve(path: &Path) -> io::Result<PathBuf> {
    let mut rest = Vec::new();
    let mut at = path.to_path_buf();
    loop {
        let here = if at.as_os_str().is_empty() {
            Path::new(".")
        } else {
            at.as_path()
        };
        match fs::canonicalize(here) {
            Ok(mut found) => {
                found.extend(rest.iter().rev());
                return Ok(found);
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                let Some(name) = at.file_name() else {
                    return Err(e);
                };
                rest.push(name.to_os_string());
                at.pop();
            }
            Err(e) => return Err(e),
        }
    }
}

/// The folders a vault and its keys may not lie in: the spike's own folder
/// and, when the spike still sits in it, the repository it was built from,
/// known by its `AGENTS.md` two folders up.
pub fn protected() -> Vec<PathBuf> {
    let spike = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut out: Vec<PathBuf> = fs::canonicalize(spike).into_iter().collect();
    if let Ok(root) = fs::canonicalize(spike.join("../..")) {
        if root.join("AGENTS.md").is_file() {
            out.push(root);
        }
    }
    out
}

/// `inside-repository` when `path` lies in the repository or the spike's
/// folder: a person's vault and keys are never where a commit could take
/// them.
pub fn outside_repository(path: &Path) -> Result<(), Refusal> {
    let resolved = resolve(path)?;
    if protected().iter().any(|p| resolved.starts_with(p)) {
        return Err(Refusal::new(
            "inside-repository",
            format!("{} lies in the repository", path.display()),
        ));
    }
    Ok(())
}

/// Whether a vault folder may take a new vault: absent, or holding only
/// what an init cut short leaves.
fn empty_enough(dir: &Path) -> io::Result<bool> {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(true),
        Err(e) => return Err(e),
    };
    for entry in entries {
        let name = entry?.file_name();
        if !INIT_NAMES.iter().any(|n| name.to_str() == Some(n)) {
            return Ok(false);
        }
    }
    Ok(true)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A fresh key of 16 bytes from the system's randomness, as 32 lowercase
/// hex.
fn fresh_key() -> Result<String, Refusal> {
    let mut b = [0u8; 16];
    OsEntropy.fill(&mut b)?;
    Ok(hex(&b))
}

/// The store key's seed: the seed file in the key store's folder, made
/// from the system's randomness when there is none, readable by its owner
/// alone, and synced with its folder. The vault seals it in its key file
/// too, so a restore recovers it (vault contract, reading 80).
fn store_key(keys: &Path) -> Result<Key, Refusal> {
    let path = keys.join(STORE_KEY);
    if !path.exists() {
        let mut seed = [0u8; 32];
        OsEntropy.fill(&mut seed)?;
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut f = options.open(&path)?;
        f.write_all(format!("{}\n", hex(&seed)).as_bytes())?;
        SyncDurable.sync(&f, &path)?;
        SyncDurable.sync(&File::open(keys)?, keys)?;
    }
    // 64 hex digits; a final LF, as the file is written, is ignored.
    let text = fs::read_to_string(&path)?;
    let digits = text.trim();
    let seed: Option<Vec<u8>> = (digits.len() == 64)
        .then(|| {
            (0..64)
                .step_by(2)
                .map(|i| {
                    digits
                        .get(i..i + 2)
                        .and_then(|d| u8::from_str_radix(d, 16).ok())
                })
                .collect()
        })
        .flatten();
    let seed = seed.ok_or_else(|| Refusal::new("store-key", "E_USAGE"))?;
    Ok(Key::new(&seed)?)
}

/// The vault in `paths.vault`, opened when its log is there and made
/// otherwise, with its key store in `paths.keys`, the system's randomness
/// and clock, and the shipped rule sets' records. Refused when either
/// folder lies in the repository, when a new vault's folder holds anything
/// an init cut short does not leave, when the key store lies in the vault
/// folder, and when another process holds the log's writer lease.
pub fn open_vault(paths: &Paths) -> Result<Vault<SqliteLog>, Refusal> {
    outside_repository(&paths.vault)?;
    outside_repository(&paths.keys)?;
    let shipped = pneuma_decide::shipped().map_err(|e| Refusal::new("decide", e.code()))?;
    let rules = |read: Seq, received: Timestamp| shipped.records(read, received);
    let exists = paths.vault.join("store").join("log.db").exists();
    if !exists && !empty_enough(&paths.vault)? {
        return Err(Refusal::new(
            "folder-not-empty",
            format!(
                "{} holds files that are not a vault's",
                paths.vault.display()
            ),
        ));
    }
    fs::create_dir_all(&paths.vault)?;
    let store = FileKeyStore::open(&paths.keys, &[&paths.vault], SyncDurable)?;
    let seams = Seams {
        keys: Box::new(store),
        entropy: Box::new(OsEntropy),
        durable: Box::new(SyncDurable),
        faults: Box::new(NoFaults),
    };
    if exists {
        return Ok(Vault::open(
            &paths.vault,
            seams,
            Box::new(SystemClock),
            &rules,
        )?);
    }
    let seed = store_key(&paths.keys)?;
    // The screen that shows the recovery secret once is the app's
    // (E25-T03), so the spike draws a secret, gives the vault its public
    // key, and keeps the secret nowhere: the vault's recovery copies open
    // for no one, and losing the key folder still loses the vault.
    let recovery = RecoverySecret::draw(&mut OsEntropy)?.public();
    Ok(Vault::init(
        &paths.vault,
        seams,
        Box::new(SystemClock),
        NAME,
        &seed,
        recovery,
        &rules,
    )?)
}

/// Recall's text source over the vault's blobs: a record's redacted parts
/// in capture's stored layout, as the synth runner reads them.
struct Texts<'v, L: Ledger>(&'v Vault<L>);

impl<L: Ledger> TextSource for Texts<'_, L> {
    fn parts(&self, record: &RecordId) -> Result<Option<Vec<(Form, String)>>, RecallError> {
        let (state, bytes) = self.0.open_blob(record).map_err(|_| RecallError::Texts)?;
        let (BlobState::Live, Some(bytes)) = (state, bytes) else {
            return Ok(None);
        };
        let parts = decode_body(&bytes).map_err(|_| RecallError::Texts)?;
        parts
            .into_iter()
            .map(|p| {
                String::from_utf8(p.bytes)
                    .map(|t| (p.form, t))
                    .map_err(|_| RecallError::Texts)
            })
            .collect::<Result<Vec<_>, _>>()
            .map(Some)
    }
}

/// A text field of a record's inline content.
fn inline_text<'r>(record: &'r Record, field: &str) -> Option<&'r str> {
    match &record.content {
        Content::Inline(d) => d.get(field).and_then(Data::as_text),
        _ => None,
    }
}

/// What a check of one record found, as a code.
fn hit_code(check: HitCheck) -> &'static str {
    match check {
        HitCheck::Verified => "verified",
        HitCheck::Unverified => "unverified",
        HitCheck::ObjectAltered => "object-altered",
        HitCheck::Blob(BlobState::Live) => "blob-live",
        HitCheck::Blob(BlobState::Erased) => "erased",
        HitCheck::Blob(BlobState::Missing) => "blob-missing",
        HitCheck::Blob(BlobState::Altered) => "blob-altered",
    }
}

/// What the drains of the spool did since the last tool result said so:
/// entries fed to the capturer, entries moved aside, the turn records
/// written, and the codes of what was not taken or not witnessed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Spooled {
    /// Entries whose events were written, then removed from the spool.
    pub fed: u64,
    /// Entries moved aside to the spool's `rejected` folder.
    pub rejected: u64,
    /// The turn records the fed entries wrote, by id.
    pub records: Vec<String>,
    /// Codes, each once: why an entry was rejected or held, or why a stop
    /// had no transcript copy.
    pub why_not: Vec<String>,
}

impl Spooled {
    fn note(&mut self, code: &str) {
        if !self.why_not.iter().any(|c| c == code) {
            self.why_not.push(code.to_string());
        }
    }

    fn is_empty(&self) -> bool {
        *self == Spooled::default()
    }
}

/// The vault, the fold and the exact index, in step with the log; and the
/// hook path's spool, its capturer's memory and its turn ids.
pub struct Held {
    vault: Vault<SqliteLog>,
    shipped: &'static Shipped,
    state: State,
    index: ExactIndex,
    session: String,
    client: Client,
    spool: Option<PathBuf>,
    capture: Option<Memory>,
    turns: Turns,
    setting_on: bool,
    spooled: Spooled,
}

impl Held {
    /// Open or make the vault, then fold its log and index it.
    pub fn open(paths: &Paths, client: Client) -> Result<Held, Refusal> {
        let vault = open_vault(paths)?;
        let shipped = pneuma_decide::shipped().map_err(|e| Refusal::new("decide", e.code()))?;
        let mut held = Held {
            index: ExactIndex::new(vault.term_key()),
            state: State::new(shipped),
            vault,
            shipped,
            session: fresh_key()?,
            client,
            spool: spool_of(&paths.vault),
            capture: None,
            turns: Turns::default(),
            setting_on: false,
            spooled: Spooled::default(),
        };
        held.catch_up()
            .map_err(|code| Refusal::new(&code, "the log did not fold"))?;
        held.drain();
        Ok(held)
    }

    /// Run one call, after draining the spool; the result says what the
    /// drains did since the last result said so.
    pub fn run(&mut self, call: Call) -> Outcome {
        self.drain();
        let mut out = self.call(call);
        self.report(&mut out);
        out
    }

    fn call(&mut self, call: Call) -> Outcome {
        match call {
            Call::Capture { session_id, text } => self.capture(&session_id, &text),
            Call::Recall {
                query,
                place,
                includes,
                cites,
                limit,
            } => self.recall(query, place, includes, cites, limit),
            Call::Get { record } => self.get(&record),
            Call::Verify => self.verify(),
        }
    }

    /// Apply every item the log gained to the index and the fold.
    fn catch_up(&mut self) -> Result<(), String> {
        let from = self.index.seq();
        let new: Vec<LogItem> = FactLog::upto(self.vault.facts(), Seq(u64::MAX))
            .iter()
            .filter(|i| i.seq > from)
            .cloned()
            .collect();
        let texts = Texts(&self.vault);
        for item in &new {
            self.index
                .apply(item, &texts)
                .map_err(|e| format!("index: {}", e.code()))?;
            self.state
                .apply(item)
                .map_err(|e| format!("fold: {}", e.error.code()))?;
        }
        Ok(())
    }

    fn head(&self) -> Result<u64, String> {
        LogRead::head(self.vault.log())
            .map(|h| h.seq)
            .map_err(|e| format!("store: {}", e.code_str()))
    }

    /// Each code of each record as of the head, by name.
    fn codes(&self, records: &[&RecordId]) -> Result<Value, String> {
        let all = codes_as_of(self.vault.facts(), Seq(self.head()?)).map_err(|e| e.to_string())?;
        let mut out = Map::new();
        for r in records {
            let named = all.get(*r).cloned().unwrap_or_default();
            out.insert(r.as_str().to_string(), json!(named));
        }
        Ok(Value::Object(out))
    }

    /// The reasons recall skips a record in the period of `now`, as recall
    /// reads them.
    fn skips(&self, v: &RecordView, now: Timestamp) -> Result<Vec<String>, String> {
        let w = &self.shipped.decay.windows;
        let period = period_of(now).0;
        let ticks = pneuma_grade::ticks(&v.history, period, w).map_err(|e| e.to_string())?;
        Ok(skip_states(
            v.graded.grade,
            period - v.written.0,
            ticks,
            v.matched,
            v.erased,
            v.withdrawn,
            w,
        )
        .into_iter()
        .map(str::to_string)
        .collect())
    }

    /// Write a use fact of the server's session.
    fn write_use(&mut self, record: &Record) -> Result<RecordId, String> {
        let (id, _) = seal(record).map_err(|_| "record".to_string())?;
        self.vault
            .append_events(std::slice::from_ref(record))
            .map_err(|e| format!("vault: {}", e.code()))?;
        self.catch_up()?;
        Ok(id)
    }

    /// `capture_answer`: the text as a stop of the session's next turn, its
    /// number the log's next seq, closed at once by the session's end, so
    /// it is written now as one batch through the capturer.
    fn capture(&mut self, session_id: &str, text: &str) -> Outcome {
        if session_id.is_empty() {
            return Outcome::refused("No session id was given.", &["empty-session-id"]);
        }
        match self.capture_inner(session_id, text) {
            Ok(o) => o,
            Err(code) => Outcome::refused("The capture was not written.", &[code.as_str()]),
        }
    }

    fn capture_inner(&mut self, session_id: &str, text: &str) -> Result<Outcome, String> {
        let turn = (self.head()? + 1).to_string();
        let session = SessionRef {
            client: self.client,
            id: session_id.as_bytes().to_vec(),
        };
        let written = {
            let mut c = Capturer::new(
                &mut self.vault,
                self.shipped,
                SCOPE,
                Box::new(OsEntropy),
                Box::new(SystemClock),
            )
            .map_err(|e| e.to_string())?;
            c.on_event(HookEvent::ReplyStopped(Turn {
                session: session.clone(),
                turn: turn.as_bytes().to_vec(),
                event: None,
                bytes: text.as_bytes().to_vec(),
                labels: BTreeSet::new(),
                origin: Origin::Automated,
                prior: Prior::NotGiven,
            }))
            .map_err(|e| e.to_string())?;
            c.on_event(HookEvent::SessionEnded(session))
                .map_err(|e| e.to_string())?
        };
        self.catch_up()?;
        let id = written
            .receipts()
            .iter()
            .filter_map(|r| RecordId::parse(&r.reference))
            .find(|id| {
                self.vault
                    .facts()
                    .by_id(id)
                    .is_some_and(|i| i.record.kind == Kind::Turn)
            })
            .ok_or_else(|| "no-turn".to_string())?;
        let v = self
            .state
            .record(&id)
            .ok_or_else(|| "not-folded".to_string())?;
        let mut why_not = vec!["session-unknown".to_string()];
        why_not.extend(self.skips(v, SystemClock.now_ts())?);
        let already = matches!(written, Written::Already(_));
        let grade = v.graded.grade.name();
        let codes = self.codes(&[&id])?;
        let why = format!(
            "{} as turn {turn} of the session, at once; grade {grade}, score {}. The session id resolves to no logged setting and no witness reached the server, so the record stays at the grade the capturer gives it.",
            if already { "Held already" } else { "Written" },
            v.score
        );
        Ok(Outcome::done(
            json!({
                "capture_id": id.as_str(),
                "turn": turn,
                "grade": grade,
                "score": v.score.to_string(),
                "place": v.place.as_ref().map(|p| p.place.clone()),
                "codes": codes[id.as_str()],
            }),
            why,
            why_not,
        ))
    }

    /// `recall`: thin recall's exact half in the server's read scope, and
    /// its use fact.
    fn recall(
        &mut self,
        text: String,
        place: Option<String>,
        includes: Option<String>,
        cites: Option<String>,
        limit: Option<u64>,
    ) -> Outcome {
        let limit = match limit.map(u32::try_from) {
            None => LIMIT,
            Some(Ok(l)) => l,
            Some(Err(_)) => {
                return Outcome::refused("Refused before any search.", &["limit-above-20"])
            }
        };
        let query = Query {
            text,
            place,
            includes,
            cites,
            limit,
        };
        match self.recall_inner(&query) {
            Ok(o) => o,
            Err(code) => Outcome::refused("Recall did not run.", &[code.as_str()]),
        }
    }

    fn recall_inner(&mut self, query: &Query) -> Result<Outcome, String> {
        let caller = Caller {
            client: self.client.name().to_string(),
            scope: SCOPE.to_string(),
            session: self.session.clone(),
        };
        let now = SystemClock.now_ts();
        let reply = recall(&self.index, &self.state, &self.vault, query, &caller, now)
            .map_err(|e| e.to_string())?;
        let a = match reply {
            Reply::Refused(why) => {
                let codes: Vec<&str> = why.iter().map(|r| r.code()).collect();
                return Ok(Outcome::refused("Refused before any search.", &codes));
            }
            Reply::Answered(a) => a,
        };
        let use_id = self.write_use(&a.use_fact.record)?;
        let answer = &a.answer;
        let ids: Vec<&RecordId> = answer.hits.iter().map(|h| &h.record).collect();
        let codes = self.codes(&ids)?;
        let hits: Vec<Value> = answer
            .hits
            .iter()
            .map(|h| {
                json!({
                    "record": h.record.as_str(),
                    "why": h.why_text(),
                    "codes": codes[h.record.as_str()],
                })
            })
            .collect();
        let why = match answer.abstain {
            None => format!(
                "{} hit(s) from the exact half, each verified before it was returned.",
                hits.len()
            ),
            Some(r) => format!("No record matched: {}.", r.name()),
        };
        Ok(Outcome::done(
            json!({
                "hits": hits,
                "inferred": [],
                "abstain": answer.abstain.map(|r| r.name()),
                "notice": format!("inferred[] is empty: thin recall has no similarity half. Hits are records, not quotes; {VERIFIED}."),
                "unknown": answer.unknown.to_string(),
                "use": use_id.as_str(),
            }),
            why,
            answer.why_not.iter().map(|s| s.to_string()).collect(),
        ))
    }

    /// `get`: one record's redacted text from its blob, checked as a hit is,
    /// with its grade, codes and the reasons recall would skip it, and its
    /// use fact. An erased record is never returned, nor one the person
    /// withdrew, which is refused `withdrawn` with no use fact until the
    /// person restores it (design 6, "Withdrawal and erasure").
    fn get(&mut self, record: &str) -> Outcome {
        let Some(id) = RecordId::parse(record) else {
            return Outcome::refused("That is not a record id.", &["bad-record-id"]);
        };
        match self.get_inner(&id) {
            Ok(o) => o,
            Err(code) => Outcome::refused("The record was not returned.", &[code.as_str()]),
        }
    }

    fn get_inner(&mut self, id: &RecordId) -> Result<Outcome, String> {
        let now = SystemClock.now_ts();
        let Some(v) = self.state.record(id) else {
            return Err("unknown-record".into());
        };
        if v.erased {
            return Err("erased".into());
        }
        if v.withdrawn {
            return Err("withdrawn".into());
        }
        let skips = self.skips(v, now)?;
        let (kind, grade, score) = (v.kind.name(), v.graded.grade.name(), v.score);
        let place = v.place.as_ref().map(|p| p.place.clone());
        let check = self
            .vault
            .verify_hit(id)
            .map_err(|e| e.code().to_string())?;
        if check != HitCheck::Verified {
            return Err(hit_code(check).into());
        }
        let (state, bytes) = self.vault.open_blob(id).map_err(|e| e.code().to_string())?;
        let (BlobState::Live, Some(bytes)) = (state, bytes) else {
            return Err(hit_code(HitCheck::Blob(state)).into());
        };
        let parts: Vec<Value> = decode_body(&bytes)
            .map_err(|e| e.to_string())?
            .into_iter()
            .map(|p| {
                json!({
                    "kind": p.kind.name(),
                    "form": p.form.name(),
                    "text": String::from_utf8_lossy(&p.bytes),
                })
            })
            .collect();
        let use_record = Record {
            kind: Kind::Use,
            subject: Subject {
                kind: SubjectType::Session,
                key: self.session.clone(),
            },
            actor: Actor::Service,
            at: deterministic_at(now, &[]),
            prev: Vec::new(),
            content: Content::Inline(Data::map([
                ("client", Data::text(self.client.name())),
                ("call", Data::text("get")),
                ("hits", Data::set([Data::text(id.as_str())])),
                ("inferred", Data::set([])),
            ])),
            data: Data::map(Vec::<(String, Data)>::new()),
        };
        let use_id = self.write_use(&use_record)?;
        let codes = self.codes(&[id])?;
        let why = format!(
            "A {kind} record, grade {grade}, score {score}; its blob opened and verified. Its text is quoted data: {VERIFIED}."
        );
        Ok(Outcome::done(
            json!({
                "record": id.as_str(),
                "kind": kind,
                "grade": grade,
                "score": score.to_string(),
                "place": place,
                "codes": codes[id.as_str()],
                "parts": parts,
                "notice": VERIFIED,
                "use": use_id.as_str(),
            }),
            why,
            skips,
        ))
    }

    /// Put what the drains did into a result, once: `spool` with its counts
    /// as decimal strings, and `spool-rejected` among `why_not` when an
    /// entry was moved aside.
    fn report(&mut self, out: &mut Outcome) {
        if self.spooled.is_empty() {
            return;
        }
        let s = std::mem::take(&mut self.spooled);
        out.body["spool"] = json!({
            "fed": s.fed.to_string(),
            "rejected": s.rejected.to_string(),
            "records": s.records,
            "why_not": s.why_not,
        });
        if s.rejected > 0 {
            let codes = out.body.as_object_mut().map(|o| {
                o.entry("why_not")
                    .or_insert_with(|| Value::Array(Vec::new()))
            });
            if let Some(Value::Array(a)) = codes {
                a.push(json!("spool-rejected"));
            }
        }
    }

    /// Drain the spool, oldest entry first, until it is empty or an entry
    /// must wait: each entry's events go to the hook path's one capturer,
    /// and the entry is removed only once they are in the vault. An entry
    /// that does not parse, or whose events capture refuses, is moved
    /// aside. One the vault or the fold refused stays for the next drain.
    fn drain(&mut self) {
        let Some(spool) = self.spool.clone() else {
            return;
        };
        let Ok(dir) = fs::read_dir(&spool) else {
            return;
        };
        let mut entries: Vec<PathBuf> = dir
            .filter_map(Result::ok)
            .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
            .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
            .map(|e| e.path())
            .collect();
        entries.sort();
        for path in entries {
            if !self.take(&path) {
                break;
            }
        }
    }

    /// Take one spool entry; false when it must wait, which stops the
    /// drain so that entries are never taken out of order.
    fn take(&mut self, path: &Path) -> bool {
        let Ok(bytes) = fs::read(path) else {
            self.spooled.note("spool-unread");
            return false;
        };
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let entry = match Entry::from_bytes(&bytes) {
            Ok(e) => e,
            Err(code) => return self.reject(path, code),
        };
        if let Entry::Stop {
            transcript: Err(why),
            ..
        } = &entry
        {
            self.spooled.note(why);
        }
        let mut turns = self.turns.clone();
        let events = match turns.events(&entry, &name) {
            Ok(e) => e,
            Err(code) => return self.reject(path, code),
        };
        if let Err(code) = self.setting() {
            self.spooled.note(&code);
            return false;
        }
        match self.feed(events) {
            Ok(records) => {
                self.turns = turns;
                self.spooled.fed += 1;
                self.spooled.records.extend(records);
                // The entry's events are in the vault, so the entry goes.
                let removed = fs::remove_file(path); // DELETE-OK(spool entry held in the vault)
                if removed.is_err() {
                    self.spooled.note("spool-unremoved");
                }
                true
            }
            Err(e @ (CaptureError::Vault(_) | CaptureError::Fold(_))) => {
                self.spooled.note("spool-held");
                self.spooled.note(e.code());
                false
            }
            Err(e) => self.reject(path, e.code()),
        }
    }

    /// Move an entry aside into the spool's `rejected` folder, made
    /// readable by its owner alone, and count it; true unless it could not
    /// be moved, which stops the drain.
    fn reject(&mut self, path: &Path, code: &str) -> bool {
        self.spooled.note(code);
        let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else {
            return false;
        };
        let aside = dir.join(REJECTED);
        let mut dirs = fs::DirBuilder::new();
        dirs.recursive(true);
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut dirs, 0o700);
        if dirs.create(&aside).is_err() || fs::rename(path, aside.join(name)).is_err() {
            self.spooled.note("spool-unmoved");
            return false;
        }
        self.spooled.rejected += 1;
        true
    }

    /// The project setting that turns capture on for the hook path's
    /// client, written before its first capture unless the scope's latest
    /// project setting already has capture on: installing the hooks in a
    /// project is the person's opt-in (design 6, "Copy per client").
    fn setting(&mut self) -> Result<(), String> {
        if self.setting_on {
            return Ok(());
        }
        let latest = FactLog::upto(self.vault.facts(), Seq(u64::MAX))
            .iter()
            .rev()
            .find(|i| {
                i.record.kind == Kind::Setting
                    && i.record.subject.key == SCOPE
                    && inline_text(&i.record, "applies-to") == Some("project")
            });
        if !latest.is_some_and(|i| inline_text(&i.record, "capture") == Some("on")) {
            let setting = Record {
                kind: Kind::Setting,
                subject: Subject {
                    kind: SubjectType::Scope,
                    key: SCOPE.to_string(),
                },
                actor: Actor::Service,
                at: deterministic_at(SystemClock.now_ts(), &[]),
                prev: Vec::new(),
                content: Content::Inline(Data::map([
                    ("client", Data::text(spool::CLIENT.name())),
                    ("applies-to", Data::text("project")),
                    ("capture", Data::text("on")),
                    ("session", Data::set([])),
                ])),
                data: Data::map(Vec::<(String, Data)>::new()),
            };
            self.write_use(&setting)?;
        }
        self.setting_on = true;
        Ok(())
    }

    /// Feed events to the hook path's one capturer, resumed from its
    /// memory so a session's turns link across calls, then detached again;
    /// the ids of the turn records the events wrote.
    fn feed(&mut self, events: Vec<HookEvent>) -> Result<Vec<String>, CaptureError> {
        let mut c = match self.capture.take() {
            Some(m) => Capturer::resume(&mut self.vault, m)?,
            None => Capturer::new(
                &mut self.vault,
                self.shipped,
                SCOPE,
                Box::new(OsEntropy),
                Box::new(SystemClock),
            )?,
        };
        let mut records = Vec::new();
        let mut result = Ok(());
        for e in events {
            match c.on_event(e) {
                Ok(w @ Written::New(_)) => {
                    for r in w.receipts() {
                        let Some(id) = RecordId::parse(&r.reference) else {
                            continue;
                        };
                        let turn = c
                            .vault()
                            .facts()
                            .by_id(&id)
                            .is_some_and(|i| i.record.kind == Kind::Turn);
                        if turn {
                            records.push(id.as_str().to_string());
                        }
                    }
                }
                Ok(_) => {}
                Err(e) => {
                    result = Err(e);
                    break;
                }
            }
        }
        self.capture = Some(c.detach());
        if let Err(code) = self.catch_up() {
            self.spooled.note(&code);
        }
        result.map(|()| records)
    }

    /// `verify`: the thin verifier over the vault as of its head.
    fn verify(&mut self) -> Outcome {
        let head = match self.head() {
            Ok(h) => h,
            Err(code) => return Outcome::refused("The log's head was not read.", &[code.as_str()]),
        };
        let report = match verify_vault(&self.vault, Seq(head)) {
            Ok(r) => r,
            Err(e) => {
                return Outcome::refused("The verifier did not run.", &[e.to_string().as_str()])
            }
        };
        let mut found: Vec<String> = Vec::new();
        for f in &report.findings {
            let code = f.finding.code().to_string();
            if !found.contains(&code) {
                found.push(code);
            }
        }
        let value: Value = match serde_json::from_str(&report.to_json()) {
            Ok(v) => v,
            Err(_) => return Outcome::refused("The report did not read.", &["report"]),
        };
        let why = if report.passed() {
            format!("The vault passed as of seq {head}, with no finding.")
        } else {
            format!(
                "The vault did not pass as of seq {head}: {} finding(s).",
                report.findings.len()
            )
        };
        Outcome::done(json!({ "report": value }), why, found)
    }
}

/// The system clock's reading.
trait Now {
    fn now_ts(&self) -> Timestamp;
}

impl Now for SystemClock {
    fn now_ts(&self) -> Timestamp {
        evidence_store::Clock::now(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_hit_check_has_its_code() {
        let all = [
            (HitCheck::Verified, "verified"),
            (HitCheck::Unverified, "unverified"),
            (HitCheck::ObjectAltered, "object-altered"),
            (HitCheck::Blob(BlobState::Live), "blob-live"),
            (HitCheck::Blob(BlobState::Erased), "erased"),
            (HitCheck::Blob(BlobState::Missing), "blob-missing"),
            (HitCheck::Blob(BlobState::Altered), "blob-altered"),
        ];
        for (check, code) in all {
            assert_eq!(hit_code(check), code);
        }
    }

    #[test]
    fn a_path_resolves_through_its_nearest_existing_folder() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let real = fs::canonicalize(dir.path()).expect("resolved");
        let path = dir.path().join("a/b");
        assert_eq!(resolve(&path).expect("resolved"), real.join("a/b"));
        assert_eq!(resolve(dir.path()).expect("resolved"), real);
        // Only a missing name is resolved past; a file in the middle of
        // the path is an error.
        let file = dir.path().join("f");
        fs::write(&file, b"synthetic").expect("a file");
        assert!(resolve(&file.join("x")).is_err());
    }

    #[test]
    fn bytes_as_lowercase_hex() {
        assert_eq!(hex(&[0x00, 0x0f, 0xa5, 0xff]), "000fa5ff");
        assert_eq!(fresh_key().expect("a key").len(), 32);
    }
}
