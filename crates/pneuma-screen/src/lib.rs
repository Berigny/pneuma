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

const PRIVATE_KEY_HEADERS: &[&[u8]] = &[
    b"-----BEGIN RSA PRIVATE KEY-----",
    b"-----BEGIN DSA PRIVATE KEY-----",
    b"-----BEGIN EC PRIVATE KEY-----",
    b"-----BEGIN OPENSSH PRIVATE KEY-----",
    b"-----BEGIN PRIVATE KEY-----",
];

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
const SECRET_VALUE_MAX: usize = 2048;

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
const LEFT_SECRET_VALUE_MIN: usize = 4;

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
    if end - start < 2 || b[start] != b'$' {
        return false;
    }
    for &c in &b[start + 1..end] {
        if !(c.is_ascii_alphanumeric() || c == b'_') {
            return false;
        }
    }
    true
}

fn is_angle_placeholder(b: &[u8], start: usize, end: usize) -> bool {
    if end - start < 3 || b[start] != b'<' || b[end - 1] != b'>' {
        return false;
    }
    for &c in &b[start + 1..end - 1] {
        if c == b'>' || c == b' ' || !(0x20..=0x7E).contains(&c) {
            return false;
        }
    }
    true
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

fn line_start(b: &[u8], at: usize) -> usize {
    let mut i = at;
    while i > 0 && b[i - 1] != b'\n' && b[i - 1] != b'\r' {
        i -= 1;
    }
    i
}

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

fn find_line_starting_with(b: &[u8], start: usize, prefix: &[u8]) -> Option<usize> {
    let mut i = start;
    let n = b.len();
    while i < n {
        let ls = line_start(b, i);
        if b[ls..].starts_with(prefix) {
            return Some(ls);
        }
        i = line_end(b, ls);
    }
    None
}

// ---------------------------------------------------------------------------
// Scanners

fn scan_private_key(b: &[u8], loose: bool) -> Vec<Hit> {
    let n = b.len();
    let mut hits = Vec::new();
    let mut i = 0;
    while i < n {
        let ls = line_start(b, i);
        let le = line_end(b, ls);
        let line = &b[ls..le];
        let mut matched = None;
        for &header in PRIVATE_KEY_HEADERS {
            if line.starts_with(header) {
                matched = Some(header);
                break;
            }
        }
        let Some(header) = matched else {
            i += 1;
            continue;
        };
        let start = ls;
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
        let after_header = le;
        let footer_prefix: &[u8] = &{
            let mut v = Vec::with_capacity(header.len());
            v.extend_from_slice(b"-----END ");
            v.extend_from_slice(&header[b"-----BEGIN ".len()..]);
            v
        };
        match find_line_starting_with(b, after_header, b"-----END ") {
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
                let footer_line = &b[fp..fle];
                let stripped = footer_line.strip_suffix(b"\r\n").unwrap_or(footer_line);
                let stripped = stripped.strip_suffix(b"\n").unwrap_or(stripped);
                let stripped = stripped.strip_suffix(b"\r").unwrap_or(stripped);
                if !stripped.starts_with(footer_prefix) || !stripped.ends_with(b" PRIVATE KEY-----")
                {
                    // Mismatched footer: refuse this block.
                    i = fle;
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
                let body_start = i + prefix.len();
                if min_len <= total
                    && total <= max_len
                    && !is_placeholder(b, body_start, j)
                    && !is_dummy_word(b, body_start, j)
                {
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
        let Some(at) = find_at(b, userinfo_start) else {
            i += 1;
            continue;
        };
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
        if userinfo.iter().any(|&c| c == b'@' || c == b'/') {
            i += 1;
            continue;
        }
        let password = &userinfo[colon + 1..];
        if password.iter().copied().any(is_url_password_forbidden) {
            i += 1;
            continue;
        }
        let pass_start = userinfo_start + colon + 1;
        if is_placeholder(b, pass_start, userinfo_end) {
            i += 1;
            continue;
        }
        hits.push(Hit {
            class: Class::UrlUserinfo,
            start: i,
            end: at + 1,
        });
        i = at + 1;
    }
    hits
}

fn find_at(b: &[u8], start: usize) -> Option<usize> {
    let at = b.get(start..)?.iter().position(|&c| c == b'@')?;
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
        if min_len <= total && total <= max_len && dot1 > i && dot2 > dot1 && j > dot2 {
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
    let mut out = Vec::new();
    let mut last_end = 0usize;
    for h in raw {
        if h.start >= last_end {
            out.push(h);
            last_end = h.end;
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
            Class::SecretAssign => {
                raw.extend(scan_secret_assign(b, SECRET_VALUE_MIN, SECRET_VALUE_MAX))
            }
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
        for h in hits.iter().rev() {
            let label = format!("[redacted:{}]", h.class.name());
            let label_bytes = label.as_bytes();
            current.splice(h.start..h.end, label_bytes.iter().copied());
            *counts.entry(h.class).or_insert(0) += 1;
        }
        // Clear the working copy of the previous pass's bytes. The caller still
        // holds `b`; this crate only promises to clear its own buffers.
        zeroize::Zeroize::zeroize(&mut b.to_vec());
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
    raw.extend(scan_jwt(b, LEFT_JWT_MIN, usize::MAX));
    raw.extend(scan_secret_assign(
        b,
        LEFT_SECRET_VALUE_MIN,
        SECRET_VALUE_MAX,
    ));
    let mut counts: BTreeMap<Class, u32> = Class::ALL.iter().map(|&c| (c, 0)).collect();
    for h in choose_hits(raw) {
        *counts.entry(h.class).or_insert(0) += 1;
    }
    counts
}
