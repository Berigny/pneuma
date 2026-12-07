//! The JSON a part declared JSON is read as (contract section 4.2): RFC
//! 8259's grammar, walked once in document order with a stack, so neither
//! nesting nor size has a limit beyond the input's. The walk owns the
//! structure and reads numbers by their grammar alone, never as values;
//! `serde_json` decodes each string, its escapes and surrogate pairs, and
//! refuses a raw control character in it.

/// What a JSON part's pieces keep beside its string values, which the
/// view's rules decide (section 4.4). The text view keeps none of these.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Keep {
    /// Each object key, before its value.
    pub keys: bool,
    /// Each number, as written.
    pub numbers: bool,
    /// Each `true`, `false` and `null`.
    pub literals: bool,
    /// Each string as written between its quotes, escapes and all, rather
    /// than decoded.
    pub raw: bool,
}

/// A container the walk is inside.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Container {
    Object,
    Array,
}

/// What the walk reads next.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Next {
    /// A value.
    Value,
    /// A value, or the `]` of an empty array.
    ValueOrEnd,
    /// A key.
    Key,
    /// A key, or the `}` of an empty object.
    KeyOrEnd,
    /// A `,` or the end of the container.
    CommaOrEnd,
    /// Nothing but whitespace: the top value is read.
    Done,
}

/// The pieces of a JSON text in document order: its string values, and
/// what `keep` adds. `None` when the text is not one JSON value with only
/// whitespace around it, or a string in it does not decode.
pub(crate) fn pieces(text: &str, keep: Keep) -> Option<Vec<String>> {
    let b = text.as_bytes();
    let mut at = 0;
    let mut stack: Vec<Container> = Vec::new();
    let mut out = Vec::new();
    let mut next = Next::Value;
    // Every pass but the last moves past at least one byte, so a text of n
    // bytes takes at most n + 1 passes: a walk that has not ended by then
    // has stopped moving, and the text is read as not parsing.
    for _ in 0..=b.len() {
        at = after_whitespace(b, at);
        match next {
            Next::Done => return (at == b.len()).then_some(out),
            Next::Value | Next::ValueOrEnd => {
                let c = *b.get(at)?;
                if c == b']' && next == Next::ValueOrEnd {
                    at += 1;
                    stack.pop();
                } else if c == b'{' {
                    at += 1;
                    stack.push(Container::Object);
                    next = Next::KeyOrEnd;
                    continue;
                } else if c == b'[' {
                    at += 1;
                    stack.push(Container::Array);
                    next = Next::ValueOrEnd;
                    continue;
                } else if c == b'"' {
                    let token = string(text, &mut at)?;
                    out.push(decoded(token, keep.raw)?);
                } else if c == b'-' || c.is_ascii_digit() {
                    let token = number(text, &mut at)?;
                    if keep.numbers {
                        out.push(token.to_owned());
                    }
                } else {
                    let token = literal(text, &mut at)?;
                    if keep.literals {
                        out.push(token.to_owned());
                    }
                }
            }
            Next::Key | Next::KeyOrEnd => {
                let c = *b.get(at)?;
                if c == b'}' && next == Next::KeyOrEnd {
                    at += 1;
                    stack.pop();
                } else if c == b'"' {
                    let token = string(text, &mut at)?;
                    let key = decoded(token, keep.raw)?;
                    if keep.keys {
                        out.push(key);
                    }
                    at = after_whitespace(b, at);
                    if b.get(at) != Some(&b':') {
                        return None;
                    }
                    at += 1;
                    next = Next::Value;
                    continue;
                } else {
                    return None;
                }
            }
            Next::CommaOrEnd => {
                let c = *b.get(at)?;
                at += 1;
                match (stack.last(), c) {
                    (Some(Container::Object), b',') => {
                        next = Next::Key;
                        continue;
                    }
                    (Some(Container::Array), b',') => {
                        next = Next::Value;
                        continue;
                    }
                    (Some(Container::Object), b'}') | (Some(Container::Array), b']') => {
                        stack.pop();
                    }
                    _ => return None,
                }
            }
        }
        // A value or a container ended.
        next = if stack.is_empty() {
            Next::Done
        } else {
            Next::CommaOrEnd
        };
    }
    None
}

/// The number of bytes from `at` on, in a run, that `keep` holds for.
fn run(b: &[u8], at: usize, keep: impl Fn(&u8) -> bool) -> usize {
    b.get(at..)
        .map_or(0, |rest| rest.iter().take_while(|c| keep(c)).count())
}

/// The offset after the whitespace at `at`: RFC 8259's four, space, tab,
/// LF and CR, and nothing else, so neither a byte order mark nor a
/// no-break space is whitespace here.
fn after_whitespace(b: &[u8], at: usize) -> usize {
    at + run(b, at, |c| matches!(c, b' ' | b'\t' | b'\n' | b'\r'))
}

/// The string token at `at`, its quotes included, and `at` moved past it:
/// up to the first quote no backslash escapes. A raw control character
/// inside it, U+0000 to U+001F, which RFC 8259 has escaped, is refused when
/// the token is decoded.
fn string<'t>(text: &'t str, at: &mut usize) -> Option<&'t str> {
    let b = text.as_bytes();
    let start = *at;
    let mut escaped = false;
    let inside = b.get(start + 1..)?.iter().position(|&c| {
        let end = c == b'"' && !escaped;
        escaped = c == b'\\' && !escaped;
        end
    })?;
    *at = start + inside + 2;
    // Both ends are ASCII quotes, so the slice lies on character
    // boundaries.
    text.get(start..*at)
}

/// A string token's text: decoded by `serde_json`, which refuses an escape
/// RFC 8259 does not have and a surrogate escape outside a pair, or, for a
/// view without the `unescaped` rule, the bytes between its quotes once it
/// decodes.
fn decoded(token: &str, raw: bool) -> Option<String> {
    let value: String = serde_json::from_str(token).ok()?;
    if raw {
        token.get(1..token.len() - 1).map(str::to_owned)
    } else {
        Some(value)
    }
}

/// The number token at `at` by RFC 8259's grammar, `-? (0 | [1-9][0-9]*)
/// (. [0-9]+)? ([eE] [+-]? [0-9]+)?`, and `at` moved past it. Its value is
/// never read, so any length and any exponent is a number.
fn number<'t>(text: &'t str, at: &mut usize) -> Option<&'t str> {
    let b = text.as_bytes();
    let start = *at;
    let mut i = start;
    if b.get(i) == Some(&b'-') {
        i += 1;
    }
    match *b.get(i)? {
        b'0' => i += 1,
        b'1'..=b'9' => i = digits(b, i),
        _ => return None,
    }
    if b.get(i) == Some(&b'.') {
        i = at_least_one_digit(b, i + 1)?;
    }
    if matches!(b.get(i), Some(b'e' | b'E')) {
        i += 1;
        if matches!(b.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        i = at_least_one_digit(b, i)?;
    }
    *at = i;
    text.get(start..i)
}

/// The offset after the run of ASCII digits at `i`.
fn digits(b: &[u8], i: usize) -> usize {
    i + run(b, i, u8::is_ascii_digit)
}

/// The offset after the run of ASCII digits at `i`, which must hold one.
fn at_least_one_digit(b: &[u8], i: usize) -> Option<usize> {
    let end = digits(b, i);
    (end > i).then_some(end)
}

/// The literal `true`, `false` or `null` at `at`, and `at` moved past it.
fn literal<'t>(text: &'t str, at: &mut usize) -> Option<&'t str> {
    let rest = text.get(*at..)?;
    let word = ["true", "false", "null"]
        .into_iter()
        .find(|w| rest.starts_with(w))?;
    *at += word.len();
    Some(word)
}
