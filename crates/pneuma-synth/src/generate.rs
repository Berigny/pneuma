//! The generated vault's plan, `pneuma-generated/0` (contract section 7):
//! from one seed and a count of records, the sessions, turns, texts and
//! batch times a vault is built from, with the shape of foundation 3.3's
//! "Synthetic vault shape". Every draw is integer arithmetic on one
//! xorshift64* generator, [`Words`], in the order `tools/ref/generated.py`
//! makes them, so the reference gives the same plan.

use evidence_log::clock::format_millis;
use pneuma_capture::{
    Client, HookEvent, Label, Origin, Prior, SessionRef, ToolKind, ToolPart, ToolUse, Turn,
};
use pneuma_match::Form;
use pneuma_profile::{Timestamp, PERIOD_SECS};
use serde_json::{json, Value};

use crate::error::ScenarioError;
use crate::scenario::FORMAT;
use crate::words::Words;

/// The plan's name.
pub const GENERATED: &str = "pneuma-generated/0";

/// The seed of foundation 5.11's vault.
pub const SEED: u64 = 193;

/// The records of foundation 5.11's vault.
pub const RECORDS: u64 = 50_000;

/// The records of the vault each push builds twice (foundation 5.11).
pub const CHECK_RECORDS: u64 = 2_000;

/// The first period a plan's turns fall in.
pub const FIRST_PERIOD: i64 = 4900;

/// A period's length in milliseconds.
pub const PERIOD_MS: i64 = PERIOD_SECS * 1000;

/// The exponent's fraction bits (section 7.2).
pub const FRACTION: u32 = 16;

const ONE: u128 = 1 << 32;

/// A session draw's range: 0 a long session, below [`SINGLE_BELOW`] a
/// single turn, else a short one (section 7.3).
pub const SESSION_DRAW: u64 = 128;
/// A long session's fewest turns, and the span of its count.
pub const LONG: (u64, u64) = (200, 400);
/// Session draws from 1 to here, less one, give a single turn.
pub const SINGLE_BELOW: u64 = 9;
/// A short session's fewest turns, and the span of its count.
pub const SHORT: (u64, u64) = (2, 9);
/// One session in this many ends with a prompt and no reply.
pub const TRAILING: u64 = 8;
/// A prompt's fewest words, and the span of its count.
pub const PROMPT: (u64, u64) = (3, 38);
/// One reply in this many is empty.
pub const EMPTY: u64 = 32;
/// A reply's median length in bytes, sigma / ln 2 in sixteenths, and the
/// cap.
pub const REPLY: (u64, i64, u64) = (300, 42, 150_000);
/// One reply in this many has no display copy.
pub const DISPLAY: u64 = 8;
/// One reply in this many uses tools.
pub const TOOL: u64 = 5;
/// A tool turn uses 1 to this many tools.
pub const TOOLS_SPAN: u64 = 3;
/// The tool kinds, by draw: listed in the evidence set and no taint source.
pub const TOOL_KINDS: [&str; 3] = ["shell", "file-read", "file-edit"];

/// [`TOOL_KINDS`] as capture's kinds, in the same order.
const KINDS: [ToolKind; 3] = [ToolKind::Shell, ToolKind::FileRead, ToolKind::FileEdit];
/// Each kind's input member.
pub const TOOL_FIELDS: [&str; 3] = ["command", "path", "content"];
/// A tool input's fewest words, and the span of its count.
pub const INPUT: (u64, u64) = (2, 12);
/// A tool output's fewest words, and the span of its count.
pub const OUTPUT: (u64, u64) = (1, 60);
/// A calm period's median count of turn slots.
pub const PERIOD_BASE: u64 = 40;
/// One period in this many is a burst.
pub const BURST: u64 = 20;
/// A burst's count, in hundredths of the base, and its span.
pub const BURST_PCT: (u64, u64) = (750, 301);
/// A calm period's count, in hundredths of the base, and its span.
pub const CALM_PCT: (u64, u64) = (50, 101);

/// The generated vault's client.
pub const CLIENT: &str = "claude-code";
/// The generated vault's project scope key.
pub const SCOPE: &str = "9e4e4a7ed9e4e4a7ed9e4e4a7ed90000";
/// The caller session that asks the fixed queries.
pub const CALLER: &str = "ca11e4ca11e4ca11e4ca11e4ca11e401";

/// The next output's top 32 bits mod `n`.
pub fn below(g: &mut Words, n: u64) -> u64 {
    (g.next_u64() >> 32) % n
}

/// A text's seed: the next output with its low bit set, so never 0.
pub fn seed_of(g: &mut Words) -> u64 {
    g.next_u64() | 1
}

/// The Q32 roots 2^(2^-j) for j from 1 to 16, each the integer square
/// root of the last shifted up 32 bits, from 2.
pub fn roots() -> [u128; FRACTION as usize] {
    let mut out = [0; FRACTION as usize];
    let mut c = 2 * ONE;
    for r in &mut out {
        c = (c << 32).isqrt();
        *r = c;
    }
    out
}

/// `m` times 2^(e / 2^16), rounded down, in integers: the whole part of
/// the exponent shifts, and each set bit j of its 16 fraction bits, from
/// the top, multiplies by the root 2^(2^-j), rounded down.
pub fn pow2(e: i64, m: u64) -> u64 {
    let roots = roots();
    let n = e >> FRACTION;
    let mut r = ONE;
    // The bits below FRACTION are the fraction's, in two's complement.
    for (j, root) in roots.iter().enumerate() {
        if e & (1 << (FRACTION as usize - 1 - j)) != 0 {
            r = (r * root) >> 32;
        }
    }
    let v = u128::from(m) * r;
    let v = if n >= 0 {
        v << n.unsigned_abs()
    } else {
        v >> n.unsigned_abs()
    };
    u64::try_from(v >> 32).unwrap_or(u64::MAX)
}

/// One log-normal draw: z, the sum of twelve 16-bit uniforms less 6 *
/// 2^16, about a standard normal in units of 2^-16 (Irwin-Hall); the
/// exponent floor(z * k16 / 16); `median` * 2^(exponent / 2^16), at least
/// 1 and at most `cap`. `k16` / 16 is sigma / ln 2.
pub fn lognormal(g: &mut Words, median: u64, k16: i64, cap: u64) -> u64 {
    let sum: i64 = (0..12)
        .map(|_| i64::try_from(g.next_u64() >> 48).unwrap_or(0))
        .sum();
    let z = sum - 6 * (1 << FRACTION);
    let e = (z * k16).div_euclid(16);
    pow2(e, median).clamp(1, cap)
}

/// The first `length` bytes of the pseudo-words from `seed`, one space
/// apart.
pub fn prefix(seed: u64, length: u64) -> Result<Vec<u8>, ScenarioError> {
    let mut w = Words::new(seed)?;
    let want = usize::try_from(length).unwrap_or(usize::MAX);
    let mut out = Vec::with_capacity(want.saturating_add(16));
    while out.len() < want {
        if !out.is_empty() {
            out.push(b' ');
        }
        out.extend_from_slice(w.word().as_bytes());
    }
    out.truncate(want);
    Ok(out)
}

fn words_of(seed: u64, count: u64) -> Result<String, ScenarioError> {
    crate::words::words(seed, count)
}

/// A timestamp at a count of milliseconds since 1970.
pub fn at_ms(ms: i64) -> Timestamp {
    Timestamp {
        secs: ms.div_euclid(1000),
        nanos: u32::try_from(ms.rem_euclid(1000) * 1_000_000).unwrap_or(0),
    }
}

/// Section 7.3's periods: each opens when the last is full, with a count
/// of turn slots drawn calm or as a burst, spread evenly across it.
struct Slots {
    period: i64,
    count: u64,
    used: u64,
    counts: Vec<(i64, u64)>,
}

impl Slots {
    fn new() -> Slots {
        Slots {
            period: FIRST_PERIOD - 1,
            count: 0,
            used: 0,
            counts: Vec::new(),
        }
    }

    fn next(&mut self, g: &mut Words) -> i64 {
        if self.used == self.count {
            self.period += 1;
            let pct = if below(g, BURST) == 0 {
                BURST_PCT.0 + below(g, BURST_PCT.1)
            } else {
                CALM_PCT.0 + below(g, CALM_PCT.1)
            };
            self.count = PERIOD_BASE * pct / 100;
            self.used = 0;
            self.counts.push((self.period, self.count));
        }
        self.used += 1;
        let step = PERIOD_MS / i64::try_from(self.count + 1).unwrap_or(i64::MAX);
        self.period * PERIOD_MS + i64::try_from(self.used).unwrap_or(0) * step
    }
}

/// One tool use of a turn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolPlan {
    /// Its kind, an index of [`TOOL_KINDS`].
    pub kind: usize,
    /// Its input's words: seed and count.
    pub input: (u64, u64),
    /// Its output's words: seed and count.
    pub output: (u64, u64),
}

impl ToolPlan {
    fn draw(g: &mut Words) -> ToolPlan {
        let kind = usize::try_from(below(g, 3)).unwrap_or(0);
        let input = (seed_of(g), INPUT.0 + below(g, INPUT.1));
        let output = (seed_of(g), OUTPUT.0 + below(g, OUTPUT.1));
        ToolPlan {
            kind,
            input,
            output,
        }
    }

    /// Its kind's name.
    pub fn kind_name(&self) -> &'static str {
        TOOL_KINDS[self.kind]
    }

    /// Its kind, as capture takes it.
    pub fn kind(&self) -> ToolKind {
        KINDS[self.kind]
    }

    /// Its input, JSON with one member, and its output: text, or JSON for
    /// a file edit.
    pub fn parts(&self) -> Result<(ToolPart, ToolPart), ScenarioError> {
        let given = format!(
            "{{\"{}\":\"{}\"}}",
            TOOL_FIELDS[self.kind],
            words_of(self.input.0, self.input.1)?
        );
        let out = words_of(self.output.0, self.output.1)?;
        let got = if self.kind == 2 {
            ToolPart {
                form: Form::Json,
                bytes: format!("{{\"result\":\"{out}\"}}").into_bytes(),
            }
        } else {
            ToolPart {
                form: Form::Text,
                bytes: out.into_bytes(),
            }
        };
        Ok((
            ToolPart {
                form: Form::Json,
                bytes: given.into_bytes(),
            },
            got,
        ))
    }
}

/// How a turn is closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Closed {
    /// By the session's next prompt, which its batch writes.
    Prompt,
    /// By the session's end.
    End,
}

/// One turn: its prompt, its reply if it has one, its slot and what its
/// batch writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TurnPlan {
    /// The prompt's words: seed and count.
    pub prompt: (u64, u64),
    /// Whether the turn has a reply.
    pub reply: bool,
    /// Whether the reply is empty.
    pub empty: bool,
    /// The reply's length in bytes; 0 when empty or absent.
    pub length: u64,
    /// The reply's seed; 0 when empty or absent.
    pub reply_seed: u64,
    /// Whether the reply has a display copy equal to it.
    pub display: bool,
    /// The tools the turn uses.
    pub tools: Vec<ToolPlan>,
    /// Its slot: the batch time, in milliseconds since 1970.
    pub slot: i64,
    /// The records of its batch, the closing prompt's two included.
    pub records: u64,
    /// Whether it writes a batch.
    pub batch: bool,
    /// What closes it.
    pub closed: Closed,
}

impl TurnPlan {
    fn draw(g: &mut Words, slots: &mut Slots, first: bool, no_reply: bool) -> TurnPlan {
        let prompt = (seed_of(g), PROMPT.0 + below(g, PROMPT.1));
        let mut t = TurnPlan {
            prompt,
            reply: !no_reply,
            empty: false,
            length: 0,
            reply_seed: 0,
            display: false,
            tools: Vec::new(),
            slot: 0,
            records: 0,
            batch: !no_reply || first,
            closed: Closed::End,
        };
        if t.reply {
            t.empty = below(g, EMPTY) == 0;
            if !t.empty {
                t.length = lognormal(g, REPLY.0, REPLY.1, REPLY.2);
                t.reply_seed = seed_of(g);
            }
            t.display = below(g, DISPLAY) != 0;
            if below(g, TOOL) == 0 {
                let n = 1 + below(g, TOOLS_SPAN);
                t.tools = (0..n).map(|_| ToolPlan::draw(g)).collect();
            }
        }
        t.slot = slots.next(g);
        t.records = t.own(first);
        t
    }

    /// The records its batch writes when the session's end closes it: the
    /// prompt and the session's record, new only in a session's first
    /// turn, and with a reply its turn, its stored place and its witness if
    /// it has a display copy (contract section 7.3).
    pub fn own(&self, first: bool) -> u64 {
        let reply = match (self.reply, self.display) {
            (false, _) => 0,
            (true, false) => 2,
            (true, true) => 3,
        };
        2 * u64::from(first) + reply
    }

    /// The period its slot falls in.
    pub fn period(&self) -> i64 {
        self.slot.div_euclid(PERIOD_MS)
    }

    /// The prompt's text.
    pub fn prompt_text(&self) -> Result<Vec<u8>, ScenarioError> {
        Ok(words_of(self.prompt.0, self.prompt.1)?.into_bytes())
    }

    /// The reply's text: none when empty.
    pub fn reply_text(&self) -> Result<Vec<u8>, ScenarioError> {
        if self.empty || !self.reply {
            return Ok(Vec::new());
        }
        prefix(self.reply_seed, self.length)
    }
}

/// A hook event and the clock reading pushed to the vault's and the
/// capturer's clocks before it, when it writes a batch.
pub struct Delivery {
    /// The batch time, when the event writes a batch.
    pub reading: Option<Timestamp>,
    /// The event.
    pub event: HookEvent,
}

/// The plan of a vault (contract section 7.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    /// The seed.
    pub seed: u64,
    /// The records asked for.
    pub target: u64,
    /// The setup's four keys: the vault's, the capturer's and the signer's
    /// seeds, and the recovery bytes.
    pub keys: [[u8; 32]; 4],
    /// Each session's turns.
    pub sessions: Vec<Vec<TurnPlan>>,
    /// The records capture writes.
    pub records: u64,
    /// Each period opened, with its count of slots.
    pub periods: Vec<(i64, u64)>,
}

impl Plan {
    /// The plan from `seed` that ends at the first turn whose batch brings
    /// the records capture writes to at least `records`; `bad-decimal` for
    /// a seed of 0 or no records.
    pub fn new(seed: u64, records: u64) -> Result<Plan, ScenarioError> {
        if records == 0 || records >= 1 << 32 {
            return Err(ScenarioError::new(
                "bad-decimal",
                "records are 1 to 2^32 - 1",
            ));
        }
        let mut g = Words::new(seed)?;
        let mut keys = [[0u8; 32]; 4];
        for key in &mut keys {
            for chunk in key.chunks_mut(8) {
                chunk.copy_from_slice(&g.next_u64().to_be_bytes());
            }
        }
        let mut slots = Slots::new();
        let mut sessions = Vec::new();
        let mut total = 0;
        while total < records {
            let r = below(&mut g, SESSION_DRAW);
            let n = if r == 0 {
                LONG.0 + below(&mut g, LONG.1)
            } else if r < SINGLE_BELOW {
                1
            } else {
                SHORT.0 + below(&mut g, SHORT.1)
            };
            let trailing = below(&mut g, TRAILING) == 0;
            let mut turns = Vec::new();
            for i in 0..n {
                let mut t = TurnPlan::draw(&mut g, &mut slots, i == 0, trailing && i == n - 1);
                if i == n - 1 || total + t.records >= records {
                    total += t.records;
                    turns.push(t);
                    break;
                }
                t.closed = Closed::Prompt;
                t.records += 2;
                total += t.records;
                turns.push(t);
            }
            sessions.push(turns);
        }
        Ok(Plan {
            seed,
            target: records,
            keys,
            sessions,
            records: total,
            periods: slots.counts,
        })
    }

    /// Every turn, in order.
    pub fn turns(&self) -> impl Iterator<Item = &TurnPlan> {
        self.sessions.iter().flatten()
    }

    /// The batches capture writes.
    pub fn batches(&self) -> u64 {
        self.turns().map(|t| u64::from(t.batch)).sum()
    }

    /// The last batch's time. A session's first turn always writes a
    /// batch, and a plan has at least one session, so there is one.
    pub fn last_batch(&self) -> i64 {
        self.turns()
            .filter(|t| t.batch)
            .map(|t| t.slot)
            .max()
            .unwrap_or_default()
    }

    /// The vault's readings for `n` recalls' use facts: each answered
    /// recall writes its use fact as a batch of its own, one millisecond
    /// after the last batch or use fact.
    pub fn use_times(&self, n: usize) -> Vec<i64> {
        let last = self.last_batch();
        (1..=n)
            .map(|k| last + i64::try_from(k).unwrap_or(i64::MAX))
            .collect()
    }

    /// The runner's setup, a scenario's twelve members (section 7.4): the
    /// keys, the setting and the first three vault readings in the first
    /// period's first milliseconds, before any slot, no capture readings
    /// yet, and the caller's clock at the last batch.
    pub fn setup(&self) -> Value {
        let first = FIRST_PERIOD * PERIOD_MS;
        let hex = |b: &[u8; 32]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
        let ms = |t: i64| format_millis(at_ms(t));
        json!({
            "name": format!("generated-{}", self.seed),
            "client": CLIENT,
            "scope": SCOPE,
            "caller": CALLER,
            "vault_seed": hex(&self.keys[0]),
            "capture_seed": hex(&self.keys[1]),
            "signer_seed": hex(&self.keys[2]),
            "recovery": hex(&self.keys[3]),
            "setting_at": ms(first + 2),
            "clock": ms(self.last_batch()),
            "vault_clock": [ms(first), ms(first + 1), ms(first + 2)],
            "capture_clock": [],
        })
    }

    /// A scenario of the setup and the given steps, for [`crate::Runner`].
    pub fn scenario(&self, steps: Vec<Value>) -> Result<crate::Scenario, ScenarioError> {
        crate::Scenario::from_value(json!({
            "format": FORMAT,
            "name": format!("generated-{}-{}", self.seed, self.target),
            "setup": self.setup(),
            "steps": steps,
        }))
    }

    /// One session's hook events in order (section 7.4), each with the
    /// batch time pushed to both clocks before it when it writes a batch.
    pub fn session_events(&self, k: usize) -> Result<Vec<Delivery>, ScenarioError> {
        let Some(turns) = self.sessions.get(k) else {
            return Ok(Vec::new());
        };
        let session = SessionRef {
            client: Client::ClaudeCode,
            id: format!("s{k}").into_bytes(),
        };
        let turn = |turn: &[u8], bytes: Vec<u8>| Turn {
            session: session.clone(),
            turn: turn.to_vec(),
            event: None,
            bytes,
            labels: Label::ALL.into_iter().collect(),
            origin: Origin::Person,
            prior: Prior::NotGiven,
        };
        let mut out = Vec::new();
        for (i, t) in turns.iter().enumerate() {
            let id = format!("t{i}").into_bytes();
            let reading = i
                .checked_sub(1)
                .and_then(|p| turns.get(p))
                .filter(|p| p.batch)
                .map(|p| at_ms(p.slot));
            out.push(Delivery {
                reading,
                event: HookEvent::PromptSubmitted(turn(&id, t.prompt_text()?)),
            });
            if !t.reply {
                continue;
            }
            for tool in &t.tools {
                let (input, output) = tool.parts()?;
                out.push(Delivery {
                    reading: None,
                    event: HookEvent::ToolUsed(ToolUse {
                        session: session.clone(),
                        turn: id.clone(),
                        kind: tool.kind(),
                        input,
                        output,
                    }),
                });
            }
            let text = t.reply_text()?;
            if t.display {
                out.push(Delivery {
                    reading: None,
                    event: HookEvent::ReplyStopped(turn(&id, text.clone())),
                });
                out.push(Delivery {
                    reading: None,
                    event: HookEvent::ReplyDisplayed(turn(&id, text)),
                });
            } else {
                out.push(Delivery {
                    reading: None,
                    event: HookEvent::ReplyStopped(turn(&id, text)),
                });
            }
        }
        let last = turns.last().filter(|t| t.batch).map(|t| at_ms(t.slot));
        out.push(Delivery {
            reading: last,
            event: HookEvent::SessionEnded(session),
        });
        Ok(out)
    }
}

/// The words of a text that are whole: every word but the last, which a
/// reply's cut may have shortened.
fn whole_words(text: &[u8]) -> Vec<String> {
    let s = String::from_utf8_lossy(text);
    let mut w: Vec<String> = s.split(' ').map(str::to_string).collect();
    w.pop();
    w
}

/// The fixed query set (contract section 7.6), as recall steps: a word of
/// the last reply long enough to hold three whole words, alone and under
/// the place `b1`; two words of the last tool input; a word of the first
/// reply; that word with the last one; a word no plan writes, since its
/// letters are not all in the syllable table; and the last reply's word
/// citing 17 times, refused.
pub fn queries(plan: &Plan) -> Result<Vec<Value>, ScenarioError> {
    let mut last = None;
    let mut first = None;
    let mut tool = None;
    for t in plan.turns().filter(|t| t.reply) {
        let w = whole_words(&t.reply_text()?);
        if w.len() >= 3 {
            first.get_or_insert_with(|| w[w.len() / 2].clone());
            last = Some(w[w.len() / 2].clone());
        }
        if let Some(x) = t.tools.last() {
            tool = Some(words_of(x.input.0, 2.min(x.input.1))?);
        }
    }
    let none = || ScenarioError::new("bad-text", "a plan too small for the query set");
    let last = last.ok_or_else(none)?;
    let first = first.ok_or_else(none)?;
    let tool = tool.ok_or_else(none)?;
    let recall = |q: Value| json!({"step": "recall", "query": q});
    Ok(vec![
        recall(json!({ "text": last })),
        recall(json!({ "text": last, "place": "b1" })),
        recall(json!({ "text": tool })),
        recall(json!({ "text": first })),
        recall(json!({ "text": format!("{first} {last}") })),
        recall(json!({ "text": "unseen" })),
        recall(json!({ "text": last, "cites": "17" })),
    ])
}

/// Whether a built vault's output holds: its shape is its plan's, and a
/// plan of 50,000 records or more keeps the stated shape (section 7.5).
pub fn holds(plan: &Plan, out: &Value) -> bool {
    let stated = plan.target < RECORDS || crate::shape::Shape::of_plan(plan).problems().is_empty();
    out["vault"] == out["plan"] && stated
}

/// Build the vault of `plan` under `root` on log `L` through the real
/// write path, the runner's capturer (contract section 7.4), with the
/// vault's syncs or none, then read its shape and answer the fixed query
/// set: the output two processes compare byte for byte (section 7.6). It
/// names no folder, so two runs under two folders give the same bytes.
pub fn build<L: pneuma_vault::Ledger>(
    plan: &Plan,
    root: &std::path::Path,
    sync: bool,
) -> Result<Value, crate::RunError> {
    let steps = queries(plan)?;
    let mut runner = crate::Runner::<L>::with_syncs(&plan.scenario(steps.clone())?, root, sync)?;
    let events = (0..plan.sessions.len()).flat_map(|k| match plan.session_events(k) {
        Ok(v) => v.into_iter().map(Ok).collect::<Vec<_>>(),
        Err(e) => vec![Err(e)],
    });
    let (batches, records) = runner.deliver(events)?;
    let vault = crate::shape::Shape::of_vault(runner.vault()?)?;
    let head =
        evidence_store::LogRead::head(runner.vault()?.log()).map_err(|e| crate::RunError {
            part: "store",
            code: e.code_str().to_string(),
        })?;
    for t in plan.use_times(steps.len()) {
        runner.push_reading(at_ms(t));
    }
    let answers = runner.run(&steps)?;
    Ok(json!({
        "format": GENERATED,
        "seed": plan.seed.to_string(),
        "records": plan.target.to_string(),
        "written": {"batches": batches.to_string(), "records": records.to_string()},
        "plan": crate::shape::Shape::of_plan(plan).to_value(),
        "vault": vault.to_value(),
        "head": {"seq": head.seq.to_string(), "entry_hash": head.entry_hash},
        "steps": steps,
        "answers": answers,
    }))
}

fn field(out: &mut Vec<u8>, b: &[u8]) {
    out.extend_from_slice(b.len().to_string().as_bytes());
    out.push(b':');
    out.extend_from_slice(b);
}

fn form_name(f: Form) -> &'static [u8] {
    match f {
        Form::Text => b"text",
        Form::Json => b"json",
    }
}

/// One event as section 7.4's digest reads it: each field as its length in
/// decimal, a colon and its bytes: the reading (empty when none), the
/// event, the session, the turn and the tool's kind (empty where the event
/// has none), then the text, or a tool's input form and bytes and output
/// form and bytes. An event the plan never delivers gives no bytes.
pub fn event_bytes(d: &Delivery) -> Vec<u8> {
    let mut out = Vec::new();
    let reading = d.reading.map(format_millis).unwrap_or_default();
    field(&mut out, reading.as_bytes());
    let turn = |out: &mut Vec<u8>, name: &[u8], t: &Turn| {
        field(out, name);
        field(out, &t.session.id);
        field(out, &t.turn);
        field(out, b"");
        field(out, &t.bytes);
    };
    match &d.event {
        HookEvent::PromptSubmitted(t) => turn(&mut out, b"prompt", t),
        HookEvent::ReplyStopped(t) => turn(&mut out, b"stop", t),
        HookEvent::ReplyDisplayed(t) => turn(&mut out, b"display", t),
        HookEvent::ToolUsed(u) => {
            field(&mut out, b"tool");
            field(&mut out, &u.session.id);
            field(&mut out, &u.turn);
            field(&mut out, u.kind.name().as_bytes());
            field(&mut out, form_name(u.input.form));
            field(&mut out, &u.input.bytes);
            field(&mut out, form_name(u.output.form));
            field(&mut out, &u.output.bytes);
        }
        HookEvent::SessionEnded(s) => {
            field(&mut out, b"end");
            field(&mut out, &s.id);
            field(&mut out, b"");
            field(&mut out, b"");
        }
        _ => return Vec::new(),
    }
    out
}

/// `sha256:` and the sha256 of every event's bytes, in order, as
/// lowercase hex.
pub fn digest(plan: &Plan) -> Result<String, ScenarioError> {
    let mut all = Vec::new();
    for k in 0..plan.sessions.len() {
        for d in plan.session_events(k)? {
            all.extend_from_slice(&event_bytes(&d));
        }
    }
    Ok(evidence_core::canon::sha256_hex(&all))
}
