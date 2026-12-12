//! Index folders and the `current` pointer, as names (contract section 5.1).
//! The adapter does the reading and writing; this part only reads and
//! writes the names.

use crate::error::SimilarError;

/// One index folder: `<model hash>/<generation>` under the similarity
/// folder.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Folder {
    model: String,
    generation: u32,
}

/// Whether `name` is a model hash: 64 lowercase hex digits.
fn is_model_hash(name: &str) -> bool {
    name.len() == 64 && name.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// A generation as a folder names it: a decimal from 1, with no leading
/// zero, that fits in 32 bits.
fn generation(name: &str) -> Option<u32> {
    let digits = name.bytes().all(|b| b.is_ascii_digit());
    if !digits || name.starts_with('0') {
        return None;
    }
    name.parse().ok()
}

impl Folder {
    /// The folder of generation `generation` of the model whose hash is
    /// `model`, or `None` when either is not in its form.
    pub fn new(model: &str, generation: u32) -> Option<Folder> {
        (is_model_hash(model) && generation != 0).then(|| Folder {
            model: model.to_owned(),
            generation,
        })
    }

    /// The model hash.
    pub fn model(&self) -> &str {
        &self.model
    }

    /// The generation, from 1.
    pub fn generation(&self) -> u32 {
        self.generation
    }

    /// The folder's path under the similarity folder, `/` between its
    /// two names.
    pub fn path(&self) -> String {
        format!("{}/{}", self.model, self.generation)
    }

    /// The bytes of a `current` pointer naming this folder: its path and
    /// LF.
    pub fn pointer_bytes(&self) -> Vec<u8> {
        format!("{}\n", self.path()).into_bytes()
    }

    /// The folder a `current` pointer names, refusing anything but the
    /// bytes [`Folder::pointer_bytes`] writes.
    pub fn parse_pointer(bytes: &[u8]) -> Result<Folder, SimilarError> {
        let text = core::str::from_utf8(bytes).map_err(|_| SimilarError::BadPointer)?;
        let line = text.strip_suffix('\n').ok_or(SimilarError::BadPointer)?;
        let (model, number) = line.split_once('/').ok_or(SimilarError::BadPointer)?;
        let number = generation(number).ok_or(SimilarError::BadPointer)?;
        Folder::new(model, number).ok_or(SimilarError::BadPointer)
    }
}

/// The generation a new build takes in a model folder holding `names`:
/// one more than the largest generation among them, 1 when there is none,
/// and `None` when the largest is already `u32::MAX`. Names that are not
/// generations are passed over.
pub fn next_generation<'n>(names: impl IntoIterator<Item = &'n str>) -> Option<u32> {
    let largest = names.into_iter().filter_map(generation).max().unwrap_or(0);
    largest.checked_add(1)
}
