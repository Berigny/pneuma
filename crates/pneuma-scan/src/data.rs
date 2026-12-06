//! JSON, TOML and CSV read into one tree of values with their places, for
//! the word-to-prime check (`docs/contracts/scan.md`, section 11).

use toml::de::{DeTable, DeValue};

/// A value and the byte offset where it starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Node {
    pub at: usize,
    pub value: Value,
}

/// A value of a data file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Value {
    /// Members in file order.
    Object(Vec<(String, Node)>),
    /// Elements, or a CSV file's rows and a row's cells.
    Array(Vec<Node>),
    /// A string, or a CSV cell.
    Text(String),
    /// An integer: its value when it is at least 0 and fits 64 bits.
    Int(Option<u64>),
    /// A float, a boolean, null or a date.
    Other,
}

/// The deepest nesting the JSON reader follows.
const DEPTH: usize = 256;

/// A JSON document, or the byte offset where it stops being JSON.
pub(crate) fn json(text: &str) -> Result<Node, usize> {
    let mut reader = Json {
        bytes: text.as_bytes(),
        text,
        at: 0,
    };
    let node = reader.value(0)?;
    reader.space();
    if reader.at < text.len() {
        return Err(reader.at);
    }
    Ok(node)
}

struct Json<'t> {
    bytes: &'t [u8],
    text: &'t str,
    at: usize,
}

impl Json<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn space(&mut self) {
        self.at += self.bytes[self.at..]
            .iter()
            .take_while(|b| matches!(b, b' ' | b'\t' | b'\n' | b'\r'))
            .count();
    }

    fn expect(&mut self, b: u8) -> Result<(), usize> {
        if self.peek() == Some(b) {
            self.at += 1;
            Ok(())
        } else {
            Err(self.at)
        }
    }

    fn value(&mut self, depth: usize) -> Result<Node, usize> {
        self.space();
        let at = self.at;
        if depth > DEPTH {
            return Err(at);
        }
        let value = match self.peek() {
            Some(b'{') => self.object(depth)?,
            Some(b'[') => self.array(depth)?,
            Some(b'"') => Value::Text(self.string()?),
            Some(b'-' | b'0'..=b'9') => self.number()?,
            _ => {
                for word in ["true", "false", "null"] {
                    if self.text[at..].starts_with(word) {
                        self.at += word.len();
                        return Ok(Node {
                            at,
                            value: Value::Other,
                        });
                    }
                }
                return Err(at);
            }
        };
        Ok(Node { at, value })
    }

    fn object(&mut self, depth: usize) -> Result<Value, usize> {
        self.at += 1;
        let mut members = Vec::new();
        self.space();
        if self.peek() == Some(b'}') {
            self.at += 1;
            return Ok(Value::Object(members));
        }
        // Each pass takes a byte at least, so this bound and those of the
        // other loops below are never met: they only stop a cursor that
        // does not move.
        for _ in 0..self.bytes.len() {
            self.space();
            if self.peek() != Some(b'"') {
                return Err(self.at);
            }
            let key = self.string()?;
            self.space();
            self.expect(b':')?;
            members.push((key, self.value(depth + 1)?));
            self.space();
            match self.peek() {
                Some(b',') => self.at += 1,
                Some(b'}') => {
                    self.at += 1;
                    return Ok(Value::Object(members));
                }
                _ => return Err(self.at),
            }
        }
        Err(self.at)
    }

    fn array(&mut self, depth: usize) -> Result<Value, usize> {
        self.at += 1;
        let mut items = Vec::new();
        self.space();
        if self.peek() == Some(b']') {
            self.at += 1;
            return Ok(Value::Array(items));
        }
        for _ in 0..self.bytes.len() {
            items.push(self.value(depth + 1)?);
            self.space();
            match self.peek() {
                Some(b',') => self.at += 1,
                Some(b']') => {
                    self.at += 1;
                    return Ok(Value::Array(items));
                }
                _ => return Err(self.at),
            }
        }
        Err(self.at)
    }

    /// Four hex digits after `\u`.
    fn hex4(&mut self) -> Result<u32, usize> {
        let digits = self.text.get(self.at..self.at + 4).ok_or(self.at)?;
        if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(self.at);
        }
        self.at += 4;
        u32::from_str_radix(digits, 16).map_err(|_| self.at)
    }

    fn string(&mut self) -> Result<String, usize> {
        self.at += 1;
        let mut out = String::new();
        for _ in 0..self.bytes.len() {
            let Some(c) = self.text[self.at..].chars().next() else {
                return Err(self.at);
            };
            self.at += c.len_utf8();
            match c {
                '"' => return Ok(out),
                '\\' => {
                    let Some(e) = self.peek() else {
                        return Err(self.at);
                    };
                    self.at += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let high = self.hex4()?;
                            let mut code = high;
                            if (0xD800..0xDC00).contains(&high)
                                && self.text[self.at..].starts_with("\\u")
                            {
                                let back = self.at;
                                self.at += 2;
                                let low = self.hex4()?;
                                if (0xDC00..0xE000).contains(&low) {
                                    code = 0x10000 + ((high - 0xD800) << 10) + (low - 0xDC00);
                                } else {
                                    self.at = back;
                                }
                            }
                            // A lone surrogate reads as U+FFFD.
                            out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                        }
                        _ => return Err(self.at - 1),
                    }
                }
                c if c < ' ' => return Err(self.at - 1),
                c => out.push(c),
            }
        }
        Err(self.at)
    }

    fn number(&mut self) -> Result<Value, usize> {
        let digits = |r: &mut Self| {
            let n = r.bytes[r.at..]
                .iter()
                .take_while(|b| b.is_ascii_digit())
                .count();
            r.at += n;
            n
        };
        let negative = self.peek() == Some(b'-');
        if negative {
            self.at += 1;
        }
        let int_start = self.at;
        let n = digits(self);
        if n == 0 || (n > 1 && self.bytes[int_start] == b'0') {
            return Err(int_start);
        }
        let mut integer = true;
        if self.peek() == Some(b'.') {
            self.at += 1;
            if digits(self) == 0 {
                return Err(self.at);
            }
            integer = false;
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.at += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.at += 1;
            }
            if digits(self) == 0 {
                return Err(self.at);
            }
            integer = false;
        }
        if !integer {
            return Ok(Value::Other);
        }
        let n = self.text[int_start..self.at].parse::<u64>().ok();
        Ok(Value::Int(if negative { None } else { n }))
    }
}

/// A TOML document, or the byte offset of its first error.
pub(crate) fn toml(text: &str) -> Result<Node, usize> {
    let (document, errors) = DeTable::parse_recoverable(text);
    if let Some(e) = errors.first() {
        return Err(e.span().map_or(0, |s| s.start));
    }
    Ok(table(document.get_ref(), 0))
}

fn table(t: &DeTable<'_>, at: usize) -> Node {
    let members = t
        .iter()
        .map(|(key, value)| (key.get_ref().to_string(), toml_value(value)))
        .collect();
    Node {
        at,
        value: Value::Object(members),
    }
}

fn toml_value(value: &toml::Spanned<DeValue<'_>>) -> Node {
    let at = value.span().start;
    let value = match value.get_ref() {
        DeValue::String(s) => Value::Text(s.to_string()),
        DeValue::Integer(i) => Value::Int(u64::from_str_radix(i.as_str(), i.radix()).ok()),
        DeValue::Array(items) => Value::Array(items.iter().map(toml_value).collect()),
        DeValue::Table(t) => return table(t, at),
        _ => Value::Other,
    };
    Node { at, value }
}

/// A CSV file: an array of rows, each an array of its cells as text. Cells
/// are split at commas; a cell in double quotes may hold commas, line
/// breaks and doubled quotes; an unclosed quote runs to the end. A line
/// break is LF or CRLF. Every node is placed at the file's start: only the
/// file itself can be a table, since a row holds text alone, and an empty
/// line is a row of one empty cell, which pairs nothing.
pub(crate) fn csv(text: &str) -> Node {
    let node = |value| Node { at: 0, value };
    let mut rows = Vec::new();
    let mut row: Vec<Node> = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match (quoted, c) {
            (true, '"') if chars.next_if_eq(&'"').is_some() => cell.push('"'),
            (true, '"') => quoted = false,
            (true, c) => cell.push(c),
            (false, '"') if cell.is_empty() => quoted = true,
            (false, ',') => row.push(node(Value::Text(std::mem::take(&mut cell)))),
            (false, '\r') if chars.peek() == Some(&'\n') => {}
            (false, '\n') => {
                row.push(node(Value::Text(std::mem::take(&mut cell))));
                rows.push(node(Value::Array(std::mem::take(&mut row))));
            }
            (false, c) => cell.push(c),
        }
    }
    row.push(node(Value::Text(cell)));
    rows.push(node(Value::Array(row)));
    node(Value::Array(rows))
}
