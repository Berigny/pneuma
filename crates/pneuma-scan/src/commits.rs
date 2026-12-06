//! Commit messages, as `git log --format='%H%n%B%x00'` writes them
//! (`docs/contracts/scan.md`, section 6).

use crate::matcher::blank;

/// One commit message: its id, if the record names one, and its text with
/// the attribution trailer blanked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Message {
    pub id: Option<String>,
    pub text: String,
}

/// The messages on standard input. Records are separated by NUL bytes; a
/// record whose first line is a full commit id (40 or 64 lowercase hex
/// digits) names its commit, and its message starts on the next line.
/// Input with no NUL byte is one message.
pub(crate) fn messages(input: &str) -> Vec<Message> {
    input
        .split('\0')
        .map(|r| r.trim_start_matches(['\n', '\r']))
        .filter(|r| !r.trim().is_empty())
        .map(|record| {
            let (first, rest) = record.split_once('\n').unwrap_or((record, ""));
            let is_id = matches!(first.len(), 40 | 64)
                && first
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
            let (id, body) = if is_id {
                (Some(first.to_owned()), rest)
            } else {
                (None, record)
            };
            Message {
                id,
                text: without_trailer(body),
            }
        })
        .collect()
}

/// The tokens of the attribution trailer that AGENTS.md's commits end
/// with: the co-author line and the session link. Only these lines go
/// unread; every other trailer line is read like the body.
pub const ATTRIBUTION: [&str; 2] = ["Co-Authored-By", "Claude-Session"];

/// A git trailer line's token: letters, digits and hyphens, starting with
/// a letter or digit, before a colon, a space and a value that is not
/// blank.
fn trailer_token(line: &str) -> Option<&str> {
    let (token, value) = line.split_once(": ")?;
    let ok = token.starts_with(|c: char| c.is_ascii_alphanumeric())
        && token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        && !value.trim().is_empty();
    ok.then_some(token)
}

/// Whether a trailer line is one of the attribution's, its token compared
/// without case as Git compares tokens.
fn is_attribution(line: &str) -> bool {
    trailer_token(line).is_some_and(|t| ATTRIBUTION.iter().any(|a| a.eq_ignore_ascii_case(t)))
}

/// The message with its attribution blanked. The trailer is the last
/// paragraph, when the message has another before it and every line of the
/// last is a trailer; in it, only the attribution's lines are blanked.
/// Line numbers stay where they were.
fn without_trailer(body: &str) -> String {
    let lines: Vec<&str> = body.split_inclusive('\n').collect();
    let blank_line = |l: &&str| l.trim().is_empty();
    let Some(last) = lines.iter().rposition(|l| !blank_line(l)) else {
        return body.to_owned();
    };
    let start = lines[..=last]
        .iter()
        .rposition(blank_line)
        .map_or(0, |b| b + 1);
    let earlier = lines[..start].iter().any(|l| !blank_line(l));
    let trailer = earlier
        && lines[start..=last]
            .iter()
            .all(|l| trailer_token(l.trim_end()).is_some());
    if !trailer {
        return body.to_owned();
    }
    let mut out = String::with_capacity(body.len());
    for (k, line) in lines.iter().enumerate() {
        if (start..=last).contains(&k) && is_attribution(line.trim_end()) {
            blank(&mut out, line);
        } else {
            out.push_str(line);
        }
    }
    out
}
