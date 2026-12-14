//! Seeded pseudo-words (contract section 2): xorshift64* over a fixed
//! table of 32 syllables, stated so `tools/ref/synth.py` gives the same
//! words from the same seed.

use crate::error::ScenarioError;

/// The syllable table's name.
pub const TABLE: &str = "pneuma-syllables/0";

/// Eight consonants, none a hex digit, so no pseudo-word is all hex.
pub const CONSONANTS: &str = "gklmnrvz";

/// Four vowels.
pub const VOWELS: &str = "aiou";

/// xorshift64*'s output multiplier.
pub const MULTIPLIER: u64 = 0x2545_F491_4F6C_DD1D;

/// The fewest syllables a word has; it has up to two more.
pub const MIN_SYLLABLES: u64 = 2;

/// How many syllable counts a word can have.
pub const MORE_SYLLABLES: u64 = 3;

/// The 32 syllables, each a consonant then a vowel, consonant by
/// consonant: `ga gi go gu ka ... zu`.
pub fn syllables() -> Vec<String> {
    CONSONANTS
        .chars()
        .flat_map(|c| VOWELS.chars().map(move |v| format!("{c}{v}")))
        .collect()
}

/// xorshift64* (Vigna 2016): a state that is never 0, stepped by
/// `x ^= x >> 12; x ^= x << 25; x ^= x >> 27`, each output the state times
/// [`MULTIPLIER`], both mod 2^64.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words {
    x: u64,
    table: Vec<String>,
}

impl Words {
    /// A generator whose first state is `seed`; `bad-decimal` for 0.
    pub fn new(seed: u64) -> Result<Words, ScenarioError> {
        if seed == 0 {
            return Err(ScenarioError::new("bad-decimal", "a seed is 1 to 2^64 - 1"));
        }
        Ok(Words {
            x: seed,
            table: syllables(),
        })
    }

    /// The next output.
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.x;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.x = x;
        x.wrapping_mul(MULTIPLIER)
    }

    /// One pseudo-word: `2 + (the next output's top 32 bits mod 3)`
    /// syllables, each the syllable at the next output's top five bits.
    pub fn word(&mut self) -> String {
        let n = MIN_SYLLABLES + (self.next_u64() >> 32) % MORE_SYLLABLES;
        let mut out = String::new();
        for _ in 0..n {
            let at = usize::try_from(self.next_u64() >> 59).unwrap_or(0);
            out.push_str(&self.table[at]);
        }
        out
    }
}

/// `count` pseudo-words from `seed`, one space apart.
pub fn words(seed: u64, count: u64) -> Result<String, ScenarioError> {
    let mut w = Words::new(seed)?;
    Ok((0..count).map(|_| w.word()).collect::<Vec<_>>().join(" "))
}
