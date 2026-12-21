//! The runner (contract section 4): a scenario's setup as a vault on a
//! watched log, and each step through the crates under test, with the
//! fold and the exact index kept in step with the log. Each step gives its
//! outcome as the JSON value the scenario's `expect` holds, which the
//! Python reference wrote.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use pneuma_capture::{
    Capturer, Client, HookEvent, Label, Memory, Origin, Paste, Prior, SessionRef, Settings,
    ToolKind, ToolPart, ToolUse, Turn,
};
use pneuma_decide::Shipped;
use pneuma_log::clock::format_millis;
use pneuma_match::Form;
use pneuma_profile::{
    period_of, Actor, Content, Data, FactLog, Kind, LogItem, Record, RecordId, Seq, Subject,
    SubjectType, Timestamp,
};
use pneuma_recall::{recall, terms, Caller, ExactIndex, Query, Reply, LIMIT};
use pneuma_state::State;
use pneuma_store::{LogRead, ScriptClock, SeedSigner};
use pneuma_vault::{
    blob_folder, restore, AnchorFile, Durable, Entropy, ErasureReason, FileKeyStore, Key, Ledger,
    NoFaults, RecoverySecret, RestoreCheck, Seams, SeededEntropy, SyncDurable, Unchecked, Vault,
    VaultError, Written, X25519Seal, BLOBS,
};
use pneuma_verify::{codes_as_of, verify_export, verify_vault, Report};
use serde_json::{json, Map, Value};

use crate::error::{RunError, ScenarioError};
use crate::flush::FlushMeter;
use crate::generate::Delivery;
use crate::scenario::{decimal_u64, hex_bytes, text, Scenario};
use crate::texts::VaultTexts;
use crate::watched::{Watch, Watched};

/// The vault folder under a run's root.
pub const VAULT: &str = "vault";

/// The key store's folder under a run's root.
pub const KEK: &str = "kek";

/// A forge: the record whose due events it changes, and the change.
type Forge = (String, Box<dyn Fn(&mut Record)>);

/// The capture seam's entropy: one seeded stream for the whole run, so a
/// capturer started after another step draws on from where the last one
/// stopped (reading 5).
#[derive(Clone)]
struct Shared(Arc<Mutex<SeededEntropy>>);

impl Entropy for Shared {
    fn fill(&mut self, buf: &mut [u8]) -> Result<(), VaultError> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .fill(buf)
    }
}

/// What one step did beside its outcome, for the checks no outcome holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Trace {
    /// The log's head before and after the step.
    pub head: (u64, u64),
    /// The commits the log took during the step.
    pub commits: u64,
    /// The blob files under the vault before and after the step.
    pub blobs: (usize, usize),
    /// For a recall that ran, whether the index's bytes were the same
    /// after the call as before it, the use fact not yet applied.
    pub index_same: Option<bool>,
}

/// What [`Runner::deliver_timed`] delivered.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Delivered {
    /// The batches written.
    pub batches: u64,
    /// The records written.
    pub records: u64,
    /// Each batch's time, from its event's delivery to its receipt, in
    /// microseconds.
    pub micros: Vec<u64>,
    /// The time of every delivery, in microseconds.
    pub total: u64,
    /// Whether every event was delivered before the budget ran out.
    pub complete: bool,
}

/// A duration in whole microseconds.
pub fn micros(d: Duration) -> u64 {
    u64::try_from(d.as_micros()).unwrap_or(u64::MAX)
}

/// A scenario's run on log `L`.
pub struct Runner<L: Ledger> {
    root: PathBuf,
    setup: Value,
    shipped: &'static Shipped,
    vault: Option<Vault<Watched<L>>>,
    watch: Watch,
    vault_clock: ScriptClock,
    capture_clock: ScriptClock,
    entropy: Shared,
    state: State,
    index: ExactIndex,
    now: Timestamp,
    exports: Vec<PathBuf>,
    forge: Option<Forge>,
    traces: Vec<Trace>,
    capturer: Option<Memory>,
    sync: Syncs,
    signer: SeedSigner,
    /// The run's first folder, under which backups, anchor files and
    /// restored vaults are kept.
    base: PathBuf,
    backups: Vec<PathBuf>,
    anchors: Vec<AnchorFile>,
    restores: usize,
}

fn str_of<'v>(v: &'v Value, name: &str) -> Result<&'v str, RunError> {
    v.get(name)
        .and_then(Value::as_str)
        .ok_or_else(|| ScenarioError::new("bad-member", name).into())
}

fn time(v: &Value) -> Result<Timestamp, RunError> {
    v.as_str()
        .and_then(|t| pneuma_evidence::time::parse(t).ok())
        .ok_or_else(|| ScenarioError::new("bad-member", "a time").into())
}

fn clock_of(v: &Value) -> Result<ScriptClock, RunError> {
    let times = v
        .as_array()
        .ok_or_else(|| ScenarioError::new("bad-member", "a clock"))?
        .iter()
        .map(time)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(ScriptClock::from_timestamps(times))
}

/// The durability seam a run gives its vault each time it opens it.
#[derive(Clone)]
pub(crate) enum Syncs {
    /// The vault's own, [`SyncDurable`].
    On,
    /// None, [`NoSync`].
    Off,
    /// A meter that counts each sync, and flushes and times it or not
    /// (contract section 9).
    Meter(FlushMeter),
}

pub(crate) fn seams(root: &Path, seed: &[u8], sync: &Syncs) -> Result<Seams, RunError> {
    let durable: Box<dyn Durable> = match sync {
        Syncs::On => Box::new(SyncDurable),
        Syncs::Off => Box::new(NoSync),
        Syncs::Meter(m) => Box::new(m.clone()),
    };
    Ok(Seams {
        keys: Box::new(FileKeyStore::open(&root.join(KEK), &[], SyncDurable)?),
        entropy: Box::new(SeededEntropy::new(seed)),
        durable,
        faults: Box::new(NoFaults),
    })
}

/// A durability seam that never syncs, for the per-push determinism check
/// only (contract section 7.6, reading 24): a sync orders writes against a
/// power loss and changes no byte a run writes or reads.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoSync;

impl Durable for NoSync {
    fn sync(&self, _f: &std::fs::File, _path: &Path) -> std::io::Result<()> {
        Ok(())
    }
}

/// Every file under a folder; none when it is not there.
fn files_under(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), RunError> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Ok(());
    };
    for entry in entries {
        let path = entry?.path();
        if path.is_dir() {
            files_under(&path, out)?;
        } else {
            out.push(path);
        }
    }
    Ok(())
}

/// A text spec's bytes as UTF-8; `bad-text` otherwise.
fn utf8(spec: &Value, at: &str) -> Result<String, RunError> {
    String::from_utf8(text(spec, at)?).map_err(|_| ScenarioError::new("bad-text", at).into())
}

/// A scenario event as the hook delivers it (contract section 4.2).
pub fn hook_event(e: &Value) -> Result<HookEvent, RunError> {
    let bad = |what: &str| RunError::from(ScenarioError::new("bad-member", what));
    let client = match e.get("client") {
        Some(c) => c
            .as_str()
            .and_then(Client::from_name)
            .ok_or_else(|| bad("client"))?,
        None => Client::ClaudeCode,
    };
    let session = SessionRef {
        client,
        id: str_of(e, "session")?.as_bytes().to_vec(),
    };
    let kind = str_of(e, "event")?;
    if kind == "end" {
        return Ok(HookEvent::SessionEnded(session));
    }
    let turn = str_of(e, "turn")?.as_bytes().to_vec();
    if kind == "tool" {
        let part = |name: &str| -> Result<ToolPart, RunError> {
            let p = &e[name];
            let form = match p["form"].as_str() {
                Some("json") => Form::Json,
                Some("text") => Form::Text,
                _ => return Err(bad(name)),
            };
            Ok(ToolPart {
                form,
                bytes: text(&p["text"], name)?,
            })
        };
        return Ok(HookEvent::ToolUsed(ToolUse {
            session,
            turn,
            kind: ToolKind::from_name(str_of(e, "kind")?).ok_or_else(|| bad("kind"))?,
            input: part("input")?,
            output: part("output")?,
        }));
    }
    let labels: BTreeSet<Label> = match e.get("labels") {
        Some(list) => list
            .as_array()
            .ok_or_else(|| bad("labels"))?
            .iter()
            .map(|l| {
                l.as_str()
                    .and_then(Label::from_name)
                    .ok_or_else(|| bad("labels"))
            })
            .collect::<Result<_, _>>()?,
        None => Label::ALL.into_iter().collect(),
    };
    let origin = match e.get("origin") {
        Some(o) => o
            .as_str()
            .and_then(Origin::from_name)
            .ok_or_else(|| bad("origin"))?,
        None => Origin::Person,
    };
    let t = Turn {
        session,
        turn,
        event: e
            .get("event_id")
            .and_then(Value::as_str)
            .map(|x| x.as_bytes().to_vec()),
        bytes: text(&e["text"], "text")?,
        labels,
        origin,
        prior: match e.get("prior") {
            None => Prior::NotGiven,
            Some(v) => match v.as_array().map(Vec::as_slice) {
                Some([]) => Prior::First,
                Some([id]) => {
                    Prior::Turn(id.as_str().ok_or_else(|| bad("prior"))?.as_bytes().to_vec())
                }
                _ => return Err(bad("prior")),
            },
        },
    };
    match kind {
        "prompt" => Ok(HookEvent::PromptSubmitted(t)),
        "stop" => Ok(HookEvent::ReplyStopped(t)),
        "display" => Ok(HookEvent::ReplyDisplayed(t)),
        _ => Err(bad("event")),
    }
}

/// A paste step as the app's paste box delivers it (contract section
/// 4.2): in the default client's session.
pub fn paste_event(s: &Value) -> Result<HookEvent, RunError> {
    Ok(HookEvent::PasteReceived(Paste {
        session: SessionRef {
            client: Client::ClaudeCode,
            id: str_of(s, "session")?.as_bytes().to_vec(),
        },
        id: str_of(s, "id")?.as_bytes().to_vec(),
        bytes: text(&s["text"], "text")?,
    }))
}

/// The project setting that turns capture on (foundation 6.1, care "by
/// your setting"), written before any capture.
fn setting(setup: &Value) -> Result<Record, RunError> {
    Ok(Record {
        kind: Kind::Setting,
        subject: Subject {
            kind: SubjectType::Scope,
            key: str_of(setup, "scope")?.to_string(),
        },
        actor: Actor::Service,
        at: str_of(setup, "setting_at")?.to_string(),
        prev: Vec::new(),
        content: Content::Inline(Data::map([
            ("client", Data::text(str_of(setup, "client")?)),
            ("applies-to", Data::text("project")),
            ("capture", Data::text("on")),
            ("session", Data::set([])),
        ])),
        data: Data::map(Vec::<(String, Data)>::new()),
    })
}

/// A timestamp `ms` milliseconds later.
pub fn advance(t: Timestamp, ms: u64) -> Timestamp {
    let nanos = u64::from(t.nanos) + (ms % 1000) * 1_000_000;
    let carry = i64::try_from(ms / 1000 + nanos / 1_000_000_000).unwrap_or(i64::MAX);
    Timestamp {
        secs: t.secs.saturating_add(carry),
        nanos: u32::try_from(nanos % 1_000_000_000).unwrap_or(0),
    }
}

/// What a restored vault's open found, as a restore step's outcome:
/// `checked`, `behind` with each erasure re-applied, or `unchecked` with
/// why.
pub fn restore_outcome(check: &RestoreCheck) -> Value {
    let (name, why, reapplied) = match check {
        RestoreCheck::Checked(_) => ("checked", None, &[][..]),
        RestoreCheck::Behind { reapplied, .. } => ("behind", None, &reapplied[..]),
        RestoreCheck::Unchecked(u) => (
            "unchecked",
            Some(match u {
                Unchecked::NoAnchor => "no-anchor",
                Unchecked::Foreign(_) => "foreign",
                Unchecked::Unlisted(_) => "unlisted",
                Unchecked::Older { .. } => "older",
            }),
            &[][..],
        ),
    };
    let mut o = json!({
        "check": name,
        "reapplied": reapplied.iter().map(|r| json!({
            "tombstone": r.tombstone.as_str(),
            "record": r.record.as_str(),
            "anchored": r.anchored.to_string(),
            "seq": r.seq.to_string(),
            "event": r.event.as_str(),
        })).collect::<Vec<_>>(),
    });
    if let Some(why) = why {
        o["why"] = json!(why);
    }
    o
}

/// Copy a folder and everything in it, as a backup of the vault folder.
pub(crate) fn copy_dir(from: &Path, to: &Path) -> Result<(), RunError> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

/// A report as a verify step's outcome: whether it passed, the seq checked
/// up to, each finding with the record it names, the records erased, and
/// each graded record's grade, by record.
pub fn report_outcome(r: &Report) -> Value {
    let findings: Vec<Value> = r
        .findings
        .iter()
        .map(|f| {
            let mut o = Map::new();
            o.insert("finding".into(), json!(f.finding.code()));
            if let Some(record) = &f.record {
                o.insert("record".into(), json!(record));
            }
            Value::Object(o)
        })
        .collect();
    let mut grades: Vec<(&str, &str)> = r
        .grades
        .iter()
        .map(|(id, g)| (id.as_str(), g.as_str()))
        .collect();
    grades.sort_unstable();
    json!({
        "passed": r.passed(),
        "as_of": r.as_of.0.to_string(),
        "findings": findings,
        "erased": r.erased.iter().map(RecordId::as_str).collect::<Vec<_>>(),
        "grades": grades
            .iter()
            .map(|(record, grade)| json!({"record": record, "grade": grade}))
            .collect::<Vec<_>>(),
    })
}

impl<L: Ledger> Runner<L> {
    /// A new vault under `root` for the scenario's setup, the project
    /// setting written, and the fold and index caught up with the log.
    pub fn new(scenario: &Scenario, root: &Path) -> Result<Runner<L>, RunError> {
        Runner::with_syncs(scenario, root, true)
    }

    /// [`Runner::new`], with the vault's durability seam syncing as the
    /// vault does, or never ([`NoSync`]) when `sync` is false.
    pub fn with_syncs(scenario: &Scenario, root: &Path, sync: bool) -> Result<Runner<L>, RunError> {
        let sync = if sync { Syncs::On } else { Syncs::Off };
        Runner::with_seam(scenario, root, sync)
    }

    /// [`Runner::new`], with `meter` as the vault's durability seam each
    /// time the run opens it (contract section 9).
    pub fn with_meter(
        scenario: &Scenario,
        root: &Path,
        meter: &FlushMeter,
    ) -> Result<Runner<L>, RunError> {
        Runner::with_seam(scenario, root, Syncs::Meter(meter.clone()))
    }

    fn with_seam(scenario: &Scenario, root: &Path, sync: Syncs) -> Result<Runner<L>, RunError> {
        let setup = scenario.setup().clone();
        let shipped = pneuma_decide::shipped()?;
        let vault_clock = clock_of(&setup["vault_clock"])?;
        let signer = SeedSigner::from_hex(str_of(&setup, "signer_seed")?)
            .map_err(|_| ScenarioError::new("bad-member", "signer_seed"))?;
        let recovery: [u8; 32] = hex_bytes(&setup["recovery"], "recovery")?
            .try_into()
            .map_err(|_| ScenarioError::new("bad-member", "recovery"))?;
        let store_seed = Key::new(&hex_bytes(&setup["signer_seed"], "signer_seed")?)
            .map_err(|_| ScenarioError::new("bad-member", "signer_seed"))?;
        let seed = hex_bytes(&setup["vault_seed"], "vault_seed")?;
        let rules = |read: Seq, received: Timestamp| shipped.records(read, received);
        let mut vault = Vault::<Watched<L>>::init(
            &root.join(VAULT),
            seams(root, &seed, &sync)?,
            Box::new(vault_clock.clone()),
            str_of(&setup, "name")?,
            &store_seed,
            recovery,
            &rules,
        )?;
        let signer = signer.clone();
        vault.append_events(&[setting(&setup)?])?;
        let watch = vault.log().watch();
        let capture_seed = hex_bytes(&setup["capture_seed"], "capture_seed")?;
        let mut runner = Runner {
            root: root.to_path_buf(),
            shipped,
            watch,
            capture_clock: clock_of(&setup["capture_clock"])?,
            entropy: Shared(Arc::new(Mutex::new(SeededEntropy::new(&capture_seed)))),
            state: State::new(shipped),
            index: ExactIndex::new(vault.term_key()),
            now: time(&setup["clock"])?,
            vault: Some(vault),
            vault_clock,
            setup,
            exports: Vec::new(),
            forge: None,
            traces: Vec::new(),
            capturer: None,
            sync,
            signer,
            base: root.to_path_buf(),
            backups: Vec::new(),
            anchors: Vec::new(),
            restores: 0,
        };
        runner.catch_up()?;
        Ok(runner)
    }

    /// The vault; `run: closed` once [`Runner::close`] has closed it.
    pub fn vault(&self) -> Result<&Vault<Watched<L>>, RunError> {
        self.vault.as_ref().ok_or_else(|| RunError::run("closed"))
    }

    fn vault_mut(&mut self) -> Result<&mut Vault<Watched<L>>, RunError> {
        self.vault.as_mut().ok_or_else(|| RunError::run("closed"))
    }

    /// The run's folder, holding the vault and its key store.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The fold, as of the log's head.
    pub fn state(&self) -> &State {
        &self.state
    }

    /// The exact index, as of the log's head.
    pub fn index(&self) -> &ExactIndex {
        &self.index
    }

    /// The watched log's handle: its commits and its edits.
    pub fn watch(&self) -> &Watch {
        &self.watch
    }

    /// The caller's clock.
    pub fn now(&self) -> Timestamp {
        self.now
    }

    /// The folder of each export step, in order.
    pub fn exports(&self) -> &[PathBuf] {
        &self.exports
    }

    /// What each step did, in order.
    pub fn traces(&self) -> &[Trace] {
        &self.traces
    }

    /// Change each due event of `record` that an idle step writes from now
    /// on with `forge`: a test's forged event (spine check 10).
    pub fn forge(&mut self, record: &str, forge: Box<dyn Fn(&mut Record)>) {
        self.forge = Some((record.to_string(), forge));
    }

    /// The log's head seq.
    pub fn head(&self) -> Result<u64, RunError> {
        Ok(LogRead::head(self.vault()?.log())
            .map_err(|e| RunError {
                part: "store",
                code: e.code_str().to_string(),
            })?
            .seq)
    }

    /// The one blob file of a record.
    pub fn blob_path(&self, record: &RecordId) -> Result<PathBuf, RunError> {
        let mut files = Vec::new();
        files_under(&blob_folder(self.vault()?.dir(), record), &mut files)?;
        match <[PathBuf; 1]>::try_from(files) {
            Ok([one]) => Ok(one),
            Err(_) => Err(RunError::run("not-one-blob")),
        }
    }

    fn blob_count(&self) -> Result<usize, RunError> {
        let mut files = Vec::new();
        files_under(&self.vault()?.dir().join(BLOBS), &mut files)?;
        Ok(files.len())
    }

    /// Close the vault's writer; the fold and the index are kept.
    pub fn close(&mut self) {
        self.vault = None;
    }

    /// Open the vault under `root`, a copy of this run's folder, with the
    /// run's own clock; the fold and the index are those kept, so they
    /// still hold what the log held before any edit (reading 10).
    pub fn open_at(&mut self, root: &Path) -> Result<(), RunError> {
        let seed = hex_bytes(&self.setup["vault_seed"], "vault_seed")?;
        let shipped = self.shipped;
        let rules = |read: Seq, received: Timestamp| shipped.records(read, received);
        let vault = Vault::<Watched<L>>::open(
            &root.join(VAULT),
            seams(root, &seed, &self.sync)?,
            Box::new(self.vault_clock.clone()),
            &rules,
        )?;
        self.watch = vault.log().watch();
        self.vault = Some(vault);
        self.root = root.to_path_buf();
        // A restart: the capturer's memory is not kept across it.
        self.capturer = None;
        self.catch_up()
    }

    /// Close the vault's writer and open it again, as a restart would.
    pub fn reopen(&mut self) -> Result<(), RunError> {
        let vault = self.vault.take().ok_or_else(|| RunError::run("closed"))?;
        let shipped = self.shipped;
        let rules = |read: Seq, received: Timestamp| shipped.records(read, received);
        self.vault = Some(vault.reopen(&rules)?);
        self.capturer = None;
        self.catch_up()
    }

    /// Apply every fact the log gained to the index and the fold.
    fn catch_up(&mut self) -> Result<(), RunError> {
        let Some(vault) = self.vault.as_ref() else {
            return Err(RunError::run("closed"));
        };
        let texts = VaultTexts(vault);
        let new: Vec<LogItem> = FactLog::upto(vault.facts(), Seq(u64::MAX))
            .iter()
            .filter(|i| i.seq > self.index.seq())
            .cloned()
            .collect();
        for item in &new {
            self.index.apply(item, &texts)?;
            self.state.apply(item)?;
        }
        Ok(())
    }

    fn trace(&self) -> Result<Trace, RunError> {
        Ok(Trace {
            head: (self.head()?, 0),
            commits: self.watch.commits(),
            blobs: (self.blob_count()?, 0),
            index_same: None,
        })
    }

    fn traced(&mut self, mut t: Trace) -> Result<(), RunError> {
        t.head.1 = self.head()?;
        t.commits = self.watch.commits() - t.commits;
        t.blobs.1 = self.blob_count()?;
        self.traces.push(t);
        Ok(())
    }

    /// Run steps in order and give each one's outcome. Capture and paste
    /// steps go to one capturer, kept for the whole run (reading 5).
    pub fn run(&mut self, steps: &[Value]) -> Result<Vec<Value>, RunError> {
        let mut out = Vec::new();
        let capture = |s: &Value| s["step"] == "capture" || s["step"] == "paste";
        for group in steps.chunk_by(|a, b| capture(a) && capture(b)) {
            if group.first().is_some_and(capture) {
                out.extend(self.captures(group)?);
                continue;
            }
            for step in group {
                let t = self.trace()?;
                let (outcome, same) = self.step(step)?;
                out.push(outcome);
                self.traced(Trace {
                    index_same: same,
                    ..t
                })?;
            }
        }
        Ok(out)
    }

    /// Run steps and compare each outcome with the step's `expect`;
    /// `run: step <n>` naming the first that differs, with both values.
    pub fn play(&mut self, steps: &[Value]) -> Result<Vec<Value>, RunError> {
        let got = self.run(steps)?;
        for (n, (s, o)) in steps.iter().zip(&got).enumerate() {
            if s.get("expect") != Some(o) {
                return Err(RunError::run(&format!(
                    "step {n} ({}): expected {}, got {o}",
                    s["step"],
                    s.get("expect").unwrap_or(&Value::Null)
                )));
            }
        }
        Ok(got)
    }

    fn captures(&mut self, steps: &[Value]) -> Result<Vec<Value>, RunError> {
        let scope = str_of(&self.setup, "scope")?.to_string();
        let mut out = Vec::new();
        let mut traces = Vec::new();
        let root_blobs = self.vault()?.dir().join(BLOBS);
        let watch = self.watch.clone();
        let entropy = Box::new(self.entropy.clone());
        let clock = Box::new(self.capture_clock.clone());
        let shipped = self.shipped;
        let person = self
            .setup
            .get("person")
            .and_then(Value::as_str)
            .map(str::to_string);
        let kept = self.capturer.take();
        let vault = self.vault_mut()?;
        let mut c = match kept {
            Some(m) => Capturer::resume(vault, m)?,
            None => {
                Capturer::new(vault, shipped, &scope, entropy, clock)?.with_settings(Settings {
                    idle_ms: None,
                    person,
                })?
            }
        };
        let count = || -> Result<usize, RunError> {
            let mut files = Vec::new();
            files_under(&root_blobs, &mut files)?;
            Ok(files.len())
        };
        let head = |v: &Vault<Watched<L>>| -> Result<u64, RunError> {
            LogRead::head(v.log()).map(|h| h.seq).map_err(|e| RunError {
                part: "store",
                code: e.code_str().to_string(),
            })
        };
        for s in steps {
            let before = (head(c.vault())?, watch.commits(), count()?);
            let e = match s["step"].as_str() {
                Some("paste") => paste_event(s)?,
                _ => hook_event(&s["event"])?,
            };
            let got = c.on_event(e)?;
            let outcome = match &got {
                Written::New(r) if r.is_empty() => json!({"outcome": "none"}),
                w => {
                    let ids: Vec<&str> =
                        w.receipts().iter().map(|r| r.reference.as_str()).collect();
                    let mut o = json!({
                        "outcome": if matches!(w, Written::New(_)) { "new" } else { "already" },
                        "records": ids,
                    });
                    let turn = ids.iter().find_map(|id| {
                        let rid = RecordId::parse(id)?;
                        let item = c.vault().facts().by_id(&rid)?;
                        (item.record.kind == Kind::Turn).then_some(rid)
                    });
                    if let (Written::New(_), Some(turn)) = (w, turn) {
                        let view = c.view(&turn).ok_or_else(|| RunError::run("no-view"))?;
                        o["turn"] = json!({
                            "record": turn.as_str(),
                            "grade": view.graded.grade.name(),
                            "score": view.score.to_string(),
                        });
                    }
                    o
                }
            };
            out.push(outcome);
            traces.push(Trace {
                head: (before.0, head(c.vault())?),
                commits: watch.commits() - before.1,
                blobs: (before.2, count()?),
                index_same: None,
            });
        }
        self.capturer = Some(c.detach());
        self.traces.extend(traces);
        self.catch_up()?;
        Ok(out)
    }

    /// Add a reading after the last of the vault's clock and of the
    /// capturer's, for a batch a later step writes, such as a recall's use
    /// fact.
    pub fn push_reading(&self, t: Timestamp) {
        self.vault_clock.push(t);
        self.capture_clock.push(t);
    }

    /// Deliver a generated vault's events through one capturer (contract
    /// section 7.4): before each event that writes a batch, its reading is
    /// pushed to the vault's and the capturer's clocks. An event with a
    /// reading must write a new batch and one without must write nothing,
    /// else `run: plan-mismatch`; a reading left unread is `run:
    /// clock-unread`. Gives the batches and the records written; the fold
    /// and the index then catch up with the log.
    pub fn deliver<I>(&mut self, events: I) -> Result<(u64, u64), RunError>
    where
        I: IntoIterator<Item = Result<Delivery, ScenarioError>>,
    {
        self.deliver_with(events, |_| {})
    }

    /// [`Runner::deliver`], calling `each` after each batch written with
    /// the time the capturer took to write it, from the event's delivery
    /// to its receipts (contract section 9).
    pub fn deliver_with<I, F>(&mut self, events: I, each: F) -> Result<(u64, u64), RunError>
    where
        I: IntoIterator<Item = Result<Delivery, ScenarioError>>,
        F: FnMut(Duration),
    {
        let d = self.deliver_each(events, None, each)?;
        self.catch_up()?;
        Ok((d.batches, d.records))
    }

    /// [`Runner::deliver`] with each event that writes a batch timed, from
    /// the event's delivery to the capturer's receipt, its sealing, commit
    /// and fold included, and without the runner's own fold and index
    /// catching up after: the write measure of foundation 5.11 (contract
    /// section 10). With a `budget`, no event is delivered once that much
    /// time has passed since the first, so the vault holds every batch
    /// before the budget ran out.
    pub fn deliver_timed<I>(
        &mut self,
        events: I,
        budget: Option<Duration>,
    ) -> Result<Delivered, RunError>
    where
        I: IntoIterator<Item = Result<Delivery, ScenarioError>>,
    {
        self.deliver_each(events, budget, |_| {})
    }

    /// The events delivered through one capturer, `each` called after each
    /// batch written with its time, until the budget, if any, runs out.
    fn deliver_each<I, F>(
        &mut self,
        events: I,
        budget: Option<Duration>,
        mut each: F,
    ) -> Result<Delivered, RunError>
    where
        I: IntoIterator<Item = Result<Delivery, ScenarioError>>,
        F: FnMut(Duration),
    {
        let scope = str_of(&self.setup, "scope")?.to_string();
        let entropy = Box::new(self.entropy.clone());
        let clock = self.capture_clock.clone();
        let vault_clock = self.vault_clock.clone();
        let shipped = self.shipped;
        let vault = self.vault_mut()?;
        let mut c = pneuma_capture::Capturer::new(
            vault,
            shipped,
            &scope,
            entropy,
            Box::new(clock.clone()),
        )?;
        let mut out = Delivered {
            complete: true,
            ..Delivered::default()
        };
        let first = Instant::now();
        for d in events {
            if budget.is_some_and(|b| first.elapsed() >= b) {
                out.complete = false;
                break;
            }
            let d = d?;
            let writes = d.reading.is_some();
            if let Some(t) = d.reading {
                vault_clock.push(t);
                clock.push(t);
            }
            let start = Instant::now();
            let wrote = match c.on_event(d.event)? {
                Written::New(r) => r.len(),
                Written::Already(_) | Written::Erased(_) => 0,
            };
            let took = start.elapsed();
            if writes != (wrote > 0) {
                return Err(RunError::run("plan-mismatch"));
            }
            if writes {
                out.micros.push(micros(took));
                each(took);
            }
            out.batches += u64::from(writes);
            out.records += u64::try_from(wrote).unwrap_or(u64::MAX);
        }
        out.total = micros(first.elapsed());
        drop(c);
        if clock.remaining().max(vault_clock.remaining()) > 0 {
            return Err(RunError::run("clock-unread"));
        }
        Ok(out)
    }

    /// One step other than a capture: its outcome, and for a recall that
    /// ran whether the index's bytes stayed as they were.
    fn step(&mut self, s: &Value) -> Result<(Value, Option<bool>), RunError> {
        match s["step"].as_str() {
            Some("idle") => self.idle().map(|o| (o, None)),
            Some("recall") => self.recall(&s["query"]),
            Some("clock") => {
                let ms = decimal_u64(&s["advance"], "advance", 1 << 53)?;
                self.now = advance(self.now, ms);
                Ok((
                    json!({"now": format_millis(self.now), "period": period_of(self.now).0.to_string()}),
                    None,
                ))
            }
            Some("export") => self.export().map(|o| (o, None)),
            Some("verify") => self.verify(&s["of"]).map(|o| (o, None)),
            Some("expect") => self.expect().map(|o| (o, None)),
            Some("checkpoint") => self.checkpoint().map(|o| (o, None)),
            Some("erase") => self.erase(s).map(|o| (o, None)),
            Some("backup") => self.backup().map(|o| (o, None)),
            Some("anchor") => self.anchor_file().map(|o| (o, None)),
            Some("restore") => self.restore(s).map(|o| (o, None)),
            _ => Err(ScenarioError::new("bad-step", "a step the runner does not take").into()),
        }
    }

    /// The events the fold lists as due at the head, written as one batch:
    /// the thin idle pass (reading 6).
    fn idle(&mut self) -> Result<Value, RunError> {
        let now = self
            .state
            .head_period()
            .ok_or_else(|| RunError::run("empty-fold"))?;
        let mut due = self.state.due_events(now)?;
        if let Some((record, forge)) = &self.forge {
            for e in due.iter_mut().filter(|e| e.subject.key == *record) {
                forge(e);
            }
        }
        let ids: Vec<String> = if due.is_empty() {
            Vec::new()
        } else {
            self.vault_mut()?
                .append_events(&due)?
                .into_iter()
                .map(|r| r.reference)
                .collect()
        };
        self.catch_up()?;
        Ok(json!({ "records": ids }))
    }

    fn recall(&mut self, q: &Value) -> Result<(Value, Option<bool>), RunError> {
        let opt = |name: &str| q.get(name).and_then(Value::as_str).map(str::to_string);
        let limit = match q.get("limit") {
            Some(l) => u32::try_from(decimal_u64(l, "limit", 1 << 32)?)
                .map_err(|_| ScenarioError::new("bad-decimal", "limit"))?,
            None => LIMIT,
        };
        let query = Query {
            text: utf8(&q["text"], "text")?,
            place: opt("place"),
            includes: opt("includes"),
            cites: opt("cites"),
            limit,
        };
        let caller = Caller {
            client: str_of(&self.setup, "client")?.to_string(),
            scope: str_of(&self.setup, "scope")?.to_string(),
            session: str_of(&self.setup, "caller")?.to_string(),
        };
        let before = self.index.bytes();
        let reply = recall(
            &self.index,
            &self.state,
            self.vault()?,
            &query,
            &caller,
            self.now,
        )?;
        let same = Some(self.index.bytes() == before);
        let a = match reply {
            Reply::Refused(why) => {
                let codes: Vec<&str> = why.iter().map(|r| r.code()).collect();
                return Ok((json!({ "refused": codes }), same));
            }
            Reply::Answered(a) => a,
        };
        let (_, bytes) =
            pneuma_profile::seal(&a.use_fact.record).map_err(|_| RunError::run("use-fact"))?;
        let held = String::from_utf8_lossy(&bytes).to_lowercase();
        if terms(&query.text).iter().any(|t| held.contains(t.as_str())) {
            return Err(RunError::run("a use fact holds a query word"));
        }
        self.vault_mut()?
            .append_events(std::slice::from_ref(&a.use_fact.record))?;
        self.catch_up()?;
        let answer = &a.answer;
        Ok((
            json!({
                "hits": answer.hits.iter().map(|h| json!({
                    "record": h.record.as_str(),
                    "why": h.why_text(),
                })).collect::<Vec<_>>(),
                "abstain": answer.abstain.map(|r| r.name()),
                "why_not": answer.why_not,
                "unknown": answer.unknown.to_string(),
                "checked": answer.checked.iter().map(RecordId::as_str).collect::<Vec<_>>(),
                "use": a.use_fact.id.as_str(),
            }),
            same,
        ))
    }

    fn export(&mut self) -> Result<Value, RunError> {
        let vault = self.vault()?;
        let head = self.head()?;
        let codes = codes_as_of(vault.facts(), Seq(head))?;
        let dir = self.root.join(format!("export-{}", self.exports.len() + 1));
        let info = vault.export(&dir, &codes)?;
        self.exports.push(dir);
        Ok(json!({
            "size": info.manifest.size.to_string(),
            "codes": codes.iter().map(|(record, c)| json!({
                "codes": c,
                "record": record.as_str(),
            })).collect::<Vec<_>>(),
        }))
    }

    /// A checkpoint over every entry so far (vault contract, section
    /// 14.1), signed by the setup's store key: the seq of its object and
    /// the size it covers.
    fn checkpoint(&mut self) -> Result<Value, RunError> {
        let signer = self.signer.clone();
        let info = self.vault_mut()?.checkpoint(&signer)?;
        self.catch_up()?;
        Ok(json!({"seq": info.seq.to_string(), "size": info.size.to_string()}))
    }

    /// The person's erasure of a blob record through the vault (vault
    /// contract, section 15), keeping no key and with no derived store
    /// but the fold and the index, which catch up with the tombstone
    /// (reading 31): the record, the tombstone's id, its `at` and its
    /// generation, what it lists as remaining and removed, and the
    /// matching copies.
    fn erase(&mut self, s: &Value) -> Result<Value, RunError> {
        let record = RecordId::parse(str_of(s, "record")?)
            .ok_or_else(|| ScenarioError::new("bad-member", "record"))?;
        let why = ErasureReason {
            by: str_of(s, "by")?.to_string(),
            kept: None,
        };
        let vault = self.vault.take().ok_or_else(|| RunError::run("closed"))?;
        let erased = vault.erase(&record, &why, &X25519Seal, &mut []);
        self.vault = erased.vault;
        let t = erased.result?.tombstone;
        let (id, _) = t.seal()?;
        self.catch_up()?;
        Ok(json!({
            "record": t.record.as_str(),
            "tombstone": id.as_str(),
            "at": t.at,
            "generation": t.generation.to_string(),
            "remains": t.remains.iter().map(|r| r.name()).collect::<Vec<_>>(),
            "removed": t.removed.iter().map(|r| r.name()).collect::<Vec<_>>(),
            "copies": t.copies.iter().map(RecordId::as_str).collect::<Vec<_>>(),
        }))
    }

    /// A backup of the vault folder as the person makes one (contract
    /// section 4.10): the vault closed, its folder copied to
    /// `backup-<n>` under the run's first folder, and the vault opened
    /// again, a restart; the head and the key file's generation. A log in
    /// memory has no folder to copy: `run: in-memory`.
    fn backup(&mut self) -> Result<Value, RunError> {
        let vault = self.vault()?;
        if vault.log().wal().is_none() {
            return Err(RunError::run("in-memory"));
        }
        let generation = vault.generation();
        let head = self.head()?;
        let root = self.root.clone();
        let dir = self.base.join(format!("backup-{}", self.backups.len() + 1));
        let commits = self.watch.commits();
        self.close();
        copy_dir(&root.join(VAULT), &dir)?;
        self.backups.push(dir);
        self.open_at(&root)?;
        self.count_on(commits);
        Ok(json!({"head": head.to_string(), "generation": generation.to_string()}))
    }

    /// The anchor file of the vault's newest checkpoint, written to
    /// `anchor-<n>` under the run's first folder (vault contract, section
    /// 14): the size it covers and each tombstone it lists, by seq and id.
    fn anchor_file(&mut self) -> Result<Value, RunError> {
        let path = self.base.join(format!("anchor-{}", self.anchors.len() + 1));
        let a = self.vault_mut()?.write_anchor_file(&path)?;
        let listed: Vec<Value> = a
            .tombstones
            .iter()
            .flatten()
            .map(|t| json!({"seq": t.seq.to_string(), "id": t.id}))
            .collect();
        let size = a.size.to_string();
        self.anchors.push(a);
        Ok(json!({"size": size, "tombstones": listed}))
    }

    /// The machine lost and the last backup restored (contract section
    /// 4.10): the backup copied to `restore-<n>/vault` under the run's
    /// first folder, an empty key store beside it, the key put back from
    /// the recovery secret alone, and the vault opened with the last anchor
    /// file or with none (vault contract, section 17). The fold and the
    /// index are built again from the restored log, and the capturer starts
    /// afresh. The outcome is what the open found, each erasure re-applied,
    /// the head and the key file's generation.
    fn restore(&mut self, s: &Value) -> Result<Value, RunError> {
        let secret = RecoverySecret::new(&hex_bytes(&s["secret"], "secret")?)?;
        let backup = self
            .backups
            .last()
            .cloned()
            .ok_or_else(|| RunError::run("no-backup"))?;
        let anchor = match str_of(s, "anchor_file")? {
            "last" => Some(
                self.anchors
                    .last()
                    .cloned()
                    .ok_or_else(|| RunError::run("no-anchor"))?,
            ),
            _ => None,
        };
        self.close();
        let root = self.base.join(format!("restore-{}", self.restores + 1));
        self.restores += 1;
        let dir = root.join(VAULT);
        copy_dir(&backup, &dir)?;
        let mut store = FileKeyStore::open(&root.join(KEK), &[], SyncDurable)?;
        restore(&dir, &secret, &mut store)?;
        drop(store);
        let seed = hex_bytes(&self.setup["vault_seed"], "vault_seed")?;
        let shipped = self.shipped;
        let rules = |read: Seq, received: Timestamp| shipped.records(read, received);
        let seams = seams(&root, &seed, &self.sync)?;
        let clock = Box::new(self.vault_clock.clone());
        let vault = match &anchor {
            Some(a) => Vault::<Watched<L>>::open_with_anchor_file(
                &dir,
                seams,
                clock,
                &rules,
                a,
                &X25519Seal,
                &mut [],
            )?,
            None => Vault::<Watched<L>>::open(&dir, seams, clock, &rules)?,
        };
        let outcome = restore_outcome(vault.restore_check());
        let commits = self.watch.commits();
        self.watch = vault.log().watch();
        self.count_on(commits);
        self.state = State::new(shipped);
        self.index = ExactIndex::new(vault.term_key());
        self.vault = Some(vault);
        self.root = root;
        self.capturer = None;
        self.catch_up()?;
        let mut outcome = outcome;
        outcome["head"] = json!(self.head()?.to_string());
        outcome["generation"] = json!(self.vault()?.generation().to_string());
        Ok(outcome)
    }

    /// Count the new log's commits on from the last log's, so a step's
    /// trace counts every commit made during it.
    fn count_on(&self, before: u64) {
        let count = &self.watch.commits;
        count.set(before + count.get());
    }

    fn verify(&mut self, of: &Value) -> Result<Value, RunError> {
        let report = if of == "export" {
            let dir = self
                .exports
                .last()
                .ok_or_else(|| RunError::run("no-export"))?;
            verify_export(dir)?
        } else {
            verify_vault(self.vault()?, Seq(self.head()?))?
        };
        Ok(report_outcome(&report))
    }

    fn expect(&mut self) -> Result<Value, RunError> {
        let vault = self.vault()?;
        let head = self.head()?;
        let codes = codes_as_of(vault.facts(), Seq(head))?;
        let mut records = Vec::new();
        for v in self.state.records() {
            let id = RecordId::parse(&v.record).ok_or_else(|| RunError::run("bad-id"))?;
            let screen = vault
                .facts()
                .by_id(&id)
                .and_then(|i| i.record.data.get("screen"))
                .map(|d| pneuma_evidence::canon::canonicalize(&d.to_value()))
                .and_then(|t| serde_json::from_str(&t).ok())
                .unwrap_or(Value::Null);
            let l = &v.levels;
            let levels: Vec<String> = [l.intact, l.linked, l.constraint_and_adaptation]
                .iter()
                .map(|x| x.value().to_string())
                .collect();
            records.push(json!({
                "record": v.record,
                "grade": v.graded.grade.name(),
                "score": v.score.to_string(),
                "product": pneuma_grade::product(l).to_string(),
                "levels": levels,
                "counts": {
                    "intact": v.counts.intact.to_string(),
                    "linked": v.counts.linked.to_string(),
                    "constraint": v.counts.constraint.to_string(),
                    "adaptation": v.counts.adaptation.to_string(),
                },
                "place": v.place.as_ref().map(|p| p.place.clone()),
                "also": v.place.as_ref().map(|p| p.also.clone()).unwrap_or_default(),
                "codes": codes.get(&id).cloned().unwrap_or_default(),
                "screen": screen,
            }));
        }
        Ok(json!({ "head": head.to_string(), "records": records }))
    }
}
