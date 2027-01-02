//! Follow-up stress test. Use only the independent author's ordered
//! descriptions of the sources. No rationale or answer labels enter search.
use super::*;
use std::collections::BTreeMap;

pub(super) fn inventory(task: &Task) -> Vec<String> {
    let (_, list) = task
        .why
        .split_once("In pool order, the matching artifacts are ")
        .expect("inventory");
    // Two descriptions have internal commas. Preserve each source intact.
    let parts: Vec<_> = list
        .trim_end_matches('.')
        .replace(
            "the motion, depth and handling",
            "the motion| depth and handling",
        )
        .replace(
            "the synchronized microphone, key-motion",
            "the synchronized microphone| key-motion",
        )
        .split(", ")
        .map(|s| s.replace('|', ","))
        .collect();
    assert_eq!(parts.len(), task.pool.len());
    assert_eq!(format!("{}.", parts.join(", ")), list);
    parts
}

#[derive(Default)]
struct ResultCounts {
    first: usize,
    full: usize,
}

const VARIANTS: [&str; 9] = [
    "current",
    "flat",
    "overlap",
    "cube",
    "joint",
    "leading",
    "rotated",
    "near_first",
    "narrow",
];

// Negative control for the penalty paid by wide categories. This
// order sees how many modes a source has, but not which ones they are.
fn narrow(focus: &Places, pool: &[Hit]) -> Vec<SortKey> {
    let mut v = keys(Order::Flat, focus, pool);
    for (key, h) in v.iter_mut().zip(pool) {
        key.2 = h
            .places
            .iter()
            .map(|p| modes_of(p.slots()[0]).len())
            .min()
            .expect("place");
    }
    v
}

// Exact probability of containing every target when a single tied
// group straddles the six-source cutoff. At most two targets here.
pub(super) fn chance(keys: &[SortKey], offsets: &[usize], targets: &[usize]) -> (usize, usize) {
    let mut ordered = keys.to_vec();
    ordered.sort_unstable();
    if ordered.is_empty() {
        return (0, 1);
    }
    let boundary = ordered[LIMIT.min(ordered.len()) - 1];
    let available = LIMIT.min(ordered.len()) - ordered.partition_point(|&k| k < boundary);
    let width = ordered.iter().filter(|&&k| k == boundary).count();
    let mut need = 0;
    for target in targets {
        let Some(i) = offsets.iter().position(|p| p == target) else {
            return (0, 1);
        };
        if keys[i] > boundary {
            return (0, 1);
        }
        need += usize::from(keys[i] == boundary);
    }
    if need > available {
        return (0, 1);
    }
    (
        (0..need).map(|i| available - i).product(),
        (0..need).map(|i| width - i).product(),
    )
}

fn experiment(tasks: &[Task], common: bool) {
    let open = wide();
    let mut index = Projection::new(&Key::new(&[33; 32]).expect("synthetic key"), SCOPE);
    let mut links = BTreeMap::new();
    let mut starts = Vec::new();
    let mut places = Vec::new();
    for task in tasks {
        starts.push(places.len());
        for (name, article) in task.pool.iter().zip(inventory(task)) {
            let record = id(places.len());
            index
                .add(&record, Seq(places.len() as u64 + 1), Kind::Turn, &article)
                .expect("add");
            links.insert(record, places.len());
            places.push(check(name, &open, true, true).expect("checked place"));
        }
    }
    let mut seed = 9411;
    let mut complete_focus = 0;
    let mut possible = 0;
    let mut candidates = 0;
    for (k, task) in tasks.iter().enumerate() {
        let start = starts[k];
        let mut rows = vec![];
        let mut offsets = vec![];
        for (record, terms) in index.hits(&task.question) {
            let i = links[record];
            if common || (start..start + task.pool.len()).contains(&i) {
                rows.push(Hit {
                    places: [places[i]].into(),
                    terms,
                    score: 80,
                });
                offsets.push(i);
            }
        }
        candidates += rows.len();
        let distinct = pneuma_recall::terms(&task.question)
            .into_iter()
            .collect::<BTreeSet<_>>()
            .len();
        let highest = rows.iter().map(|h| h.terms).max().unwrap_or_default();
        let union = |count| {
            rows.iter()
                .filter(|h| h.terms == count)
                .flat_map(|h| h.places.iter().copied())
                .collect::<Places>()
        };
        let current = union(distinct);
        complete_focus += usize::from(!current.is_empty());
        let leading = union(highest);
        let task_places = |t: &Task| {
            t.focus
                .iter()
                .map(|name| check(name, &open, true, true).expect("focus"))
                .collect::<Places>()
        };
        let focus = task_places(task);
        let rotated = task_places(&tasks[(k + 1) % tasks.len()]);
        let variants = [
            keys(Order::Flat, &current, &rows),
            keys(Order::Flat, &focus, &rows),
            keys(Order::Overlap, &focus, &rows),
            keys(Order::Nearest, &focus, &rows),
            keys(Order::Joint, &focus, &rows),
            keys(Order::Nearest, &leading, &rows),
            keys(Order::Nearest, &rotated, &rows),
            keys(Order::Nearest, &focus, &rows),
            narrow(&focus, &rows),
        ];
        // No required record can be introduced by ordering.
        let targets: Vec<_> = task.targets.iter().map(|i| start + i).collect();
        if targets.is_empty() {
            continue;
        }
        possible += usize::from(targets.iter().all(|i| offsets.contains(i)));
        if common {
            for (j, other) in tasks.iter().enumerate() {
                let other_focus = task_places(other);
                let mut comparison = [(0, 1); 2];
                for (slot, order) in comparison.iter_mut().zip([Order::Flat, Order::Nearest]) {
                    *slot = chance(&keys(order, &other_focus, &rows), &offsets, &targets);
                }
                let [(a, b), (c, d)] = comparison;
                eprintln!("SWAP,{},{},{a},{b},{c},{d}", k + 1, j + 1);
            }
        }
        let mut stats = VARIANTS.map(|_| ResultCounts::default());
        let mut recent: Vec<_> = (0..rows.len()).collect();
        for _ in 0..SHUFFLES {
            shuffle(&mut seed, &mut recent);
            for (j, (method, s)) in variants.iter().zip(&mut stats).enumerate() {
                let ranked = if VARIANTS[j] == "near_first" {
                    let mut v = recent.clone();
                    v.sort_by_key(|&i| {
                        let (terms, other, gap, grade) = method[i];
                        (other, gap, terms, grade)
                    });
                    v
                } else {
                    rank(method, &recent)
                };
                let window: Vec<_> = ranked.iter().take(LIMIT).map(|&i| offsets[i]).collect();
                s.first += usize::from(window.first().is_some_and(|i| targets.contains(i)));
                s.full += usize::from(targets.iter().all(|i| window.contains(i)));
            }
        }
        for (name, s) in VARIANTS.iter().zip(stats) {
            eprintln!(
                "WORDS,{common},{},{name},{},{},{}",
                k + 1,
                rows.len(),
                s.first,
                s.full
            );
        }
    }
    eprintln!("wording: common={common} rows={} candidates={candidates} complete_focus={complete_focus} possible={possible}",places.len());
}

#[test]
fn actual_term_postings_and_unsupplied_focus() {
    let panel = tasks();
    for common in [false, true] {
        experiment(&panel, common);
    }
}

#[test]
fn exchange_query_focus_across_all_other_tasks() {
    let panel = tasks();
    let open = wide();
    let mut seed = 9419;
    for (i, task) in panel.iter().enumerate() {
        if task.targets.is_empty() {
            continue;
        }
        let (focus, pool) = panel_signals(task, &open);
        let mut controls = [0; 2];
        let indices: Vec<_> = (0..pool.len()).collect();
        let (a, b) = chance(&narrow(&focus, &pool), &indices, &task.targets);
        eprintln!("WIDTH,{},{a},{b}", i + 1);
        for (j, other) in panel.iter().enumerate() {
            if i == j {
                continue;
            }
            let focus = other
                .focus
                .iter()
                .map(|s| check(s, &open, true, true).expect("place"))
                .collect();
            let methods = [Order::Flat, Order::Nearest].map(|o| keys(o, &focus, &pool));
            let mut input: Vec<_> = (0..pool.len()).collect();
            for _ in 0..SHUFFLES {
                shuffle(&mut seed, &mut input);
                for (n, method) in methods.iter().enumerate() {
                    let ranked = rank(method, &input);
                    controls[n] +=
                        usize::from(task.targets.iter().all(|t| ranked[..LIMIT].contains(t)));
                }
            }
        }
        eprintln!(
            "OTHER,{},{},{},{}",
            i + 1,
            (panel.len() - 1) * SHUFFLES,
            controls[0],
            controls[1]
        );
    }
}
