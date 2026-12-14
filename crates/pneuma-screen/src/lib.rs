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

/// Screen version 2 (contract section 5): screen v1's six classes, with
/// JSON string values decoded, secret names matched without case and inside
/// quotes, indented private-key blocks, and provider keys up to 256 bytes.
pub const VERSION: u32 = 2;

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
const PROVIDER_MAX: usize = 256;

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
const LEFT_PROVIDER_MAX: usize = 512;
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
const fn is_quote(b: u8) -> bool {
    b == b'"' || b == b'\''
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

/// The number of blanks (U+0020 and U+0009) that begin `line`: an
/// indented private-key block's header and footer lines may have them
/// (contract 1.1).
fn blanks(line: &[u8]) -> usize {
    line.iter()
        .take_while(|&&c| c == b' ' || c == b'\t')
        .count()
}

/// The start of the first footer line at or after the line start `start`,
/// past its leading blanks: a line that begins, after any blanks, with
/// `-----END ` and ends with ` PRIVATE KEY-----` (contract 1.1). Other
/// `-----END ` lines are not footers.
fn find_footer_line(b: &[u8], start: usize) -> Option<usize> {
    let mut i = start;
    while i < b.len() {
        let le = line_end(b, i);
        let line = bare_line(&b[i..le]);
        let at = blanks(line);
        if line[at..].starts_with(FOOTER_START) && line.ends_with(KEY_END) {
            return Some(i + at);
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
        let line = bare_line(&b[i..le]);
        let at = blanks(line);
        let header = &line[at..];
        if !header.starts_with(HEADER_START) || !header.ends_with(KEY_END) {
            i = le;
            continue;
        }
        // The hit starts past the blanks, so an indented block keeps them.
        let start = i + at;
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
            // A name matches in any case: `DB_PASSWORD`, `Token`
            // (contract 1.6).
            if b.len() - i >= name.len() && b[i..i + name.len()].eq_ignore_ascii_case(name) {
                name_len = name.len();
                break;
            }
        }
        if name_len == 0 {
            i += 1;
            continue;
        }
        let mut j = i + name_len;
        // The quote that closes a quoted name: `"password": ...`.
        if j < n && is_quote(b[j]) {
            j += 1;
        }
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
        // A quoted value's hit is the value alone, so the quotes around it
        // stay balanced and a JSON part stays JSON.
        let quoted = j < n && is_quote(b[j]);
        if quoted {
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
                start: if quoted { val_start } else { i },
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

/// The length ranges a scan uses: `scan`'s, or the looser ones of
/// `leftovers` (contract 3.2).
#[derive(Clone, Copy)]
enum Ranges {
    Scan,
    Leftovers,
}

/// Every hit of `class` in `b`, before overlaps are resolved.
fn class_hits(b: &[u8], class: Class, ranges: Ranges) -> Vec<Hit> {
    match (class, ranges) {
        (Class::PrivateKey, Ranges::Scan) => scan_private_key(b, false),
        (Class::PrivateKey, Ranges::Leftovers) => scan_private_key(b, true),
        (Class::ProviderKey, Ranges::Scan) => scan_provider_key(b, PROVIDER_MIN, PROVIDER_MAX),
        (Class::ProviderKey, Ranges::Leftovers) => {
            scan_provider_key(b, LEFT_PROVIDER_MIN, LEFT_PROVIDER_MAX)
        }
        (Class::UrlUserinfo, _) => scan_url_userinfo(b),
        (Class::Bearer, Ranges::Scan) => scan_bearer(b, BEARER_MIN, BEARER_MAX),
        (Class::Bearer, Ranges::Leftovers) => scan_bearer(b, LEFT_BEARER_MIN, LEFT_BEARER_MAX),
        (Class::Jwt, Ranges::Scan) => scan_jwt(b, JWT_MIN, usize::MAX),
        (Class::Jwt, Ranges::Leftovers) => scan_jwt(b, LEFT_JWT_MIN, LEFT_JWT_MAX),
        (Class::SecretAssign, Ranges::Scan) => scan_secret_assign(b, SECRET_VALUE_MIN, usize::MAX),
        (Class::SecretAssign, Ranges::Leftovers) => {
            scan_secret_assign(b, LEFT_SECRET_VALUE_MIN, LEFT_SECRET_VALUE_MAX)
        }
    }
}

/// The hits of `classes` in `b`: those in its bytes as they stand, then
/// those in each JSON string's decoded value, mapped back to the bytes that
/// encode them (contract 1.8), with overlaps resolved (contract 1.7).
fn scan_classes(b: &[u8], classes: &[Class], ranges: Ranges) -> Vec<Hit> {
    let mut raw = Vec::new();
    for &c in classes {
        raw.extend(class_hits(b, c, ranges));
    }
    for mut s in json_strings(b) {
        let mut inner = Vec::new();
        for &c in classes {
            inner.extend(class_hits(&s.value, c, ranges));
        }
        for h in choose_hits(inner) {
            raw.push(Hit {
                class: h.class,
                start: s.spans[h.start].0,
                end: s.spans[h.end - 1].1,
            });
        }
        // The decoded value is this crate's own copy of what may be a
        // secret: clear it before it is dropped.
        zeroize::Zeroize::zeroize(&mut s.value);
    }
    choose_hits(raw)
}

// ---------------------------------------------------------------------------
// JSON strings (contract 1.8)

/// A JSON string found in the bytes: its decoded value, and for each byte
/// of the value the range of the bytes that encode it.
struct JsonString {
    value: Vec<u8>,
    spans: Vec<(usize, usize)>,
}

/// The value of the hex digit `c`, if it is one.
const fn hex_digit(c: u8) -> Option<u32> {
    match c {
        b'0'..=b'9' => Some((c - b'0') as u32),
        b'a'..=b'f' => Some((c - b'a') as u32 + 10),
        b'A'..=b'F' => Some((c - b'A') as u32 + 10),
        _ => None,
    }
}

/// The code unit of a `\uXXXX` escape at `at`, if one is there.
fn unit_at(b: &[u8], at: usize) -> Option<u32> {
    let e = b.get(at..at + 6)?;
    if e[0] != b'\\' || e[1] != b'u' {
        return None;
    }
    e[2..]
        .iter()
        .try_fold(0u32, |v, &c| Some(v * 16 + hex_digit(c)?))
}

/// One escape at `at` (a backslash): the bytes it decodes to and its
/// length, or `None` if it is not a JSON escape.
fn escape_at(b: &[u8], at: usize) -> Option<(Vec<u8>, usize)> {
    let simple = match b.get(at + 1)? {
        b'"' => b'"',
        b'\\' => b'\\',
        b'/' => b'/',
        b'b' => 0x08,
        b'f' => 0x0c,
        b'n' => b'\n',
        b'r' => b'\r',
        b't' => b'\t',
        b'u' => {
            let hi = unit_at(b, at)?;
            let (point, len) = match hi {
                0xD800..=0xDBFF => {
                    let lo = unit_at(b, at + 6)?;
                    if !(0xDC00..=0xDFFF).contains(&lo) {
                        return None;
                    }
                    (0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00), 12)
                }
                _ => (hi, 6),
            };
            // A low surrogate alone is no char, so it is refused here.
            let c = char::from_u32(point)?;
            let mut buf = [0u8; 4];
            return Some((c.encode_utf8(&mut buf).as_bytes().to_vec(), len));
        }
        _ => return None,
    };
    Some((alloc::vec![simple], 2))
}

/// Every JSON string in `b`, left to right: a `"`, then bytes other than
/// `"`, `\` and the bytes below U+0020, or JSON escapes, then a `"`. A `"`
/// that does not begin one is passed over, and the search goes on from the
/// byte that ended it, so each byte is read at most twice.
fn json_strings(b: &[u8]) -> Vec<JsonString> {
    let n = b.len();
    let mut out = Vec::new();
    let mut i = 0;
    while i < n {
        if b[i] != b'"' {
            i += 1;
            continue;
        }
        let mut s = JsonString {
            value: Vec::new(),
            spans: Vec::new(),
        };
        let mut j = i + 1;
        let closed = loop {
            if j >= n || b[j] < 0x20 {
                break false;
            }
            match b[j] {
                b'"' => break true,
                b'\\' => match escape_at(b, j) {
                    Some((bytes, len)) => {
                        for c in bytes {
                            s.value.push(c);
                            s.spans.push((j, j + len));
                        }
                        j += len;
                    }
                    None => break false,
                },
                c => {
                    s.value.push(c);
                    s.spans.push((j, j + 1));
                    j += 1;
                }
            }
        };
        if closed {
            if !s.value.is_empty() {
                out.push(s);
            }
            i = j + 1;
        } else {
            zeroize::Zeroize::zeroize(&mut s.value);
            i = j;
        }
    }
    out
}

/// Scan `b` for every non-overlapping hit of the six classes.
pub fn scan(b: &[u8]) -> Vec<Hit> {
    scan_classes(b, Class::ALL, Ranges::Scan)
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
    scan_classes(b, &classes, Ranges::Scan)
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
        let hits = scan_classes(&current, Class::ALL, Ranges::Scan);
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
    let mut counts: BTreeMap<Class, u32> = Class::ALL.iter().map(|&c| (c, 0)).collect();
    for h in scan_classes(b, Class::ALL, Ranges::Leftovers) {
        *counts.entry(h.class).or_insert(0) += 1;
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::{escape_at, hex_digit};

    #[test]
    fn hex_digits_read_in_either_case() {
        let got: Vec<Option<u32>> = b"09afAFg".iter().map(|&c| hex_digit(c)).collect();
        assert_eq!(
            got,
            [
                Some(0),
                Some(9),
                Some(10),
                Some(15),
                Some(10),
                Some(15),
                None
            ]
        );
    }

    #[test]
    fn a_surrogate_pair_decodes_to_its_code_point() {
        // U+1F600, which UTF-8 writes in four bytes.
        assert_eq!(
            escape_at(br"\ud83d\ude00", 0),
            Some((alloc::vec![0xF0, 0x9F, 0x98, 0x80], 12))
        );
        // U+10FFFF, the last code point, and U+10000, the first past the
        // basic plane.
        assert_eq!(
            escape_at(br"\uDBFF\uDFFF", 0),
            Some((alloc::vec![0xF4, 0x8F, 0xBF, 0xBF], 12))
        );
        assert_eq!(
            escape_at(br"\ud800\udc00", 0),
            Some((alloc::vec![0xF0, 0x90, 0x80, 0x80], 12))
        );
        assert_eq!(
            escape_at(br"\u00e9", 0),
            Some(("\u{e9}".as_bytes().to_vec(), 6))
        );
        assert_eq!(escape_at(br"\udc00", 0), None);
    }
}
