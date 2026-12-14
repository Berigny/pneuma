//! Refusals: a scenario out of form ([`ScenarioError`], contract section
//! 3) and a run that could not go on ([`RunError`], section 4).

use std::fmt;

/// A scenario out of form: one of [`ScenarioError::CODES`] and where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScenarioError {
    /// The code.
    pub code: &'static str,
    /// Where in the scenario, as a path from `$`, or what was wrong.
    pub at: String,
}

impl ScenarioError {
    /// The codes, in the contract's order.
    pub const CODES: [&'static str; 7] = [
        "bad-format",
        "bad-member",
        "bad-text",
        "bad-decimal",
        "bad-step",
        "later-step",
        "bad-plant",
    ];

    /// A refusal with this code. The code must be one of [`Self::CODES`].
    pub fn new(code: &'static str, at: &str) -> ScenarioError {
        ScenarioError {
            code,
            at: at.to_string(),
        }
    }
}

impl fmt::Display for ScenarioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.at)
    }
}

impl std::error::Error for ScenarioError {}

/// Why a run stopped: the crate that refused, and its code. A message
/// holds codes and paths, never captured text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunError {
    /// Which part refused: `scenario`, `vault`, `capture`, `recall`,
    /// `state`, `verify` or `run`.
    pub part: &'static str,
    /// Its code, or what the runner found.
    pub code: String,
}

impl RunError {
    /// The runner's own refusal.
    pub fn run(code: &str) -> RunError {
        RunError {
            part: "run",
            code: code.to_string(),
        }
    }
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.part, self.code)
    }
}

impl std::error::Error for RunError {}

impl From<ScenarioError> for RunError {
    fn from(e: ScenarioError) -> RunError {
        RunError {
            part: "scenario",
            code: e.to_string(),
        }
    }
}

impl From<pneuma_vault::VaultError> for RunError {
    fn from(e: pneuma_vault::VaultError) -> RunError {
        RunError {
            part: "vault",
            code: e.code().to_string(),
        }
    }
}

impl From<pneuma_capture::CaptureError> for RunError {
    fn from(e: pneuma_capture::CaptureError) -> RunError {
        RunError {
            part: "capture",
            code: e.code().to_string(),
        }
    }
}

impl From<pneuma_recall::RecallError> for RunError {
    fn from(e: pneuma_recall::RecallError) -> RunError {
        RunError {
            part: "recall",
            code: e.code().to_string(),
        }
    }
}

impl From<pneuma_state::Refusal> for RunError {
    fn from(e: pneuma_state::Refusal) -> RunError {
        RunError {
            part: "state",
            code: e.error.code().to_string(),
        }
    }
}

impl From<pneuma_verify::VerifyError> for RunError {
    fn from(e: pneuma_verify::VerifyError) -> RunError {
        RunError {
            part: "verify",
            code: e.to_string(),
        }
    }
}

impl From<pneuma_decide::DecideError> for RunError {
    fn from(e: pneuma_decide::DecideError) -> RunError {
        RunError {
            part: "decide",
            code: e.to_string(),
        }
    }
}

impl From<std::io::Error> for RunError {
    fn from(e: std::io::Error) -> RunError {
        RunError {
            part: "run",
            code: format!("io: {:?}", e.kind()),
        }
    }
}
