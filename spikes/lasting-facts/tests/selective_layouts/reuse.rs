//! E65-T01. Test reuse of deterministic parsing within one synthetic vault.
//! Every contributing source must pass the current gate on every read.
use super::*;
use pneuma_lasting_facts::derived::{Standing, Standings};
use pneuma_lasting_facts::valid_time::Claim;

#[derive(Default)]
struct Parsed(BTreeMap<RecordId, (Standing, Vec<Claim>)>);

fn sources_at(w: &World) -> Vec<RecordId> {
    let log = w.vault().facts().upto(Seq(u64::MAX));
    assert_eq!(log.last().unwrap().seq, w.state.head());
    log.iter()
        .filter(|item| {
            item.record.kind == Kind::Turn
                && item.record.data.get("path").and_then(|p| p.as_text()) == Some("hook-stop")
        })
        .map(|item| item.id.clone())
        .collect()
}

// The grammar, caller and vault are fixed. Only direct, single-source claims
// are memoized. Recompute all exclusions, new material and rule decisions.
// An error drops the previous table, including entries not yet processed.
impl Parsed {
    fn read(&mut self, w: &World, gate: &dyn Verifier) -> Result<(Known, usize), RecallError> {
        let mut previous = std::mem::take(&mut self.0);
        let mut next = BTreeMap::new();
        let mut refresh = Vec::new();
        for id in sources_at(w) {
            let Some((then, claims)) = previous.remove(&id) else {
                refresh.push(id);
                continue;
            };
            if w.state.standing(&id) == Some(then) && gate.verified(&id)? {
                next.insert(id, (then, claims));
            } else {
                refresh.push(id);
            }
        }
        let reused = next.len();
        let mut known = Known::read(
            &refresh,
            &DATED,
            &Sources {
                standing: &w.state,
                texts: &Texts(w.vault()),
                verify: gate,
            },
        )?;
        let mut fresh: BTreeMap<RecordId, (Standing, Vec<Claim>)> = BTreeMap::new();
        // Never cache the outcome of a disagreement, or the absence of a
        // claim. A previously unreadable objection may become eligible.
        for claim in &known.claims {
            let [source] = claim.fact.rests_on.as_slice() else {
                unreachable!("direct hook claim")
            };
            let id = &source.record;
            fresh
                .entry(id.clone())
                .or_insert_with(|| (w.state.standing(id).unwrap(), Vec::new()))
                .1
                .push(claim.clone());
        }
        for (standing, claims) in next.values() {
            debug_assert!(!standing.erased && !standing.tainted && !standing.withdrawn);
            known.claims.extend(claims.iter().cloned());
        }
        known.claims.sort_by_cached_key(Claim::id);
        next.append(&mut fresh);
        self.0 = next;
        Ok((known, reused))
    }
}

fn full(w: &World, gate: &dyn Verifier) -> Known {
    Known::read(
        &sources_at(w),
        &DATED,
        &Sources {
            standing: &w.state,
            texts: &Texts(w.vault()),
            verify: gate,
        },
    )
    .unwrap()
}

// This comparison assumes an immutable synthetic vault during a single
// read. Construct a new verifier even for the same head. Errors propagate.
struct Once<'a> {
    gate: &'a dyn Verifier,
    results: std::cell::RefCell<BTreeMap<RecordId, bool>>,
}

impl<'a> Once<'a> {
    fn new(gate: &'a dyn Verifier) -> Self {
        Self {
            gate,
            results: Default::default(),
        }
    }
}

impl Verifier for Once<'_> {
    fn verified(&self, id: &RecordId) -> Result<bool, RecallError> {
        if let Some(&ok) = self.results.borrow().get(id) {
            return Ok(ok);
        }
        let ok = self.gate.verified(id)?;
        self.results.borrow_mut().insert(id.clone(), ok);
        Ok(ok)
    }
}

const ARMS: [&str; 4] = ["full", "reuse", "full_once", "reuse_once"];

fn exercise(groups: usize, round: usize) -> [u128; 8] {
    let mut caches: [Parsed; 2] = Default::default();
    let mut elapsed = [0u128; 8];
    let mut checks = [0; 4];
    let mut cuts = 0;
    let rules = valid_time::candidate().unwrap();
    let mut order = round;
    scenario(groups, false, |w, step, _| {
        let mut baseline = None;
        // Charge all arms for discovering the live sources and rechecking
        // them. Rotate the first reader. Timings exclude parity checks.
        for i in 0..4 {
            let arm = (order + i) % 4;
            let t = Instant::now();
            let gate = Gate::new(w);
            let (known, reused) = match arm {
                0 => (full(w, &gate), 0),
                1 => caches[0].read(w, &gate).unwrap(),
                2 => (full(w, &Once::new(&gate)), 0),
                _ => caches[1].read(w, &Once::new(&gate)).unwrap(),
            };
            elapsed[arm] += t.elapsed().as_nanos();
            let at = Question {
                day: DAY,
                known: w.state.head(),
            };
            let verdict = valid_time::resolve(&known, at, &rules).unwrap();
            elapsed[4 + arm] += t.elapsed().as_nanos();
            checks[arm] += gate.checks.get();
            if arm == 1 || arm == 3 {
                if matches!(step, Step::Duplicate | Step::Use | Step::NewUse) {
                    assert!(reused > 0);
                    assert!(gate.checks.get() >= reused);
                }
                if matches!(step, Step::Start | Step::Erase | Step::Replay) {
                    assert_eq!(reused, 0);
                }
            }
            let actual = (known, verdict);
            if let Some(expected) = &baseline {
                assert_eq!(expected, &actual, "different evidence at {step:?}");
            } else {
                baseline = Some(actual);
            }
        }
        order += 1;
        cuts += 1;
        // Synchronous disposal before the next operation (erasure or
        // replay). The trial owns the writer and never persists a cache.
        if matches!(step, Step::Taint | Step::Age) {
            for (j, cache) in caches.iter_mut().enumerate() {
                let t = Instant::now();
                *cache = Parsed::default();
                let cost = t.elapsed().as_nanos();
                elapsed[j * 2 + 1] += cost;
                elapsed[j * 2 + 5] += cost;
            }
        }
    });
    assert_eq!(cuts, 18);
    assert_eq!(checks[2], checks[3]);
    assert!(checks[2] < checks[0]);
    if round == 0 {
        eprintln!("groups={groups} checks {ARMS:?} {checks:?}");
    }
    elapsed
}

#[test]
fn reused_parsing_preserves_every_claim_objection_and_verdict() {
    exercise(1, 0);
}

#[test]
fn missing_source_at_the_same_head_revokes_reuse_and_can_return() {
    let mut w = World::new();
    let id = record(&mut w, "first", BRIN);
    let mut cached = Parsed::default();
    let mut cached_once = Parsed::default();
    let head = w.state.head();
    for (deny, reused) in [(false, 0), (false, 1), (true, 0), (false, 0)] {
        let failed = if deny { vec![&id] } else { vec![] };
        let gate = w.checks(&failed);
        let (known, hits) = cached.read(&w, &gate).unwrap();
        let (batched, batched_hits) = cached_once.read(&w, &Once::new(&gate)).unwrap();
        assert_eq!(hits, batched_hits);
        assert_eq!(known, batched);
        assert_eq!(cached_once.0.contains_key(&id), !deny);
        assert_eq!(known, full(&w, &gate));
        assert_eq!(known, full(&w, &Once::new(&gate)));
        assert_eq!(known.read, head);
        assert_eq!(hits, reused);
        assert_eq!(cached.0.contains_key(&id), !deny);
        assert_eq!(known.claims.is_empty(), deny);
    }
}

#[test]
#[ignore = "local release timings for a complete series of 18 reads"]
fn measure_rechecked_parsing() {
    if cfg!(debug_assertions) {
        panic!("use --release");
    }
    for groups in [0, 1, 4] {
        let mut stages: [Vec<u128>; 8] = Default::default();
        for round in 0..12 {
            for (stage, ns) in stages.iter_mut().zip(exercise(groups, round)) {
                stage.push(ns);
            }
        }
        eprintln!("groups={groups} ns per series (parse for {ARMS:?}, then including resolution) p50/p95 {:?}",stages.map(percentiles));
    }
}
