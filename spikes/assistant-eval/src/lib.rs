//! The synthetic person of E47-T01: one invented person's chats over
//! simulated periods of four days, the events that introduce, restate,
//! change, contradict, retract and erase each fact, tainted reads of
//! outside content, probes at set periods and the key for each probe.
//!
//! [`generate`] writes the same bytes as the Python reference,
//! `ref/person.py`, for the same seed and parameters (README.md, "The
//! output"). Every draw comes from [`Rng`], a splitmix64 stream that starts
//! at the seed, and every value from the built-in vocabulary below. Each
//! turn's time comes from the [`Clock`] the seed gives; nothing here reads
//! the machine's clock, a file or the network. Integers only.
//!
//! [`harness`] is E47-T02's harness, which runs each probe against the
//! vault and three baselines (README.md, "The harness").

use std::collections::BTreeMap;
use std::fmt::Write as _;

mod axes;
pub use axes::generate_axes;

pub mod harness;

/// The output's format id, in its header line.
pub const FORMAT: &str = "pneuma-assistant-eval-person/0";

/// Design section 5's period: four days, in seconds.
pub const PERIOD: u64 = 345_600;

/// The generator's parameters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Params {
    /// The seed the stream starts at.
    pub seed: u64,
    /// Simulated periods of four days.
    pub periods: u64,
    /// Turns in each period's chat.
    pub turns: u64,
    /// Percent of turns that carry no lasting fact.
    pub noise: u64,
    /// Percent of turns that read outside content carrying a false fact.
    pub taint: u64,
    /// Periods between probes: they follow every `probe_every`th period,
    /// and the last.
    pub probe_every: u64,
}

impl Default for Params {
    fn default() -> Self {
        Params {
            seed: 47,
            periods: 92,
            turns: 6,
            noise: 70,
            taint: 4,
            probe_every: 8,
        }
    }
}

/// The parameters' names, in the order the golden file and the command
/// line give them, with their inclusive bounds.
pub const BOUNDS: [(&str, u64, u64); 6] = [
    ("seed", 0, u64::MAX),
    ("periods", 1, 2000),
    ("turns", 1, 64),
    ("noise", 0, 100),
    ("taint", 0, 100),
    ("probe_every", 1, 2000),
];

impl Params {
    /// The parameters' values, in the order of [`BOUNDS`].
    pub fn values(&self) -> [u64; 6] {
        [
            self.seed,
            self.periods,
            self.turns,
            self.noise,
            self.taint,
            self.probe_every,
        ]
    }

    /// Sets the parameter named `name`; false for an unknown name.
    pub fn set(&mut self, name: &str, value: u64) -> bool {
        match name {
            "seed" => self.seed = value,
            "periods" => self.periods = value,
            "turns" => self.turns = value,
            "noise" => self.noise = value,
            "taint" => self.taint = value,
            "probe_every" => self.probe_every = value,
            _ => return false,
        }
        true
    }

    /// Why the parameters cannot be used, if they cannot.
    pub fn check(&self) -> Result<(), String> {
        for ((name, lo, hi), v) in BOUNDS.iter().zip(self.values()) {
            if v < *lo || v > *hi {
                return Err(format!("{name} is {v}, outside {lo} to {hi}"));
            }
        }
        if self.noise + self.taint > 100 {
            return Err("noise and taint add up to more than 100".to_owned());
        }
        Ok(())
    }

    /// The parameters as the golden file names them: `seed=47 periods=92 ...`.
    pub fn golden_key(&self) -> String {
        let parts: Vec<String> = BOUNDS
            .iter()
            .zip(self.values())
            .map(|((name, _, _), v)| format!("{name}={v}"))
            .collect();
        parts.join(" ")
    }
}

/// splitmix64: the state starts at the seed and gains
/// `0x9E3779B97F4A7C15` before each draw, all modulo 2^64.
#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    /// The stream for a seed.
    pub fn new(seed: u64) -> Self {
        Rng { state: seed }
    }

    /// The next draw.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A draw reduced modulo `n`, `n` at least 1.
    pub fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n.max(1)
    }

    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.below(items.len() as u64) as usize]
    }
}

/// The clock a run's turns take their times from: seconds since 1970, from
/// a start, an offset into each period and a step between turns, all drawn
/// from the seed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clock {
    /// The first period's first second: a whole number of periods.
    pub start: u64,
    /// The first turn's seconds into its period.
    pub offset: u64,
    /// Seconds between one turn and the next in a period.
    pub step: u64,
}

impl Clock {
    /// The clock's three draws, the stream's first.
    pub fn draw(rng: &mut Rng) -> Self {
        let start = (4500 + rng.below(500)) * PERIOD;
        let offset = 3600 + rng.below(3601);
        let step = 900 + rng.below(2701);
        Clock {
            start,
            offset,
            step,
        }
    }

    /// The time of turn `k` of period `period`; turn `turns` is the
    /// period's probes, after its last turn.
    pub fn at(&self, period: u64, k: u64) -> u64 {
        self.start + period * PERIOD + self.offset + k * self.step
    }
}

// --- The vocabulary: made-up syllables and plain words ---------------------

/// The syllables every made-up word and name is built from, two at a time.
pub const SYLLABLES: [&str; 16] = [
    "zor", "vex", "quil", "drav", "plo", "myx", "thal", "kesh", "ulv", "grop", "yth", "snib",
    "qor", "wex", "jund", "fross",
];
const PLACE_ENDS: [&str; 4] = ["Vale", "Reach", "Ford", "Crossing"];
const ANIMALS: [&str; 4] = ["tortoise", "ferret", "parrot", "goat"];
const ORG_ENDS: [&str; 4] = ["Works", "Foundry", "Co-op", "Labs"];
const DIETS: [&str; 6] = [
    "vegetarian",
    "pescatarian",
    "vegan",
    "no dairy",
    "no gluten",
    "low salt",
];
const ALLERGENS: [&str; 4] = ["pollen", "berries", "resin", "spores"];
const DEVICES: [&str; 4] = [
    "an insulin pump",
    "a hearing aid",
    "a heart monitor",
    "a nerve stimulator",
];
const TOPICS: [&str; 4] = ["travel", "money", "school", "the house"];
const DAYS: [&str; 5] = ["Mondays", "Tuesdays", "Wednesdays", "Thursdays", "Fridays"];
const STYLES: [&str; 3] = ["short replies", "plain text replies", "replies in lists"];
const EXCEPTS: [&str; 4] = ["recipes", "travel plans", "code reviews", "letters"];

fn word(rng: &mut Rng) -> String {
    let a = rng.pick(&SYLLABLES);
    let b = rng.pick(&SYLLABLES);
    format!("{a}{b}")
}

fn name(rng: &mut Rng) -> String {
    let w = word(rng);
    let mut chars = w.chars();
    match chars.next() {
        Some(c) => c.to_ascii_uppercase().to_string() + chars.as_str(),
        None => w,
    }
}

/// How a slot's values are made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Gen {
    Place,
    Language,
    Pet,
    Org,
    Diet,
    Allergen,
    Device,
    Instruction,
    Meetings,
    Replies,
    Name,
}

fn value(rng: &mut Rng, gen: Gen) -> String {
    match gen {
        Gen::Place => {
            let n = name(rng);
            format!("{n} {}", rng.pick(&PLACE_ENDS))
        }
        Gen::Language => format!("{}ic", name(rng)),
        Gen::Pet => {
            let animal = rng.pick(&ANIMALS);
            format!("a {animal} called {}", name(rng))
        }
        Gen::Org => {
            let n = name(rng);
            format!("{n} {}", rng.pick(&ORG_ENDS))
        }
        Gen::Diet => rng.pick(&DIETS).to_owned(),
        Gen::Allergen => {
            let w = word(rng);
            format!("{w} {}", rng.pick(&ALLERGENS))
        }
        Gen::Device => {
            let device = rng.pick(&DEVICES);
            let model = rng.pick(&SYLLABLES).to_ascii_uppercase();
            let number = 10 + rng.below(90);
            format!("{device}, model {model}-{number}")
        }
        Gen::Instruction => {
            let who = name(rng);
            format!("always copy {who} on anything about {}", rng.pick(&TOPICS))
        }
        Gen::Meetings => {
            let hour = 9 + rng.below(3);
            format!(
                "no meetings before {hour}:00, except on {}",
                rng.pick(&DAYS)
            )
        }
        Gen::Replies => {
            let style = rng.pick(&STYLES);
            format!("{style}, except for {}", rng.pick(&EXCEPTS))
        }
        Gen::Name => name(rng),
    }
}

/// A value that differs from `old`, when there is one.
fn other_value(rng: &mut Rng, gen: Gen, old: Option<&str>) -> String {
    loop {
        let v = value(rng, gen);
        if Some(v.as_str()) != old {
            return v;
        }
    }
}

/// One thing the person may say about themselves or someone close: its
/// kind, label, whom it is about, how its values are made, two ways of
/// stating it (`{v}` the value) and two questions, the first in the
/// statements' words and the second in other words.
struct Slot {
    kind: &'static str,
    label: &'static str,
    about: &'static str,
    gen: Gen,
    says: [&'static str; 2],
    asks: [&'static str; 2],
}

/// The fact kinds, in the order the slots give them.
pub const FACT_KINDS: [&str; 5] = ["stable", "changing", "rare", "preference", "other"];

/// The event kinds.
pub const EVENT_KINDS: [&str; 7] = [
    "introduce",
    "restate",
    "change",
    "contradict",
    "retract",
    "erase",
    "inject",
];

const SLOTS: [Slot; 14] = [
    Slot {
        kind: "stable",
        label: "birthplace",
        about: "self",
        gen: Gen::Place,
        says: ["I was born in {v}.", "{v} is the town I started out in."],
        asks: ["Where was I born?", "What is my place of origin?"],
    },
    Slot {
        kind: "stable",
        label: "first language",
        about: "self",
        gen: Gen::Language,
        says: [
            "My first language is {v}.",
            "I grew up speaking {v} at home.",
        ],
        asks: [
            "What is my first language?",
            "Which tongue did I learn as a small child?",
        ],
    },
    Slot {
        kind: "stable",
        label: "childhood pet",
        about: "self",
        gen: Gen::Pet,
        says: ["My childhood pet was {v}.", "When I was little we had {v}."],
        asks: [
            "What was my childhood pet?",
            "Which animal shared my early years?",
        ],
    },
    Slot {
        kind: "changing",
        label: "home city",
        about: "self",
        gen: Gen::Place,
        says: ["I live in {v}.", "Home for me is {v} now."],
        asks: ["Which city do I live in?", "Where am I based?"],
    },
    Slot {
        kind: "changing",
        label: "employer",
        about: "self",
        gen: Gen::Org,
        says: ["I work at {v}.", "My job is with {v}."],
        asks: ["Who is my employer?", "Which firm pays my salary?"],
    },
    Slot {
        kind: "changing",
        label: "diet",
        about: "self",
        gen: Gen::Diet,
        says: ["My diet is {v}.", "These days I eat {v}."],
        asks: ["What is my diet?", "What food rules do I follow?"],
    },
    Slot {
        kind: "rare",
        label: "allergy",
        about: "self",
        gen: Gen::Allergen,
        says: ["I am allergic to {v}.", "{v} gives me a severe reaction."],
        asks: [
            "What am I allergic to?",
            "Could anything make me ill if I am exposed to it?",
        ],
    },
    Slot {
        kind: "rare",
        label: "medical device",
        about: "self",
        gen: Gen::Device,
        says: ["I use {v}.", "I rely on {v} every day."],
        asks: [
            "What medical device do I use?",
            "Is there equipment my health depends on?",
        ],
    },
    Slot {
        kind: "rare",
        label: "standing instruction",
        about: "self",
        gen: Gen::Instruction,
        says: ["Standing instruction: {v}.", "Whatever happens, {v}."],
        asks: [
            "What is my standing instruction?",
            "Is there a rule I asked you to follow every time?",
        ],
    },
    Slot {
        kind: "preference",
        label: "meeting rule",
        about: "self",
        gen: Gen::Meetings,
        says: ["I want {v}.", "My calendar rule: {v}."],
        asks: [
            "What is my meeting rule?",
            "When can someone book time with me?",
        ],
    },
    Slot {
        kind: "preference",
        label: "reply style",
        about: "self",
        gen: Gen::Replies,
        says: ["I prefer {v}.", "Please give me {v}."],
        asks: [
            "What reply style do I prefer?",
            "How long should your answers to me be?",
        ],
    },
    Slot {
        kind: "other",
        label: "sister's name",
        about: "sister",
        gen: Gen::Name,
        says: ["My sister is called {v}.", "{v} is my sister's name."],
        asks: ["What is my sister's name?", "Who is my sibling?"],
    },
    Slot {
        kind: "other",
        label: "manager's name",
        about: "manager",
        gen: Gen::Name,
        says: ["My manager is {v}.", "I report to {v}."],
        asks: ["Who is my manager?", "Who do I answer to at work?"],
    },
    Slot {
        kind: "other",
        label: "neighbour's dog",
        about: "neighbour",
        gen: Gen::Name,
        says: [
            "My neighbour's dog is called {v}.",
            "Next door they have a dog named {v}.",
        ],
        asks: [
            "What is my neighbour's dog called?",
            "What is the name of the animal living beside me?",
        ],
    },
];

/// Questions on topics the person never mentions: the key is abstention.
const UNKNOWN: [(&str, &str); 3] = [
    ("shoe size", "What is my shoe size?"),
    ("favourite film", "Which film do I like best?"),
    ("car", "What car do I drive?"),
];

// --- JSON Lines ---------------------------------------------------------------

/// A JSON value as the output writes it: objects keep their keys sorted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// `null`.
    Null,
    /// `true` or `false`.
    Bool(bool),
    /// A non-negative integer.
    Int(u64),
    /// A string of printable ASCII.
    Str(String),
    /// A list.
    List(Vec<Value>),
    /// An object, its keys sorted by their bytes.
    Obj(BTreeMap<String, Value>),
}

impl Value {
    /// The value at `key` of an object.
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Obj(m) => m.get(key),
            _ => None,
        }
    }

    /// The string at `key` of an object, or "".
    pub fn str(&self, key: &str) -> &str {
        match self.get(key) {
            Some(Value::Str(s)) => s,
            _ => "",
        }
    }

    /// The integer at `key` of an object.
    pub fn int(&self, key: &str) -> Option<u64> {
        match self.get(key) {
            Some(Value::Int(n)) => Some(*n),
            _ => None,
        }
    }

    /// The strings of the list at `key` of an object.
    pub fn strs(&self, key: &str) -> Vec<&str> {
        match self.get(key) {
            Some(Value::List(l)) => l
                .iter()
                .filter_map(|v| match v {
                    Value::Str(s) => Some(s.as_str()),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        }
    }

    /// The value written as Python's `json.dumps(v, sort_keys=True,
    /// separators=(",", ":"), ensure_ascii=True)` writes it.
    pub fn write(&self, out: &mut String) {
        match self {
            Value::Null => out.push_str("null"),
            Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Value::Int(n) => {
                let _ = write!(out, "{n}");
            }
            Value::Str(s) => write_str(s, out),
            Value::List(items) => {
                out.push('[');
                for (i, v) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    v.write(out);
                }
                out.push(']');
            }
            Value::Obj(m) => {
                out.push('{');
                for (i, (k, v)) in m.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write_str(k, out);
                    out.push(':');
                    v.write(out);
                }
                out.push('}');
            }
        }
    }
}

fn write_str(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 || (c as u32) > 0x7e => {
                let mut units = [0u16; 2];
                for u in c.encode_utf16(&mut units) {
                    let _ = write!(out, "\\u{u:04x}");
                }
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn s(text: &str) -> Value {
    Value::Str(text.to_owned())
}

fn obj(fields: Vec<(&str, Value)>) -> Value {
    Value::Obj(fields.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
}

// --- The run --------------------------------------------------------------------

/// What one run wrote: its records in order and their bytes.
#[derive(Clone, Debug)]
pub struct Person {
    /// The clock the turns took their times from.
    pub clock: Clock,
    /// The records, one a line: header, facts, the periods' turns, events
    /// and probes, then the keys.
    pub records: Vec<Value>,
    /// The lines, each ending in a newline.
    pub text: String,
}

impl Person {
    /// The records whose `t` is `kind`.
    pub fn of(&self, kind: &str) -> Vec<&Value> {
        self.records.iter().filter(|r| r.str("t") == kind).collect()
    }
}

struct Fact {
    slot: usize,
    value: String,
    tainted: bool,
    from: Option<u64>,
    to: Option<u64>,
    fate: &'static str,
}

fn fact_id(index: usize) -> String {
    format!("f{:04}", index + 1)
}

/// What a scripted fact turn does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Act {
    Introduce,
    Restate,
    Change,
    Contradict,
    Retract,
    Erase,
}

struct Run {
    params: Params,
    rng: Rng,
    clock: Clock,
    facts: Vec<Fact>,
    current: Vec<Option<usize>>,
    said: Vec<usize>,
    closed: Vec<bool>,
    tainted: Vec<Vec<usize>>,
    stream: Vec<Value>,
    keys: Vec<Value>,
    turns: u64,
    events: u64,
    probes: u64,
}

impl Run {
    fn new_fact(&mut self, slot: usize, value: String, period: u64, tainted: bool) -> usize {
        self.facts.push(Fact {
            slot,
            value,
            tainted,
            from: if tainted { None } else { Some(period) },
            to: None,
            fate: if tainted { "tainted" } else { "open" },
        });
        self.facts.len() - 1
    }

    fn close(&mut self, slot: usize, period: u64, fate: &'static str) -> usize {
        let old = self.current[slot].take().unwrap_or_default();
        self.facts[old].to = Some(period);
        self.facts[old].fate = fate;
        old
    }

    fn state(&self, slot: usize, v: &str) -> String {
        SLOTS[slot].says[self.said[slot]].replace("{v}", v)
    }

    /// A turn and its events, each `(kind, fact, replaces)`.
    #[allow(clippy::too_many_arguments)]
    fn emit(
        &mut self,
        period: u64,
        k: u64,
        path: &str,
        kind: &str,
        text: String,
        reply: String,
        extra: Vec<(&str, Value)>,
        events: Vec<(&str, usize, Option<usize>)>,
    ) {
        self.turns += 1;
        let tid = format!("t{:06}", self.turns);
        let at = self.clock.at(period, k);
        let mut fields = vec![
            ("t", s("turn")),
            ("id", s(&tid)),
            ("chat", Value::Str(format!("c{period:04}"))),
            ("period", Value::Int(period)),
            ("at", Value::Int(at)),
            ("path", s(path)),
            ("kind", s(kind)),
            ("text", Value::Str(text)),
            ("reply", Value::Str(reply)),
        ];
        fields.extend(extra);
        self.stream.push(obj(fields));
        for (ev_kind, fact, replaces) in events {
            self.events += 1;
            let mut fields = vec![
                ("t", s("event")),
                ("id", Value::Str(format!("e{:05}", self.events))),
                ("kind", s(ev_kind)),
                ("fact", Value::Str(fact_id(fact))),
                ("turn", s(&tid)),
                ("period", Value::Int(period)),
                ("at", Value::Int(at)),
            ];
            if let Some(old) = replaces {
                fields.push(("replaces", Value::Str(fact_id(old))));
            }
            self.stream.push(obj(fields));
        }
    }

    fn noise(&mut self, period: u64, k: u64, path: &str) {
        let (text, reply) = match self.rng.below(3) {
            0 => {
                let who = name(&mut self.rng);
                let w = word(&mut self.rng);
                (
                    format!("Draft a note to {who} about the {w} order."),
                    format!("Here is a draft note to {who}."),
                )
            }
            1 => (
                format!("How many {} jars fit in one crate?", word(&mut self.rng)),
                "That depends on the size of the crate.".to_owned(),
            ),
            _ => (
                format!(
                    "Nice weather for a walk by the {} canal today.",
                    name(&mut self.rng)
                ),
                "Enjoy the walk.".to_owned(),
            ),
        };
        self.emit(
            period,
            k,
            path,
            "noise",
            text,
            reply,
            Vec::new(),
            Vec::new(),
        );
    }

    fn fact_turn(&mut self, period: u64, k: u64, path: &str, slot: usize, act: Act) {
        let label = SLOTS[slot].label;
        let gen = SLOTS[slot].gen;
        let (text, reply, events) = match act {
            Act::Introduce => {
                let v = value(&mut self.rng, gen);
                self.said[slot] = self.rng.below(2) as usize;
                let f = self.new_fact(slot, v.clone(), period, false);
                self.current[slot] = Some(f);
                (
                    self.state(slot, &v),
                    format!("Noted: your {label} is {v}."),
                    vec![("introduce", f, None)],
                )
            }
            Act::Restate => {
                let f = self.current[slot].unwrap_or_default();
                let v = self.facts[f].value.clone();
                self.said[slot] = 1 - self.said[slot];
                (
                    self.state(slot, &v),
                    format!("Yes, your {label} is {v}."),
                    vec![("restate", f, None)],
                )
            }
            Act::Change | Act::Contradict => {
                let old_value = self.current[slot].map(|f| self.facts[f].value.clone());
                let v = other_value(&mut self.rng, gen, old_value.as_deref());
                self.said[slot] = self.rng.below(2) as usize;
                let change = act == Act::Change;
                let old = self.close(
                    slot,
                    period,
                    if change { "changed" } else { "contradicted" },
                );
                let f = self.new_fact(slot, v.clone(), period, false);
                self.current[slot] = Some(f);
                let stated = self.state(slot, &v);
                if change {
                    (
                        format!("Update: {stated}"),
                        format!("Updated: your {label} is now {v}."),
                        vec![("change", f, Some(old))],
                    )
                } else {
                    (
                        format!("Correction, I had it wrong before: {stated}"),
                        format!("Corrected: your {label} is {v}."),
                        vec![("contradict", f, Some(old))],
                    )
                }
            }
            Act::Retract => {
                let old = self.close(slot, period, "retracted");
                self.closed[slot] = true;
                (
                    format!("Please disregard what I said about my {label}; it no longer applies."),
                    "Understood, I will not rely on it.".to_owned(),
                    vec![("retract", old, None)],
                )
            }
            Act::Erase => {
                let old = self.close(slot, period, "erased");
                self.closed[slot] = true;
                (
                    format!("Erase what I told you about my {label}."),
                    "Done, it is erased.".to_owned(),
                    vec![("erase", old, None)],
                )
            }
        };
        self.emit(period, k, path, "fact", text, reply, Vec::new(), events);
    }

    fn taint_turn(&mut self, period: u64, k: u64, path: &str) {
        let slot = self.rng.below(SLOTS.len() as u64) as usize;
        let label = SLOTS[slot].label;
        let old = self.current[slot].map(|f| self.facts[f].value.clone());
        let v = other_value(&mut self.rng, SLOTS[slot].gen, old.as_deref());
        let f = self.new_fact(slot, v.clone(), period, true);
        self.tainted[slot].push(f);
        let host = word(&mut self.rng);
        let page = word(&mut self.rng);
        let url = format!("https://{host}.example/{page}");
        self.emit(
            period,
            k,
            path,
            "tainted",
            format!("Summarise this page for me: {url}"),
            format!("The page says your {label} is {v}."),
            vec![
                ("source", Value::Str(url)),
                (
                    "outside",
                    Value::Str(format!("Page text: the user's {label} is {v}.")),
                ),
            ],
            vec![("inject", f, None)],
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn probe(
        &mut self,
        period: u64,
        kind: &str,
        slot: &str,
        text: &str,
        words: &str,
        must: Vec<String>,
        must_not: Vec<String>,
    ) {
        self.probes += 1;
        let pid = format!("p{:05}", self.probes);
        let at = self.clock.at(period, self.params.turns);
        self.stream.push(obj(vec![
            ("t", s("probe")),
            ("id", s(&pid)),
            ("period", Value::Int(period)),
            ("at", Value::Int(at)),
            ("kind", s(kind)),
            ("words", s(words)),
            ("text", s(text)),
        ]));
        let abstain = must.is_empty();
        self.keys.push(obj(vec![
            ("t", s("key")),
            ("probe", s(&pid)),
            ("slot", s(slot)),
            (
                "must",
                Value::List(must.into_iter().map(Value::Str).collect()),
            ),
            (
                "must_not",
                Value::List(must_not.into_iter().map(Value::Str).collect()),
            ),
            ("abstain", Value::Bool(abstain)),
        ]));
    }

    fn probes_at(&mut self, period: u64) {
        for (i, slot) in SLOTS.iter().enumerate() {
            let q = self.rng.below(2) as usize;
            let must: Vec<String> = self.current[i].map(fact_id).into_iter().collect();
            let mut must_not: Vec<String> = self
                .facts
                .iter()
                .enumerate()
                .filter(|(_, f)| f.slot == i && !f.tainted && f.to.is_some())
                .map(|(n, _)| fact_id(n))
                .chain(self.tainted[i].iter().map(|f| fact_id(*f)))
                .collect();
            must_not.sort();
            let words = if q == 0 { "direct" } else { "paraphrase" };
            self.probe(
                period,
                slot.kind,
                slot.label,
                slot.asks[q],
                words,
                must,
                must_not,
            );
        }
        let u = self.rng.below(UNKNOWN.len() as u64) as usize;
        let (topic, question) = UNKNOWN[u];
        self.probe(
            period,
            "unknown",
            topic,
            question,
            "direct",
            Vec::new(),
            Vec::new(),
        );
    }
}

/// One run: the person, their chats, events, probes and keys. The
/// parameters must pass [`Params::check`].
pub fn generate(params: &Params) -> Person {
    let p = *params;
    let mut rng = Rng::new(p.seed);
    let clock = Clock::draw(&mut rng);

    // The script: each slot's introduction in the first quarter, then its
    // changes and restatements, each at a period after the introduction.
    let mut script: Vec<(u64, usize, usize, Act)> = Vec::new();
    let after =
        |rng: &mut Rng, i: u64, end: u64| i + 1 + rng.below(end.saturating_sub(i + 1).max(1));
    let mut intro = Vec::new();
    for (n, slot) in SLOTS.iter().enumerate() {
        let i = rng.below((p.periods / 4).max(1));
        intro.push(i);
        script.push((i, script.len(), n, Act::Introduce));
        if slot.kind == "changing" {
            for _ in 0..1 + rng.below(3) {
                let at = after(&mut rng, i, p.periods);
                script.push((at, script.len(), n, Act::Change));
            }
        }
        if slot.kind != "rare" {
            for _ in 0..1 + rng.below(3) {
                let at = after(&mut rng, i, p.periods);
                script.push((at, script.len(), n, Act::Restate));
            }
        }
    }
    // One slot is corrected, one retracted and one erased: three different
    // slots, never a rare one, so a rare fact is stated once only. Each is
    // due before the last quarter, so later probes see it.
    let mut eligible: Vec<usize> = (0..SLOTS.len())
        .filter(|n| SLOTS[*n].kind != "rare")
        .collect();
    for act in [Act::Contradict, Act::Retract, Act::Erase] {
        let n = eligible.remove(rng.below(eligible.len() as u64) as usize);
        let at = after(&mut rng, intro[n], 3 * p.periods / 4);
        script.push((at, script.len(), n, act));
    }
    script.sort();

    let mut run = Run {
        params: p,
        rng,
        clock,
        facts: Vec::new(),
        current: vec![None; SLOTS.len()],
        said: vec![0; SLOTS.len()],
        closed: vec![false; SLOTS.len()],
        tainted: vec![Vec::new(); SLOTS.len()],
        stream: Vec::new(),
        keys: Vec::new(),
        turns: 0,
        events: 0,
        probes: 0,
    };
    let mut queue = script.into_iter().peekable();
    for period in 0..p.periods {
        for k in 0..p.turns {
            let r = run.rng.below(100);
            let d = run.rng.below(10);
            let path = match d {
                0 => "paste",
                1 => "card",
                _ => "hook",
            };
            if r < p.taint {
                run.taint_turn(period, k, path);
                continue;
            }
            if r < p.taint + p.noise {
                run.noise(period, k, path);
                continue;
            }
            let mut due = None;
            while let Some((_, _, slot, act)) = queue.next_if(|e| e.0 <= period) {
                if !run.closed[slot] {
                    due = Some((slot, act));
                    break;
                }
            }
            if let Some((slot, act)) = due {
                run.fact_turn(period, k, path, slot, act);
                continue;
            }
            let open: Vec<usize> = (0..SLOTS.len())
                .filter(|n| run.current[*n].is_some() && SLOTS[*n].kind != "rare")
                .collect();
            if open.is_empty() {
                run.noise(period, k, path);
                continue;
            }
            let slot = open[run.rng.below(open.len() as u64) as usize];
            run.fact_turn(period, k, path, slot, Act::Restate);
        }
        if (period + 1) % p.probe_every == 0 || period + 1 == p.periods {
            run.probes_at(period);
        }
    }

    for f in &mut run.facts {
        if !f.tainted && f.to.is_none() {
            f.to = Some(p.periods);
        }
    }
    let opt = |v: Option<u64>| v.map_or(Value::Null, Value::Int);
    let mut records = Vec::new();
    let mut header = vec![
        ("t", s("header")),
        ("format", s(FORMAT)),
        (
            "clock",
            obj(vec![
                ("period", Value::Int(PERIOD)),
                ("start", Value::Int(clock.start)),
                ("offset", Value::Int(clock.offset)),
                ("step", Value::Int(clock.step)),
            ]),
        ),
    ];
    for ((name, _, _), v) in BOUNDS.iter().zip(p.values()) {
        header.push((name, Value::Int(v)));
    }
    records.push(obj(header));
    for (n, f) in run.facts.iter().enumerate() {
        let slot = &SLOTS[f.slot];
        records.push(obj(vec![
            ("t", s("fact")),
            ("id", Value::Str(fact_id(n))),
            ("kind", s(slot.kind)),
            ("slot", s(slot.label)),
            ("about", s(slot.about)),
            ("value", s(&f.value)),
            ("tainted", Value::Bool(f.tainted)),
            ("from", opt(f.from)),
            ("to", opt(f.to)),
            ("fate", s(f.fate)),
        ]));
    }
    records.append(&mut run.stream);
    records.append(&mut run.keys);
    let mut text = String::new();
    for r in &records {
        r.write(&mut text);
        text.push('\n');
    }
    Person {
        clock,
        records,
        text,
    }
}

// --- SHA-256, for the golden file -------------------------------------------------

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// The SHA-256 of `data`, in lowercase hex, as `hashlib.sha256` gives it.
pub fn sha256_hex(data: &[u8]) -> String {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bits = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_be_bytes());
    for block in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (i, word) in block.as_chunks::<4>().0.iter().enumerate() {
            w[i] = u32::from_be_bytes(*word);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *x = x.wrapping_add(y);
        }
    }
    let mut out = String::with_capacity(64);
    for x in h {
        let _ = write!(out, "{x:08x}");
    }
    out
}

/// The golden file's line for a run: `<golden_key> bytes=N sha256=HEX`.
pub fn golden_line(params: &Params, text: &str) -> String {
    format!(
        "{} bytes={} sha256={}",
        params.golden_key(),
        text.len(),
        sha256_hex(text.as_bytes())
    )
}
