//! The model trait and the integer test model (contract section 1).

use core::fmt;
use core::fmt::Write as _;

use sha2::{Digest, Sha256};

/// The fixed label hashed before each word (section 1.3).
pub const LABEL: &[u8] = b"pneuma-similar-test/1";

/// The test model's number of buckets.
pub const BUCKETS: usize = 64;

/// The most words one entry may hold, and the test model's default limit
/// (section 1.5): 2^24, so the products of section 2 fit in 128 bits.
pub const MAX_WORDS: u32 = 1 << 24;

/// What a model gives a text: whole counts, which section 2 compares. The
/// counts add up to at most [`MAX_WORDS`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    counts: Vec<u32>,
}

impl Entry {
    /// An entry of these counts, or `None` when they add up to more than
    /// [`MAX_WORDS`].
    pub fn new(counts: Vec<u32>) -> Option<Entry> {
        let total: u64 = counts.iter().map(|&c| u64::from(c)).sum();
        (total <= u64::from(MAX_WORDS)).then_some(Entry { counts })
    }

    /// The counts, in order.
    pub fn counts(&self) -> &[u32] {
        &self.counts
    }
}

/// A model's version: printable ASCII naming the model, its runtime build
/// and its settings (section 1.4). Two models with one version give one
/// entry to each text.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ModelVersion(String);

impl ModelVersion {
    /// The version `text`, or `None` when it is empty or holds a byte
    /// outside U+0020 to U+007E.
    pub fn new(text: &str) -> Option<ModelVersion> {
        let printable = text.bytes().all(|b| (b' '..=b'~').contains(&b));
        (printable && !text.is_empty()).then(|| ModelVersion(text.to_owned()))
    }

    /// The version text.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The name of the model's folder of indexes (section 5.1): the
    /// lowercase hex SHA-256 of the version text.
    pub fn hash(&self) -> String {
        let mut out = String::with_capacity(64);
        for b in Sha256::digest(self.0.as_bytes()) {
            // Writing to a String cannot fail.
            let _ = write!(out, "{b:02x}");
        }
        out
    }
}

/// Why a model gave no entry (section 1.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ModelError {
    /// The text holds more words than the model's limit.
    TooManyWords,
    /// The model or its runtime cannot run here.
    Unavailable,
}

impl ModelError {
    /// Every error, in the order of the contract's table.
    pub const ALL: &[ModelError] = &[ModelError::TooManyWords, ModelError::Unavailable];

    /// The error's code, as the vectors write it.
    pub fn code(self) -> &'static str {
        match self {
            ModelError::TooManyWords => "too-many-words",
            ModelError::Unavailable => "unavailable",
        }
    }
}

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl std::error::Error for ModelError {}

/// A similarity model (section 1.1).
pub trait SimilarityModel {
    /// The version, which covers the model, its runtime build and its
    /// settings.
    fn version(&self) -> ModelVersion;
    /// The entry of a text, or why the model cannot give one.
    fn vector(&self, text: &str) -> Result<Entry, ModelError>;
}

/// The bucket of a word (section 1.3): SHA-256 of [`LABEL`], a zero byte
/// and the word's UTF-8 bytes, read as a big-endian number, modulo 64,
/// which is the low six bits of its last byte.
pub fn bucket(word: &str) -> usize {
    let digest = Sha256::new()
        .chain_update(LABEL)
        .chain_update([0u8])
        .chain_update(word.as_bytes())
        .finalize();
    usize::from(digest[31] % 64)
}

/// The words the test model counts (section 1.2): those of the compare
/// normalisation of the text, as `pneuma-match` gives them, with no case
/// folded.
pub fn words(text: &str) -> Vec<String> {
    let norm = pneuma_match::normalise(text);
    pneuma_match::words(&norm)
        .map(|w| norm[w.start..w.end].to_owned())
        .collect()
}

/// The integer test model (section 1): the correctness model, which Python
/// reproduces on any machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TestModel {
    max_words: u32,
}

impl TestModel {
    /// The test model with the limit [`MAX_WORDS`].
    pub const fn new() -> TestModel {
        TestModel {
            max_words: MAX_WORDS,
        }
    }

    /// The test model refusing a text of more than `max_words` words, or
    /// `None` when `max_words` is above [`MAX_WORDS`]. The limit is part
    /// of the version.
    pub fn with_max_words(max_words: u32) -> Option<TestModel> {
        (max_words <= MAX_WORDS).then_some(TestModel { max_words })
    }

    /// The model's limit on words.
    pub fn max_words(self) -> u32 {
        self.max_words
    }
}

impl Default for TestModel {
    fn default() -> TestModel {
        TestModel::new()
    }
}

impl SimilarityModel for TestModel {
    fn version(&self) -> ModelVersion {
        let (major, minor, update) = pneuma_match::UNICODE_VERSION;
        ModelVersion(format!(
            "pneuma-similar-test/1 unicode={major}.{minor}.{update} buckets={BUCKETS} max-words={}",
            self.max_words
        ))
    }

    fn vector(&self, text: &str) -> Result<Entry, ModelError> {
        let norm = pneuma_match::normalise(text);
        let mut counts = vec![0u32; BUCKETS];
        let mut seen = 0u32;
        for w in pneuma_match::words(&norm) {
            seen += 1;
            if seen > self.max_words {
                return Err(ModelError::TooManyWords);
            }
            counts[bucket(&norm[w.start..w.end])] += 1;
        }
        // At most max_words, which is at most MAX_WORDS.
        Ok(Entry { counts })
    }
}
