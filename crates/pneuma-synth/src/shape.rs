//! The generated vault's shape (contract section 7.5): its length, session
//! and period statistics, read from a plan or from the vault built from
//! it, and the bounds foundation 3.3's "Synthetic vault shape" sets them,
//! as `tools/ref/generated.py` reads them.

use std::collections::BTreeMap;

use pneuma_capture::decode_body;
use pneuma_profile::{period_of, FactLog, Kind, Seq};
use pneuma_vault::{BlobState, Ledger, Vault};
use serde_json::{Map, Value};

use crate::error::RunError;
use crate::generate::{Plan, LONG, REPLY};

/// The statistics, each a count.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shape {
    /// Sessions.
    pub sessions: u64,
    /// Sessions of one prompt.
    pub single: u64,
    /// Sessions of 2 to 10 prompts.
    pub short: u64,
    /// Sessions of 200 prompts or more.
    pub long: u64,
    /// The most prompts in a session.
    pub longest_session: u64,
    /// Prompts.
    pub prompts: u64,
    /// Replies, empty ones included.
    pub replies: u64,
    /// Empty replies.
    pub empty: u64,
    /// The lengths of the replies that are not empty: the median, the 90th
    /// and 99th centiles and the longest, in bytes.
    pub length_median: u64,
    /// See `length_median`.
    pub length_p90: u64,
    /// See `length_median`.
    pub length_p99: u64,
    /// See `length_median`.
    pub longest_reply: u64,
    /// Replies with a tool use.
    pub tool_turns: u64,
    /// Tool uses.
    pub tool_uses: u64,
    /// Periods holding a reply.
    pub periods: u64,
    /// Replies per period, over each period holding one but the last: the
    /// median and the most.
    pub period_median: u64,
    /// See `period_median`.
    pub period_peak: u64,
}

/// The value at index floor(n * pct / 100) of sorted values, the last at
/// 100; 0 for none.
pub fn quantile(sorted: &[u64], pct: usize) -> u64 {
    let n = sorted.len();
    match n {
        0 => 0,
        _ => sorted[(n * pct / 100).min(n - 1)],
    }
}

/// The statistics from each session's count of prompts, each reply's
/// length (0 when empty), period and count of tool uses, and the count of
/// prompts.
fn summary(sessions: &[u64], replies: &[(u64, i64, u64)], prompts: u64) -> Shape {
    let mut sizes = sessions.to_vec();
    sizes.sort_unstable();
    let mut lengths: Vec<u64> = replies.iter().map(|r| r.0).filter(|n| *n > 0).collect();
    lengths.sort_unstable();
    let mut per: BTreeMap<i64, u64> = BTreeMap::new();
    for r in replies {
        *per.entry(r.1).or_default() += 1;
    }
    // The last period is cut short where the plan ends, so it is left out.
    let mut full: Vec<u64> = per.values().copied().collect();
    full.pop();
    full.sort_unstable();
    let count = |f: &dyn Fn(u64) -> bool| -> u64 { sizes.iter().map(|n| u64::from(f(*n))).sum() };
    Shape {
        sessions: len(&sizes),
        single: count(&|n| n == 1),
        short: count(&|n| (2..=10).contains(&n)),
        long: count(&|n| n >= LONG.0),
        longest_session: sizes.last().copied().unwrap_or(0),
        prompts,
        replies: len(replies),
        empty: replies.iter().map(|r| u64::from(r.0 == 0)).sum(),
        length_median: quantile(&lengths, 50),
        length_p90: quantile(&lengths, 90),
        length_p99: quantile(&lengths, 99),
        longest_reply: lengths.last().copied().unwrap_or(0),
        tool_turns: replies.iter().map(|r| u64::from(r.2 > 0)).sum(),
        tool_uses: replies.iter().map(|r| r.2).sum(),
        periods: len(&per.keys().collect::<Vec<_>>()),
        period_median: quantile(&full, 50),
        period_peak: full.last().copied().unwrap_or(0),
    }
}

fn len<T>(v: &[T]) -> u64 {
    u64::try_from(v.len()).unwrap_or(u64::MAX)
}

impl Shape {
    /// The statistics of a plan, as [`Shape::of_vault`] reads them from
    /// the vault built from it.
    pub fn of_plan(plan: &Plan) -> Shape {
        let sessions: Vec<u64> = plan.sessions.iter().map(|s| len(s)).collect();
        let replies: Vec<(u64, i64, u64)> = plan
            .turns()
            .filter(|t| t.reply)
            .map(|t| (t.length, t.period(), len(&t.tools)))
            .collect();
        summary(&sessions, &replies, plan.turns().map(|_| 1).sum())
    }

    /// The statistics of a vault: its prompts by session, and each turn's
    /// reply length, tool uses and period, read from its blob's stored
    /// parts (the text, then each tool's input and output) and its
    /// `received_at`. A turn whose blob is not live or out of the layout
    /// is `run: shape-unreadable`.
    pub fn of_vault<L: Ledger>(vault: &Vault<L>) -> Result<Shape, RunError> {
        let mut sessions: BTreeMap<String, u64> = BTreeMap::new();
        let mut replies = Vec::new();
        let mut prompts = 0;
        for item in FactLog::upto(vault.facts(), Seq(u64::MAX)) {
            let session = || {
                item.record
                    .data
                    .get("session")
                    .and_then(|d| d.as_text())
                    .map(str::to_string)
                    .ok_or_else(|| RunError::run("shape-unreadable"))
            };
            match item.record.kind {
                Kind::Prompt => {
                    prompts += 1;
                    *sessions.entry(session()?).or_default() += 1;
                }
                Kind::Turn => {
                    let unreadable = || RunError::run("shape-unreadable");
                    let (state, bytes) = vault.open_blob(&item.id)?;
                    let (BlobState::Live, Some(bytes)) = (state, bytes) else {
                        return Err(unreadable());
                    };
                    let parts = decode_body(&bytes).map_err(|_| unreadable())?;
                    let text = parts.first().ok_or_else(unreadable)?;
                    replies.push((
                        len(&text.bytes),
                        period_of(item.received_at).0,
                        len(&parts) / 2,
                    ));
                }
                _ => {}
            }
        }
        let sizes: Vec<u64> = sessions.into_values().collect();
        Ok(summary(&sizes, &replies, prompts))
    }

    /// Each statistic by name, as a decimal string.
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        for (name, v) in self.named() {
            m.insert(name.to_string(), Value::String(v.to_string()));
        }
        Value::Object(m)
    }

    /// Each statistic with its name.
    pub fn named(&self) -> [(&'static str, u64); 17] {
        [
            ("sessions", self.sessions),
            ("single", self.single),
            ("short", self.short),
            ("long", self.long),
            ("longest_session", self.longest_session),
            ("prompts", self.prompts),
            ("replies", self.replies),
            ("empty", self.empty),
            ("length_median", self.length_median),
            ("length_p90", self.length_p90),
            ("length_p99", self.length_p99),
            ("longest_reply", self.longest_reply),
            ("tool_turns", self.tool_turns),
            ("tool_uses", self.tool_uses),
            ("periods", self.periods),
            ("period_median", self.period_median),
            ("period_peak", self.period_peak),
        ]
    }

    fn get(&self, name: &str) -> u64 {
        self.named()
            .iter()
            .find(|(n, _)| *n == name)
            .map_or(0, |(_, v)| *v)
    }

    /// Each bound of [`BOUNDS`] the statistics leave, by its name.
    pub fn problems(&self) -> Vec<&'static str> {
        BOUNDS
            .iter()
            .filter(|b| !b.holds(self))
            .map(|b| b.name)
            .collect()
    }
}

/// One bound of the stated shape: `low <= value <= high`, where the value
/// is the statistic, or with a denominator the statistic times 100 over
/// the denominator's, rounded down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bound {
    /// What foundation 3.3 states.
    pub name: &'static str,
    /// The statistic.
    pub num: &'static str,
    /// The statistic it is a share of, in hundredths.
    pub den: Option<&'static str>,
    /// The least value.
    pub low: u64,
    /// The most.
    pub high: u64,
}

impl Bound {
    /// Whether the statistics keep the bound; a share of a zero
    /// denominator never does.
    pub fn holds(&self, s: &Shape) -> bool {
        let v = match self.den {
            None => Some(s.get(self.num)),
            Some(d) => (s.get(d) > 0).then(|| s.get(self.num) * 100 / s.get(d)),
        };
        v.is_some_and(|v| self.low <= v && v <= self.high)
    }
}

const fn bound(
    name: &'static str,
    num: &'static str,
    den: Option<&'static str>,
    low: u64,
    high: u64,
) -> Bound {
    Bound {
        name,
        num,
        den,
        low,
        high,
    }
}

/// The stated shape, as bounds on the statistics of a vault of at least
/// 50,000 records (contract section 7.5, reading 21).
pub const BOUNDS: [Bound; 11] = [
    bound(
        "about one prompt per reply",
        "prompts",
        Some("replies"),
        100,
        105,
    ),
    bound(
        "sessions mostly of 2 to 10 turns",
        "short",
        Some("sessions"),
        80,
        100,
    ),
    bound(
        "a few sessions of several hundred turns",
        "long",
        None,
        3,
        30,
    ),
    bound(
        "the longest session",
        "longest_session",
        None,
        LONG.0,
        LONG.0 + LONG.1 - 1,
    ),
    bound(
        "reply lengths around a few hundred characters",
        "length_median",
        None,
        200,
        500,
    ),
    bound(
        "a log-normal tail: the 90th centile over the median",
        "length_p90",
        Some("length_median"),
        700,
        1400,
    ),
    bound(
        "a log-normal tail: the 99th centile over the median",
        "length_p99",
        Some("length_median"),
        4000,
        10_000,
    ),
    bound(
        "a tail to about 150,000 characters",
        "longest_reply",
        None,
        100_000,
        REPLY.2,
    ),
    bound("a share of empty replies", "empty", Some("replies"), 1, 6),
    bound("tool turns", "tool_turns", Some("replies"), 10, 30),
    bound(
        "bursty periods: the peak over the median",
        "period_peak",
        Some("period_median"),
        800,
        1300,
    ),
];
