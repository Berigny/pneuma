//! E59-T02. Rebuild the ordinary, unfiltered probe's entire posting union
//! at its read cut. Never rank only the first 20 returned records.
use super::*;
use pneuma_grade::{ticks, tier};
use pneuma_recall::Verifier;
use std::cmp::Reverse;

#[derive(Default)]
struct Matched {
    // Query-local offsets only. No words or term ids reach the output.
    words: Vec<usize>,
    rarest: usize,
}

impl Matched {
    fn add(&mut self, word: usize, frequency: usize) {
        if self.words.is_empty() || frequency < self.rarest {
            self.rarest = frequency;
        }
        self.words.push(word);
    }
}

struct Eligible<'a> {
    id: &'a RecordId,
    tier: Option<u8>,
    held: Matched,
}

impl Eligible<'_> {
    fn key(&self) -> (Reverse<Option<u8>>, Reverse<usize>, usize, &str) {
        (
            Reverse(self.tier),
            Reverse(self.held.words.len()),
            self.held.rarest,
            self.id.as_str(),
        )
    }
}

pub(super) fn compare(
    v: &VaultArm,
    p: &Probe,
    base: &Answer,
) -> Result<(Answer, Value), HarnessError> {
    let q = Query::new(&p.text);
    let scope = v.caller.read_scope();
    let distinct: BTreeSet<_> = terms(&q.text).into_iter().collect();
    let mut held: BTreeMap<&RecordId, Matched> = BTreeMap::new();
    for (n, term) in distinct.iter().enumerate() {
        if let Some(posting) = v.index.lookup(&scope, &v.index.term_id(term)) {
            let frequency = posting.len();
            for id in posting {
                held.entry(id).or_default().add(n, frequency);
            }
        }
    }
    let docs = v
        .records_of
        .iter()
        .flatten()
        .filter(|id| v.index.doc(id).is_some_and(|doc| doc.scope == scope))
        .count();
    let windows = &pneuma_decide::shipped()
        .map_err(fail("decay"))?
        .decay
        .windows;
    let now = period_of(ts(p.at));
    let mut eligible = vec![];
    for (id, matched) in held {
        let (Some(view), Some(_)) = (v.state.record(id), v.index.doc(id)) else {
            continue;
        };
        if view.written > now {
            continue;
        }
        let fade = ticks(&view.history, now.0, windows).map_err(fail("ticks"))?;
        if skip_states(
            view.graded.grade,
            now.0 - view.written.0,
            fade,
            view.matched,
            view.erased,
            view.withdrawn,
            windows,
        )
        .is_empty()
        {
            eligible.push(Eligible {
                id,
                tier: tier(view.graded.grade),
                held: matched,
            });
        }
    }
    let vault = v.vault()?;
    let mut verified = BTreeMap::new();
    let mut check = |id: &RecordId| -> Result<bool, HarnessError> {
        if let Some(ok) = verified.get(id) {
            return Ok(*ok);
        }
        let ok = vault.verified(id).map_err(fail("order-verify"))?;
        verified.insert(id.clone(), ok);
        Ok(ok)
    };
    // An unfiltered query is the only kind the harness issues. Reproduce
    // its shipped order first. Any unstated filter or drift stops the run.
    eligible.sort_by_key(|c| Reverse(c.tier)); // stable over the id-ordered map
    let mut before = Vec::new();
    for c in &eligible {
        if check(c.id)? {
            before.push(c.id.as_str());
        }
        if before.len() == q.limit as usize {
            break;
        }
    }
    if before != base.ids {
        return Err(bad(
            "order",
            "candidate reconstruction disagrees with recall",
        ));
    }
    eligible.sort_by(|a, b| a.key().cmp(&b.key()));
    let texts = Texts(vault);
    let mut a = Answer::default();
    let mut reached = BTreeSet::new();
    let mut best = 0;
    let mut rarest = docs;
    for c in &eligible {
        if !check(c.id)? {
            continue;
        }
        let &t = v
            .turn_of
            .get(c.id.as_str())
            .ok_or_else(|| bad("order", "unmapped record"))?;
        let parts = texts
            .parts(c.id)
            .map_err(fail("order-text"))?
            .ok_or_else(|| bad("order", "missing text"))?;
        a.bytes += parts.iter().map(|(_, s)| s.len() as u64).sum::<u64>();
        a.ids.push(c.id.as_str().to_owned());
        a.items.push(Item::Turn(t));
        best = best.max(c.held.words.len());
        rarest = rarest.min(c.held.rarest);
        reached.extend(c.held.words.iter().copied());
        if a.ids.len() == q.limit as usize {
            break;
        }
    }
    let record = obj(vec![
        ("t", s("order")),
        ("probe", s(&p.id)),
        ("docs", Value::Int(docs as u64)),
        ("terms", Value::Int(distinct.len() as u64)),
        ("eligible", Value::Int(eligible.len() as u64)),
        ("best", Value::Int(best as u64)),
        ("union", Value::Int(reached.len() as u64)),
        ("rarest", Value::Int(rarest as u64)),
    ]);
    Ok((a, record))
}
