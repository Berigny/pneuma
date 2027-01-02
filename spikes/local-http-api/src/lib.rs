//! Capture bridge for the online inference chat application (E62-T01).
//!
//! Opens a throwaway Pneuma vault in a folder outside the repository and
//! writes prompt/reply pairs through `pneuma-capture` as linked hook events.
//! An actor thread owns the vault and capturer so their borrow lifetimes stay
//! local and no self-referential struct is needed.

use std::collections::BTreeSet;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc as std_mpsc;
use std::sync::{Mutex, MutexGuard};
use std::thread;
#[cfg(test)]
use std::time::Instant;

use pneuma_capture::{
    decode_body, CaptureError, Capturer, Client, HookEvent, Label, Origin, Prior, SessionRef,
    Settings, Turn,
};
use pneuma_place::PartKind;
use pneuma_profile::{Content, FactLog, Kind, RecordId, Seq, Timestamp};
use pneuma_store::{open_for_sync, Clock, SqliteLog, SystemClock};
use pneuma_vault::{
    open_keys, restore, Entropy, FileKeyStore, Key, KeyStore, MemKeyStore, NoFaults, OsEntropy,
    RecoverySecret, Seams, SyncDurable, Vault, Written, STORE,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

mod custody;
mod foundation;
mod identity;
pub use identity::anchors::{AnchorRequest, AnchorView, Operation};
pub use identity::erase_payload;
pub use identity::{IdentityOrigin, IdentityRecord, IdentityUpdate, VerifiedIdentity};

pub mod applicability;
pub mod migration;
pub mod project;
pub mod restore;
mod session_read;
pub use session_read::{
    ChatPair, ChatSnapshot, TrialSessionRequest, TrialSessionResponse, TrialSessionTurn,
    TrialSessionWrite,
};

#[cfg(test)]
mod verified_use;

/// A 32-hex scope key for this project. Synthetic and fixed per vault.
const SCOPE: &str = "62e262e262e262e262e262e262e262e2";
/// The log file name inside the vault store.
const LOG: &str = "log.db";
/// A made-up person id for the local user (32 lowercase hex after `human:`).
const DEFAULT_PERSON: &str = "human:62626262626262626262626262626262";

/// Error from the capture bridge.
#[derive(Debug)]
pub enum BridgeError {
    /// A vault or key path lies inside the repository.
    InsideRepository,
    /// The vault or capture layer refused the operation.
    Capture(String),
    /// A filesystem or other IO error.
    Io(String),
    /// The receipts do not describe the complete experimental capture cut.
    TrialCut,
    /// The selected IDs are not an ordered subset of the cut's prompts.
    #[cfg(feature = "trial-read")]
    TrialSelection,
    /// A selected prompt body could not be opened as text.
    TrialBody,
}

impl std::fmt::Display for BridgeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BridgeError::InsideRepository => write!(f, "vault or keys inside repository"),
            BridgeError::Capture(s) => write!(f, "capture: {s}"),
            BridgeError::Io(s) => write!(f, "io: {s}"),
            BridgeError::TrialCut => write!(f, "trial receipts do not match the capture cut"),
            #[cfg(feature = "trial-read")]
            BridgeError::TrialSelection => {
                write!(f, "trial selection is not an ordered prompt subset")
            }
            BridgeError::TrialBody => write!(f, "trial prompt body unavailable"),
        }
    }
}

impl std::error::Error for BridgeError {}

impl From<CaptureError> for BridgeError {
    fn from(e: CaptureError) -> Self {
        BridgeError::Capture(e.code().to_string())
    }
}

impl From<std::io::Error> for BridgeError {
    fn from(e: std::io::Error) -> Self {
        BridgeError::Io(e.to_string())
    }
}

impl From<pneuma_vault::VaultError> for BridgeError {
    fn from(e: pneuma_vault::VaultError) -> Self {
        BridgeError::Capture(e.code().to_string())
    }
}

/// A request to record one prompt and its reply.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct RecordTurnRequest {
    pub session_id: String,
    pub turn_id: String,
    pub model: String,
    pub prompt: String,
    pub reply: String,
}

/// The result of recording a turn.
#[derive(Clone, Debug, Serialize)]
pub struct RecordTurnResponse {
    pub written: String,
    pub prompt_id: Option<String>,
    pub reply_id: Option<String>,
    pub reply_grade: Option<Value>,
}

/// A request to recall records matching a query from the vault.
#[derive(Clone, Debug, Deserialize)]
pub struct RecallRequest {
    pub query: String,
    #[serde(default = "default_recall_limit")]
    pub limit: usize,
}

fn default_recall_limit() -> usize {
    6
}

/// One recalled record.
#[derive(Clone, Debug, Serialize)]
pub struct RecalledRecord {
    pub id: String,
    pub kind: String,
    pub text: String,
    pub grade: Option<String>,
    pub score: Option<String>,
    pub context_only: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matched_terms: Option<Vec<String>>,
}

/// Result of a recall.
#[derive(Clone, Debug, Serialize)]
pub struct RecallResponse {
    pub query: String,
    pub records: Vec<RecalledRecord>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receipt: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_turn: Option<String>,
}

/// The complete ordered receipt cut and an ordered subset of its prompts.
#[cfg(feature = "trial-read")]
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrialReadRequest {
    pub receipts: Vec<(String, String)>,
    pub selected: Vec<String>,
    /// Opt in to one cold restart, naming the final pre-restart reply.
    #[serde(default)]
    pub restart_after: Option<String>,
}

/// One selected prompt and its captured text.
#[cfg(feature = "trial-read")]
#[derive(Debug, Serialize)]
pub struct TrialPrompt {
    pub id: String,
    pub text: String,
}

/// Selected prompt records, actual open attempts, and total prompt rows.
#[cfg(feature = "trial-read")]
#[derive(Debug, Serialize)]
pub struct TrialReadResponse {
    pub records: Vec<TrialPrompt>,
    pub opened: usize,
    pub available: usize,
}

#[derive(Clone, Debug, Deserialize)]
pub struct TurnBinding {
    pub session_id: String,
    pub turn_id: String,
}

struct Pending {
    binding: TurnBinding,
    prompt: String,
    receipt: String,
    hits: Vec<(RecordId, String)>,
}

impl Pending {
    fn matches(&self, req: &RecordTurnRequest, receipt: Option<&str>) -> bool {
        receipt == Some(&self.receipt)
            && req.session_id == self.binding.session_id
            && req.turn_id == self.binding.turn_id
            && req.prompt == self.prompt
    }
}

#[cfg(test)]
struct StartupTiming {
    stages_us: std::collections::BTreeMap<&'static str, u128>,
    open_started: Instant,
    open_ended: Instant,
    capturer_new_us: u128,
    ready: Instant,
}

#[cfg(test)]
#[derive(Serialize)]
struct SearchTiming {
    queue_us: u128,
    actor_read_us: u128,
    read: foundation::ReadTiming,
}

/// Commands sent to the actor thread.
enum BridgeCommand {
    Chat {
        session_id: String,
        receipt: Option<String>,
        query: Option<String>,
        reply: std_mpsc::Sender<Result<ChatSnapshot, BridgeError>>,
    },
    RecordTurn {
        position: Option<String>,
        receipt: Option<String>,
        req: RecordTurnRequest,
        reply: std_mpsc::Sender<Result<RecordTurnResponse, BridgeError>>,
    },
    EndSession {
        session_id: String,
        reply: std_mpsc::Sender<Result<Value, BridgeError>>,
    },
    Search {
        req: RecallRequest,
        reply: std_mpsc::Sender<Result<RecallResponse, BridgeError>>,
        #[cfg(test)]
        timing: Option<(Instant, std_mpsc::Sender<SearchTiming>)>,
    },
    Recall {
        resume: bool,
        binding: Option<TurnBinding>,
        req: RecallRequest,
        reply: std_mpsc::Sender<Result<RecallResponse, BridgeError>>,
    },
    Identity {
        req: identity::Request,
        reply: std_mpsc::Sender<Result<Option<VerifiedIdentity>, BridgeError>>,
    },
    #[cfg(feature = "trial-read")]
    TrialRead {
        req: TrialReadRequest,
        reply: std_mpsc::Sender<Result<TrialReadResponse, BridgeError>>,
    },
    #[cfg(feature = "trial-read")]
    TrialSession {
        req: TrialSessionRequest,
        reply: std_mpsc::Sender<Result<TrialSessionResponse, BridgeError>>,
    },
    #[cfg(feature = "trial-read")]
    TrialSessionWrite {
        req: TrialSessionWrite,
        reply: std_mpsc::Sender<Result<RecordTurnResponse, BridgeError>>,
    },
    Shutdown {
        reply: std_mpsc::Sender<Result<(), BridgeError>>,
    },
}

/// A handle to the capture bridge actor.
pub struct CaptureBridge {
    tx: std_mpsc::Sender<BridgeCommand>,
    vault_dir: PathBuf,
    keys_dir: PathBuf,
    onboarding_lock: Mutex<()>,
    #[cfg(test)]
    startup_times: std::sync::Arc<std::sync::OnceLock<StartupTiming>>,
}

impl CaptureBridge {
    /// Start the bridge in its own thread, opening or initialising the vault.
    pub fn start(vault_dir: PathBuf, keys_dir: PathBuf) -> Result<Self, BridgeError> {
        Self::start_with(vault_dir, keys_dir, open_vault)
    }

    fn start_with(
        vault_dir: PathBuf,
        keys_dir: PathBuf,
        open: impl FnOnce(&Path, &Path) -> Result<Vault<SqliteLog>, BridgeError> + Send + 'static,
    ) -> Result<Self, BridgeError> {
        refuse_inside_repo(&vault_dir)?;
        refuse_inside_repo(&keys_dir)?;

        let (tx, rx) = std_mpsc::channel::<BridgeCommand>();
        let (init_tx, init_rx) = std_mpsc::channel::<Result<(), BridgeError>>();
        #[cfg(test)]
        let startup_times = std::sync::Arc::new(std::sync::OnceLock::new());
        #[cfg(test)]
        let actor_times = startup_times.clone();

        let actor_vault_dir = vault_dir.clone();
        let actor_keys_dir = keys_dir.clone();
        thread::Builder::new()
            .name("pneuma-chat-capture-bridge".into())
            .spawn(move || {
                #[cfg(test)]
                let open_started = Instant::now();
                let vault = open(&actor_vault_dir, &actor_keys_dir);
                #[cfg(test)]
                let open_ended = Instant::now();
                run_actor(
                    rx,
                    vault,
                    actor_vault_dir,
                    actor_keys_dir,
                    init_tx,
                    #[cfg(test)]
                    (actor_times, open_started, open_ended),
                );
            })
            .map_err(|e| BridgeError::Io(e.to_string()))?;

        init_rx
            .recv()
            .map_err(|e| BridgeError::Io(e.to_string()))??;
        Ok(Self {
            tx,
            vault_dir: vault_dir.clone(),
            keys_dir: keys_dir.clone(),
            onboarding_lock: Mutex::new(()),
            #[cfg(test)]
            startup_times,
        })
    }

    /// Record one prompt and reply, closing the turn immediately.
    pub async fn record_turn(
        &self,
        req: RecordTurnRequest,
    ) -> Result<RecordTurnResponse, BridgeError> {
        self.record_bound(req, None).await
    }

    /// An expired or mismatched receipt loses credit, never the capture.
    pub async fn record_bound(
        &self,
        req: RecordTurnRequest,
        receipt: Option<String>,
    ) -> Result<RecordTurnResponse, BridgeError> {
        self.capture_at(req, receipt, None).await
    }

    pub fn chat_session(&self, session_id: String) -> Result<ChatSnapshot, BridgeError> {
        self.chat_focus(session_id, None)
    }

    pub fn chat_focus(
        &self,
        session_id: String,
        query: Option<String>,
    ) -> Result<ChatSnapshot, BridgeError> {
        self.chat_at_reservation(session_id, query, None)
    }

    /// Observe the current session without consuming its pending use receipt.
    pub fn chat_at_reservation(
        &self,
        session_id: String,
        query: Option<String>,
        receipt: Option<String>,
    ) -> Result<ChatSnapshot, BridgeError> {
        let (reply, rx) = std_mpsc::channel();
        self.tx
            .send(BridgeCommand::Chat {
                session_id,
                receipt,
                query,
                reply,
            })
            .map_err(|e| BridgeError::Io(e.to_string()))?;
        rx.recv().map_err(|e| BridgeError::Io(e.to_string()))?
    }

    pub async fn capture_at(
        &self,
        req: RecordTurnRequest,
        receipt: Option<String>,
        position: Option<String>,
    ) -> Result<RecordTurnResponse, BridgeError> {
        let (tx, rx) = std_mpsc::channel();
        self.tx
            .send(BridgeCommand::RecordTurn {
                position,
                req,
                receipt,
                reply: tx,
            })
            .map_err(|e| BridgeError::Io(e.to_string()))?;
        tokio::task::spawn_blocking(move || rx.recv())
            .await
            .map_err(|e| BridgeError::Io(e.to_string()))?
            .map_err(|e| BridgeError::Io(e.to_string()))?
    }

    /// Close any open turn in a session and write its session record.
    pub async fn end_session(&self, session_id: String) -> Result<Value, BridgeError> {
        let (tx, rx) = std_mpsc::channel();
        self.tx
            .send(BridgeCommand::EndSession {
                session_id,
                reply: tx,
            })
            .map_err(|e| BridgeError::Io(e.to_string()))?;
        tokio::task::spawn_blocking(move || rx.recv())
            .await
            .map_err(|e| BridgeError::Io(e.to_string()))?
            .map_err(|e| BridgeError::Io(e.to_string()))?
    }

    /// Recall records from the vault whose text matches the query.
    pub async fn recall(&self, req: RecallRequest) -> Result<RecallResponse, BridgeError> {
        self.recall_bound(req, None).await
    }

    /// Scoped, read-only excerpts. No turn reservation or credit for a search.
    pub async fn search(&self, req: RecallRequest) -> Result<RecallResponse, BridgeError> {
        self.search_inner(
            req,
            #[cfg(test)]
            None,
        )
        .await
    }

    async fn search_inner(
        &self,
        req: RecallRequest,
        #[cfg(test)] timing: Option<std_mpsc::Sender<SearchTiming>>,
    ) -> Result<RecallResponse, BridgeError> {
        if !(1..=12).contains(&req.limit)
            || req.query.len() > 4096
            || !req.query.split_whitespace().any(|s| s.len() > 2)
        {
            return Err(BridgeError::Capture("invalid vault search".into()));
        }
        let (reply, response) = std_mpsc::channel();
        self.tx
            .send(BridgeCommand::Search {
                req,
                reply,
                #[cfg(test)]
                timing: timing.map(|tx| (Instant::now(), tx)),
            })
            .map_err(|e| BridgeError::Io(e.to_string()))?;
        tokio::task::spawn_blocking(move || response.recv())
            .await
            .map_err(|e| BridgeError::Io(e.to_string()))?
            .map_err(|e| BridgeError::Io(e.to_string()))?
    }

    /// Bind an observed return to the next capture of this prompt.
    pub async fn recall_bound(
        &self,
        req: RecallRequest,
        binding: Option<TurnBinding>,
    ) -> Result<RecallResponse, BridgeError> {
        self.send_recall(req, binding, false).await
    }

    /// Reserve the next numbered turn of a local conversation. The
    /// reservation is deliberately lost if either process restarts.
    pub async fn recall_next(
        &self,
        req: RecallRequest,
        session_id: String,
    ) -> Result<RecallResponse, BridgeError> {
        self.send_recall(
            req,
            Some(TurnBinding {
                session_id,
                turn_id: String::new(),
            }),
            true,
        )
        .await
    }

    async fn send_recall(
        &self,
        req: RecallRequest,
        binding: Option<TurnBinding>,
        resume: bool,
    ) -> Result<RecallResponse, BridgeError> {
        let (tx, rx) = std_mpsc::channel();
        self.tx
            .send(BridgeCommand::Recall {
                req,
                resume,
                binding,
                reply: tx,
            })
            .map_err(|e| BridgeError::Io(e.to_string()))?;
        tokio::task::spawn_blocking(move || rx.recv())
            .await
            .map_err(|e| BridgeError::Io(e.to_string()))?
            .map_err(|e| BridgeError::Io(e.to_string()))?
    }

    /// Replay and authenticate the current identity, importing a legacy
    /// profile or creating a default version on first use.
    pub fn identity(&self) -> Result<VerifiedIdentity, BridgeError> {
        self.identity_command(identity::Request::Read)?
            .ok_or_else(|| BridgeError::Capture("identity-withdrawn".into()))
    }

    /// Save the fields used by the original local profile editor.
    pub fn set_identity(&self, id: IdentityRecord) -> Result<IdentityRecord, BridgeError> {
        Ok(self.update_identity(id.into())?.profile)
    }

    /// Append a sponsored version, retaining any omitted collections from
    /// the current identity.
    pub fn update_identity(&self, update: IdentityUpdate) -> Result<VerifiedIdentity, BridgeError> {
        self.identity_command(identity::Request::Set(update))?
            .ok_or_else(|| BridgeError::Capture("identity-write-missing".into()))
    }

    /// Withdraw one signed version. Repeating a recorded withdrawal succeeds.
    pub fn withdraw_identity(&self, record_id: String) -> Result<(), BridgeError> {
        identity::withdrawal_target(&record_id)?;
        self.identity_command(identity::Request::Withdraw(record_id))?;
        Ok(())
    }

    pub fn change_declaration(&self, request: AnchorRequest) -> Result<(), BridgeError> {
        self.identity_command(identity::Request::Anchor(request))?;
        Ok(())
    }

    fn identity_command(
        &self,
        req: identity::Request,
    ) -> Result<Option<VerifiedIdentity>, BridgeError> {
        let (tx, rx) = std_mpsc::channel();
        self.tx
            .send(BridgeCommand::Identity { req, reply: tx })
            .map_err(|e| BridgeError::Io(e.to_string()))?;
        rx.recv().map_err(|e| BridgeError::Io(e.to_string()))?
    }

    /// Validate and open selected prompt bodies in one actor operation.
    #[cfg(feature = "trial-read")]
    pub async fn trial_read(
        &self,
        req: TrialReadRequest,
    ) -> Result<TrialReadResponse, BridgeError> {
        let (tx, rx) = std_mpsc::channel();
        self.tx
            .send(BridgeCommand::TrialRead { req, reply: tx })
            .map_err(|e| BridgeError::Io(e.to_string()))?;
        tokio::task::spawn_blocking(move || rx.recv())
            .await
            .map_err(|e| BridgeError::Io(e.to_string()))?
            .map_err(|e| BridgeError::Io(e.to_string()))?
    }

    /// Read an already signed identity and one verified numbered prompt history.
    #[cfg(feature = "trial-read")]
    pub async fn trial_session(
        &self,
        req: TrialSessionRequest,
    ) -> Result<TrialSessionResponse, BridgeError> {
        let (reply, response) = std_mpsc::channel();
        self.tx
            .send(BridgeCommand::TrialSession { req, reply })
            .map_err(|e| BridgeError::Io(e.to_string()))?;
        tokio::task::spawn_blocking(move || response.recv())
            .await
            .map_err(|e| BridgeError::Io(e.to_string()))?
            .map_err(|e| BridgeError::Io(e.to_string()))?
    }

    /// Append only at the exact identity version and next numbered turn checked by the actor.
    #[cfg(feature = "trial-read")]
    pub async fn record_trial_session(
        &self,
        req: TrialSessionWrite,
    ) -> Result<RecordTurnResponse, BridgeError> {
        let (reply, response) = std_mpsc::channel();
        self.tx
            .send(BridgeCommand::TrialSessionWrite { req, reply })
            .map_err(|e| BridgeError::Io(e.to_string()))?;
        tokio::task::spawn_blocking(move || response.recv())
            .await
            .map_err(|e| BridgeError::Io(e.to_string()))?
            .map_err(|e| BridgeError::Io(e.to_string()))?
    }

    /// Close the actor thread cleanly.
    pub fn shutdown(self) -> Result<(), BridgeError> {
        let (tx, rx) = std_mpsc::channel();
        self.tx
            .send(BridgeCommand::Shutdown { reply: tx })
            .map_err(|e| BridgeError::Io(e.to_string()))?;
        rx.recv().map_err(|e| BridgeError::Io(e.to_string()))?
    }
}

fn run_actor(
    rx: std_mpsc::Receiver<BridgeCommand>,
    opened: Result<Vault<SqliteLog>, BridgeError>,
    vault_dir: PathBuf,
    keys_dir: PathBuf,
    init_tx: std_mpsc::Sender<Result<(), BridgeError>>,
    #[cfg(test)] (startup_times, open_started, open_ended): (
        std::sync::Arc<std::sync::OnceLock<StartupTiming>>,
        Instant,
        Instant,
    ),
) {
    let mut vault = match opened {
        Ok(v) => {
            let _ = init_tx.send(Ok(()));
            v
        }
        Err(e) => {
            let _ = init_tx.send(Err(e));
            return;
        }
    };

    #[cfg(feature = "trial-read")]
    let initial_len = vault.facts().items().len();

    let shipped = match pneuma_decide::shipped() {
        Ok(s) => s,
        Err(e) => {
            let _ = init_tx.send(Err(BridgeError::Capture(e.code().to_string())));
            return;
        }
    };

    #[cfg(test)]
    let stages_us = vault.open_timing_us();
    #[cfg(test)]
    let capturer_started = Instant::now();
    let capturer = Capturer::new(
        &mut vault,
        shipped,
        SCOPE,
        Box::new(OsEntropy),
        Box::new(SystemClock),
    );
    #[cfg(test)]
    let capturer_new_us = capturer_started.elapsed().as_micros();
    let capturer = match capturer {
        Ok(c) => c,
        Err(e) => {
            let _ = init_tx.send(Err(BridgeError::Capture(e.code().to_string())));
            return;
        }
    };
    let mut capturer = match capturer.with_settings(Settings {
        idle_ms: Some(0),
        person: Some(DEFAULT_PERSON.into()),
    }) {
        Ok(c) => c,
        Err(e) => {
            let _ = init_tx.send(Err(BridgeError::Capture(e.code().to_string())));
            return;
        }
    };

    let mut cache = foundation::Cache::default();
    let mut pending: Option<Pending> = None;
    #[cfg(test)]
    {
        // Observe the loop boundary without moving the existing open acknowledgement.
        let _ = startup_times.set(StartupTiming {
            stages_us,
            open_started,
            open_ended,
            capturer_new_us,
            ready: Instant::now(),
        });
    }
    for cmd in rx {
        #[cfg(test)]
        let dequeued = matches!(
            &cmd,
            BridgeCommand::Search {
                timing: Some(_),
                ..
            }
        )
        .then(Instant::now);
        // Identity reads and scoped searches leave outstanding reservations intact.
        let observing = matches!(
            &cmd,
            BridgeCommand::Search { .. }
                | BridgeCommand::Chat { .. }
                | BridgeCommand::Identity {
                    req: identity::Request::Read,
                    ..
                }
        );
        #[cfg(feature = "trial-read")]
        let observing = observing || matches!(&cmd, BridgeCommand::TrialSession { .. });
        if !observing && !matches!(&cmd, BridgeCommand::Recall { .. }) {
            cache = foundation::Cache::default();
        }
        let previous = if observing { None } else { pending.take() };
        match cmd {
            BridgeCommand::Chat {
                session_id,
                query,
                receipt,
                reply,
            } => {
                if let Some(token) = receipt {
                    if pending
                        .as_ref()
                        .is_none_or(|p| p.receipt != token || p.binding.session_id != session_id)
                    {
                        let _ = reply.send(Err(BridgeError::TrialCut));
                        continue;
                    }
                }
                let _ = reply.send(session_read::chat(
                    &mut capturer,
                    session_id,
                    query.as_deref(),
                ));
            }
            BridgeCommand::RecordTurn {
                position,
                req,
                receipt,
                reply,
            } => {
                if let Some(position) = &position {
                    if let Err(e) = session_read::check_append(&mut capturer, &req, position) {
                        let _ = reply.send(Err(e));
                        continue;
                    }
                }
                let managed = receipt
                    .as_deref()
                    .is_some_and(|token| token.starts_with("next-"));
                let matched = previous.filter(|p| p.matches(&req, receipt.as_deref()));
                if managed && matched.is_none() {
                    let _ =
                        reply.send(Err(BridgeError::Capture("expired turn reservation".into())));
                    continue;
                }
                let hits = matched.map(|p| p.hits).unwrap_or_default();
                let res = capturer
                    .set_use_recount(managed)
                    .map_err(BridgeError::from)
                    .and_then(|()| record_turn_inner(&mut capturer, req, &hits))
                    .and_then(|r| {
                        if position.is_some()
                            && (r.written != "new" || r.prompt_id.is_none() || r.reply_id.is_none())
                        {
                            Err(BridgeError::TrialCut)
                        } else {
                            Ok(r)
                        }
                    });
                let _ = reply.send(res);
            }
            BridgeCommand::EndSession { session_id, reply } => {
                let res = end_session_inner(&mut capturer, &session_id);
                let _ = reply.send(res);
            }
            BridgeCommand::Search {
                req,
                reply,
                #[cfg(test)]
                timing,
            } => {
                #[cfg(test)]
                if let (Some((queued, tx)), Some(dequeued)) = (timing, dequeued) {
                    let (response, read) = cache.read_timed(&capturer, req);
                    let actor_read_us = dequeued.elapsed().as_micros();
                    let _ = reply.send(response);
                    let _ = tx.send(SearchTiming {
                        queue_us: dequeued.duration_since(queued).as_micros(),
                        actor_read_us,
                        read,
                    });
                    continue;
                }
                // Reuse the checked scope and evidence filters without touching
                // pending receipts, the next turn or the current recount mode.
                let _ = reply.send(cache.read(&capturer, req, true, true));
            }
            BridgeCommand::Recall {
                req,
                mut binding,
                resume,
                reply,
            } => {
                if let Some(b) = binding.as_mut().filter(|_| resume) {
                    let s = SessionRef {
                        client: Client::Other,
                        id: b.session_id.as_bytes().to_vec(),
                    };
                    match capturer.next_numbered_turn(&s) {
                        Ok(n) => b.turn_id = format!("turn-{n}"),
                        Err(err) => {
                            let _ = reply.send(Err(err.into()));
                            continue;
                        }
                    }
                }
                let mut res = capturer
                    .set_use_recount(resume)
                    .map_err(BridgeError::from)
                    .and_then(|()| cache.read(&capturer, req, binding.is_some(), false));
                if let (Some(binding), Ok(response)) = (binding, &mut res) {
                    let mut nonce = [0u8; 16];
                    if !binding.session_id.is_empty()
                        && !binding.turn_id.is_empty()
                        && (resume || !response.records.is_empty())
                        && OsEntropy.fill(&mut nonce).is_ok()
                    {
                        let receipt: String = nonce.iter().map(|b| format!("{b:02x}")).collect();
                        let hits = response
                            .records
                            .iter()
                            .map(|r| RecordId::parse(&r.id).map(|id| (id, r.text.clone())))
                            .collect::<Option<Vec<_>>>();
                        if let Some(hits) = hits {
                            let receipt = if resume {
                                response.next_turn = Some(binding.turn_id.clone());
                                format!("next-{receipt}")
                            } else {
                                receipt
                            };
                            response.receipt = Some(receipt.clone());
                            pending = Some(Pending {
                                binding,
                                prompt: response.query.clone(),
                                receipt,
                                hits,
                            });
                        }
                    }
                }
                if resume && res.is_ok() && pending.is_none() {
                    res = Err(BridgeError::Capture("missing turn reservation".into()));
                }
                if reply.send(res).is_err() {
                    pending = None;
                }
            }
            BridgeCommand::Identity { req, reply } => {
                let memory = capturer.detach();
                let result = match identity::prepare(&mut vault, req) {
                    Ok(identity::Prepared::Write(write)) => {
                        let written = write.publish(&mut vault);
                        drop(vault);
                        match write.reopen(&vault_dir, &keys_dir, written.as_ref().ok()) {
                            Ok((reopened, current)) => {
                                vault = reopened;
                                written.map(|_| current)
                            }
                            Err(e) => {
                                let _ = reply.send(Err(e));
                                break;
                            }
                        }
                    }
                    Ok(identity::Prepared::Read(current)) => Ok(current),
                    Err(e) => Err(e),
                };
                capturer = match Capturer::resume(&mut vault, memory) {
                    Ok(capturer) => capturer,
                    Err(e) => {
                        let _ = reply.send(Err(e.into()));
                        break;
                    }
                };
                let _ = reply.send(result);
            }
            #[cfg(feature = "trial-read")]
            BridgeCommand::TrialRead { req, reply } => {
                let _ = reply.send(trial_read_inner(capturer.vault(), req, initial_len));
            }
            #[cfg(feature = "trial-read")]
            BridgeCommand::TrialSession { req, reply } => {
                let _ = reply.send(session_read::snapshot(&mut capturer, req.session_id));
            }
            #[cfg(feature = "trial-read")]
            BridgeCommand::TrialSessionWrite { req, reply } => {
                let _ = reply.send(session_read::append(&mut capturer, req));
            }
            BridgeCommand::Shutdown { reply } => {
                drop(capturer);
                drop(vault);
                let _ = reply.send(Ok(()));
                break;
            }
        }
    }
}

fn open_vault(vault_dir: &Path, keys_dir: &Path) -> Result<Vault<SqliteLog>, BridgeError> {
    let shipped =
        pneuma_decide::shipped().map_err(|e| BridgeError::Capture(e.code().to_string()))?;
    let rules = |read: Seq, received: Timestamp| shipped.records(read, received);

    fs::create_dir_all(vault_dir)?;
    let store = FileKeyStore::open(keys_dir, &[vault_dir], SyncDurable)?;
    let database = vault_dir.join(STORE).join(LOG);
    // Key creation precedes the log's writer lease. Recheck after claiming both
    // directories, since different vaults may be pointed at the same key store.
    let initializing = if database.try_exists()? {
        None
    } else {
        Some((
            lock_recovery_init(vault_dir)?,
            lock_recovery_init(keys_dir)?,
        ))
    };
    let prepared = if initializing.is_some() && !database.try_exists()? {
        Some(prepare_recovery(vault_dir, keys_dir, &store)?)
    } else {
        None
    };
    let seams = Seams {
        keys: Box::new(store),
        entropy: Box::new(OsEntropy),
        durable: Box::new(SyncDurable),
        faults: Box::new(NoFaults),
    };
    match prepared {
        Some((seed, recovery)) => Ok(Vault::init(
            vault_dir,
            seams,
            Box::new(SystemClock),
            "pneuma-local-http-api",
            &seed,
            recovery,
            &rules,
        )?),
        None => {
            Vault::open(vault_dir, seams, Box::new(SystemClock), &rules).map_err(BridgeError::from)
        }
    }
}

fn record_turn_inner(
    capturer: &mut Capturer<'_, SqliteLog>,
    req: RecordTurnRequest,
    returned: &[(RecordId, String)],
) -> Result<RecordTurnResponse, BridgeError> {
    let session = SessionRef {
        client: Client::Other,
        id: req.session_id.as_bytes().to_vec(),
    };

    let all_labels: BTreeSet<Label> = Label::ALL.into_iter().collect();

    let prompt_turn = Turn {
        session: session.clone(),
        turn: req.turn_id.as_bytes().to_vec(),
        event: None,
        bytes: req.prompt.as_bytes().to_vec(),
        labels: all_labels.clone(),
        origin: Origin::Person,
        prior: Prior::NotGiven,
    };
    let reply_turn = Turn {
        session: session.clone(),
        turn: req.turn_id.as_bytes().to_vec(),
        // The provider selection contributes to the event key. The signed
        // record holds a digest, so this alone cannot report who answered.
        event: Some(req.model.as_bytes().to_vec()),
        bytes: req.reply.as_bytes().to_vec(),
        labels: all_labels,
        origin: Origin::Person,
        prior: Prior::NotGiven,
    };

    let _ = capturer.on_event(HookEvent::PromptSubmitted(prompt_turn))?;
    let _ = capturer.on_event(HookEvent::ReplyStopped(reply_turn))?;
    // Close the open turn at once through the idle-timeout mechanism; this
    // is the batch that writes prompt and reply to the log.
    let clock = SystemClock;
    let written = if returned.is_empty() {
        capturer.on_event(HookEvent::Tick(clock.now()))?
    } else {
        match capturer.finish_returned(&session, req.turn_id.as_bytes(), returned) {
            Err(CaptureError::Record) => capturer.on_event(HookEvent::Tick(clock.now()))?,
            written => written?,
        }
    };

    let receipts = match &written {
        Written::New(r) | Written::Already(r) | Written::Erased(r) => r.clone(),
    };

    let mut prompt_id: Option<RecordId> = None;
    let mut reply_id: Option<RecordId> = None;
    for r in &receipts {
        if let Some(id) = RecordId::parse(&r.reference) {
            if let Some(item) = capturer.vault().facts().by_id(&id) {
                match item.record.kind {
                    Kind::Prompt => prompt_id = Some(id),
                    Kind::Turn => reply_id = Some(id),
                    _ => {}
                }
            }
        }
    }

    let reply_grade = reply_id
        .as_ref()
        .and_then(|id| capturer.view(id))
        .map(grade_json);

    let status = match written {
        Written::New(_) => "new",
        Written::Already(_) => "already",
        Written::Erased(_) => "erased",
    };

    Ok(RecordTurnResponse {
        written: status.into(),
        prompt_id: prompt_id.map(|id| id.as_str().to_string()),
        reply_id: reply_id.map(|id| id.as_str().to_string()),
        reply_grade,
    })
}

#[cfg(test)]
fn recall_inner(
    capturer: &mut Capturer<'_, SqliteLog>,
    req: RecallRequest,
    bound: bool,
) -> Result<RecallResponse, BridgeError> {
    foundation::Cache::default().read(capturer, req, bound, false)
}

// A search excerpt should show the match. Other reads keep the exact
// historical prefix required by the capture receipt.
fn search_excerpt(text: &str, terms: &BTreeSet<String>) -> String {
    const WINDOW: usize = 1500;
    let before = pneuma_match::words(text)
        .find(|w| terms.contains(&text[w.start..w.end].to_lowercase()))
        .map_or(0, |w| text[..w.start].chars().count());
    let start = if before < WINDOW / 2 { 0 } else { before - 120 };
    text.chars().skip(start).take(WINDOW).collect()
}

fn open_record_text(vault: &Vault<SqliteLog>, id: &RecordId) -> Option<String> {
    let (pneuma_vault::HitCheck::Verified, Some(bytes)) = vault.verified_body(id).ok()? else {
        return None;
    };
    let parts = decode_body(&bytes).ok()?;
    let texts: Vec<String> = parts
        .into_iter()
        .filter(|p| p.kind == PartKind::Text)
        .filter_map(|p| String::from_utf8(p.bytes).ok())
        .collect();
    Some(texts.join("\n").trim().to_string())
}

#[cfg(feature = "trial-read")]
fn trial_prompt_ids<'a>(
    items: &'a [pneuma_profile::LogItem],
    receipts: &[(String, String)],
) -> Result<Vec<&'a RecordId>, BridgeError> {
    if items.iter().any(|item| {
        matches!(
            item.record.kind,
            Kind::NotCaptured | Kind::Erasure | Kind::ErasureReapplied | Kind::Act
        )
    }) {
        return Err(BridgeError::TrialCut);
    }
    let mut captured = items.iter().filter(|item| {
        trial_field(&item.record.data, "scope") != Some(custody::PRIVATE)
            && matches!(item.record.kind, Kind::Prompt | Kind::Turn)
    });
    let mut prompts = Vec::new();
    let mut session = None;
    for (prompt_id, reply_id) in receipts {
        let prompt = captured.next().ok_or(BridgeError::TrialCut)?;
        let reply = captured.next().ok_or(BridgeError::TrialCut)?;
        let p = &prompt.record.data;
        let r = &reply.record.data;
        let captured_session = trial_field(p, "session").ok_or(BridgeError::TrialCut)?;
        let turn = trial_field(p, "turn").ok_or(BridgeError::TrialCut)?;
        let paired = matches!(r.get("prompt").and_then(|ids| ids.as_list()),
            Some([id]) if id.as_text() == Some(prompt.id.as_str()));
        if prompt.record.kind != Kind::Prompt
            || reply.record.kind != Kind::Turn
            || prompt.id.as_str() != prompt_id
            || reply.id.as_str() != reply_id
            || !paired
            || trial_field(p, "origin") != Some("person")
            || trial_field(r, "path") != Some(pneuma_capture::CapturePath::HookStop.name())
            || session.is_some_and(|seen| seen != captured_session)
            || [p, r].into_iter().any(|data| {
                trial_field(data, "scope") != Some(SCOPE)
                    || trial_field(data, "client") != Some(Client::Other.name())
                    || trial_field(data, "session") != Some(captured_session)
                    || trial_field(data, "turn") != Some(turn)
            })
        {
            return Err(BridgeError::TrialCut);
        }
        session = Some(captured_session);
        prompts.push(&prompt.id);
    }
    if captured.next().is_some() {
        return Err(BridgeError::TrialCut);
    }
    Ok(prompts)
}

fn trial_field<'a>(data: &'a pneuma_profile::Data, name: &str) -> Option<&'a str> {
    data.get(name)?.as_text()
}

#[cfg(feature = "trial-read")]
fn trial_read_inner(
    vault: &Vault<SqliteLog>,
    req: TrialReadRequest,
    initial_len: usize,
) -> Result<TrialReadResponse, BridgeError> {
    let items = vault.facts().items();
    let prompts = if let Some(last) = req.restart_after {
        // Only the actor knows the log boundary. Each side must independently
        // prove one complete, nonempty capture session. No arbitrary joins.
        let (before, after) = items
            .split_at_checked(initial_len)
            .ok_or(BridgeError::TrialCut)?;
        let pos = req
            .receipts
            .iter()
            .position(|(_, id)| *id == last)
            .ok_or(BridgeError::TrialCut)?;
        let (old, new) = req.receipts.split_at(pos + 1);
        if new.is_empty() {
            return Err(BridgeError::TrialCut);
        }
        let mut verified = trial_prompt_ids(before, old)?;
        verified.extend(trial_prompt_ids(after, new)?);
        verified
    } else {
        trial_prompt_ids(items, &req.receipts)?
    };
    let available = prompts.len();
    // A single forward cursor rejects repeats, reply IDs and wrong order.
    // Finish the entire selection check before opening even its first body.
    let mut in_order = prompts.into_iter();
    let selected: Option<Vec<_>> = req
        .selected
        .iter()
        .map(|id| in_order.find(|prompt| prompt.as_str() == id))
        .collect();
    let mut records = Vec::new();
    let mut opened = 0;
    for id in selected.ok_or(BridgeError::TrialSelection)? {
        opened += 1;
        let Ok((pneuma_vault::BlobState::Live, Some(bytes))) = vault.open_blob(id) else {
            return Err(BridgeError::TrialBody);
        };
        let parts = decode_body(&bytes).map_err(|_| BridgeError::TrialBody)?;
        let [part] = parts.as_slice() else {
            return Err(BridgeError::TrialBody);
        };
        if part.kind != PartKind::Text {
            return Err(BridgeError::TrialBody);
        }
        let text = std::str::from_utf8(&part.bytes).map_err(|_| BridgeError::TrialBody)?;
        records.push(TrialPrompt {
            id: id.as_str().to_owned(),
            text: text.to_owned(),
        });
    }
    Ok(TrialReadResponse {
        records,
        opened,
        available,
    })
}

fn end_session_inner(
    capturer: &mut Capturer<'_, SqliteLog>,
    session_id: &str,
) -> Result<Value, BridgeError> {
    let session = SessionRef {
        client: Client::Other,
        id: session_id.as_bytes().to_vec(),
    };
    let written = capturer.on_event(HookEvent::SessionEnded(session))?;
    let status = match written {
        Written::New(_) => "new",
        Written::Already(_) => "already",
        Written::Erased(_) => "erased",
    };
    let receipts = match written {
        Written::New(r) | Written::Already(r) | Written::Erased(r) => r,
    };
    Ok(json!({
        "written": status,
        "records": receipts.len().to_string(),
    }))
}

fn grade_json(view: &pneuma_state::RecordView) -> Value {
    json!({
        "grade": view.graded.grade.name(),
        "score": view.score.to_string(),
        "intact": view.counts.intact.to_string(),
        "linked": view.counts.linked.to_string(),
        "constraint": view.counts.constraint.to_string(),
        "adaptation": view.counts.adaptation.to_string(),
        "state": format!("{:?}", view.state),
    })
}

fn refuse_inside_repo(path: &Path) -> Result<(), BridgeError> {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let repo_canon = repo.canonicalize()?;
    let resolved = resolved_path(path)?;
    if resolved.starts_with(&repo_canon) {
        return Err(BridgeError::InsideRepository);
    }
    Ok(())
}

fn resolved_path(path: &Path) -> std::io::Result<PathBuf> {
    let absolute = std::path::absolute(path)?;
    let mut rest = Vec::new();
    let mut at = absolute.as_path();
    loop {
        if let Ok(real) = at.canonicalize() {
            return Ok(rest.iter().rev().fold(real, |p, part| p.join(part)));
        }
        match (at.parent(), at.file_name()) {
            (Some(parent), Some(name)) => {
                rest.push(name.to_os_string());
                at = parent;
            }
            _ => return Ok(absolute),
        }
    }
}

/// Onboarding progress for the first-run wizard, stored beside the vault.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct OnboardingState {
    #[serde(default)]
    pub completed: bool,
    #[serde(default)]
    pub lock_enabled: bool,
    pub recovery_acknowledged: bool,
    #[serde(default)]
    pub provider: Option<String>,
}

/// What the first-run wizard needs: vault location, progress, and the
/// recovery key while its display is permitted.
#[derive(Clone, Serialize)]
pub struct OnboardingResponse {
    pub vault_dir: String,
    pub recovery_key: Option<String>,
    pub state: OnboardingState,
}

impl std::fmt::Debug for OnboardingResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OnboardingResponse")
            .field("vault_dir", &self.vault_dir)
            .field("state", &self.state)
            .finish_non_exhaustive()
    }
}

/// A partial update from the wizard. A recovery acknowledgment can only be set.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct OnboardingUpdate {
    pub completed: Option<bool>,
    pub lock_enabled: Option<bool>,
    pub recovery_acknowledged: Option<bool>,
    pub provider: Option<String>,
}

const ONBOARDING_FILE: &str = "onboarding.json";
const RECOVERY_FILE: &str = "recovery.key";
const RECOVERY_DISPLAY_FILE: &str = "recovery-display";
const RECOVERY_BINDING_FILE: &str = "recovery-binding.json";
const RECOVERY_INIT_LOCK: &str = ".recovery-init.lock";

// A vault-side receipt survives moves and holds acknowledgment independently
// of wizard progress and of any restored or copied private key directory.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct RecoveryBinding {
    id: [u8; 32],
    public: Option<[u8; 32]>,
    acknowledged: bool,
}

fn hex32(bytes: &[u8; 32]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn lock_recovery_init(dir: &Path) -> Result<fs::File, BridgeError> {
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join(RECOVERY_INIT_LOCK))?;
    lock.try_lock().map_err(|err| match err {
        fs::TryLockError::WouldBlock => {
            BridgeError::Capture("recovery setup already in progress".into())
        }
        fs::TryLockError::Error(err) => err.into(),
    })?;
    Ok(lock)
}

fn read_recovery_file(path: &Path) -> Result<Option<String>, BridgeError> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() => Ok(Some(fs::read_to_string(path)?)),
        Ok(_) => Err(BridgeError::Capture(
            "recovery setup file is not a regular file".into(),
        )),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err.into()),
    }
}

fn read_recovery_binding(dir: &Path) -> Result<Option<RecoveryBinding>, BridgeError> {
    read_recovery_file(&dir.join(RECOVERY_BINDING_FILE))?
        .map(|text| {
            serde_json::from_str(&text)
                .map_err(|_| BridgeError::Capture("recovery binding unreadable".into()))
        })
        .transpose()
}

fn save_recovery_binding(dir: &Path, binding: &RecoveryBinding) -> Result<(), BridgeError> {
    let bytes = serde_json::to_vec(binding).map_err(|err| BridgeError::Io(err.to_string()))?;
    write_onboarding_file(dir, RECOVERY_BINDING_FILE, &bytes)
}

fn recovery_secret(text: &str) -> Result<RecoverySecret, BridgeError> {
    let invalid = || BridgeError::Capture("recovery key unreadable".into());
    let digits = text.trim();
    if digits.len() != 64 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(invalid());
    }
    let mut bytes = [0; 32];
    for (index, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&digits[index * 2..index * 2 + 2], 16).map_err(|_| invalid())?;
    }
    Ok(RecoverySecret::new(&bytes)?)
}

fn prepare_recovery(
    vault_dir: &Path,
    keys_dir: &Path,
    store: &FileKeyStore<SyncDurable>,
) -> Result<(Key, [u8; 32]), BridgeError> {
    let mismatch =
        || BridgeError::Capture("recovery key directory belongs to another vault or setup".into());
    let claim = read_recovery_file(&keys_dir.join(RECOVERY_DISPLAY_FILE))?;
    let key_path = keys_dir.join(RECOVERY_FILE);
    let has_key = match fs::symlink_metadata(&key_path) {
        Ok(_) => true,
        Err(err) if err.kind() == ErrorKind::NotFound => false,
        Err(err) => return Err(err.into()),
    };
    let has_generation = !store.generations()?.is_empty();
    let unclaimed = claim.is_none() && !has_key && !has_generation;
    let mut binding = match read_recovery_binding(vault_dir)? {
        Some(binding) if !binding.acknowledged => binding,
        None if unclaimed => {
            let mut id = [0; 32];
            OsEntropy.fill(&mut id)?;
            let binding = RecoveryBinding {
                id,
                public: None,
                acknowledged: false,
            };
            save_recovery_binding(vault_dir, &binding)?;
            binding
        }
        _ => return Err(mismatch()),
    };
    let id = hex32(&binding.id);
    if claim.as_deref() != Some(id.as_str()) {
        if !unclaimed || binding.public.is_some() {
            return Err(mismatch());
        }
        write_onboarding_file(keys_dir, RECOVERY_DISPLAY_FILE, id.as_bytes())?;
    }
    // Never redraw a bound secret, even if the database has not been created.
    let recovery = match read_recovery_file(&key_path)? {
        Some(text) => recovery_secret(&text)?,
        None if binding.public.is_none() && !has_generation => {
            let seed = Key::draw(&mut OsEntropy)?;
            write_onboarding_file(keys_dir, RECOVERY_FILE, hex32(seed.as_bytes()).as_bytes())?;
            RecoverySecret::new(seed.as_bytes())?
        }
        None => return Err(mismatch()),
    }
    .public();

    match binding.public {
        Some(public) if public == recovery => {}
        None if !has_generation => {
            // Commit pending display before the vault can finish initialising.
            binding.public = Some(recovery);
            save_recovery_binding(vault_dir, &binding)?;
        }
        _ => return Err(mismatch()),
    }
    let seed = if has_generation {
        let keys = open_keys(vault_dir, store)?;
        if keys.recovery != recovery {
            return Err(mismatch());
        }
        keys.store.ok_or_else(mismatch)?
    } else {
        Key::draw(&mut OsEntropy)?
    };
    Ok((seed, recovery))
}

fn write_onboarding_file(dir: &Path, name: &str, bytes: &[u8]) -> Result<(), BridgeError> {
    let temp = dir.join(format!(".{name}.tmp"));
    let removed = fs::remove_file(&temp); // DELETE-OK(onboarding: replace only this operation's staging name)
    match removed {
        Ok(()) => (),
        Err(err) if err.kind() == ErrorKind::NotFound => (),
        Err(err) => return Err(err.into()),
    }
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(&temp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    fs::rename(temp, dir.join(name))?;
    open_for_sync(dir)?.sync_all()?;
    Ok(())
}

impl CaptureBridge {
    fn lock_onboarding(&self) -> Result<MutexGuard<'_, ()>, BridgeError> {
        self.onboarding_lock
            .lock()
            .map_err(|_| BridgeError::Io("onboarding lock unavailable".into()))
    }

    fn read_onboarding(&self) -> Result<(OnboardingState, Option<RecoveryBinding>), BridgeError> {
        let unreadable = || BridgeError::Capture("onboarding state unreadable".into());
        let mut state: OnboardingState =
            match fs::read_to_string(self.vault_dir.join(ONBOARDING_FILE)) {
                Ok(text) if text.trim_start().starts_with('{') => {
                    serde_json::from_str(&text).map_err(|_| unreadable())?
                }
                Ok(_) => return Err(unreadable()),
                Err(err) if err.kind() == ErrorKind::NotFound => OnboardingState::default(),
                Err(err) => return Err(err.into()),
            };
        let binding = read_recovery_binding(&self.vault_dir)?;
        state.recovery_acknowledged |= binding.as_ref().is_some_and(|saved| saved.acknowledged);
        Ok((state, binding))
    }

    fn pending_recovery_key(
        &self,
        binding: &RecoveryBinding,
    ) -> Result<Option<String>, BridgeError> {
        let Some(public) = binding.public else {
            return Ok(None);
        };
        let claim = read_recovery_file(&self.keys_dir.join(RECOVERY_DISPLAY_FILE))?;
        if claim.as_deref() != Some(hex32(&binding.id).as_str()) {
            return Ok(None);
        }
        let Some(text) = read_recovery_file(&self.keys_dir.join(RECOVERY_FILE))? else {
            return Ok(None);
        };
        let secret = recovery_secret(&text)?;
        // Prove that these bytes restore the opened vault's sealed keys using
        // a throwaway in-memory key store. A matching receipt alone is insufficient.
        if secret.public() != public
            || restore(&self.vault_dir, &secret, &mut MemKeyStore::default()).is_err()
        {
            return Ok(None);
        }
        Ok(Some(text.trim().to_owned()))
    }

    fn onboarding_response(
        &self,
        state: OnboardingState,
        binding: Option<&RecoveryBinding>,
    ) -> Result<OnboardingResponse, BridgeError> {
        let recovery_key = match binding {
            Some(binding) if !state.recovery_acknowledged => self.pending_recovery_key(binding)?,
            _ => None,
        };
        Ok(OnboardingResponse {
            vault_dir: self.vault_dir.display().to_string(),
            recovery_key,
            state,
        })
    }

    /// Read wizard progress and the key if the fresh-vault display is still pending.
    pub fn onboarding(&self) -> Result<OnboardingResponse, BridgeError> {
        let _guard = self.lock_onboarding()?;
        let (state, binding) = self.read_onboarding()?;
        self.onboarding_response(state, binding.as_ref())
    }

    /// Merge a wizard update into the stored progress.
    pub fn set_onboarding(
        &self,
        update: OnboardingUpdate,
    ) -> Result<OnboardingResponse, BridgeError> {
        let _guard = self.lock_onboarding()?;
        let (mut state, mut binding) = self.read_onboarding()?;
        if let Some(v) = update.completed {
            state.completed = v;
        }
        if let Some(v) = update.lock_enabled {
            state.lock_enabled = v;
        }
        if update.provider.is_some() {
            state.provider = update.provider;
        }
        state.recovery_acknowledged |= update.recovery_acknowledged == Some(true);
        if state.recovery_acknowledged {
            if let Some(saved) = binding.as_mut().filter(|saved| !saved.acknowledged) {
                // Consume display permission before saving ordinary wizard progress.
                saved.acknowledged = true;
                save_recovery_binding(&self.vault_dir, saved)?;
            }
        }
        let bytes =
            serde_json::to_vec_pretty(&state).map_err(|e| BridgeError::Io(e.to_string()))?;
        write_onboarding_file(&self.vault_dir, ONBOARDING_FILE, &bytes)?;
        self.onboarding_response(state, binding.as_ref())
    }
}
