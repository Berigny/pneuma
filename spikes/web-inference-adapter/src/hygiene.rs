//! Clean known provider notices and trailing UI chrome.

const REFUSED_PREFIXES: &[&str] = &[
    "Rate limit exceeded",
    "Too many requests",
    "Service unavailable",
    "We're experiencing high demand",
    "Something went wrong",
    "An error occurred",
    "Unable to load",
];

const FOLLOW_UP_MARKERS: &[&str] = &[
    "Related searches:",
    "People also ask:",
    "Was this helpful?",
    "Sign in to",
    "Upgrade to",
];

fn starts_with_notice(text: &str, notices: &[&str]) -> bool {
    notices.iter().any(|notice| {
        text.as_bytes()
            .get(..notice.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(notice.as_bytes()))
    })
}

/// Trim edges and cut at the first UI marker at the start of a line.
/// Body whitespace and inline text stay byte-for-byte as captured.
pub fn clean(text: &str) -> &str {
    let text = text.trim();
    if starts_with_notice(text, REFUSED_PREFIXES) {
        return "";
    }
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        if starts_with_notice(line.trim_start(), FOLLOW_UP_MARKERS) {
            return text[..offset].trim_end();
        }
        offset += line.len();
    }
    text
}

#[cfg(test)]
mod tests {
    use super::clean;

    #[test]
    fn canned_error_returns_empty() {
        assert!(clean("  rate limit exceeded. Try again.").is_empty());
    }

    #[test]
    fn trailing_chrome_is_cut_at_the_first_marker() {
        assert_eq!(
            clean("The answer is 42.\r\n  People also ask:\nRelated searches: more info"),
            "The answer is 42."
        );
    }

    #[test]
    fn body_whitespace_and_inline_markers_are_preserved() {
        let body = "{\r\n  \"value\": \"a  b\\tRelated searches:\"\r\n}";
        assert_eq!(clean(&format!(" {body}\n")), body);
    }
}
