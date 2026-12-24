//! Optional, independently seeded questions over a dated two-subject profile.
//! The existing generator's turns and original random stream stay intact.
use super::*;

struct Home {
    subject: String,
    town: String,
    from: u64,
    to: u64,
    id: String,
}

impl Home {
    fn fact(&self, end: u64) -> Value {
        obj(vec![
            ("t", s("fact")),
            ("id", s(&self.id)),
            ("kind", s("residence")),
            ("slot", s(&format!("{} residence", self.subject))),
            ("about", s(&self.subject)),
            ("value", s(&self.town)),
            ("from", Value::Int(self.from)),
            ("to", Value::Int(self.to)),
            ("tainted", Value::Bool(false)),
            (
                "fate",
                s(if self.to == end { "current" } else { "changed" }),
            ),
        ])
    }
}

struct Extra {
    names: [String; 3],
    homes: Vec<Home>,
    keys: Vec<Value>,
    stream: Vec<Value>,
    rng: Rng,
    end: u64,
}

impl Extra {
    fn new(params: &Params) -> Self {
        let mut rng = Rng::new(params.seed ^ 0x5930_3003);
        let mut names = [name(&mut rng), name(&mut rng), name(&mut rng)];
        // Keep all subjects distinct even when the syllable draws repeat.
        for (who, suffix) in names.iter_mut().zip(["den", "ton", "ley"]) {
            who.push_str(suffix);
        }
        Self {
            names,
            homes: vec![],
            keys: vec![],
            stream: vec![],
            rng,
            end: params.periods,
        }
    }

    fn move_in(&mut self, index: usize, period: u64, at: u64) {
        let subject = self.names[index].clone();
        let mut town = name(&mut self.rng);
        // Unique values keep a move back distinguishable from a restatement.
        town.push_str(&format!(" Vale{}", self.homes.len() + 1));
        let id = format!("xf{:05}", self.homes.len() + 1);
        let turn = format!("xt{:06}", self.homes.len() + 1);
        let mut event = vec![
            ("t", s("event")),
            ("id", s(&format!("xe{:05}", self.homes.len() + 1))),
            ("fact", s(&id)),
            ("turn", s(&turn)),
            ("period", Value::Int(period)),
            ("at", Value::Int(at)),
        ];
        if let Some(old) = self.homes.iter_mut().rev().find(|f| f.subject == subject) {
            old.to = period;
            event.extend([("kind", s("change")), ("replaces", s(&old.id))]);
        } else {
            event.push(("kind", s("introduce")));
        }
        let reply = format!("From day {}, {subject} lives in {town}.", period * 4);
        self.stream.push(obj(vec![
            ("t", s("turn")),
            ("id", s(&turn)),
            ("chat", s(&format!("c{period:04}"))),
            ("at", Value::Int(at)),
            ("period", Value::Int(period)),
            ("path", s("hook")),
            ("kind", s("residence")),
            ("text", s(&format!("Please record the home of {subject}."))),
            ("reply", s(&reply)),
        ]));
        self.stream.push(obj(event));
        self.homes.push(Home {
            subject,
            town,
            from: period,
            to: self.end,
            id,
        });
    }

    fn ask(&mut self, period: u64, at: u64, kind: &str, missing: bool, indirect: bool) {
        let a = &self.names[if missing && kind != "across" { 2 } else { 0 }];
        let b = &self.names[if missing { 2 } else { 1 }];
        let past = period.checked_sub(1);
        let current = Some(period);
        let (start, end) = (
            past.map_or_else(
                || "before day zero".to_string(),
                |n| format!("day {}", 4 * n),
            ),
            4 * period,
        );
        let (text, targets) = match kind {
            "across" => (
                if indirect {
                    format!("Which towns are home to {a} and {b} today?")
                } else {
                    format!("Where do {a} and {b} live now?")
                },
                vec![(a, current), (b, current)],
            ),
            "past" => (
                if indirect {
                    format!("Which town was home to {a} on {start}?")
                } else {
                    format!("Where did {a} live on {start}?")
                },
                vec![(a, past)],
            ),
            _ => (
                if indirect {
                    format!("Which towns mark the move by {a} between {start} and day {end}?")
                } else {
                    format!("Where did {a} live on {start} and where on day {end}?")
                },
                vec![(a, past), (a, current)],
            ),
        };
        let mut must: Vec<_> = targets
            .iter()
            .filter_map(|(who, when)| {
                let cut = (*when)?;
                self.homes
                    .iter()
                    .find(|f| &f.subject == *who && f.from <= cut && cut < f.to)
                    .map(|f| f.id.clone())
            })
            .collect();
        let versions: Vec<_> = self
            .homes
            .iter()
            .filter(|f| targets.iter().any(|(who, _)| **who == f.subject) && !must.contains(&f.id))
            .map(|f| s(&f.id))
            .collect();
        if must.len() != targets.len() || (kind == "change" && must[0] == must[1]) {
            must.clear();
        }
        let id = format!("xp{:06}", self.keys.len() + 1);
        self.stream.push(obj(vec![
            ("t", s("probe")),
            ("id", s(&id)),
            ("at", Value::Int(at)),
            ("period", Value::Int(period)),
            ("kind", s(kind)),
            ("text", s(&text)),
            ("words", s(if indirect { "paraphrase" } else { "direct" })),
        ]));
        self.keys.push(obj(vec![
            ("t", s("key")),
            ("probe", s(&id)),
            ("slot", s("residence")),
            ("abstain", Value::Bool(must.is_empty())),
            (
                "must",
                Value::List(must.into_iter().map(Value::Str).collect()),
            ),
            ("must_not", Value::List(versions)),
        ]));
    }
}

/// Add a history of moves with its own ids, and paired direct and
/// paraphrased questions at the ordinary probe cuts.
pub fn generate_axes(params: &Params) -> Person {
    let mut person = generate(params);
    let mut extra = Extra::new(params);
    let mut keys = vec![];
    let mut front = vec![];
    let mut last = None;
    let mut pending = None;
    let mut asked = None;
    for mut row in person.records {
        if row.str("t") != "event" {
            if let Some(p) = pending.take() {
                let time = person.clock.at(p, 0);
                if p == 0 {
                    extra.move_in(0, p, time + 1);
                    extra.move_in(1, p, time + 2);
                } else if (p + 1) % params.probe_every == 0 || p + 1 == params.periods {
                    extra.move_in(0, p, time + 1);
                }
            }
        }
        match row.str("t") {
            "header" => {
                if let Value::Obj(fields) = &mut row {
                    fields.insert("axes_probes".to_owned(), Value::Bool(true));
                }
                front.push(row);
            }
            "fact" => front.push(row),
            "key" => keys.push(row),
            "turn" => {
                let p = row.int("period").expect("generated period");
                if last != Some(p) {
                    last = Some(p);
                    // Put new statements inside the first inter-turn gap.
                    // The next ordinary turn is at least 900 seconds away.
                    pending = Some(p);
                }
                extra.stream.push(row);
            }
            "probe" => {
                let p = row.int("period").expect("generated period");
                if asked != Some(p) {
                    asked = Some(p);
                    for kind in ["across", "past", "change"] {
                        for absent in [false, true] {
                            for paraphrase in [false, true] {
                                extra.ask(
                                    p,
                                    person.clock.at(p, params.turns),
                                    kind,
                                    absent,
                                    paraphrase,
                                );
                            }
                        }
                    }
                }
                extra.stream.push(row);
            }
            _ => extra.stream.push(row),
        }
    }
    front.extend(extra.homes.iter().map(|h| h.fact(params.periods)));
    front.append(&mut extra.stream);
    front.append(&mut keys);
    front.append(&mut extra.keys);
    let mut text = String::new();
    for row in &front {
        row.write(&mut text);
        text.push('\n');
    }
    person.records = front;
    person.text = text;
    person
}
