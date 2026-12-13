//! The stored parts (contract section 2): the redacted bytes a capture's
//! blob holds, as its declared parts, each with its kind and form, so a
//! reader can build the record's text view and its default place again.

use pneuma_match::Form;
use pneuma_place::PartKind;

use crate::error::CaptureError;

/// One stored part: its kind, its form and its redacted bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredPart {
    /// `text`, `tool-use` or `tool-result`.
    pub kind: PartKind,
    /// Text, or JSON.
    pub form: Form,
    /// The bytes, redacted.
    pub bytes: Vec<u8>,
}

/// The bytes each part opens with: one for its kind, one for its form and
/// four for its length.
pub const PART_HEADER: usize = 6;

fn kind_byte(kind: PartKind) -> Option<u8> {
    match kind {
        PartKind::Text => Some(1),
        PartKind::ToolUse => Some(2),
        PartKind::ToolResult => Some(3),
        PartKind::Attachment => None,
    }
}

fn kind_of(byte: u8) -> Option<PartKind> {
    [PartKind::Text, PartKind::ToolUse, PartKind::ToolResult]
        .into_iter()
        .find(|&k| kind_byte(k) == Some(byte))
}

fn form_byte(form: Form) -> u8 {
    match form {
        Form::Text => 1,
        Form::Json => 2,
    }
}

fn form_of(byte: u8) -> Option<Form> {
    Form::ALL.into_iter().find(|&f| form_byte(f) == byte)
}

/// The body: each part in order, as its kind byte (1 text, 2 tool use,
/// 3 tool result), its form byte (1 text, 2 JSON), its length in four
/// bytes, big-endian, and its bytes. `record` for an attachment, which the
/// thin capture never stores, or a part of 2^32 bytes or more.
pub fn encode_body(parts: &[StoredPart]) -> Result<Vec<u8>, CaptureError> {
    let mut out = Vec::with_capacity(parts.iter().map(|p| PART_HEADER + p.bytes.len()).sum());
    for part in parts {
        let kind = kind_byte(part.kind).ok_or(CaptureError::Record)?;
        let len = u32::try_from(part.bytes.len()).map_err(|_| CaptureError::Record)?;
        out.push(kind);
        out.push(form_byte(part.form));
        out.extend_from_slice(&len.to_be_bytes());
        out.extend_from_slice(&part.bytes);
    }
    Ok(out)
}

/// The parts a body holds; `bad-body` for an unknown kind or form byte, or
/// a part cut short.
pub fn decode_body(body: &[u8]) -> Result<Vec<StoredPart>, CaptureError> {
    let mut out = Vec::new();
    let mut rest = body;
    while let [kind, form, a, b, c, d, after @ ..] = rest {
        let kind = kind_of(*kind).ok_or(CaptureError::BadBody)?;
        let form = form_of(*form).ok_or(CaptureError::BadBody)?;
        let len = usize::try_from(u32::from_be_bytes([*a, *b, *c, *d]))
            .map_err(|_| CaptureError::BadBody)?;
        let bytes = after.get(..len).ok_or(CaptureError::BadBody)?;
        out.push(StoredPart {
            kind,
            form,
            bytes: bytes.to_vec(),
        });
        rest = &after[len..];
    }
    if rest.is_empty() {
        Ok(out)
    } else {
        Err(CaptureError::BadBody)
    }
}
