//! One throwaway chat, with a new verification boundary on every turn.
//! A prompt is quoted as prior speech only. A generated answer can never
//! supply a statement about the person.
use super::*;
use crate::{obj, s};
use pneuma_lasting_facts::prompt_pairs::{
    pair_recall, Alone, Attached, Pair, Pairs, PromptIndex, PromptPart,
};
use pneuma_recall::Verifier;
use std::cell::Cell;
use std::time::Instant;

const START: u64 = 1_760_000_000;
const TOPICS: [&str; 6] = ["Alder", "Birch", "Cedar", "Drift", "Elm", "Fern"];
const SCRIPT: [&str; 10] = [
    "Alder tag is violet. Birch tag is coral. Cedar tag is amber. Drift tag is jade.",
    "Elm tag is lilac.",
    "What tag did I give Alder?",
    "Which tags did I give Alder and Elm?",
    "What were my tags for Alder and Birch?",
    "List my tags for Alder, Birch, Cedar and Drift in that order?",
    "What tag did I give Fern?",
    "Alder tag is silver.",
    "What tag did I give Alder?",
    "Which tags did I give Birch and Cedar?",
];

/// The inner paired reader already shares checks inside each lookup.
/// Only the shared arm can reuse the result between lookups.
struct Checks<'a> {
    source: &'a dyn Verifier,
    shared: bool,
    calls: Cell<u64>,
    seen: RefCell<BTreeMap<RecordId, bool>>,
}

impl<'a> Checks<'a> {
    fn new(source: &'a dyn Verifier, shared: bool) -> Self {
        Self {
            source,
            shared,
            calls: Cell::new(0),
            seen: RefCell::default(),
        }
    }
}

impl Verifier for Checks<'_> {
    fn verified(&self, id: &RecordId) -> Result<bool, RecallError> {
        if self.shared {
            if let Some(&result) = self.seen.borrow().get(id) {
                return Ok(result);
            }
        }
        self.calls.set(self.calls.get() + 1);
        let result = self.source.verified(id)?;
        if self.shared {
            self.seen.borrow_mut().insert(id.clone(), result);
        }
        Ok(result)
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Selection {
    lookups: Vec<Pairs>,
    reason: &'static str,
    quotes: Vec<Value>,
}

struct Chat {
    arm: VaultArm,
    prompts: PromptIndex,
    turns: BTreeMap<RecordId, usize>,
    _folder: tempfile::TempDir,
}

impl Chat {
    fn new() -> Result<Self, HarnessError> {
        Self::with_turns(SCRIPT.len())
    }

    fn with_turns(turns: usize) -> Result<Self, HarnessError> {
        let folder = tempfile::tempdir().map_err(fail("temp"))?;
        let arm = VaultArm::open(folder.path(), 66, START, turns)?;
        let prompts = PromptIndex::graded(arm.vault()?.term_key());
        let mut chat = Self {
            arm,
            prompts,
            turns: BTreeMap::new(),
            _folder: folder,
        };
        chat.sync()?;
        Ok(chat)
    }

    fn sync(&mut self) -> Result<(), HarnessError> {
        self.arm.catch_up()?;
        let v = self.arm.vault()?;
        let head = self.prompts.seq();
        for item in v
            .facts()
            .upto(Seq(u64::MAX))
            .iter()
            .filter(|i| i.seq > head)
        {
            self.prompts
                .apply(item, &Texts(v))
                .map_err(fail("prompts"))?;
        }
        Ok(())
    }

    fn capture(&mut self, i: usize, reply: &str) -> Result<Value, HarnessError> {
        self.capture_turn(i, SCRIPT[i], reply, i + 1 == SCRIPT.len())
    }

    fn capture_turn(
        &mut self,
        i: usize,
        words: &str,
        reply: &str,
        end: bool,
    ) -> Result<Value, HarnessError> {
        let turn = (i + 1).to_string();
        let session = hook_session("tags");
        let mut prompt = hook_turn(&session, &turn, words);
        prompt.prior = if i == 0 {
            Prior::First
        } else {
            Prior::Turn(i.to_string().into_bytes())
        };
        let a = &mut self.arm;
        let at = START + 10 * (i as u64 + 1);
        a.clock.set(at);
        let memory = a.memory.take().ok_or_else(|| bad("capture", "no memory"))?;
        let mut c = Capturer::resume(
            a.vault.as_mut().ok_or_else(|| bad("vault", "closed"))?,
            memory,
        )
        .map_err(fail("resume"))?
        .with_settings(CaptureSettings {
            idle_ms: Some(1000),
            person: Some(a.person.clone()),
        })
        .map_err(fail("settings"))?;
        // This scripted client observes the reply at stop. A display witness
        // is unavailable. The prompt transcript is separate from the reply.
        let before = self.prompts.seq();
        for event in [
            HookEvent::PromptSubmitted(prompt),
            HookEvent::ReplyStopped(hook_turn(&session, &turn, reply)),
            HookEvent::Tick(ts(at + 1)),
            HookEvent::Tick(ts(at + 3)),
        ] {
            c.on_event(event).map_err(fail("capture"))?;
        }
        if end {
            c.on_event(HookEvent::SessionEnded(session))
                .map_err(fail("end"))?;
        }
        a.memory = Some(c.detach());
        self.sync()?;
        let vault = self.arm.vault()?;
        let new_id = |kind| {
            let mut ids = vault
                .facts()
                .upto(Seq(u64::MAX))
                .iter()
                .filter(|x| x.seq > before && x.record.kind == kind)
                .map(|x| &x.id);
            match (ids.next(), ids.next()) {
                (Some(id), None) => Ok(id.clone()),
                _ => Err(bad("capture", "missing or duplicate receipt")),
            }
        };
        let p = new_id(Kind::Prompt)?;
        let r = new_id(Kind::Turn)?;
        if self.prompts.prompt_of(&r) != Some(&p)
            || !self.prompts.transcript(vault, &p, words.as_bytes())
            || !vault.verified(&r).map_err(fail("receipt"))?
            || !vault.verified(&p).map_err(fail("receipt"))?
        {
            return Err(bad("capture", "unverified pair"));
        }
        self.turns.insert(p.clone(), i + 1);
        Ok(obj(vec![
            ("prompt", s(p.as_str())),
            ("reply", s(r.as_str())),
        ]))
    }

    fn read(
        &self,
        question: &str,
        shared: bool,
        now: Timestamp,
    ) -> Result<(Selection, u64), HarnessError> {
        let v = self.arm.vault()?;
        let checks = Checks::new(v, shared);
        let mut selection = Selection {
            lookups: vec![],
            reason: "statement",
            quotes: vec![],
        };
        if question.ends_with('?') {
            selection.reason = "selected";
            // One scope, one instant and one immutable borrow. No future
            // turn, provider output, answer key or transcript in this path.
            for topic in question
                .split(|c: char| !c.is_ascii_alphabetic())
                .filter(|w| TOPICS.contains(w))
            {
                let hits = pair_recall(
                    &self.arm.index,
                    &self.prompts,
                    &self.arm.state,
                    &checks,
                    &Query::new(topic),
                    &self.arm.caller,
                    now,
                )
                .map_err(fail("recall"))?
                .map_err(|_| bad("recall", "refused"))?;
                let mut values = BTreeMap::new();
                for hit in &hits.pairs {
                    let Some(part) = source_prompt(hit) else {
                        continue;
                    };
                    let Some((grade, _)) = part.graded else {
                        continue;
                    };
                    if !part.person || part.terms == 0 {
                        continue;
                    }
                    let Some(&turn) = self.turns.get(&part.record) else {
                        continue;
                    };
                    let parts = Texts(v)
                        .parts(&part.record)
                        .map_err(fail("quote"))?
                        .ok_or_else(|| bad("quote", "lost source"))?;
                    for (_, text) in parts {
                        if !text.ends_with('.') {
                            continue;
                        }
                        for phrase in text.split_terminator('.').map(str::trim) {
                            if let Some(tag) = phrase.strip_prefix(&format!("{topic} tag is ")) {
                                if !tag.is_empty() && tag.bytes().all(|b| b.is_ascii_lowercase()) {
                                    values.entry(tag.to_owned()).or_insert_with(|| {
                                        obj(vec![
                                            ("source", s(part.record.as_str())),
                                            ("turn", Value::Int(turn as u64)),
                                            ("grade", s(grade.name())),
                                            ("text", s(&format!("{phrase}."))),
                                        ])
                                    });
                                }
                            }
                        }
                    }
                }
                if hits.pairs.len() >= pneuma_recall::LIMIT as usize {
                    selection.reason = "truncated";
                } else if values.len() > 1 {
                    selection.reason = "conflict";
                } else if let Some(value) = values.into_values().next() {
                    selection.quotes.push(value);
                } else {
                    selection.reason = "missing";
                }
                selection.lookups.push(hits);
            }
            if selection.lookups.is_empty() {
                selection.reason = "unknown";
            }
            if selection.reason != "selected" {
                selection.quotes.clear();
            }
        }
        Ok((selection, checks.calls.get()))
    }
}

fn source_prompt(pair: &Pair) -> Option<&PromptPart> {
    match pair {
        Pair::Reply {
            reply,
            prompt: Attached::Prompt(prompt),
            ..
        } if !reply.tainted => Some(prompt),
        Pair::Prompt {
            prompt,
            why: Alone::ReplyNotServed,
        } => Some(prompt),
        _ => None,
    }
}

pub mod blind;

#[cfg(test)]
mod turns;

fn timed(
    chat: &Chat,
    q: &str,
    shared: bool,
    now: Timestamp,
) -> Result<(Selection, u64, u64), HarnessError> {
    let start = Instant::now();
    let (selection, calls) = chat.read(q, shared, now)?;
    Ok((selection, calls, start.elapsed().as_nanos() as u64))
}

/// Run the fixed script. The host supplies only the answer to the current
/// prompt. No result from the read can be reused across this callback.
pub fn run(
    mode: &str,
    mut start_turn: impl FnMut() -> Result<(), HarnessError>,
    mut exchange: impl FnMut(Value) -> Result<String, HarnessError>,
    mut receipt: impl FnMut(Value) -> Result<(), HarnessError>,
) -> Result<(), HarnessError> {
    if !matches!(mode, "shared" | "normal" | "paired") {
        return Err(bad("mode", "unsupported"));
    }
    let mut chat = Chat::new()?;
    for (i, &question) in SCRIPT.iter().enumerate() {
        start_turn()?;
        let now = ts(START + 10 * (i as u64 + 1));
        let cut = chat.prompts.seq();
        let shared = mode == "shared" || (mode == "paired" && i % 2 == 1);
        let (sel, checks, ns) = timed(&chat, question, shared, now)?;
        let mut stats = vec![
            ("question", s(question)),
            ("turn", Value::Int(i as u64 + 1)),
            ("cut", s(&cut.0.to_string())),
            ("shared", Value::Bool(shared)),
            ("checks", Value::Int(checks)),
            ("readNs", Value::Int(ns)),
            ("lookups", Value::Int(sel.lookups.len() as u64)),
            ("reason", s(sel.reason)),
        ];
        if mode == "paired" {
            let (other, calls, time) = timed(&chat, question, !shared, now)?;
            if other != sel || cut != chat.prompts.seq() {
                return Err(bad("parity", "read changed"));
            }
            stats.push(("otherChecks", Value::Int(calls)));
            stats.push(("otherReadNs", Value::Int(time)));
        }
        stats.push(("quotes", Value::List(sel.quotes)));
        let reply = exchange(obj(stats))?;
        if reply.is_empty()
            || reply.len() > 128
            || !reply.bytes().all(|c| c == b' ' || c.is_ascii_graphic())
        {
            return Err(bad("provider", "invalid response"));
        }
        let start = Instant::now();
        let ids = chat.capture(i, &reply)?;
        receipt(obj(vec![
            ("ids", ids),
            ("captureNs", Value::Int(start.elapsed().as_nanos() as u64)),
        ]))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_ordered_hits_and_citations_with_fewer_checks_only_on_overlap(
    ) -> Result<(), HarnessError> {
        let mut chat = Chat::new()?;
        for (i, &q) in SCRIPT.iter().enumerate() {
            let now = ts(START + 10 * (i as u64 + 1));
            let (normal, a) = chat.read(q, false, now)?;
            let (shared, b) = chat.read(q, true, now)?;
            assert_eq!(normal, shared);
            let (repeated, c) = chat.read(q, true, now)?;
            assert_eq!((repeated, c), (shared, b));
            if matches!(i, 4 | 5 | 9) {
                assert!(a > b && b > 0);
            } else {
                assert_eq!(a, b);
            }
            let expected = [
                "statement",
                "statement",
                "selected",
                "selected",
                "selected",
                "selected",
                "missing",
                "statement",
                "conflict",
                "selected",
            ];
            assert_eq!(normal.reason, expected[i], "{q}");
            for quote in &normal.quotes {
                assert!(quote.int("turn").is_some_and(|n| n <= i as u64));
                assert!(!quote.str("text").contains("invented"));
            }
            // Neither the supposed missing statement nor a competing
            // statement from the generated side may settle a question.
            chat.capture(i, "Fern tag is invented. Birch tag is invented.")?;
        }
        Ok(())
    }

    #[test]
    fn failures_propagate_and_a_new_read_rechecks_the_same_id() -> Result<(), HarnessError> {
        struct Mutable(Cell<usize>);
        impl Verifier for Mutable {
            fn verified(&self, _: &RecordId) -> Result<bool, RecallError> {
                self.0.set(self.0.get() + 1);
                match self.0.get() {
                    1 => Err(RecallError::Texts),
                    2 => Ok(true),
                    _ => Ok(false),
                }
            }
        }
        let mut chat = Chat::new()?;
        chat.capture(0, "OK")?;
        let id = chat
            .turns
            .keys()
            .next()
            .ok_or_else(|| bad("test", "no prompt"))?;
        let source = Mutable(Cell::new(0));
        {
            let first = Checks::new(&source, true);
            assert!(first.verified(id).is_err());
            assert!(first.verified(id).map_err(fail("verify"))?);
            assert!(first.verified(id).map_err(fail("verify"))?);
            assert_eq!(first.calls.get(), 2);
        }
        assert!(!Checks::new(&source, true)
            .verified(id)
            .map_err(fail("verify"))?);
        Ok(())
    }

    #[test]
    fn matched_script_captures_the_same_pairs_and_withholds_missing_or_disputed_tags(
    ) -> Result<(), HarnessError> {
        let mut captures = Vec::new();
        let mut counts = Vec::new();
        for mode in ["normal", "shared", "paired"] {
            let mut ids = Vec::new();
            let mut calls = 0;
            let mut index = 0;
            run(
                mode,
                || Ok(()),
                |packet| {
                    let expected = [
                        "OK",
                        "OK",
                        "violet",
                        "violet, lilac",
                        "violet, coral",
                        "violet, coral, amber, jade",
                        "UNKNOWN",
                        "OK",
                        "UNKNOWN",
                        "coral, amber",
                    ];
                    assert_eq!(packet.int("turn"), Some(index as u64 + 1));
                    if index == 6 || index == 8 {
                        assert_eq!(packet.get("quotes"), Some(&Value::List(vec![])));
                    }
                    calls += packet
                        .int("checks")
                        .ok_or_else(|| bad("test", "no count"))?;
                    index += 1;
                    Ok(expected[index - 1].to_string())
                },
                |r| {
                    ids.push(r.get("ids").ok_or_else(|| bad("test", "no ids"))?.clone());
                    Ok(())
                },
            )?;
            assert_eq!(ids.len(), SCRIPT.len());
            captures.push(ids);
            counts.push(calls);
        }
        assert!(captures.windows(2).all(|w| w[0] == w[1]));
        assert_eq!(&counts[..2], &[27, 20]);
        Ok(())
    }
}
