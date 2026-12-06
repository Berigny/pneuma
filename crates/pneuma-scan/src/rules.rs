//! The rule-set check (foundation 3.3, "Rules"; `docs/contracts/scan.md`,
//! section 13): every rule set the repository ships, a TOML file directly
//! under `rules/`, loads, passes `pneuma_rules::check`, and carries the id
//! `pneuma-rules-<its file's name>/<version>`.
//!
//! Foundation step F3.4 adds the other half of the plan's check: each
//! set's hash equals the one `pneuma-decide` compiles in.

use crate::{finding, Finding};

/// The folder that holds the shipped rule sets.
pub const RULES_DIR: &str = "rules/";

/// The set's name when `path` is a shipped rule set: a `.toml` file
/// directly under `rules/`.
pub fn rule_set_name(path: &str) -> Option<&str> {
    let name = path.strip_prefix(RULES_DIR)?.strip_suffix(".toml")?;
    (!name.is_empty() && !name.contains('/')).then_some(name)
}

/// The rule-set findings of the file at `path`, holding `bytes`: none for
/// a file that is not a shipped set. Each is at line 0, since the checker
/// names parts, not lines: a file that is not UTF-8; each load code of a
/// set that does not load; an id not named for its file; and each finding
/// of the checker, as its lint and part.
pub fn rules(path: &str, bytes: &[u8]) -> Vec<Finding> {
    let Some(name) = rule_set_name(path) else {
        return Vec::new();
    };
    let Ok(text) = std::str::from_utf8(bytes) else {
        return vec![finding(path, 0, "not UTF-8")];
    };
    let rs = match pneuma_rules::parse_toml(text) {
        Ok(rs) => rs,
        Err(e) => {
            return e
                .codes()
                .iter()
                .map(|code| finding(path, 0, &format!("load {code}")))
                .collect();
        }
    };
    let mut out = Vec::new();
    let named = rs
        .id()
        .rsplit_once('/')
        .is_some_and(|(stem, _)| stem.strip_prefix("pneuma-rules-") == Some(name));
    if !named {
        out.push(finding(path, 0, "id not named for its file"));
    }
    for f in pneuma_rules::check(&rs) {
        out.push(finding(path, 0, &f.to_string()));
    }
    out
}
