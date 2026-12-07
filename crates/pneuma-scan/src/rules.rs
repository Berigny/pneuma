//! The rule-set check (foundation 3.3, "Rules"; `docs/contracts/scan.md`,
//! section 13): every rule set the repository ships, a TOML file directly
//! under `rules/`, loads, passes `pneuma_rules::check`, carries the id
//! `pneuma-rules-<its file's name>/<version>`, and has the hash
//! `pneuma-decide` compiles in beside its name (foundation step F3.4).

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
/// set that does not load; an id not named for its file; each finding of
/// the checker, as its lint and part; and a set whose hash is not the one
/// `pneuma-decide` compiles in beside its name, or that it compiles in
/// under no name.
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
    match pneuma_decide::SHIPPED
        .iter()
        .find(|(set, _, _)| *set == name)
    {
        Some((_, _, hash)) if pneuma_rules::hash(&rs) != *hash => {
            out.push(finding(
                path,
                0,
                "hash not the one pneuma-decide compiles in",
            ));
        }
        Some(_) => {}
        None => out.push(finding(path, 0, "not a set pneuma-decide ships")),
    }
    out
}
