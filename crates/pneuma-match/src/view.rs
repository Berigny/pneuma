//! The text view of a record (contract section 4): what term ids and quote
//! spans read, one rule for both.

use crate::json::{pieces, Keep};

/// The rule's name and version, part of the term index's identity
/// (foundation 3.3): a change to anything section 4 says is a new version.
pub const TEXT_VIEW_VERSION: &str = "pneuma-text-view/0";

/// How a record's part was declared at capture (section 4.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Form {
    /// Words written by the person or the model: kept as captured.
    Text,
    /// A tool's input or output declared JSON: its string values.
    Json,
}

impl Form {
    /// The two, in the contract's order.
    pub const ALL: [Form; 2] = [Form::Text, Form::Json];

    /// Its name in the vectors.
    pub fn name(self) -> &'static str {
        match self {
            Form::Text => "text",
            Form::Json => "json",
        }
    }

    /// The form the vectors name so.
    pub fn from_name(name: &str) -> Option<Form> {
        Form::ALL.into_iter().find(|f| f.name() == name)
    }
}

/// A rule of the text view (section 4.4), each a removal seam (foundation
/// 2.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ViewRule {
    /// A JSON part's object keys are structure, not pieces.
    KeysLeftOut,
    /// A JSON part's numbers are structure, not pieces.
    NumbersLeftOut,
    /// A JSON part's `true`, `false` and `null` are structure, not pieces.
    LiteralsLeftOut,
    /// A JSON part's strings are decoded: `\n` is a line feed and `\u00e9`
    /// is U+00E9.
    Unescaped,
    /// Pieces are joined by LF, so no word runs across two.
    LineBetweenPieces,
    /// A part declared JSON that does not parse is one piece of its bytes.
    BytesIfUnparsed,
}

impl ViewRule {
    /// The six, in the contract's order.
    pub const ALL: [ViewRule; 6] = [
        ViewRule::KeysLeftOut,
        ViewRule::NumbersLeftOut,
        ViewRule::LiteralsLeftOut,
        ViewRule::Unescaped,
        ViewRule::LineBetweenPieces,
        ViewRule::BytesIfUnparsed,
    ];

    /// Its name in the vectors and tables.
    pub fn name(self) -> &'static str {
        match self {
            ViewRule::KeysLeftOut => "keys-left-out",
            ViewRule::NumbersLeftOut => "numbers-left-out",
            ViewRule::LiteralsLeftOut => "literals-left-out",
            ViewRule::Unescaped => "unescaped",
            ViewRule::LineBetweenPieces => "line-between-pieces",
            ViewRule::BytesIfUnparsed => "bytes-if-unparsed",
        }
    }
}

/// The text view of a record's parts, in order (section 4): a text part as
/// captured; a JSON part as its string values, decoded, in document order,
/// with keys, numbers, `true`, `false` and `null` left out as structure; a
/// part declared JSON that does not parse as its bytes. Each text part,
/// each string value and each unparsed part is one piece, an empty one
/// included, and the pieces are joined by LF, with none at either end. A
/// JSON part with no string value gives no piece.
pub fn text_view(parts: &[(Form, &str)]) -> String {
    view(parts, None)
}

/// The text view with one rule left out, the removal seam of foundation
/// 2.5.
pub fn text_view_without(parts: &[(Form, &str)], rule: ViewRule) -> String {
    view(parts, Some(rule))
}

fn view(parts: &[(Form, &str)], skip: Option<ViewRule>) -> String {
    let off = |rule: ViewRule| skip == Some(rule);
    let keep = Keep {
        keys: off(ViewRule::KeysLeftOut),
        numbers: off(ViewRule::NumbersLeftOut),
        literals: off(ViewRule::LiteralsLeftOut),
        raw: off(ViewRule::Unescaped),
    };
    let mut all: Vec<String> = Vec::new();
    for &(form, text) in parts {
        match form {
            Form::Text => all.push(text.to_owned()),
            Form::Json => match pieces(text, keep) {
                Some(found) => all.extend(found),
                None if off(ViewRule::BytesIfUnparsed) => {}
                None => all.push(text.to_owned()),
            },
        }
    }
    all.join(if off(ViewRule::LineBetweenPieces) {
        ""
    } else {
        "\n"
    })
}
