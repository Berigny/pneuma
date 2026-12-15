//! The MCP side: four tools over stdio, each a message to the thread that
//! holds the vault, whose answer comes back as the tool's result. A
//! refusal is a tool result with `isError` set, never a protocol error.

use std::sync::mpsc;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, Implementation, ServerCapabilities, ServerConfig};
use rmcp::{tool, tool_handler, tool_router, ErrorData, ServerHandler};
use schemars::JsonSchema;
use serde::Deserialize;
use tokio::sync::oneshot;

use pneuma_capture::Client;

use crate::args::Paths;
use crate::held::{Call, Held, Outcome, Refusal};

/// What the model is told when the server starts as the desktop chat's.
pub const INSTRUCTIONS: &str = "pneuma keeps a person's chats as records with grades. Call capture_answer once with each answer you give and this chat's session id: it is written at once, at the grade its evidence gives it. recall searches the records by their words and abstains, with reasons, when none qualifies; get reads one record by id; verify checks the whole vault. Every code is a decimal string. A tool that refuses says why in why_not.";

/// What the model is told when the server starts as the Code tab's, whose
/// hooks capture each turn.
pub const CODE_INSTRUCTIONS: &str = "pneuma keeps a person's chats as records with grades. This project's hooks capture each prompt and reply, so do not call capture_answer for them. recall searches the records by their words and abstains, with reasons, when none qualifies; get reads one record by id; verify checks the whole vault. Every code is a decimal string. A tool that refuses says why in why_not.";

/// One call and where its answer goes.
pub struct Job {
    call: Call,
    answer: oneshot::Sender<Outcome>,
}

/// Start the thread that holds the vault: it opens or makes it, says
/// whether it could, then runs each job in the order they come until every
/// sender is gone, and closes the vault, which releases the log's lease.
pub fn start(paths: Paths, client: Client) -> Result<(mpsc::Sender<Job>, JoinHandle<()>), Refusal> {
    let (ready_tx, ready_rx) = mpsc::channel::<Result<(), Refusal>>();
    let (jobs_tx, jobs_rx) = mpsc::channel::<Job>();
    let worker = thread::Builder::new()
        .name("vault".into())
        .spawn(move || match Held::open(&paths, client) {
            Err(e) => {
                let _ = ready_tx.send(Err(e));
            }
            Ok(mut held) => {
                let _ = ready_tx.send(Ok(()));
                for job in jobs_rx {
                    let kind = match &job.call {
                        Call::Capture { .. } => "capture_answer",
                        Call::Recall { .. } => "recall",
                        Call::Get { .. } => "get",
                        Call::Verify => "verify",
                    };
                    let out = held.run(job.call);
                    tracing::info!(tool = kind, refused = out.refused, "call");
                    let _ = job.answer.send(out);
                }
            }
        })
        .map_err(|e| Refusal {
            code: "thread".into(),
            detail: e.kind().to_string(),
        })?;
    match ready_rx.recv() {
        Ok(Ok(())) => Ok((jobs_tx, worker)),
        Ok(Err(e)) => {
            let _ = worker.join();
            Err(e)
        }
        Err(_) => {
            let _ = worker.join();
            Err(Refusal {
                code: "thread".into(),
                detail: "the vault's thread stopped".into(),
            })
        }
    }
}

/// `capture_answer`'s input.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct CaptureArgs {
    /// The chat's session id: the same for every answer of one chat.
    pub session_id: String,
    /// The answer, as given.
    pub text: String,
}

/// `recall`'s input.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct RecallArgs {
    /// The words to search for.
    pub query: String,
    /// Only records under this place, an address such as "b1".
    #[serde(default)]
    pub place: Option<String>,
    /// Only records that include this mode, "b1" to "b6".
    #[serde(default)]
    pub includes: Option<String>,
    /// Only records with at least this many verified citations, a decimal
    /// string from "0" to "16".
    #[serde(default)]
    pub cites: Option<String>,
    /// At most this many hits, 1 to 20; 20 when left out.
    #[serde(default)]
    pub limit: Option<u64>,
}

/// `get`'s input.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct GetArgs {
    /// The record's id, "sha256:" and 64 hex digits.
    pub record: String,
}

/// The server: the sender of jobs to the vault's thread, and its tools.
#[derive(Clone)]
pub struct Server {
    jobs: Arc<Mutex<mpsc::Sender<Job>>>,
    client: Client,
    tool_router: ToolRouter<Server>,
}

/// A result as a tool's result: the value as structured content and as
/// text, with `isError` when it is a refusal.
pub fn result_of(out: Outcome) -> CallToolResult {
    if out.refused {
        CallToolResult::structured_error(out.body)
    } else {
        CallToolResult::structured(out.body)
    }
}

#[tool_router]
impl Server {
    /// A server for `client` whose tools send their calls to this thread.
    pub fn new(jobs: mpsc::Sender<Job>, client: Client) -> Server {
        Server {
            jobs: Arc::new(Mutex::new(jobs)),
            client,
            tool_router: Self::tool_router(),
        }
    }

    async fn ask(&self, call: Call) -> Result<CallToolResult, ErrorData> {
        let (answer, back) = oneshot::channel();
        let sent = self
            .jobs
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .send(Job { call, answer })
            .is_ok();
        let out = match (sent, back.await) {
            (true, Ok(out)) => out,
            _ => Outcome::refused("The vault's thread has stopped.", &["vault-stopped"]),
        };
        Ok(result_of(out))
    }

    #[tool(
        description = "Write this answer to the person's vault as this chat's next turn, at once. Call it once per answer, with the chat's session id and the answer's text. Returns {capture_id, turn, grade, score, codes, why, why_not}."
    )]
    async fn capture_answer(
        &self,
        Parameters(a): Parameters<CaptureArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        self.ask(Call::Capture {
            session_id: a.session_id,
            text: a.text,
        })
        .await
    }

    #[tool(
        description = "Search the person's records by their words, in exact rule order. Returns {hits[], inferred[], abstain, notice, why, why_not}; it abstains, with every reason, when no record qualifies."
    )]
    async fn recall(
        &self,
        Parameters(a): Parameters<RecallArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        self.ask(Call::Recall {
            query: a.query,
            place: a.place,
            includes: a.includes,
            cites: a.cites,
            limit: a.limit,
        })
        .await
    }

    #[tool(
        description = "Read one record by its id: its text as quoted data, its grade, codes, and why recall would skip it."
    )]
    async fn get(&self, Parameters(a): Parameters<GetArgs>) -> Result<CallToolResult, ErrorData> {
        self.ask(Call::Get { record: a.record }).await
    }

    #[tool(
        description = "Check the whole vault: its log, every record, blob, grade event and code. Returns the report and why_not with each finding's code."
    )]
    async fn verify(&self) -> Result<CallToolResult, ErrorData> {
        self.ask(Call::Verify).await
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        let mut info = ServerConfig::new(ServerCapabilities::builder().enable_tools().build());
        info.server_info = Implementation::new("pneuma-mcp-thin", env!("CARGO_PKG_VERSION"));
        info.instructions = Some(
            match self.client {
                Client::ClaudeCode => CODE_INSTRUCTIONS,
                _ => INSTRUCTIONS,
            }
            .to_string(),
        );
        info
    }
}
