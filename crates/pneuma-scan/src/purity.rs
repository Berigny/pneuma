//! The purity check (`docs/contracts/scan.md`, section 10): a pure crate's
//! sources name no file, network, process, thread or clock item; its root
//! denies the lints its `clippy.toml` feeds; `cargo tree -e normal` lists
//! none of the crates a pure crate may not pull, as CER's own purity step
//! reads it (CER `.github/workflows/ci.yml:26-40`); and every other
//! crate's root denies the float lint, but those allowed floats.

use crate::lexicon::line_of;
use crate::rust::{float_literals, matching, rust_tokens};
use crate::{finding, DepPolicy, Finding, ScanError};

/// What a pure crate's sources never name: std's file, network, process
/// and thread modules, and its clock types and constant.
pub const IMPURE_NAMES: [&str; 7] = [
    "std::fs",
    "std::net",
    "std::process",
    "std::thread",
    "SystemTime",
    "Instant",
    "UNIX_EPOCH",
];

/// The modules a braced import of `std` may not name.
const MODULES: [&str; 4] = ["fs", "net", "process", "thread"];

/// The float types a pure crate's code never names.
pub const FLOAT_TYPES: [&str; 2] = ["f32", "f64"];

/// What a float literal in a pure crate's code is reported as.
pub const FLOAT_LITERAL: &str = "float literal";

/// The lint every crate's root denies but those the policy lets use
/// floats (foundation 3.2).
pub const FLOAT_LINT: &str = "clippy::float_arithmetic";

/// The lints a pure crate's root denies, so that its `clippy.toml` lists,
/// the float lint and writing to standard error are errors.
pub const PURE_LINTS: [&str; 4] = [
    FLOAT_LINT,
    "clippy::disallowed_methods",
    "clippy::disallowed_types",
    "clippy::print_stderr",
];

/// The similarity crate's adapter: the one part of a pure crate that may
/// read the model's files and use floats (foundation 3.1 and 4.2). As a
/// file, `adapter.rs`, or a folder.
pub const ADAPTER: &str = "crates/pneuma-similar/src/adapter";

fn is_ident(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

/// The byte offsets where `name` occurs in `text` as a whole: no letter,
/// digit or underscore just before or just after it.
fn occurrences(text: &str, name: &str) -> Vec<usize> {
    text.match_indices(name)
        .map(|(at, _)| at)
        .filter(|&at| {
            let before = text[..at].chars().next_back();
            let after = text[at + name.len()..].chars().next();
            !before.is_some_and(is_ident) && !after.is_some_and(is_ident)
        })
        .collect()
}

/// The findings of a pure crate's source file at `path`: each of
/// `IMPURE_NAMES` where it occurs as a whole, and each of std's `fs`,
/// `net`, `process` and `thread` modules inside a braced import of `std`
/// (from `std::{` to the next `;`). Comments and strings count too, as in
/// CER's step: a pure crate's source does not name them at all. In its
/// code, outside comments and strings, each float type it names and each
/// float literal, which clippy's settings cannot see when the type is
/// never written.
pub fn source(path: &str, text: &str) -> Vec<Finding> {
    let mut out = Vec::new();
    for t in rust_tokens(text) {
        if let Some(name) = t.ident(text).filter(|w| FLOAT_TYPES.contains(w)) {
            out.push(finding(path, line_of(text, t.span.start), name));
        }
    }
    for at in float_literals(text) {
        out.push(finding(path, line_of(text, at), FLOAT_LITERAL));
    }
    for name in IMPURE_NAMES {
        for at in occurrences(text, name) {
            out.push(finding(path, line_of(text, at), name));
        }
    }
    for open in occurrences(text, "std") {
        let rest = &text[open + 3..];
        if !rest.starts_with("::{") {
            continue;
        }
        let group = &rest[..rest.find(';').unwrap_or(rest.len())];
        for module in MODULES {
            for at in occurrences(group, module) {
                let line = line_of(text, open + 3 + at);
                out.push(finding(path, line, &format!("std::{module}")));
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

/// The findings of a crate's root at `path`: each of `lints` that no
/// inner `deny` or `forbid` attribute names.
pub fn crate_root(path: &str, text: &str, lints: &[&str]) -> Vec<Finding> {
    let tokens = rust_tokens(text);
    let mut denied = Vec::new();
    for (k, t) in tokens.iter().enumerate() {
        let level = tokens.get(k + 3).and_then(|t| t.ident(text));
        let inner = t.is(text, "#")
            && tokens.get(k + 1).is_some_and(|t| t.is(text, "!"))
            && tokens.get(k + 2).is_some_and(|t| t.is(text, "["))
            && matches!(level, Some("deny" | "forbid"));
        if !inner {
            continue;
        }
        let close = matching(&tokens, text, k + 2);
        let body = &tokens[k + 4..close.max(k + 4)];
        for w in body.windows(4) {
            if w[0].ident(text) == Some("clippy") && w[1].is(text, ":") && w[2].is(text, ":") {
                if let Some(lint) = w[3].ident(text) {
                    denied.push(format!("clippy::{lint}"));
                }
            }
        }
    }
    lints
        .iter()
        .filter(|lint| !denied.iter().any(|d| d == *lint))
        .map(|lint| finding(path, 0, &format!("does not deny {lint}")))
        .collect()
}

/// The findings of `output`, what `cargo tree -p <package> -e normal
/// --prefix none` printed for the pure crate whose manifest is at
/// `manifest`: one per crate of `policy.impure` that a line names, as
/// CER's step greps the lines' first word. Output with no line for the
/// package itself is an error, as CER's step fails on an empty tree.
pub fn tree(
    manifest: &str,
    package: &str,
    output: &str,
    policy: &DepPolicy,
) -> Result<Vec<Finding>, ScanError> {
    let names: Vec<&str> = output
        .lines()
        .filter_map(|line| line.split(' ').next())
        .collect();
    if !names.contains(&package) {
        return Err(ScanError::Cargo { command: "tree" });
    }
    let mut out: Vec<Finding> = names
        .iter()
        .filter(|name| policy.impure.contains(name))
        .map(|name| finding(manifest, 0, &format!("{name} in cargo tree -e normal")))
        .collect();
    out.sort();
    out.dedup();
    Ok(out)
}

/// Whether `path` lies in the similarity crate's adapter.
pub(crate) fn in_adapter(path: &str) -> bool {
    path.strip_prefix(ADAPTER)
        .is_some_and(|rest| rest == ".rs" || rest.starts_with('/'))
}
