//! Words (contract section 1): Unicode 17.0.0's default word boundaries,
//! UAX #29 with no dictionary, through `unicode-segmentation`, and the
//! segments among them that hold a letter or a digit.

use unicode_segmentation::UnicodeSegmentation;

/// A word: the byte offsets of its first byte and of the byte after its
/// last, into the text it was found in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Word {
    pub start: usize,
    pub end: usize,
}

/// Every word boundary of the text, as byte offsets in increasing order
/// (section 1.2): the start, the end, and each place UAX #29's default
/// rules break between them. An empty text has one boundary, 0.
pub fn word_breaks(text: &str) -> impl Iterator<Item = usize> + '_ {
    std::iter::once(0).chain(
        text.split_word_bound_indices()
            .map(|(start, segment)| start + segment.len()),
    )
}

/// The words of the text, in order (section 1.3): the segments between two
/// neighbouring boundaries that hold a letter (Unicode's Alphabetic
/// property) or a digit (general category N), at Unicode 17.0.0. Each Han
/// character, kanji or hiragana is a word, a run of katakana is one, `3.14`
/// is one, and emoji and punctuation are none.
pub fn words(text: &str) -> impl Iterator<Item = Word> + '_ {
    text.unicode_word_indices().map(|(start, word)| Word {
        start,
        end: start + word.len(),
    })
}
