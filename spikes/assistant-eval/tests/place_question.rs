//! E59-T05. Each cut sees only statements already made. The answer
//! key and event-to-fact mapping are used for scoring alone.
#![allow(clippy::unwrap_used)]
#[path = "../../lasting-facts/tests/harness/mod.rs"]
mod world;

use pneuma_assistant_eval::{generate_axes, Params, Value};
use pneuma_lasting_facts::derived::PREDICATES;
use pneuma_lasting_facts::place_question::InScope;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use world::{caller, chat, Texts, World, HERE};

fn required(key: &Value) -> BTreeSet<String> {
    let Some(Value::List(values)) = key.get("must") else {
        panic!("missing key")
    };
    values
        .iter()
        .map(|v| match v {
            Value::Str(name) => name.clone(),
            _ => panic!("bad fact id"),
        })
        .collect()
}

// Optional local comparison against the E59-T03 full vault runs.
// Check the exact run bytes and the hash of this generator's input
// before accepting even the first turn id.
fn archived(dir: &Path, params: &Params, person: &str) -> BTreeMap<String, Vec<String>> {
    let hash = match (params.seed, params.periods) {
        (47, 92) => "468b3d40036e7115ba00382ef08f4a86b133038f5ce3af22f3e1ac79cd72e948",
        (47, 276) => "a2c032e2fcb239b3d4115a96fa4055fd5bcc504b6cde26510a79a7da8267ec0d",
        (1, 92) => "0936bc695ffe8d12a50618a4a931fe1bece7878b6937f0668ec04dc2b5cf9858",
        (1, 276) => "f0ad7ba37337223e562adf83002b220e4deb25fd70f7c323823bfcc2ddca4181",
        _ => panic!("unrecorded run"),
    };
    let file = dir.join(format!("axes-{}-{}.jsonl", params.seed, params.periods));
    let bytes = std::fs::read(&file).unwrap();
    assert_eq!(pneuma_vault::content_hash(&bytes), format!("sha256:{hash}"));
    let py = r#"
import json,sys
with open(sys.argv[1],encoding="utf8") as stream:
    if "sha256:"+json.loads(next(stream))["person"]["sha256"] != sys.argv[2]:
        raise ValueError("different input")
    for line in stream:
        row=json.loads(line)
        if row["t"]=="result" and row["arm"]=="vault":
            print(row["probe"],*row["turns"])
"#;
    let output = std::process::Command::new("python3")
        .args(["-I", "-c", py])
        .arg(file)
        .arg(pneuma_vault::content_hash(person.as_bytes()))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| {
            let mut words = line.split_whitespace().map(str::to_owned);
            (words.next().unwrap(), words.collect())
        })
        .collect()
}

// A prior web read taints later records in the same hook session.
// Reproduce that path through the capturer before the selected reply.
// A paste or card from this period is not the same hook session.
fn witness(w: &mut World, t: &Value, prior: Option<&Value>) {
    use pneuma_capture::{HookEvent, ToolKind, ToolPart, ToolUse};
    use pneuma_match::Form;
    let id = t.str("id");
    let mut events = Vec::new();
    if let Some(source) = prior {
        let mut first = world::asked(
            id,
            source.str("id"),
            source.str("text"),
            source.str("reply"),
        );
        let part = |name| ToolPart {
            form: Form::Text,
            bytes: source.str(name).as_bytes().to_vec(),
        };
        first.insert(
            1,
            HookEvent::ToolUsed(ToolUse {
                session: world::session(id),
                turn: source.str("id").as_bytes().to_vec(),
                kind: ToolKind::WebFetch,
                input: part("source"),
                output: part("outside"),
            }),
        );
        events.extend(first);
    }
    events.extend(chat(id, t.str("text"), t.str("reply")));
    w.events(events);
    let r = w.reply(t.str("reply"));
    assert_eq!(w.state.record(&r).unwrap().tainted, prior.is_some());
}

// Charge the harness's full-turn byte cost to both readers, even when
// the range lookup only needs a cited span. No key participates in lookup.
fn cost(t: &Value) -> u64 {
    let mut bytes = t.str("text").len() + 1 + t.str("reply").len();
    if t.get("outside").is_some() && t.get("source").is_some() {
        bytes += t.str("outside").len() + t.str("source").len() + 2;
    }
    pneuma_assistant_eval::harness::tokens(bytes as u64)
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Paired {
    questions: usize,
    window: usize,
    ranges: usize,
    gained: usize,
    lost: usize,
    controls: usize,
    window_false: usize,
    range_false: usize,
    wrong: usize,
    peak: u64,
}

fn measure(dir: Option<&Path>, seeds: [u64; 2]) -> Paired {
    let mut paired = Paired::default();
    let mut counts = BTreeMap::<(String, String), [usize; 3]>::new();
    let mut smallest = BTreeMap::new();
    let mut totals = [0usize; 3];
    let mut saved = 0;
    let mut added = 0;
    let mut cuts = 0;
    let mut fresh = 0;
    let mut tainted = 0;
    for seed in seeds {
        for periods in [92, 276] {
            let params = Params {
                seed,
                periods,
                ..Params::default()
            };
            let person = generate_axes(&params);
            let mut original = dir.map(|p| archived(p, &params, &person.text));
            let keys: BTreeMap<_, _> = person
                .of("key")
                .into_iter()
                .map(|k| (k.str("probe"), k))
                .collect();
            let events: BTreeMap<_, _> = person
                .of("event")
                .into_iter()
                .map(|e| (e.str("turn"), e.str("fact")))
                .collect();
            let probes = person.of("probe");
            let times: BTreeSet<_> = probes.iter().map(|p| p.int("period").unwrap()).collect();
            let mut turns = person.of("turn").into_iter().peekable();
            let mut recent = Vec::new();
            let mut costs = BTreeMap::new();
            let mut w = World::new();
            let mut source = BTreeMap::new();
            let mut seen = 0;
            let mut barred = BTreeSet::new();
            let mut exposure = BTreeMap::new();
            for cut in times {
                cuts += 1;
                while let Some(t) = turns.next_if(|t| t.int("period").unwrap() <= cut) {
                    seen += 1;
                    recent.push(t.str("id"));
                    costs.insert(t.str("id"), cost(t));
                    if t.str("path") != "hook" {
                        continue;
                    }
                    // Same necessary wording check as E59-T04. Do not
                    // use answer keys, event tags or a future reply.
                    let reply = t.str("reply");
                    if t.get("outside").is_some() && t.get("source").is_some() {
                        exposure.insert(t.str("chat"), t);
                    }
                    let may_match = PREDICATES.entries.iter().flat_map(|p| p.wordings).any(|s| {
                        reply.contains(
                            s.strip_prefix("{subject}")
                                .unwrap()
                                .strip_suffix("{value}.")
                                .unwrap(),
                        )
                    });
                    if !may_match {
                        continue;
                    }
                    witness(&mut w, t, exposure.get(t.str("chat")).copied());
                    if exposure.contains_key(t.str("chat")) {
                        barred.insert(events[t.str("id")].to_owned());
                        tainted += 1;
                    }
                    source.insert(w.reply(reply), t.str("id").to_owned());
                }
                let mut used = 0;
                let mut window = BTreeSet::new();
                for id in recent.iter().rev() {
                    used += costs[id];
                    if used > 1024 {
                        break;
                    }
                    if let Some(fact) = events.get(id) {
                        window.insert((*fact).to_owned());
                    }
                }
                let v = w.vault();
                let filter = InScope {
                    index: &w.ix,
                    scope: caller(HERE).read_scope(),
                    verify: v,
                };
                let read = filter
                    .read(v.facts(), &w.state, &Texts(v), v.term_key(), cut * 4)
                    .unwrap();
                let mut questions = read.questions();
                for probe in probes.iter().filter(|p| p.int("period") == Some(cut)) {
                    let pid = probe.str("id");
                    let text = probe.str("text");
                    let placed = questions.ask(text).unwrap();
                    let baseline = w.shipped(text);
                    let widened = placed.widen(&baseline);
                    assert!(widened.starts_with(&baseline));
                    if placed.ranges().is_empty() {
                        assert_eq!(widened, baseline);
                    }
                    fresh += baseline.len();
                    if let Some(stored) = original.as_mut() {
                        let full = stored.remove(pid).unwrap();
                        let all = placed.widen_as(&full, |r| source[r].clone());
                        assert!(all.starts_with(&full));
                        if placed.ranges().is_empty() {
                            assert_eq!(all, full);
                        }
                        saved += full.len();
                        added += all.len() - full.len();
                    }
                    // Compare the entire set, so one lucky match cannot
                    // hide a lost subject or an extra obsolete value.
                    let actual: BTreeSet<_> = placed
                        .claims()
                        .iter()
                        .flat_map(|c| &c.fact.rests_on)
                        .map(|cite| events[source[&cite.record].as_str()].to_owned())
                        .collect();
                    for c in placed.claims() {
                        for cite in &c.fact.rests_on {
                            assert!(!w.state.record(&cite.record).unwrap().tainted);
                        }
                    }
                    let expected = required(keys[pid]);
                    if pid.starts_with("xp") {
                        let turns = placed.widen_as(&[], |r| source[r].clone());
                        let spend = turns.iter().map(|id| costs[id.as_str()]).sum::<u64>();
                        assert!(spend <= 1024);
                        paired.peak = paired.peak.max(spend);
                        if expected.is_empty() {
                            paired.controls += 1;
                            paired.window_false += usize::from(
                                !recent.is_empty() && costs[recent.last().unwrap()] <= 1024,
                            );
                            paired.range_false += usize::from(!turns.is_empty());
                        } else {
                            let win = window.is_superset(&expected);
                            let found = actual.is_superset(&expected);
                            paired.questions += 1;
                            paired.window += usize::from(win);
                            paired.ranges += usize::from(found);
                            paired.gained += usize::from(found && !win);
                            paired.lost += usize::from(win && !found);
                            paired.wrong += usize::from(!turns.is_empty() && actual != expected);
                        }
                    }
                    let class = if placed.ranges().is_empty() {
                        2
                    } else if !expected.is_empty() && actual == expected {
                        0
                    } else {
                        1
                    };
                    if class == 1 {
                        assert!(!expected.is_disjoint(&barred), "unexpected miss: {pid}");
                    }
                    let group = (probe.str("kind").to_owned(), probe.str("words").to_owned());
                    counts.entry(group.clone()).or_default()[class] += 1;
                    totals[class] += 1;
                    let example = (seen, seed, periods, pid.to_owned(), text.to_owned());
                    let best = smallest
                        .entry((group, class))
                        .or_insert_with(|| example.clone());
                    if example < *best {
                        *best = example;
                    }
                }
            }
            assert_eq!(source.len(), periods.div_ceil(8) as usize + 2);
            if let Some(rest) = original {
                assert!(rest.is_empty());
            }
        }
    }
    for (group, n) in counts {
        eprintln!("{group:?} {n:?}");
        for class in 0..3 {
            if let Some(sample) = smallest.get(&(group.clone(), class)) {
                eprintln!("  {class}: {sample:?}");
            }
        }
    }
    eprintln!("totals {totals:?}, {cuts} cuts, {fresh} fresh hits, {saved} archived hits and {added} additions");
    eprintln!("paired {seeds:?} {paired:?}");
    if seeds == [47, 1] {
        assert_eq!((totals, cuts), ([540, 24, 1974], 94));
        assert_eq!(tainted, 3);
    }
    assert!(fresh > 0);
    if dir.is_some() {
        assert_eq!((saved, added), (35_252, 388));
    }
    paired
}

#[test]
fn fresh_people_compare_dated_candidates_with_the_same_window_budget() {
    let scores = measure(None, [6101, 6102]);
    assert_eq!(
        scores,
        Paired {
            questions: 564,
            window: 24,
            ranges: 548,
            gained: 524,
            lost: 0,
            controls: 564,
            window_false: 564,
            range_false: 0,
            wrong: 16,
            peak: 46
        }
    );
}

#[test]
fn every_seeded_probe_preserves_ordinary_hits_and_counts_misplaced_ranges() {
    let scores = measure(None, [47, 1]);
    assert_eq!(
        scores,
        Paired {
            questions: 564,
            window: 30,
            ranges: 540,
            gained: 514,
            lost: 4,
            controls: 564,
            window_false: 564,
            range_false: 0,
            wrong: 24,
            peak: 46
        }
    );
}

#[test]
#[ignore = "local comparison with the four complete E59-T03 vault runs"]
fn every_full_vault_candidate_is_preserved_on_the_pinned_runs() {
    let dir = std::env::var_os("PNEUMA_EVAL_RUNS").expect("directory of E59-T03 runs");
    measure(Some(Path::new(&dir)), [47, 1]);
}
