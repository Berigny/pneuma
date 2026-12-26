//! Shadow reads against the fold immediately before the vault writes its
//! ordinary use event. No trial gets to change another trial's history.
use super::*;

#[cfg(feature = "layout-measure")]
#[path = "layouts.rs"]
mod layouts;
use pneuma_lasting_facts::{
    bridge, brief, derived as d, lasting, prompt_pairs as pp, valid_time as vt,
};

/// A single additional reader. The matrix runs all readers at identical cuts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Prototype {
    Order,
    Prompts,
    Graded,
    Unwitnessed,
    Derived,
    Time,
    Lasting,
    Brief,
    Bridge,
    All,
    /// E59-T09: checked facts under the predicate revision, with the
    /// shipped decay and E52-T03's rules as they are.
    Stated,
    /// The same, kept under the revision's lasting list.
    StatedLasting,
    /// The same again, with a replacing statement taken at its word.
    StatedReplace,
    /// E59-T10: a fact rests on the person's own witnessed prompt and the
    /// reply that confirms it, and only the person's own opening words
    /// replace. A topic in doubt is served with its mark.
    Paired,
    /// The same, with a topic in doubt answered with nothing.
    PairedHeld,
}
impl Prototype {
    /// E59-T09's three readers. They are not part of the matrix.
    pub const STATED: [Self; 3] = [Self::Stated, Self::StatedLasting, Self::StatedReplace];
    /// E59-T10's two readers. They are not part of the matrix.
    pub const PAIRED: [Self; 2] = [Self::Paired, Self::PairedHeld];
    pub const ALL: [Self; 9] = [
        Self::Prompts,
        Self::Graded,
        Self::Unwitnessed,
        Self::Derived,
        Self::Time,
        Self::Lasting,
        Self::Brief,
        Self::Bridge,
        Self::All,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Order => "word-order",
            Self::Prompts => "prompts",
            Self::Graded => "graded",
            Self::Unwitnessed => "unwitnessed",
            Self::Derived => "derived",
            Self::Time => "time",
            Self::Lasting => "lasting",
            Self::Brief => "brief",
            Self::Bridge => "bridge",
            Self::All => "all-six",
            Self::Stated => "stated",
            Self::StatedLasting => "stated-lasting",
            Self::StatedReplace => "stated-replace",
            Self::Paired => "paired",
            Self::PairedHeld => "paired-held",
        }
    }
    fn stated(self) -> bool {
        Self::STATED.contains(&self)
    }
    fn paired(self) -> bool {
        Self::PAIRED.contains(&self)
    }
    /// Whether the arm reads checked facts under the predicate revision.
    fn checked(self) -> bool {
        self.stated() || self.paired()
    }
    fn prompts(self) -> bool {
        matches!(
            self,
            Self::Prompts | Self::Graded | Self::Unwitnessed | Self::All
        )
    }
}

struct Arm {
    kind: Prototype,
    rows: Vec<Row>,
    lines: Vec<Value>,
    standalone: u64,
    attached: u64,
    served_facts: u64,
    attempts: u64,
    /// E59-T09: probes whose question the closed list holds, those of
    /// them answered with nothing, and of those the ones where a value
    /// holds but has faded and the ones where no value is decided.
    placed: u64,
    silent: u64,
    faded: u64,
    undecided: u64,
    /// E59-T10: probes the reply-only reading answers and the paired one
    /// does not, by cause; those it answers alone; those served in doubt;
    /// and the asked facts with no pair, by reason.
    lost: [u64; 3],
    gained: u64,
    doubt: u64,
    doubt_later: u64,
    unpaired: BTreeMap<paired::Unpaired, u64>,
}

pub(super) struct Trials {
    arms: Vec<Arm>,
    budget: u64,
    prompts: BTreeMap<&'static str, pp::PromptIndex>,
    // The scripted transcript is supplied independently of the vault.
    prompt_of: BTreeMap<RecordId, usize>,
    copies: u64,
    scanned: Seq,
    turn_count: u64,
    candidates: Vec<RecordId>,
    seen: BTreeSet<String>,
    pasted: BTreeSet<String>,
    rules: Option<pneuma_rules::Compiled>,
    stated: stated::Reader,
    /// Untainted turns the hook captured that the script says state a fact.
    stating: u64,
    paired: paired::Reader,
}

impl Trials {
    pub(super) fn new(
        kinds: &[Prototype],
        v: &VaultArm,
        budget: u64,
    ) -> Result<Self, HarnessError> {
        let mut arms = Vec::new();
        let mut prompts = BTreeMap::new();
        let key = v.vault()?.term_key();
        for &kind in kinds {
            if arms.iter().any(|a: &Arm| a.kind == kind) {
                return Err(bad("prototype", "duplicate arm"));
            }
            if kind.paired() {
                // A prompt's grade and standing come from the graded index.
                prompts
                    .entry("graded")
                    .or_insert_with(|| pp::PromptIndex::graded(key));
            }
            if kind.prompts() {
                let name = if kind == Prototype::All {
                    "graded"
                } else {
                    kind.name()
                };
                prompts.entry(name).or_insert_with(|| {
                    if kind == Prototype::Prompts {
                        pp::PromptIndex::new(key)
                    } else {
                        pp::PromptIndex::graded(key)
                    }
                });
            }
            arms.push(Arm {
                kind,
                rows: vec![],
                lines: vec![],
                standalone: 0,
                attached: 0,
                served_facts: 0,
                attempts: 0,
                placed: 0,
                silent: 0,
                faded: 0,
                undecided: 0,
                lost: [0; 3],
                gained: 0,
                doubt: 0,
                doubt_later: 0,
                unpaired: BTreeMap::new(),
            });
        }
        let rules = if kinds
            .iter()
            .any(|k| (!k.prompts() && *k != Prototype::Order) || *k == Prototype::All)
        {
            Some(vt::candidate().map_err(fail("valid-time"))?)
        } else {
            None
        };
        Ok(Self {
            arms,
            budget,
            prompts,
            prompt_of: BTreeMap::new(),
            copies: 0,
            scanned: Seq(0),
            turn_count: 0,
            candidates: vec![],
            seen: BTreeSet::new(),
            pasted: BTreeSet::new(),
            rules,
            stated: stated::Reader::default(),
            stating: 0,
            paired: paired::Reader::default(),
        })
    }

    fn update(&mut self, v: &VaultArm, script: &Script) -> Result<(), HarnessError> {
        let vault = v.vault()?;
        let texts = Texts(vault);
        let from = d::Sources {
            standing: &v.state,
            texts: &texts,
            verify: vault,
        };
        // A record's text is immutable. Only recheck candidate records on
        // later probes. Withdrawal and erasure are terminal in this script.
        let mut copies = script
            .turns
            .iter()
            .enumerate()
            .filter(|(_, t)| t.path == "hook")
            .skip(self.prompt_of.len());
        let start = self.scanned;
        for item in FactLog::upto(vault.facts(), v.state.head())
            .iter()
            .filter(|i| i.seq > start)
        {
            for index in self.prompts.values_mut() {
                index.apply(item, &texts).map_err(fail("prompt-index"))?;
            }
            if item.record.kind == Kind::Prompt && !self.prompts.is_empty() {
                let (n, t) = copies
                    .next()
                    .ok_or_else(|| bad("transcript", "unexpected prompt"))?;
                self.prompt_of.insert(item.id.clone(), n);
                if let Some(index) = self.prompts.get_mut("graded") {
                    if !index.transcript(vault, &item.id, t.text.as_bytes()) {
                        return Err(bad("transcript", "copy did not verify"));
                    }
                    self.copies += 1;
                }
                self.paired.witness(vault, &item.id, t.text.as_bytes());
            }
            if item.record.kind == Kind::Turn && self.arms.iter().any(|a| a.kind.checked()) {
                let turn = v
                    .turn_of
                    .get(item.id.as_str())
                    .ok_or_else(|| bad("trial", "source without a turn"))?;
                let turn = &script.turns[*turn];
                self.stating +=
                    u64::from(turn.path == "hook" && !turn.tainted && !turn.states.is_empty());
                self.stated.note(&item.id, turn.path.as_str(), &from)?;
                if self.arms.iter().any(|a| a.kind.paired()) {
                    self.paired.note(&item.id, turn.path.as_str(), &from)?;
                }
            }
            if item.record.kind == Kind::Turn && self.rules.is_some() {
                self.turn_count += 1;
                let claims = vt::read(&item.id, &vt::DATED, &from).map_err(fail("read-facts"))?;
                if !claims.is_empty() {
                    let turn = v
                        .turn_of
                        .get(item.id.as_str())
                        .ok_or_else(|| bad("trial", "source without a turn"))?;
                    let path = script.turns[*turn].path.as_str();
                    // The paste path contains both sides of the chat. Count
                    // matches there, but do not treat them as witnessed.
                    for c in claims {
                        self.seen.insert(c.fact.id());
                        if path == "paste" {
                            self.pasted.insert(c.fact.id());
                        }
                    }
                    if path == "hook" {
                        self.candidates.push(item.id.clone());
                    }
                }
            }
        }
        self.scanned = v.state.head();
        Ok(())
    }

    pub(super) fn score(
        &mut self,
        v: &VaultArm,
        script: &Script,
        p: &Probe,
        base: &Recalled,
        ordinary: &Answer,
    ) -> Result<(), HarnessError> {
        if self.arms.is_empty() {
            return Ok(());
        }
        self.update(v, script)?;
        let vault = v.vault()?;
        let texts = Texts(vault);
        let sources = d::Sources {
            standing: &v.state,
            texts: &texts,
            verify: vault,
        };
        let mut derived = Vec::new();
        for id in &self.candidates {
            derived.extend(d::derive(id, &d::PREDICATES, &sources).map_err(fail("derive"))?);
        }
        let now = ts(p.at);
        let period = period_of(now);
        let resolution = if let Some(rules) = &self.rules {
            let known = vt::Known::read(&self.candidates, &vt::DATED, &sources)
                .map_err(fail("read-time"))?;
            Some(
                vt::resolve(
                    &known,
                    vt::Question {
                        day: p.period * 4,
                        known: v.state.head(),
                    },
                    rules,
                )
                .map_err(fail("resolve"))?,
            )
        } else {
            None
        };
        let current = |a: &d::Accepted| resolution.as_ref().is_some_and(|r| r.is_current(&a.fact));
        let q = Query::new(&p.text);
        let mut pairs = BTreeMap::new();
        let wanted = self.arms.iter().any(|a| a.kind.prompts());
        for (name, index) in self.prompts.iter().filter(|_| wanted) {
            let found = pp::pair_recall(&v.index, index, &v.state, vault, &q, &v.caller, now)
                .map_err(fail("pairs"))?
                .map_err(fail("refused-pairs"))?;
            pairs.insert(*name, found.pairs);
        }
        let mut active = vec![];
        let mut ordinary_facts = vec![];
        for fact in &derived {
            let rules = lasting::Rules {
                lasting: &lasting::LASTING,
                predicates: &d::PREDICATES,
                windows: &pneuma_decide::shipped()
                    .map_err(fail("rules"))?
                    .decay
                    .windows,
            };
            let reads = lasting::Reads {
                records: &v.state,
                superseded: &lasting::NoneSuperseded,
            };
            let fade = lasting::fade(fact, &rules, &reads, period).map_err(fail("fade"))?;
            if fade.shipped_in() {
                ordinary_facts.push(fact.clone());
            }
            if current(fact) && fade.is_in() {
                active.push(fact.clone());
            }
        }
        let held = if self.arms.iter().any(|a| a.kind.checked()) {
            let rules = self
                .rules
                .as_ref()
                .ok_or_else(|| bad("stated", "no rule set"))?;
            self.stated.read(v, &sources, rules, p.period * 4, period)?
        } else {
            Vec::new()
        };
        let (pairings, others) = if self.arms.iter().any(|a| a.kind.paired()) {
            let index = self
                .prompts
                .get("graded")
                .ok_or_else(|| bad("paired", "no prompt index"))?;
            (
                self.paired.read(&held, v, index, &sources, period)?,
                self.paired.others(&sources)?,
            )
        } else {
            (Vec::new(), Vec::new())
        };
        // Intersect only after the two source readers see the whole cut.
        // Keep every source of doubt, even when an index would omit it.
        #[cfg(feature = "layout-measure")]
        let (held, pairings) = if self.arms.iter().any(|arm| arm.kind.checked()) {
            let ids = layouts::select(v, &p.text, &held)?;
            let asked = brief::Asked {
                scope: v.caller.read_scope(),
                now: period,
                budget: self.budget,
            };
            let ordinary = layouts::briefs(v, &p.text, &asked, base, &held, false)?;
            let widened = layouts::briefs(v, &p.text, &asked, base, &held, true)?;
            for (arm, answer) in [("shipped-brief", ordinary), ("ranged-brief", widened)] {
                let (line, _) = score(script, p, arm, &answer);
                let mut shown = String::new();
                line.write(&mut shown);
                eprintln!("scored {shown}");
            }
            (layouts::keep(held, &ids), layouts::keep(pairings, &ids))
        } else {
            (held, pairings)
        };
        let mut bridged = None;
        for arm in &mut self.arms {
            if arm.kind.paired() {
                let kind = arm.kind;
                let mut a = ordinary.clone();
                if let Some(predicate) = stated::asks(&p.text) {
                    arm.placed += 1;
                    a = Answer::default();
                    let asked: Vec<(&stated::Held, &paired::Pairing)> = held
                        .iter()
                        .zip(&pairings)
                        .filter(|(h, _)| h.accepted.fact.predicate == predicate)
                        .collect();
                    for (_, pairing) in &asked {
                        if let Err(why) = pairing.own {
                            *arm.unpaired.entry(why).or_default() += 1;
                        }
                    }
                    // What E59-T09's widest reader serves: the reply alone,
                    // its own words taken as a replacement.
                    let alone = asked.iter().any(|(h, _)| h.by_word && h.lasting);
                    // Only a pair is a fact, and only the person's opening
                    // words replace. A value the dated rules decide stands
                    // as they decide it.
                    let facts: Vec<(&stated::Held, bool)> = asked
                        .iter()
                        .filter_map(|(h, pairing)| pairing.own.ok().map(|replaces| (*h, replaces)))
                        .collect();
                    let said: Vec<stated::Said<'_>> = facts
                        .iter()
                        .map(|(h, replaces)| stated::Said {
                            subject: &h.accepted.fact.subject,
                            predicate: &h.accepted.fact.predicate,
                            value: &h.accepted.fact.value,
                            seq: h.seq,
                            replaces: *replaces,
                        })
                        .collect();
                    let by_word = stated::by_word(&said);
                    let dated = facts.iter().any(|(h, _)| h.strict);
                    let holds: Vec<&stated::Held> = facts
                        .iter()
                        .zip(by_word)
                        .filter(|((h, _), word)| if dated { h.strict } else { *word })
                        .map(|((h, _), _)| *h)
                        .collect();
                    let kept = |h: &stated::Held| {
                        asked
                            .iter()
                            .any(|(x, pairing)| std::ptr::eq(*x, h) && pairing.kept)
                    };
                    let mut newest: BTreeMap<&str, &stated::Held> = BTreeMap::new();
                    for h in holds.iter().copied().filter(|h| kept(h)) {
                        let slot = newest.entry(h.accepted.fact.value.as_str()).or_insert(h);
                        if h.seq > slot.seq {
                            *slot = h;
                        }
                    }
                    // A record that supports no fact replaces nothing. One
                    // that gives another value puts the topic in doubt: a
                    // paste, a card, or a reply with no pair.
                    let served: BTreeSet<&str> = newest.keys().copied().collect();
                    let last = newest.values().map(|h| h.seq).max();
                    let mut differs: Vec<Seq> = others
                        .iter()
                        .filter(|o| o.predicate == predicate && !served.contains(o.value.as_str()))
                        .map(|o| o.seq)
                        .collect();
                    differs.extend(
                        asked
                            .iter()
                            .filter(|(h, pairing)| {
                                pairing.own.is_err()
                                    && !served.contains(h.accepted.fact.value.as_str())
                            })
                            .map(|(h, _)| h.seq),
                    );
                    let doubt = !served.is_empty() && !differs.is_empty();
                    let later = doubt && differs.iter().any(|seq| Some(*seq) > last);
                    arm.doubt += u64::from(doubt);
                    arm.doubt_later += u64::from(later);
                    let withheld = kind == Prototype::PairedHeld && later;
                    if !withheld {
                        for h in newest.values() {
                            add_fact(&mut a, v, &h.accepted)?;
                            arm.served_facts += 1;
                        }
                    }
                    let cause = if !newest.is_empty() {
                        if !alone {
                            arm.gained += 1;
                        }
                        ""
                    } else {
                        arm.silent += 1;
                        if !alone {
                            ""
                        } else if facts.is_empty() {
                            arm.lost[0] += 1;
                            "unpaired"
                        } else if !holds.is_empty() {
                            arm.lost[1] += 1;
                            "grade"
                        } else {
                            arm.lost[2] += 1;
                            "undecided"
                        }
                    };
                    arm.lines.push(obj(vec![
                        ("t", s("paired")),
                        ("probe", s(&p.id)),
                        ("arm", s(kind.name())),
                        ("values", Value::Int(newest.len() as u64)),
                        ("reply_alone", Value::Bool(alone)),
                        ("lost", s(cause)),
                        ("doubt", Value::Bool(doubt)),
                        ("doubt_later", Value::Bool(later)),
                        ("withheld", Value::Bool(withheld)),
                    ]));
                }
                let (line, row) = score(script, p, kind.name(), &a);
                arm.lines.push(line);
                arm.rows.push(row);
                continue;
            }
            if arm.kind.stated() {
                let kind = arm.kind;
                // A question the closed list does not hold gets the
                // ordinary answer. One it holds gets checked facts only,
                // and nothing when none holds.
                let mut a = ordinary.clone();
                if let Some(predicate) = stated::asks(&p.text) {
                    arm.placed += 1;
                    a = Answer::default();
                    let holds = |h: &stated::Held| {
                        if kind == Prototype::StatedReplace {
                            h.by_word
                        } else {
                            h.strict
                        }
                    };
                    let kept = |h: &stated::Held| {
                        if kind == Prototype::Stated {
                            h.shipped
                        } else {
                            h.lasting
                        }
                    };
                    let asked: Vec<&stated::Held> = held
                        .iter()
                        .filter(|h| h.accepted.fact.predicate == predicate)
                        .collect();
                    // One line for each value, from the newest record
                    // that states it.
                    let mut newest: BTreeMap<&str, &stated::Held> = BTreeMap::new();
                    for h in asked.iter().copied().filter(|h| holds(h) && kept(h)) {
                        let slot = newest.entry(h.accepted.fact.value.as_str()).or_insert(h);
                        if h.seq > slot.seq {
                            *slot = h;
                        }
                    }
                    for h in newest.values() {
                        add_fact(&mut a, v, &h.accepted)?;
                        arm.served_facts += 1;
                    }
                    if newest.is_empty() {
                        arm.silent += 1;
                        if asked.iter().any(|h| holds(h)) {
                            arm.faded += 1;
                        } else if !asked.is_empty() {
                            arm.undecided += 1;
                        }
                    }
                }
                let (line, row) = score(script, p, kind.name(), &a);
                arm.lines.push(line);
                arm.rows.push(row);
                continue;
            }
            if arm.kind == Prototype::Order {
                let (a, order) = super::order::compare(v, p, ordinary)?;
                let (line, row) = score(script, p, arm.kind.name(), &a);
                arm.lines.extend([order, line]);
                arm.rows.push(row);
                continue;
            }
            let mut a = ordinary.clone();
            let mut hits = base.hits.clone();
            let mut attachments = BTreeMap::new();
            let mut alone = Vec::new();
            let kind = arm.kind;
            if kind.prompts() {
                hits.clear();
                let name = if kind == Prototype::All {
                    "graded"
                } else {
                    kind.name()
                };
                for pair in &pairs[name] {
                    match pair {
                        pp::Pair::Reply {
                            reply,
                            prompt,
                            siblings,
                            ..
                        } => {
                            if let pp::Attached::Prompt(part) = prompt {
                                attachments.insert(reply.record.clone(), part.record.clone());
                            }
                            for r in std::iter::once(reply).chain(siblings) {
                                hits.push(pneuma_recall::Hit {
                                    record: r.record.clone(),
                                    why: vec![],
                                });
                            }
                        }
                        pp::Pair::Prompt { prompt, .. } => alone.push(prompt.record.clone()),
                    }
                }
                a = Answer::default();
                for h in &hits {
                    push_turn(&mut a, v, &h.record, bytes(&texts, &h.record)?)?;
                }
            }
            if matches!(
                kind,
                Prototype::Derived | Prototype::Time | Prototype::Lasting
            ) {
                let words = terms(&p.text);
                let facts = if kind == Prototype::Lasting {
                    &active
                } else {
                    &ordinary_facts
                };
                for fact in facts {
                    if kind == Prototype::Time && !current(fact) {
                        continue;
                    }
                    if ![&fact.fact.subject, &fact.fact.predicate, &fact.fact.value]
                        .iter()
                        .flat_map(|text| terms(text))
                        .any(|w| words.contains(&w))
                    {
                        continue;
                    }
                    // A derived item can only carry the assertion of its
                    // own source. The generated turns state at most one.
                    if a.ids.contains(&fact.cited[0].record.as_str().to_owned()) {
                        continue;
                    }
                    add_fact(&mut a, v, fact)?;
                    arm.served_facts += 1;
                }
            }
            if matches!(kind, Prototype::Brief | Prototype::All) {
                let asked = brief::Asked {
                    scope: v.caller.read_scope(),
                    now: period,
                    budget: self.budget,
                };
                let reads = brief::Reads {
                    state: &v.state,
                    index: &v.index,
                    texts: &texts,
                    verify: vault,
                    list: &d::PREDICATES,
                };
                let eligible = if kind == Prototype::All {
                    &active
                } else {
                    &ordinary_facts
                };
                let (lasting, project): (Vec<_>, Vec<_>) = eligible
                    .iter()
                    .filter(|f| current(f))
                    .cloned()
                    .partition(|f| lasting::LASTING.holds(&f.fact.predicate));
                let conflicts: Vec<_> = resolution
                    .iter()
                    .flat_map(|r| r.open_conflicts())
                    .map(|topic| brief::Conflict {
                        sides: ordinary_facts
                            .iter()
                            .filter(|a| {
                                a.fact.subject == topic.subject
                                    && a.fact.predicate == topic.predicate
                            })
                            .cloned()
                            .collect(),
                    })
                    .collect();
                let given = brief::Given {
                    conflicts: &conflicts,
                    lasting: &lasting,
                    project: &project,
                    hits: &hits,
                };
                let brief = brief::assemble(&asked, &brief::SHARES, &given, &reads)
                    .map_err(fail("brief"))?;
                a = Answer::default();
                for item in &brief.placed {
                    match &item.rests {
                        brief::Rests::Hit { record, .. } => push_turn(&mut a, v, record, 0)?,
                        brief::Rests::Fact(f) => {
                            add_fact(&mut a, v, f)?;
                            arm.served_facts += 1;
                        }
                        brief::Rests::Conflict(fs) => {
                            for f in fs {
                                add_fact(&mut a, v, f)?;
                                arm.served_facts += 1;
                            }
                        }
                    }
                }
                a.bytes = brief.shown().len() as u64;
            }
            for (reply, id) in attachments {
                if a.ids.iter().any(|i| i == reply.as_str()) {
                    let cost = bytes(&texts, &id)?;
                    if kind == Prototype::All && tokens(a.bytes + cost) > self.budget {
                        continue;
                    }
                    a.bytes += cost;
                    a.ids.push(id.as_str().to_owned());
                    arm.attached += 1;
                }
            }
            // A standalone prompt is visible in the prompt trial. It
            // cannot enter a brief as evidence for a fact.
            if kind != Prototype::All {
                for id in alone {
                    a.items.push(Item::Prompt(self.prompt_of[&id]));
                    a.ids.push(id.as_str().to_owned());
                    a.bytes += bytes(&texts, &id)?;
                    arm.standalone += 1;
                }
            }
            if matches!(kind, Prototype::Bridge | Prototype::All)
                && hits.is_empty()
                && a.items.is_empty()
            {
                arm.attempts += 1;
                if bridged.is_none() {
                    let standing = |a: &d::Accepted, _: Timestamp| {
                        Ok(
                            if current(a)
                                && a.cited
                                    .iter()
                                    .all(|source| self.candidates.contains(&source.record))
                            {
                                bridge::Held::Current
                            } else {
                                bridge::Held::Not("not-current")
                            },
                        )
                    };
                    let model = TestModel::new();
                    let settings = bridge::Settings {
                        model: &model,
                        floor: Hundredths::new(1).ok_or_else(|| bad("bridge", "floor"))?,
                        limit: bridge::LIMIT,
                        list: &d::PREDICATES,
                        current: &standing,
                    };
                    let reads = bridge::Reads {
                        ix: &v.index,
                        state: &v.state,
                        texts: &texts,
                        verify: vault,
                    };
                    let asked = bridge::Asked::of(&q, &v.caller, now);
                    let proposed = bridge::propose(&reads, &p.text, &asked, &settings)
                        .map_err(fail("propose"))?;
                    bridged = Some(
                        bridge::confirm(&reads, &asked, &proposed.proposals, &settings)
                            .map_err(fail("confirm"))?,
                    );
                }
                if let Some(checked) = &bridged {
                    for f in &checked.facts {
                        if kind == Prototype::All
                            && tokens(a.bytes + f.accepted.fact.text().len() as u64) > self.budget
                        {
                            continue;
                        }
                        add_fact(&mut a, v, &f.accepted)?;
                        arm.served_facts += 1;
                    }
                }
            }
            let (line, row) = score(script, p, kind.name(), &a);
            arm.lines.push(line);
            arm.rows.push(row);
        }
        Ok(())
    }
    pub(super) fn finish(self, lines: &mut Vec<Value>) {
        for arm in self.arms {
            let kind = arm.kind;
            if kind.stated() {
                lines.push(obj(vec![
                    ("t", s("prototype")),
                    ("arm", s(kind.name())),
                    ("predicates", s(stated::PREDICATES.version)),
                    ("lasting", s(stated::LASTING.version)),
                    ("questions", s(stated::QUESTIONS_VERSION)),
                    ("turns_checked", Value::Int(self.turn_count)),
                    ("stating_turns", Value::Int(self.stating)),
                    ("sources", Value::Int(self.stated.sources())),
                    ("served_facts", Value::Int(arm.served_facts)),
                    ("placed", Value::Int(arm.placed)),
                    ("silent", Value::Int(arm.silent)),
                    ("silent_faded", Value::Int(arm.faded)),
                    ("silent_undecided", Value::Int(arm.undecided)),
                ]));
                lines.extend(arm.lines);
                summaries(kind.name(), &arm.rows, lines);
                continue;
            }
            if kind.paired() {
                let mut fields = vec![
                    ("t", s("prototype")),
                    ("arm", s(kind.name())),
                    ("predicates", s(stated::PREDICATES.version)),
                    ("lasting", s(stated::LASTING.version)),
                    ("questions", s(stated::QUESTIONS_VERSION)),
                    ("says", s(paired::SAYS_VERSION)),
                    ("replaces", s(paired::OPENS_VERSION)),
                    ("turns_checked", Value::Int(self.turn_count)),
                    ("stating_turns", Value::Int(self.stating)),
                    ("sources", Value::Int(self.stated.sources())),
                    ("witnessed_prompts", Value::Int(self.paired.witnessed())),
                    ("served_facts", Value::Int(arm.served_facts)),
                    ("placed", Value::Int(arm.placed)),
                    ("silent", Value::Int(arm.silent)),
                    ("lost_unpaired", Value::Int(arm.lost[0])),
                    ("lost_grade", Value::Int(arm.lost[1])),
                    ("lost_undecided", Value::Int(arm.lost[2])),
                    ("gained", Value::Int(arm.gained)),
                    ("in_doubt", Value::Int(arm.doubt)),
                    ("in_doubt_later", Value::Int(arm.doubt_later)),
                ];
                for why in paired::Unpaired::ALL {
                    let n = arm.unpaired.get(&why).copied().unwrap_or(0);
                    fields.push((why.name(), Value::Int(n)));
                }
                lines.push(obj(fields));
                lines.extend(arm.lines);
                summaries(kind.name(), &arm.rows, lines);
                continue;
            }
            let derives = (!kind.prompts() && kind != Prototype::Order) || kind == Prototype::All;
            lines.push(obj(vec![
                ("t", s("prototype")),
                ("arm", s(kind.name())),
                (
                    "turns_checked",
                    Value::Int(if derives { self.turn_count } else { 0 }),
                ),
                (
                    "derived",
                    Value::Int(if derives { self.seen.len() as u64 } else { 0 }),
                ),
                (
                    "from_paste",
                    Value::Int(if derives { self.pasted.len() as u64 } else { 0 }),
                ),
                ("served_facts", Value::Int(arm.served_facts)),
                ("standalone", Value::Int(arm.standalone)),
                ("attached", Value::Int(arm.attached)),
                ("attempts", Value::Int(arm.attempts)),
                (
                    "copies",
                    Value::Int(if matches!(kind, Prototype::Graded | Prototype::All) {
                        self.copies
                    } else {
                        0
                    }),
                ),
            ]));
            lines.extend(arm.lines);
            summaries(kind.name(), &arm.rows, lines);
        }
    }
}

fn bytes(texts: &Texts<'_>, id: &RecordId) -> Result<u64, HarnessError> {
    let parts = texts
        .parts(id)
        .map_err(fail("trial-text"))?
        .ok_or_else(|| bad("trial-text", "missing live text"))?;
    Ok(parts.iter().map(|(_, part)| part.len() as u64).sum())
}
fn push_turn(a: &mut Answer, v: &VaultArm, id: &RecordId, cost: u64) -> Result<(), HarnessError> {
    let t = v
        .turn_of
        .get(id.as_str())
        .ok_or_else(|| bad("trial", "unmapped source"))?;
    a.items.push(Item::Turn(*t));
    a.ids.push(id.as_str().to_owned());
    a.bytes += cost;
    Ok(())
}
fn add_fact(a: &mut Answer, v: &VaultArm, f: &d::Accepted) -> Result<(), HarnessError> {
    let source = f
        .cited
        .first()
        .ok_or_else(|| bad("trial", "uncited fact"))?;
    push_turn(a, v, &source.record, f.fact.text().len() as u64)?;
    a.ids.push(f.fact.id());
    Ok(())
}
