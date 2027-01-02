//! HTTP server wrapper around the capture bridge.

mod routing;

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Json},
    routing::{get, post},
    Router,
};
use clap::Parser;
use pneuma_local_http_api::{
    AnchorRequest, BridgeError, CaptureBridge, IdentityUpdate, OnboardingUpdate, RecallRequest,
    RecordTurnRequest,
};
#[cfg(feature = "trial-read")]
use pneuma_local_http_api::{TrialReadRequest, TrialSessionRequest, TrialSessionWrite};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Parser)]
#[command(name = "pneuma-chat-capture-bridge")]
struct Args {
    /// Vault directory (must be outside the repository).
    #[arg(long, env = "PNEUMA_CHAT_VAULT")]
    vault: PathBuf,
    /// Key store directory (must be outside the repository).
    #[arg(long, env = "PNEUMA_CHAT_KEYS")]
    keys: PathBuf,
    /// Process one bounded project request on private standard streams. No listener.
    #[arg(long, conflicts_with_all=["erase_payload", "save_position", "restore_position", "migrate_profile_to", "migration_keys"])]
    project_stdio: bool,
    /// Erase a signed private record by descriptor id offline, then exit.
    #[arg(long)]
    erase_payload: Option<String>,
    /// Save a new independent witness file for this closed vault and exit.
    #[arg(long, conflicts_with = "erase_payload")]
    save_position: Option<PathBuf>,
    /// Require this independently held witness when starting a recovered vault.
    #[arg(long,conflicts_with_all=["erase_payload","save_position"])]
    restore_position: Option<PathBuf>,
    /// Import a checked legacy profile into this new vault, then exit.
    #[arg(long,requires="migration_keys",conflicts_with_all=["save_position","restore_position","erase_payload"])]
    migrate_profile_to: Option<PathBuf>,
    /// Fresh, separate key directory for the imported profile.
    #[arg(long, requires = "migrate_profile_to")]
    migration_keys: Option<PathBuf>,
}

struct AppState {
    bridge: CaptureBridge,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ChatRead {
    session_id: String,
    receipt: Option<String>,
    query: Option<String>,
}

#[derive(Deserialize)]
struct EndSessionBody {
    session_id: String,
}

async fn health() -> Json<Value> {
    Json(json!({"status": "ok"}))
}

#[derive(Deserialize)]
struct CaptureInput {
    #[serde(flatten)]
    request: RecordTurnRequest,
    #[cfg(feature = "trial-read")]
    receipt: Option<String>,
}

#[derive(Deserialize)]
struct RecallInput {
    #[serde(flatten)]
    request: RecallRequest,
    #[cfg(feature = "trial-read")]
    binding: Option<pneuma_local_http_api::TurnBinding>,
    #[cfg(feature = "trial-read")]
    next_session: Option<String>,
}

async fn record_turn(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CaptureInput>,
) -> impl IntoResponse {
    #[cfg(feature = "trial-read")]
    let result = state.bridge.record_bound(req.request, req.receipt).await;
    #[cfg(not(feature = "trial-read"))]
    let result = state.bridge.record_turn(req.request).await;
    match result {
        Ok(resp) => (StatusCode::OK, Json(json!(resp))).into_response(),
        Err(e) => error_response(e),
    }
}

async fn search(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RecallRequest>,
) -> impl IntoResponse {
    match state.bridge.search(req).await {
        Ok(resp) => (StatusCode::OK, Json(json!(resp))).into_response(),
        Err(e) => error_response(e),
    }
}

async fn recall(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RecallInput>,
) -> impl IntoResponse {
    #[cfg(feature = "trial-read")]
    let result = match (req.next_session, req.binding) {
        (Some(_), Some(_)) => Err(BridgeError::Capture("ambiguous turn request".into())),
        (Some(s), None) => state.bridge.recall_next(req.request, s).await,
        (None, binding) => state.bridge.recall_bound(req.request, binding).await,
    };
    #[cfg(not(feature = "trial-read"))]
    let result = state.bridge.recall(req.request).await;
    match result {
        Ok(resp) => (StatusCode::OK, Json(json!(resp))).into_response(),
        Err(e) => error_response(e),
    }
}

#[cfg(feature = "trial-read")]
async fn trial_read(
    State(state): State<Arc<AppState>>,
    Json(req): Json<TrialReadRequest>,
) -> impl IntoResponse {
    match state.bridge.trial_read(req).await {
        Ok(resp) => Json(resp).into_response(),
        Err(e) => error_response(e),
    }
}

#[cfg(feature = "trial-read")]
async fn trial_session(
    State(state): State<Arc<AppState>>,
    Json(req): Json<TrialSessionRequest>,
) -> axum::response::Response {
    let mut response = match state.bridge.trial_session(req).await {
        Ok(resp) => Json(resp).into_response(),
        Err(e) => error_response(e),
    };
    response.headers_mut().insert(
        axum::http::header::CACHE_CONTROL,
        axum::http::HeaderValue::from_static("no-store"),
    );
    response
}

#[cfg(feature = "trial-read")]
async fn record_trial_session(
    State(state): State<Arc<AppState>>,
    Json(req): Json<TrialSessionWrite>,
) -> axum::response::Response {
    match state.bridge.record_trial_session(req).await {
        Ok(resp) => Json(resp).into_response(),
        Err(e) => error_response(e),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ChatWrite {
    read_position: String,
    turn: RecordTurnRequest,
    #[cfg(feature = "trial-read")]
    receipt: Option<String>,
}

async fn chat(State(state): State<Arc<AppState>>, Json(req): Json<ChatRead>) -> impl IntoResponse {
    identity_response(move || {
        state
            .bridge
            .chat_at_reservation(req.session_id, req.query, req.receipt)
    })
    .await
}

async fn change_declaration(
    State(state): State<Arc<AppState>>,
    Json(req): Json<AnchorRequest>,
) -> impl IntoResponse {
    identity_response(move || state.bridge.change_declaration(req)).await
}

async fn chat_write(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ChatWrite>,
) -> impl IntoResponse {
    #[cfg(feature = "trial-read")]
    let receipt = req.receipt;
    #[cfg(not(feature = "trial-read"))]
    let receipt = None;
    match state
        .bridge
        .capture_at(req.turn, receipt, Some(req.read_position))
        .await
    {
        Ok(value) => Json(value).into_response(),
        Err(e) => error_response(e),
    }
}

async fn get_identity(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    identity_response(move || state.bridge.identity()).await
}

async fn set_identity(
    State(state): State<Arc<AppState>>,
    Json(req): Json<IdentityUpdate>,
) -> impl IntoResponse {
    identity_response(move || state.bridge.update_identity(req)).await
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IdentityWithdrawal {
    record_id: String,
}

async fn withdraw_identity(
    State(state): State<Arc<AppState>>,
    Json(req): Json<IdentityWithdrawal>,
) -> impl IntoResponse {
    identity_response(move || state.bridge.withdraw_identity(req.record_id)).await
}

async fn identity_response<T: Serialize + Send + 'static>(
    action: impl FnOnce() -> Result<T, BridgeError> + Send + 'static,
) -> axum::response::Response {
    match tokio::task::spawn_blocking(action).await {
        Ok(Ok(value)) => (
            [(axum::http::header::CACHE_CONTROL, "no-store")],
            Json(value),
        )
            .into_response(),
        Ok(Err(e)) => error_response(e),
        Err(e) => error_response(BridgeError::Io(e.to_string())),
    }
}

async fn get_onboarding(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    match state.bridge.onboarding() {
        Ok(resp) => (StatusCode::OK, Json(json!(resp))).into_response(),
        Err(e) => error_response(e),
    }
}

async fn set_onboarding(
    State(state): State<Arc<AppState>>,
    Json(req): Json<OnboardingUpdate>,
) -> impl IntoResponse {
    match state.bridge.set_onboarding(req) {
        Ok(resp) => (StatusCode::OK, Json(json!(resp))).into_response(),
        Err(e) => error_response(e),
    }
}

async fn end_session(
    State(state): State<Arc<AppState>>,
    Json(body): Json<EndSessionBody>,
) -> impl IntoResponse {
    match state.bridge.end_session(body.session_id).await {
        Ok(v) => (StatusCode::OK, Json(v)).into_response(),
        Err(e) => error_response(e),
    }
}

fn error_response(e: BridgeError) -> axum::response::Response {
    let status = match e {
        BridgeError::InsideRepository => StatusCode::BAD_REQUEST,
        BridgeError::Capture(_) => StatusCode::UNPROCESSABLE_ENTITY,
        BridgeError::Io(_) => StatusCode::INTERNAL_SERVER_ERROR,
        #[cfg(feature = "trial-read")]
        BridgeError::TrialSelection => StatusCode::BAD_REQUEST,
        BridgeError::TrialCut => StatusCode::BAD_REQUEST,
        BridgeError::TrialBody => StatusCode::UNPROCESSABLE_ENTITY,
    };
    (status, Json(json!({"error": e.to_string()}))).into_response()
}

fn app(bridge: CaptureBridge) -> Router {
    let state = Arc::new(AppState { bridge });
    let routes = Router::new()
        .route("/health", get(health))
        .route("/chat/session", post(chat))
        .route("/chat/turn", post(chat_write))
        .route("/chat/anchor", post(change_declaration))
        .route("/routing/check", post(routing::check))
        .route("/record-turn", post(record_turn))
        .route("/recall", post(recall))
        .route("/search", post(search))
        .route("/identity", get(get_identity))
        .route("/identity", post(set_identity))
        .route("/identity/withdraw", post(withdraw_identity))
        .route("/onboarding", get(get_onboarding))
        .route("/onboarding", post(set_onboarding))
        .route("/end-session", post(end_session));
    #[cfg(feature = "trial-read")]
    let routes = routes
        .route("/trial/read", post(trial_read))
        .route("/trial/session", post(trial_session))
        .route("/trial/session/turn", post(record_trial_session));
    routes.with_state(state)
}

fn main() -> ExitCode {
    // A standalone stream operation has no vault, key or listener arguments.
    if std::env::args_os().skip(1).eq(["--project-impact"]) {
        return match pneuma_local_http_api::applicability::run() {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        };
    }
    let args = Args::parse();
    if args.project_stdio {
        return match pneuma_local_http_api::project::run(&args.vault, &args.keys) {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => {
                eprintln!("Project request refused. Check access, current state and source before retrying.");
                ExitCode::FAILURE
            }
        };
    }

    if let (Some(destination), Some(fresh_keys)) = (&args.migrate_profile_to, &args.migration_keys)
    {
        return match pneuma_local_http_api::migration::migrate(
            &args.vault,
            &args.keys,
            destination,
            fresh_keys,
        ) {
            Ok(()) => {
                eprintln!("Imported profile into a new instance. The original plaintext and history remain at the source.");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("Profile import failed: {e}");
                ExitCode::FAILURE
            }
        };
    }
    if let Some(record) = args.erase_payload {
        return match pneuma_local_http_api::erase_payload(&args.vault, &args.keys, &record) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("private record erasure failed: {e}");
                ExitCode::FAILURE
            }
        };
    }
    use pneuma_local_http_api::restore::save_position;
    if let Some(path) = args.save_position {
        return match save_position(&args.vault, &args.keys, &path) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("could not save witness: {e}");
                ExitCode::FAILURE
            }
        };
    }
    serve(args)
}

// The single-request project pipe needs no network runtime or worker pool.
#[tokio::main]
async fn serve(args: Args) -> ExitCode {
    use pneuma_local_http_api::restore::read_position;
    let opened = if let Some(path) = args.restore_position {
        read_position(&path)
            .and_then(|position| CaptureBridge::start_restored(args.vault, args.keys, position))
    } else {
        CaptureBridge::start(args.vault, args.keys)
    };
    let bridge = match opened {
        Ok(b) => b,
        Err(e) => {
            eprintln!("capture bridge failed to start: {e}");
            return ExitCode::FAILURE;
        }
    };

    let listener = match tokio::net::TcpListener::bind("127.0.0.1:0").await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("failed to bind: {e}");
            return ExitCode::FAILURE;
        }
    };
    let addr = match listener.local_addr() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("failed to read local addr: {e}");
            return ExitCode::FAILURE;
        }
    };

    // Print the address to stderr so the parent process can read it.
    eprintln!("bridge listening at http://{addr}");

    if axum::serve(listener, app(bridge)).await.is_err() {
        eprintln!("server error");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
