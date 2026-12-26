//! Free deterministic checks run on captured text before it is returned.
//!
//! These checks are cheap and exact. They can refuse a response, but they
//! never promote a response to checked evidence. The caller must still run
//! its own governance before writing anything to durable state.

use std::collections::BTreeMap;

/// Name of a check and its result.
pub type CheckResults = BTreeMap<String, CheckResult>;

/// Result of one check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckResult {
    pub pass: bool,
    pub why_not: Vec<String>,
}

impl CheckResult {
    fn pass() -> Self {
        Self {
            pass: true,
            why_not: Vec::new(),
        }
    }

    fn fail(reason: impl Into<String>) -> Self {
        Self {
            pass: false,
            why_not: vec![reason.into()],
        }
    }
}

/// Configuration for the deterministic checks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CheckConfig {
    pub required_terms: Vec<String>,
    pub banned_terms: Vec<String>,
    pub word_cap: Option<u64>,
    pub abstention_phrases: Vec<String>,
    pub require_valid_json: bool,
}

/// Run every configured check on `text`. Returns the map and whether all
/// passed.
pub fn check(text: &str, cfg: &CheckConfig) -> (CheckResults, bool) {
    let mut results = BTreeMap::new();
    let lower = text.to_lowercase();

    results.insert(
        "required_terms".into(),
        if cfg.required_terms.is_empty() {
            CheckResult::pass()
        } else {
            let mut missing = Vec::new();
            for term in &cfg.required_terms {
                if !lower.contains(&term.to_lowercase()) {
                    missing.push(term.clone());
                }
            }
            if missing.is_empty() {
                CheckResult::pass()
            } else {
                CheckResult::fail(format!("missing required terms: {}", missing.join(", ")))
            }
        },
    );

    results.insert("banned_terms".into(), {
        let mut found = Vec::new();
        for term in &cfg.banned_terms {
            if lower.contains(&term.to_lowercase()) {
                found.push(term.clone());
            }
        }
        if found.is_empty() {
            CheckResult::pass()
        } else {
            CheckResult::fail(format!("banned terms found: {}", found.join(", ")))
        }
    });

    results.insert(
        "word_cap".into(),
        if let Some(cap) = cfg.word_cap {
            let words = text.split_whitespace().count() as u64;
            if words <= cap {
                CheckResult::pass()
            } else {
                CheckResult::fail(format!("word count {words} exceeds cap {cap}"))
            }
        } else {
            CheckResult::pass()
        },
    );

    results.insert("abstention_wording".into(), {
        let mut found = Vec::new();
        for phrase in &cfg.abstention_phrases {
            if lower.contains(&phrase.to_lowercase()) {
                found.push(phrase.clone());
            }
        }
        // The check passes if the wording is *absent*. If present, it is a
        // signal, not a failure, but we record it so the caller can decide.
        if found.is_empty() {
            CheckResult::pass()
        } else {
            CheckResult::fail(format!("abstention wording detected: {}", found.join(", ")))
        }
    });

    results.insert(
        "schema_valid".into(),
        if cfg.require_valid_json {
            match serde_json::from_str::<serde_json::Value>(text) {
                Ok(_) => CheckResult::pass(),
                Err(e) => CheckResult::fail(format!("invalid json: {e}")),
            }
        } else {
            CheckResult::pass()
        },
    );

    let all_pass = results.values().all(|r| r.pass);
    (results, all_pass)
}

/// Convert internal check results into the API serialisable form.
pub fn to_api_results(results: &CheckResults) -> crate::api::CheckResults {
    results
        .iter()
        .map(|(k, v)| {
            let why_not = if v.why_not.is_empty() {
                None
            } else {
                Some(v.why_not.clone())
            };
            (
                k.clone(),
                crate::api::CheckResult {
                    pass: v.pass,
                    why_not,
                },
            )
        })
        .collect()
}
