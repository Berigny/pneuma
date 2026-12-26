//! Output hygiene: strip UI chrome and known error/rate-limit notices.
//!
//! This is the deterministic, rule-based cleanup step. It removes trailing
//! whitespace, common canned error prefixes, and unsolicited follow-up text.
//! It does not use a model to judge quality.

/// Canned error/rate-limit prefixes the spike refuses to return as text.
const REFUSED_PREFIXES: &[&str] = &[
    "Rate limit exceeded",
    "Too many requests",
    "Service unavailable",
    "We're experiencing high demand",
    "Something went wrong",
    "An error occurred",
    "Unable to load",
];

/// Unsolicited follow-up markers that suggest trailing UI chrome.
const FOLLOW_UP_MARKERS: &[&str] = &[
    "Related searches:",
    "People also ask:",
    "Was this helpful?",
    "Sign in to",
    "Upgrade to",
];

/// Clean captured text before deterministic checks.
pub fn clean(text: &str) -> String {
    let mut out = text.trim().to_string();

    // Refuse canned error messages by returning an empty string. The retry
    // loop will treat this as a check failure and try again.
    for prefix in REFUSED_PREFIXES {
        if out.starts_with(prefix) {
            return String::new();
        }
    }

    // Trim at unsolicited follow-up markers.
    for marker in FOLLOW_UP_MARKERS {
        if let Some(pos) = out.find(marker) {
            out.truncate(pos);
            out = out.trim().to_string();
        }
    }

    // Normalise line endings and collapse runs of spaces.
    out = out.replace("\r\n", "\n").replace('\r', "\n");
    let mut collapsed = String::with_capacity(out.len());
    let mut prev_space = false;
    for ch in out.chars() {
        if ch.is_whitespace() {
            if !prev_space {
                collapsed.push(' ');
            }
            prev_space = true;
        } else {
            collapsed.push(ch);
            prev_space = false;
        }
    }
    collapsed.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canned_error_returns_empty() {
        assert!(clean("Rate limit exceeded. Please try again.").is_empty());
    }

    #[test]
    fn follow_up_is_trimmed() {
        assert_eq!(
            clean("The answer is 42.\n\nRelated searches: more info"),
            "The answer is 42."
        );
    }

    #[test]
    fn whitespace_is_collapsed() {
        assert_eq!(clean("hello\n\n\tworld  !!"), "hello world !!");
    }
}
