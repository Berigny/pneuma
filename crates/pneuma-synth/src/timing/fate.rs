//! Gate A's reading 54 (`docs/contracts/reason.md`; `docs/decisions.md`,
//! "Gate A", third recheck), kept beside the measures (contract section
//! 9.4): the shipped sets run over facts that put many candidates under
//! one key, where the fate step's comparisons grow with their square. No
//! limit of foundation 5.11 names them; each run's time is reported.
//!
//! - `two-candidates`: the place set over `most` records, each with a
//!   default place and one model claim, two candidates under one
//!   functional conflict's key per record.
//! - `heads`: the place set over one record with n model claims at
//!   distinct addresses, none replaced or ranked, which leaves the record
//!   undecided with n heads; n is `most` / 8, / 4, / 2 and `most`.
//! - `supersessions`: the standing set over one target with n standing
//!   supersessions, each maker established; n is `most`, twice and four
//!   times it.
//! - `supersessions-and-contradictions`: the standing set over one Thin
//!   target with `most` standing supersessions and `most` standing
//!   contradictions.

use std::time::Instant;

use pneuma_rules::{run, Atom, Compiled};
use serde_json::{json, Value};

use super::{line, Args, Measure, Summary};
use crate::runner::micros;
use crate::RunError;

/// The largest count reading 54 names: 8,000 heads, claims or makers.
pub const MOST: u64 = 8_000;

/// A record id from a number and a tag byte, so that the ids of each role
/// differ.
pub fn record(tag: u8, k: u64) -> String {
    format!("sha256:{tag:02x}{k:062x}")
}

/// The k-th category address, k from 0: `b1` to `b26`, then `b1-s1` to
/// `b26-s26`, then the two-step ones, in that order.
pub fn address(k: u64) -> String {
    let (b, rest) = (k % 26 + 1, k / 26);
    if rest == 0 {
        return format!("b{b}");
    }
    let (s, rest) = ((rest - 1) % 26 + 1, (rest - 1) / 26);
    if rest == 0 {
        return format!("b{b}-s{s}");
    }
    format!("b{b}-s{s}-s{}", (rest - 1) % 26 + 1)
}

fn atom(parts: &[&str]) -> Atom {
    Atom::new(parts.iter().copied())
}

/// One case's run: its name, n, the facts given, the time of the run
/// alone, and how many atoms were held and how many keys undecided.
fn case(c: &Compiled, name: &str, n: u64, atoms: Vec<Atom>) -> Result<(Value, u64), RunError> {
    let mut facts = c.facts();
    let given = atoms.len();
    for a in atoms {
        facts
            .insert(a)
            .map_err(|e| RunError::run(&format!("fact: {}", e.code())))?;
    }
    let t = Instant::now();
    let r = run(&facts).map_err(|e| RunError::run(&format!("run: {e}")))?;
    let us = micros(t.elapsed());
    Ok((
        json!({
            "case": name,
            "n": n.to_string(),
            "facts": given.to_string(),
            "run_us": us.to_string(),
            "held": r.held().len().to_string(),
            "undecided": r.undecided().len().to_string(),
        }),
        us,
    ))
}

/// The place set's facts for `n` records, each with a default place `b1`
/// and one model claim of `b2`.
pub fn two_candidates(n: u64) -> Vec<Atom> {
    let mut out = Vec::new();
    for k in 0..n {
        let r = record(0x0a, k);
        out.push(atom(&["default_place", &r, "b1"]));
        out.push(atom(&["model_claim", &r, &record(0xc1, k), "b2"]));
    }
    out
}

/// The place set's facts for one record with `n` model claims, each at an
/// address of its own.
pub fn heads(n: u64) -> Vec<Atom> {
    let r = record(0x0a, 0);
    (0..n)
        .map(|k| atom(&["model_claim", &r, &record(0xc1, k), &address(k)]))
        .collect()
}

/// The standing set's facts for one target with `n` supersessions and `m`
/// contradictions, each by a maker of its own that is established; the
/// target is Thin when `m` is not 0.
pub fn standing(n: u64, m: u64) -> Vec<Atom> {
    let t = record(0x7a, 0);
    let mut out = Vec::new();
    for k in 0..n {
        let s = record(0x5e, k);
        out.push(atom(&["supersedes", &s, &t]));
        out.push(atom(&["maker_established", &s]));
    }
    for k in 0..m {
        let s = record(0xc0, k);
        out.push(atom(&["contradicts", &s, &t]));
        out.push(atom(&["maker_established", &s]));
    }
    if m > 0 {
        out.push(atom(&["thin", &t]));
    }
    out
}

/// The four cases at `--most`, each run once and reported.
pub fn measure(a: &Args) -> Result<Value, RunError> {
    let shipped = pneuma_decide::shipped()?;
    let (place, stand) = (&shipped.place, &shipped.standing);
    let most = a.most;
    let mut cases = Vec::new();
    let mut times = Vec::new();
    let mut push = |r: (Value, u64)| {
        cases.push(r.0);
        times.push(r.1);
    };
    push(case(place, "two-candidates", most, two_candidates(most))?);
    for n in [most / 8, most / 4, most / 2, most] {
        push(case(place, "heads", n, heads(n))?);
    }
    for n in [most, 2 * most, 4 * most] {
        push(case(stand, "supersessions", n, standing(n, 0))?);
    }
    push(case(
        stand,
        "supersessions-and-contradictions",
        most,
        standing(most, most),
    )?);
    Ok(line(
        Measure::Fate,
        most,
        &Summary::of(times),
        json!({ "cases": cases }),
    ))
}
