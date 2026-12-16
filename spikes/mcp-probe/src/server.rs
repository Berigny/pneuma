//! The MCP side: two tools. `round_trip_code` returns the vector's tagged
//! code, whose coordinate is a decimal string. `refuse` always refuses: a
//! tool result with `isError` set, never a protocol error.

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, Implementation, ServerCapabilities, ServerConfig};
use rmcp::{tool, tool_handler, tool_router, ErrorData, ServerHandler};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::vector;

/// What the model is told when the probe starts.
pub const INSTRUCTIONS: &str = "A probe server with synthetic data. round_trip_code returns one 194-bit code as a decimal string. refuse always refuses, and says why in why_not.";

/// The `why_not` code of every refusal of `refuse`.
pub const ALWAYS: &str = "probe-always-refuses";

/// The `why_not` code when the built-in vector has no valid code.
pub const NO_VECTOR: &str = "vector-invalid";

/// `refuse`'s input.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct RefuseArgs {
    /// What is asked for. It is refused whatever it is.
    pub ask: String,
}

/// The probe: its tools.
#[derive(Clone)]
pub struct Probe {
    tool_router: ToolRouter<Probe>,
}

impl Default for Probe {
    fn default() -> Probe {
        Probe::new()
    }
}

/// A refusal as a tool's result: `why_not` holds `code`.
pub fn refusal(code: &str, why: &str) -> CallToolResult {
    CallToolResult::structured_error(json!({ "why": why, "why_not": [code] }))
}

/// `round_trip_code`'s value: the record and its tagged code, or a refusal
/// when the vector has none.
pub fn code_result() -> CallToolResult {
    match vector::code() {
        Some(c) => CallToolResult::structured(json!({
            "record": c.record,
            "code": Value::Object(c.tagged),
        })),
        None => refusal(
            NO_VECTOR,
            "The built-in round-trip vector has no valid code.",
        ),
    }
}

#[tool_router]
impl Probe {
    /// A probe with its two tools.
    pub fn new() -> Probe {
        Probe {
            tool_router: Self::tool_router(),
        }
    }

    #[tool(
        description = "Return the 194-bit code of the round-trip vector. Returns {record, code: {profile, dictionary, coordinate}}; the coordinate is a decimal string."
    )]
    async fn round_trip_code(&self) -> Result<CallToolResult, ErrorData> {
        tracing::trace!(tool = "round_trip_code", "call");
        let out = code_result();
        tracing::debug!(tool = "round_trip_code", refused = ?out.is_error, "answer");
        Ok(out)
    }

    #[tool(
        description = "Refuse whatever is asked. Returns {why, why_not} as a refusal, never a protocol error."
    )]
    async fn refuse(
        &self,
        Parameters(a): Parameters<RefuseArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        tracing::trace!(tool = "refuse", bytes = a.ask.len(), "call");
        tracing::info!(tool = "refuse", "refused");
        Ok(refusal(ALWAYS, "This probe refuses every call to refuse."))
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for Probe {
    fn get_info(&self) -> ServerConfig {
        let mut info = ServerConfig::new(ServerCapabilities::builder().enable_tools().build());
        info.server_info = Implementation::new("pneuma-mcp-probe", env!("CARGO_PKG_VERSION"));
        info.instructions = Some(INSTRUCTIONS.to_string());
        info
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_code_tool_answers_with_the_vectors_tagged_code() {
        let r = code_result();
        assert_ne!(r.is_error, Some(true));
        let v = r.structured_content.expect("structured content");
        let c = vector::code().expect("the vector's code");
        assert_eq!(v["code"], Value::Object(c.tagged));
        assert!(v["code"]["coordinate"].is_string());
    }

    #[test]
    fn a_refusal_is_an_error_result_with_its_code() {
        let r = refusal(ALWAYS, "why");
        assert_eq!(r.is_error, Some(true));
        let v = r.structured_content.expect("structured content");
        assert_eq!(v["why_not"], json!([ALWAYS]));
    }
}
