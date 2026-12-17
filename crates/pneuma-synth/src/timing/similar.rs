//! Brute-force similarity (contract section 10.3): seeded entries of 384
//! numbers each, searched by `pneuma-similar`'s brute-force search,
//! independent of the test model, which stays the correctness model.
//!
//! The crate's search compares whole counts exactly (similar contract,
//! section 2); its float form waits for the real model's runtime (Epics 21
//! and 28). So the numbers here are whole counts, each below 2^14, which
//! keeps an entry's sum under the crate's 2^24.

use std::time::Instant;

use pneuma_similar::{
    Entry, Hundredths, ModelError, ModelVersion, SimilarIndex, SimilarityModel, LIMIT,
};
use serde_json::{json, Value};

use super::{line, Args, Measure, Summary};
use crate::runner::micros;
use crate::words::Words;
use crate::RunError;

/// The entries foundation 5.11 searches.
pub const ENTRIES: u64 = 50_000;

/// The numbers in each entry.
pub const DIMS: usize = 384;

/// Each number is below this.
pub const BELOW: u64 = 1 << 14;

/// The first seed of the queries; entry k's seed is k + 1.
pub const QUERY_SEED: u64 = 1 << 40;

/// A model whose entry for a text that is a decimal seed is [`DIMS`]
/// numbers drawn from that seed.
pub struct Seeded;

impl SimilarityModel for Seeded {
    fn version(&self) -> ModelVersion {
        ModelVersion::new("pneuma-time-seeded/384").unwrap_or_else(|| unreachable!())
    }

    fn vector(&self, text: &str) -> Result<Entry, ModelError> {
        let seed = super::decimal(text).ok_or(ModelError::Unavailable)?;
        entry(seed).ok_or(ModelError::Unavailable)
    }
}

/// The entry of a seed: [`DIMS`] numbers, each the next draw's top 32 bits
/// modulo [`BELOW`].
pub fn entry(seed: u64) -> Option<Entry> {
    let mut g = Words::new(seed).ok()?;
    Entry::new(
        (0..DIMS)
            .map(|_| u32::try_from(crate::generate::below(&mut g, BELOW)).unwrap_or(0))
            .collect(),
    )
}

/// The record id of entry k: 64 lowercase hex digits after `sha256:`, as
/// a record's, from k.
pub fn entry_id(k: u64) -> String {
    format!("sha256:{k:064x}")
}

/// The index of `n` entries, k from 1 to n, each under [`entry_id`].
pub fn index(n: u64) -> Result<SimilarIndex, RunError> {
    let mut items = (1..=n).map(|k| (entry_id(k), k.to_string()));
    let (index, skipped) =
        SimilarIndex::build(&Seeded, &mut items).map_err(|e| RunError::run(e.code()))?;
    if !skipped.is_empty() {
        return Err(RunError::run("entry-skipped"));
    }
    Ok(index)
}

/// Similarity: `--runs` queries, each a seeded entry, searched over
/// `--entries` entries with no floor and the crate's limit; each search
/// timed, and the sha256 of every list in order given, which two runs
/// compare.
pub fn measure(a: &Args) -> Result<Value, RunError> {
    let ix = index(a.entries)?;
    let mut samples = Vec::new();
    let mut lists = String::new();
    for q in 0..a.runs {
        let query = entry(QUERY_SEED + q).ok_or_else(|| RunError::run("bad-query"))?;
        let t = Instant::now();
        let hits = ix.search(&query, Hundredths::ZERO, LIMIT);
        samples.push(micros(t.elapsed()));
        for (id, h) in &hits {
            lists.push_str(&format!("{q} {id} {}\n", h.get()));
        }
    }
    Ok(line(
        Measure::Similarity,
        a.entries,
        &Summary::of(samples),
        json!({
            "entries": ix.len().to_string(),
            "dims": DIMS.to_string(),
            "lists_sha256": pneuma_evidence::canon::sha256_hex(lists.as_bytes()),
        }),
    ))
}
