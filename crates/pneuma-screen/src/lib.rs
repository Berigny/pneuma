//! The secret screen of design 6: a local scan for keys, tokens and passwords
//! run on every stream a capture seals before the blob is written. The
//! contract is `docs/contracts/screen.md`; the Python reference is
//! `tools/ref/screen.py`.

// A pure crate (foundation 1.2): integers only, and none of the file system,
// network, process, thread, clock, environment, standard-stream or
// hash-ordered items that this crate's clippy.toml lists; nothing written to
// standard error.
#![deny(
    clippy::float_arithmetic,
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::print_stderr
)]

extern crate alloc;

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

/// Screen version 1.
pub const VERSION: u32 = 1;

/// One of the six secret classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    PrivateKey,
    ProviderKey,
    UrlUserinfo,
    Bearer,
    Jwt,
    SecretAssign,
}

impl Class {
    /// The six classes, in the order of `Pattern::ALL`.
    pub const ALL: &[Class] = &[
        Class::PrivateKey,
        Class::ProviderKey,
        Class::UrlUserinfo,
        Class::Bearer,
        Class::Jwt,
        Class::SecretAssign,
    ];

    /// The kebab-case name used in vectors and redacted labels.
    pub const fn name(self) -> &'static str {
        match self {
            Class::PrivateKey => "private-key",
            Class::ProviderKey => "provider-key",
            Class::UrlUserinfo => "url-userinfo",
            Class::Bearer => "bearer",
            Class::Jwt => "jwt",
            Class::SecretAssign => "secret-assign",
        }
    }
}

/// A pattern that `scan_without` can remove.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    PrivateKey,
    ProviderKey,
    UrlUserinfo,
    Bearer,
    Jwt,
    SecretAssign,
    /// Remove every class; `scan_without` returns an empty list.
    All,
}

impl Pattern {
    /// Every pattern, in the order used by the contract tables.
    pub const ALL: &[Pattern] = &[
        Pattern::PrivateKey,
        Pattern::ProviderKey,
        Pattern::UrlUserinfo,
        Pattern::Bearer,
        Pattern::Jwt,
        Pattern::SecretAssign,
        Pattern::All,
    ];

    /// The class this pattern removes, if it is not `All`.
    pub const fn class(self) -> Option<Class> {
        match self {
            Pattern::PrivateKey => Some(Class::PrivateKey),
            Pattern::ProviderKey => Some(Class::ProviderKey),
            Pattern::UrlUserinfo => Some(Class::UrlUserinfo),
            Pattern::Bearer => Some(Class::Bearer),
            Pattern::Jwt => Some(Class::Jwt),
            Pattern::SecretAssign => Some(Class::SecretAssign),
            Pattern::All => None,
        }
    }

    /// The kebab-case name used in vectors and tables.
    pub const fn name(self) -> &'static str {
        match self {
            Pattern::PrivateKey => "private-key",
            Pattern::ProviderKey => "provider-key",
            Pattern::UrlUserinfo => "url-userinfo",
            Pattern::Bearer => "bearer",
            Pattern::Jwt => "jwt",
            Pattern::SecretAssign => "secret-assign",
            Pattern::All => "all",
        }
    }
}

/// A hit: a class and the byte range it covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    pub class: Class,
    pub start: usize,
    pub end: usize,
}

/// The result of `redact`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Redacted {
    pub bytes: Vec<u8>,
    pub counts: BTreeMap<Class, u32>,
    pub passes: u32,
    pub fixed: bool,
}

// ---------------------------------------------------------------------------
// Constants

// A header line begins with `-----BEGIN ` and ends with ` PRIVATE KEY-----`
// (contract 1.1), so every kind of private key is caught, `ENCRYPTED` too.
const HEADER_START: &[u8] = b"-----BEGIN ";
const FOOTER_START: &[u8] = b"-----END ";
const KEY_END: &[u8] = b" PRIVATE KEY-----";

const PROVIDER_PREFIXES: &[&[u8]] = &[b"sk-", b"sk-proj-"];
const PROVIDER_MIN: usize = 32;
const PROVIDER_MAX: usize = 64;

const URL_SCHEMES: &[&[u8]] = &[
    b"http://",
    b"https://",
    b"ftp://",
    b"ftps://",
    b"ssh://",
    b"git://",
    b"sftp://",
];

const BEARER_LITERALS: &[&[u8]] = &[
    b"Authorization: Bearer ",
    b"Authorization: Basic ",
    b"Bearer ",
    b"Basic ",
];
const BEARER_MIN: usize = 8;
const BEARER_MAX: usize = 1024;

const JWT_MIN: usize = 30;

const SECRET_NAMES: &[&[u8]] = &[b"key", b"token", b"secret", b"password"];
const SECRET_VALUE_MIN: usize = 8;

const DUMMY_WORDS: &[&[u8]] = &[
    b"example",
    b"dummy",
    b"test",
    b"fake",
    b"sample",
    b"placeholder",
    b"redacted",
];

// Leftover (looser) length ranges.
const LEFT_PROVIDER_MIN: usize = 20;
const LEFT_PROVIDER_MAX: usize = 128;
const LEFT_BEARER_MIN: usize = 4;
const LEFT_BEARER_MAX: usize = 2048;
const LEFT_JWT_MIN: usize = 20;
const LEFT_JWT_MAX: usize = 2048;
const LEFT_SECRET_VALUE_MIN: usize = 4;
const LEFT_SECRET_VALUE_MAX: usize = 2048;

// ---------------------------------------------------------------------------
// Character predicates

#[inline]
const fn is_provider_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
}

#[inline]
const fn is_bearer_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'=' | b'_' | b'-')
}

#[inline]
const fn is_jwt_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
}

#[inline]
const fn is_secret_value_char(b: u8) -> bool {
    b.is_ascii_alphanumeric()
        || matches!(
            b,
            b'_' | b'!'
                | b'@'
                | b'#'
                | b'$'
                | b'%'
                | b'^'
                | b'&'
                | b'*'
                | b'+'
                | b'-'
                | b'/'
                | b'='
                | b'.'
                | b'~'
        )
}

#[inline]
const fn is_url_password_forbidden(b: u8) -> bool {
    matches!(
        b,
        b'@' | b'/' | b' ' | b'\t' | b'\n' | b'\r' | b'\x0c' | b'\x0b'
    )
}

// ---------------------------------------------------------------------------
// Placeholders

fn is_shell_variable(b: &[u8], start: usize, end: usize) -> bool {
    match &b[start..end] {
        [b'$', name @ ..] if !name.is_empty() => {
            name.iter().all(|&c| c.is_ascii_alphanumeric() || c == b'_')
        }
        _ => false,
    }
}

fn is_angle_placeholder(b: &[u8], start: usize, end: usize) -> bool {
    match &b[start..end] {
        [b'<', inner @ .., b'>'] if !inner.is_empty() => inner
            .iter()
            .all(|&c| c != b'>' && c != b' ' && (0x20..=0x7E).contains(&c)),
        _ => false,
    }
}

fn is_dummy_word(b: &[u8], start: usize, end: usize) -> bool {
    let slice = &b[start..end];
    DUMMY_WORDS.contains(&slice)
}

fn is_placeholder(b: &[u8], start: usize, end: usize) -> bool {
    is_shell_variable(b, start, end)
        || is_angle_placeholder(b, start, end)
        || is_dummy_word(b, start, end)
}

// ---------------------------------------------------------------------------
// Line helpers

fn line_end(b: &[u8], at: usize) -> usize {
    let n = b.len();
    let mut i = at;
    while i < n && b[i] != b'\n' && b[i] != b'\r' {
        i += 1;
    }
    while i < n && (b[i] == b'\n' || b[i] == b'\r') {
        i += 1;
    }
    i
}

/// A line without the line-ending bytes that `line_end` takes with it.
fn bare_line(line: &[u8]) -> &[u8] {
    let mut e = line.len();
    while e > 0 && matches!(line[e - 1], b'\n' | b'\r') {
        e -= 1;
    }
    &line[..e]
}

/// The start of the first footer line at or after the line start `start`:
/// a line that begins with `-----END ` and ends with ` PRIVATE KEY-----`
/// (contract 1.1). Other `-----END ` lines are not footers.
fn find_footer_line(b: &[u8], start: usize) -> Option<usize> {
    let mut i = start;
    while i < b.len() {
        let le = line_end(b, i);
        let line = bare_line(&b[i..le]);
        if line.starts_with(FOOTER_START) && line.ends_with(KEY_END) {
            return Some(i);
        }
        i = le;
    }
    None
}

// ---------------------------------------------------------------------------
// Scanners

fn scan_private_key(b: &[u8], loose: bool) -> Vec<Hit> {
    let n = b.len();
    let mut hits = Vec::new();
    // `i` is always the start of a line.
    let mut i = 0;
    while i < n {
        let le = line_end(b, i);
        let header = bare_line(&b[i..le]);
        if !header.starts_with(HEADER_START) || !header.ends_with(KEY_END) {
            i = le;
            continue;
        }
        let start = i;
        if loose {
            // In loose mode any private-key header line is a leftover hit.
            hits.push(Hit {
                class: Class::PrivateKey,
                start,
                end: le,
            });
            i = le;
            continue;
        }
        let kind = &header[HEADER_START.len()..];
        match find_footer_line(b, le) {
            None => {
                // No footer: run to the end.
                hits.push(Hit {
                    class: Class::PrivateKey,
                    start,
                    end: n,
                });
                break;
            }
            Some(fp) => {
                let fle = line_end(b, fp);
                let footer = &bare_line(&b[fp..fle])[FOOTER_START.len()..];
                if footer != kind {
                    // Mismatched footer: refuse this block, and go on from
                    // the line after its header, so a header between the
                    // two starts a block of its own.
                    i = le;
                    continue;
                }
                hits.push(Hit {
                    class: Class::PrivateKey,
                    start,
                    end: fle,
                });
                i = fle;
            }
        }
    }
    hits
}

fn scan_provider_key(b: &[u8], min_len: usize, max_len: usize) -> Vec<Hit> {
    let n = b.len();
    let mut hits = Vec::new();
    let mut i = 0;
    while i < n {
        let mut found = false;
        for &prefix in PROVIDER_PREFIXES {
            if b[i..].starts_with(prefix) {
                let mut j = i + prefix.len();
                while j < n && is_provider_char(b[j]) {
                    j += 1;
                }
                let total = j - i;
                // No placeholder fits the body's characters at this length,
                // so none is checked (contract 2.1).
                if min_len <= total && total <= max_len {
                    hits.push(Hit {
                        class: Class::ProviderKey,
                        start: i,
                        end: j,
                    });
                }
                i = j;
                found = true;
                break;
            }
        }
        if !found {
            i += 1;
        }
    }
    hits
}

fn scan_url_userinfo(b: &[u8]) -> Vec<Hit> {
    let n = b.len();
    let mut hits = Vec::new();
    let mut i = 0;
    while i < n {
        let mut scheme_len = 0;
        for &scheme in URL_SCHEMES {
            if b[i..].starts_with(scheme) {
                scheme_len = scheme.len();
                break;
            }
        }
        if scheme_len == 0 {
            i += 1;
            continue;
        }
        let userinfo_start = i + scheme_len;
        // The userinfo ends at the next `@`, and holds no `/`: so the scan
        // stops at whichever comes first, which keeps the whole scan
        // linear. With neither left, no later URL can hit.
        let Some(at) = find_at_or_slash(b, userinfo_start) else {
            break;
        };
        if b[at] == b'/' {
            i += 1;
            continue;
        }
        let userinfo_end = at;
        let userinfo = &b[userinfo_start..userinfo_end];
        let Some(colon) = userinfo.iter().position(|&c| c == b':') else {
            i += 1;
            continue;
        };
        if colon == 0 || colon + 1 == userinfo.len() {
            i += 1;
            continue;
        }
        let pass_start = userinfo_start + colon + 1;
        if b[pass_start..userinfo_end]
            .iter()
            .copied()
            .any(is_url_password_forbidden)
        {
            i += 1;
            continue;
        }
        if is_placeholder(b, pass_start, userinfo_end) {
            i += 1;
            continue;
        }
        hits.push(Hit {
            class: Class::UrlUserinfo,
            start: i,
            end: at + 1,
        });
        // The `@` starts no scheme, so the next search may begin on it.
        i = at;
    }
    hits
}

/// The first `@` or `/` at or after `start`.
fn find_at_or_slash(b: &[u8], start: usize) -> Option<usize> {
    let at = b
        .get(start..)?
        .iter()
        .position(|&c| c == b'@' || c == b'/')?;
    Some(start + at)
}

fn scan_bearer(b: &[u8], min_len: usize, max_len: usize) -> Vec<Hit> {
    let n = b.len();
    let mut hits = Vec::new();
    let mut i = 0;
    while i < n {
        let mut matched = None;
        for &lit in BEARER_LITERALS {
            if b[i..].starts_with(lit) {
                matched = Some(lit);
                break;
            }
        }
        let Some(lit) = matched else {
            i += 1;
            continue;
        };
        let val_start = i + lit.len();
        let mut j = val_start;
        while j < n && is_bearer_char(b[j]) {
            j += 1;
        }
        let val_len = j - val_start;
        if min_len <= val_len && val_len <= max_len && !is_placeholder(b, val_start, j) {
            hits.push(Hit {
                class: Class::Bearer,
                start: i,
                end: j,
            });
        }
        i = j;
    }
    hits
}

fn scan_jwt(b: &[u8], min_len: usize, max_len: usize) -> Vec<Hit> {
    let n = b.len();
    let mut hits = Vec::new();
    let mut i = 0;
    while i < n {
        if !b[i..].starts_with(b"eyJ") {
            i += 1;
            continue;
        }
        let mut j = i + 3;
        while j < n && is_jwt_char(b[j]) {
            j += 1;
        }
        if j >= n || b[j] != b'.' {
            i += 1;
            continue;
        }
        let dot1 = j;
        j += 1;
        while j < n && is_jwt_char(b[j]) {
            j += 1;
        }
        if j >= n || b[j] != b'.' {
            i += 1;
            continue;
        }
        let dot2 = j;
        j += 1;
        while j < n && is_jwt_char(b[j]) {
            j += 1;
        }
        let total = j - i;
        // The second and third parts are non-empty (contract 1.5).
        if min_len <= total && total <= max_len && dot2 > dot1 + 1 && j > dot2 + 1 {
            hits.push(Hit {
                class: Class::Jwt,
                start: i,
                end: j,
            });
        }
        i = j;
    }
    hits
}

fn scan_secret_assign(b: &[u8], min_len: usize, max_len: usize) -> Vec<Hit> {
    let n = b.len();
    let mut hits = Vec::new();
    let mut i = 0;
    while i < n {
        let mut name_len = 0;
        for &name in SECRET_NAMES {
            if b[i..].starts_with(name) {
                name_len = name.len();
                break;
            }
        }
        if name_len == 0 {
            i += 1;
            continue;
        }
        let mut j = i + name_len;
        while j < n && b[j] == b' ' {
            j += 1;
        }
        if j >= n || (b[j] != b'=' && b[j] != b':') {
            i += 1;
            continue;
        }
        j += 1;
        while j < n && b[j] == b' ' {
            j += 1;
        }
        let val_start = j;
        while j < n && is_secret_value_char(b[j]) {
            j += 1;
        }
        let val_len = j - val_start;
        if min_len <= val_len && val_len <= max_len && !is_placeholder(b, val_start, j) {
            hits.push(Hit {
                class: Class::SecretAssign,
                start: i,
                end: j,
            });
        }
        i = j;
    }
    hits
}

// ---------------------------------------------------------------------------
// Public API

fn choose_hits(mut raw: Vec<Hit>) -> Vec<Hit> {
    raw.sort_by(|a, b| {
        let la = a.end - a.start;
        let lb = b.end - b.start;
        la.cmp(&lb).then_with(|| a.start.cmp(&b.start))
    });
    // The chosen hits, start to end. They never overlap, so the chosen hit
    // with the greatest start before `h.end` is the only one that could
    // overlap `h`.
    let mut chosen: BTreeMap<usize, usize> = BTreeMap::new();
    let mut out = Vec::new();
    for h in raw {
        let clear = match chosen.range(..h.end).next_back() {
            Some((_, &end)) => end <= h.start,
            None => true,
        };
        if clear {
            chosen.insert(h.start, h.end);
            out.push(h);
        }
    }
    out
}

fn scan_classes(b: &[u8], classes: &[Class]) -> Vec<Hit> {
    let mut raw = Vec::new();
    for &c in classes {
        match c {
            Class::PrivateKey => raw.extend(scan_private_key(b, false)),
            Class::ProviderKey => raw.extend(scan_provider_key(b, PROVIDER_MIN, PROVIDER_MAX)),
            Class::UrlUserinfo => raw.extend(scan_url_userinfo(b)),
            Class::Bearer => raw.extend(scan_bearer(b, BEARER_MIN, BEARER_MAX)),
            Class::Jwt => raw.extend(scan_jwt(b, JWT_MIN, usize::MAX)),
            Class::SecretAssign => raw.extend(scan_secret_assign(b, SECRET_VALUE_MIN, usize::MAX)),
        }
    }
    choose_hits(raw)
}

/// Scan `b` for every non-overlapping hit of the six classes.
pub fn scan(b: &[u8]) -> Vec<Hit> {
    scan_classes(b, Class::ALL)
}

/// Scan `b` for every class except the one named by `p`.
///
/// `Pattern::All` removes every class and returns an empty list.
pub fn scan_without(b: &[u8], p: Pattern) -> Vec<Hit> {
    // Only `Pattern::All` has no class.
    let Some(omitted) = p.class() else {
        return Vec::new();
    };
    let classes: Vec<Class> = Class::ALL
        .iter()
        .copied()
        .filter(|c| *c != omitted)
        .collect();
    scan_classes(b, &classes)
}

/// The bytes that replace a hit of `class`.
fn label(class: Class) -> String {
    format!("[redacted:{}]", class.name())
}

/// Redact `b` to a fixed point, running at most 3 passes.
pub fn redact(b: &[u8]) -> Redacted {
    let mut current = b.to_vec();
    let mut counts: BTreeMap<Class, u32> = Class::ALL.iter().map(|&c| (c, 0)).collect();
    let mut passes = 0u32;
    let mut fixed = false;
    for _ in 0..3 {
        let hits = scan_classes(&current, Class::ALL);
        if hits.is_empty() {
            fixed = true;
            break;
        }
        passes += 1;
        let mut in_order = hits;
        in_order.sort_by_key(|h| h.start);
        // Sized exactly, so it never grows: a buffer that grew would leave
        // its first allocation, which may hold secrets, uncleared.
        let size = in_order.iter().fold(current.len(), |n, h| {
            n - (h.end - h.start) + label(h.class).len()
        });
        let mut next = Vec::with_capacity(size);
        let mut at = 0;
        for h in &in_order {
            next.extend_from_slice(&current[at..h.start]);
            next.extend_from_slice(label(h.class).as_bytes());
            at = h.end;
            *counts.entry(h.class).or_insert(0) += 1;
        }
        next.extend_from_slice(&current[at..]);
        // This pass's working copy still holds the secrets just replaced.
        // Clear it before it is dropped. The caller still holds `b`; this
        // crate only promises to clear its own buffers.
        zeroize::Zeroize::zeroize(&mut current);
        current = next;
    }
    Redacted {
        bytes: current,
        counts,
        passes,
        fixed,
    }
}

/// Run the six classes with looser length ranges on `b` and return counts.
pub fn leftovers(b: &[u8]) -> BTreeMap<Class, u32> {
    let mut raw = Vec::new();
    raw.extend(scan_private_key(b, true));
    raw.extend(scan_provider_key(b, LEFT_PROVIDER_MIN, LEFT_PROVIDER_MAX));
    raw.extend(scan_url_userinfo(b));
    raw.extend(scan_bearer(b, LEFT_BEARER_MIN, LEFT_BEARER_MAX));
    raw.extend(scan_jwt(b, LEFT_JWT_MIN, LEFT_JWT_MAX));
    raw.extend(scan_secret_assign(
        b,
        LEFT_SECRET_VALUE_MIN,
        LEFT_SECRET_VALUE_MAX,
    ));
    let mut counts: BTreeMap<Class, u32> = Class::ALL.iter().map(|&c| (c, 0)).collect();
    for h in choose_hits(raw) {
        *counts.entry(h.class).or_insert(0) += 1;
    }
    counts
}
