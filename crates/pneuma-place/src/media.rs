//! Declared parts and media types (contract sections 1.1 and 1.2).

/// The kind of a part a record's capture declares (section 1.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PartKind {
    /// Words the person or the model wrote.
    Text,
    /// A tool call the model made.
    ToolUse,
    /// What a tool returned, test output among it.
    ToolResult,
    /// A file the turn carries, read by its declared media type.
    Attachment,
}

impl PartKind {
    /// The four, in the order of the contract's table.
    pub const ALL: [PartKind; 4] = [
        PartKind::Text,
        PartKind::ToolUse,
        PartKind::ToolResult,
        PartKind::Attachment,
    ];

    /// The kind's name, as the vectors and the type list write it.
    pub fn name(self) -> &'static str {
        match self {
            PartKind::Text => "text",
            PartKind::ToolUse => "tool-use",
            PartKind::ToolResult => "tool-result",
            PartKind::Attachment => "attachment",
        }
    }

    /// The kind with this name.
    pub fn from_name(name: &str) -> Option<PartKind> {
        PartKind::ALL.into_iter().find(|k| k.name() == name)
    }
}

/// One declared part: its kind, and the media type it declares, if any.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Part {
    pub kind: PartKind,
    pub media_type: Option<String>,
}

/// A declared media type's type and subtype, in lowercase (section 1.2).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MediaType {
    type_name: String,
    subtype: String,
}

impl MediaType {
    /// Reads a declared media type: the text before the first `;`, less
    /// trailing spaces and tabs, must be exactly a type, `/` and a subtype,
    /// each RFC 6838's restricted name. Both are kept in ASCII lowercase.
    /// `None` for anything else (reading 5).
    pub fn parse(text: &str) -> Option<MediaType> {
        let head = text.split(';').next().unwrap_or_default();
        let head = head.trim_end_matches([' ', '\t']);
        let (type_name, subtype) = head.split_once('/')?;
        if !is_name(type_name) || !is_name(subtype) {
            return None;
        }
        Some(MediaType {
            type_name: type_name.to_ascii_lowercase(),
            subtype: subtype.to_ascii_lowercase(),
        })
    }

    /// The type, such as `image`.
    pub fn type_name(&self) -> &str {
        &self.type_name
    }

    /// The subtype, such as `png`.
    pub fn subtype(&self) -> &str {
        &self.subtype
    }
}

/// RFC 6838's restricted name: a letter or digit, then up to 126 letters,
/// digits or `!#$&^_.+-`, in any case. A second `/` fails here too.
pub(crate) fn is_name(text: &str) -> bool {
    let bytes = text.as_bytes();
    match bytes.split_first() {
        Some((first, rest)) => {
            bytes.len() <= 127
                && first.is_ascii_alphanumeric()
                && rest
                    .iter()
                    .all(|b| b.is_ascii_alphanumeric() || b"!#$&^_.+-".contains(b))
        }
        None => false,
    }
}

/// A type list's restricted name: as [`is_name`], in lowercase only.
pub(crate) fn is_entry_name(text: &str) -> bool {
    is_name(text) && !text.bytes().any(|b| b.is_ascii_uppercase())
}
