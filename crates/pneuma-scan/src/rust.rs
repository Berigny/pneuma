//! A lexical reader of Rust source, shared by the declared-name reader,
//! the delete guard and the purity check (`docs/contracts/scan.md`,
//! sections 3.2, 10 and 12): identifiers and single punctuation, with
//! comments, strings, characters, lifetimes and numbers left out.

use std::ops::Range;

#[derive(Clone, Debug)]
pub(crate) struct Token {
    /// Where the token is in the text.
    pub span: Range<usize>,
    /// Whether it is an identifier, rather than punctuation.
    pub ident: bool,
}

impl Token {
    /// The identifier's text, if the token is one.
    pub fn ident<'t>(&self, text: &'t str) -> Option<&'t str> {
        self.ident.then(|| &text[self.span.clone()])
    }

    /// Whether the token is the punctuation `punct`.
    pub fn is(&self, text: &str, punct: &str) -> bool {
        !self.ident && &text[self.span.clone()] == punct
    }

    /// An identifier that is not a keyword that may stand where a name does.
    pub fn is_name(&self, text: &str) -> bool {
        self.ident(text)
            .is_some_and(|w| !matches!(w, "fn" | "mut" | "_" | "unsafe" | "async" | "extern"))
    }
}

/// The tokens of Rust source that the readers need: identifiers and
/// single punctuation, with comments, strings, characters, lifetimes and
/// numbers left out. Every step takes at least one character, so the
/// reader always reaches the end.
pub(crate) fn rust_tokens(text: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if let Some(len) = raw_string(&text[i..]) {
            while chars.next_if(|&(j, _)| j < i + len).is_some() {}
            continue;
        }
        let next = chars.peek().map(|&(_, n)| n);
        match (c, next) {
            ('/', Some('/')) => while chars.next_if(|&(_, c)| c != '\n').is_some() {},
            ('/', Some('*')) => {
                chars.next();
                block_comment(&mut chars);
            }
            ('b', Some('"')) => {
                chars.next();
                string(&mut chars);
            }
            ('"', _) => string(&mut chars),
            ('\'', _) => quote(&mut chars),
            (c, _) if c == '_' || c.is_alphabetic() => {
                let mut end = i + c.len_utf8();
                while let Some((j, c)) = chars.next_if(|&(_, c)| c == '_' || c.is_alphanumeric()) {
                    end = j + c.len_utf8();
                }
                out.push(Token {
                    span: i..end,
                    ident: true,
                });
            }
            (c, _) if c.is_ascii_digit() => {
                while chars
                    .next_if(|&(_, c)| c == '_' || c == '.' || c.is_alphanumeric())
                    .is_some()
                {}
            }
            (c, _) if c.is_whitespace() => {}
            (c, _) => out.push(Token {
                span: i..i + c.len_utf8(),
                ident: false,
            }),
        }
    }
    out
}

type Chars<'a> = std::iter::Peekable<std::str::CharIndices<'a>>;

/// The rest of a block comment after its opening `/*`, nested ones
/// included.
fn block_comment(chars: &mut Chars<'_>) {
    let mut depth = 1u32;
    while let Some((_, c)) = chars.next() {
        match (c, chars.peek().map(|&(_, n)| n)) {
            ('/', Some('*')) => {
                chars.next();
                depth += 1;
            }
            ('*', Some('/')) => {
                chars.next();
                depth -= 1;
                if depth == 0 {
                    return;
                }
            }
            _ => {}
        }
    }
}

/// The rest of a string or byte string after its opening quote.
fn string(chars: &mut Chars<'_>) {
    while let Some((_, c)) = chars.next() {
        match c {
            '\\' => {
                chars.next();
            }
            '"' => return,
            _ => {}
        }
    }
}

/// The rest of a character literal or a lifetime after its quote.
fn quote(chars: &mut Chars<'_>) {
    match chars.next() {
        Some((_, '\\')) => {
            // An escape, then everything to the closing quote.
            chars.next();
            for (_, c) in chars.by_ref() {
                if c == '\'' || c == '\n' {
                    return;
                }
            }
        }
        // A lifetime or a label: the rest of its name.
        Some(_) if chars.next_if(|&(_, c)| c == '\'').is_none() => {
            while chars
                .next_if(|&(_, c)| c == '_' || c.is_alphanumeric())
                .is_some()
            {}
        }
        _ => {}
    }
}

/// The length of the raw string (`r"…"`, `r#"…"#`, `br"…"`) that `rest`
/// starts with, if it starts with one; unclosed, it runs to the end.
fn raw_string(rest: &str) -> Option<usize> {
    let after_r = rest.strip_prefix("br").or_else(|| rest.strip_prefix('r'))?;
    let body = after_r.trim_start_matches('#');
    let hashes = after_r.len() - body.len();
    let body = body.strip_prefix('"')?;
    let close = format!("\"{}", "#".repeat(hashes));
    let opened = rest.len() - body.len();
    Some(
        body.find(&close)
            .map_or(rest.len(), |k| opened + k + close.len()),
    )
}

/// The index of the bracket that closes the one at `open`, or the last
/// token.
pub(crate) fn matching(tokens: &[Token], text: &str, open: usize) -> usize {
    let mut depth = 0i32;
    for (k, t) in tokens.iter().enumerate().skip(open) {
        match t.ident(text).is_none().then(|| &text[t.span.clone()]) {
            Some("{" | "(" | "[") => depth += 1,
            Some("}" | ")" | "]") => {
                depth -= 1;
                if depth == 0 {
                    return k;
                }
            }
            _ => {}
        }
    }
    tokens.len().saturating_sub(1)
}
