//! Equal-term synthetic controls. The order function has no answer key.
//! Supply checked placements only. Unavailable geometry leaves flat order intact.
use super::cubical::{distance, grid};
use super::{
    checked_subject, id, modes_of, shared_depth, steps, Category, Key, Kind, Open, Path, Place,
    Projection, Seq, SCOPE,
};
use serde::Deserialize;
use std::{cmp::Reverse, collections::BTreeSet};

#[derive(Clone, Copy, Debug)]
enum Order {
    Flat,
    Prefix,
    Tree,
    Overlap,
    Nearest,
    Joint,
}
const ORDERS: [Order; 6] = [
    Order::Flat,
    Order::Prefix,
    Order::Tree,
    Order::Overlap,
    Order::Nearest,
    Order::Joint,
];
const SHUFFLES: usize = 256;
const LIMIT: usize = 6;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Task {
    question: String,
    focus: Vec<String>,
    pool: Vec<String>,
    targets: Vec<usize>,
    why: String,
}

fn tasks() -> Vec<Task> {
    serde_json::from_str(include_str!("../../../../../development/epics/epic-94-foundation-hardening/findings/03-subject-questions.json")).expect("synthetic panel")
}

fn check(name: &str, open: &Open, c: bool, a: bool) -> Option<Path> {
    let p = Place::parse(name)?;
    checked_subject(p, 2, c, a, open).then(|| Path::of_place(p))
}

#[expect(
    clippy::disallowed_methods,
    reason = "Only the synthetic T04 panel opens the full lattice"
)]
fn wide() -> Open {
    // These scoped openings exist only in this synthetic comparison.
    let mut places = Vec::new();
    for n in 1..=26 {
        let b = Category::block(n).expect("block");
        places.push(b);
        for i in 1..=2 {
            let child = b.kind(i).expect("child");
            places.push(child);
            for j in 1..=2 {
                places.push(child.kind(j).expect("grandchild"));
            }
        }
    }
    Open::new(places)
}

type Places = BTreeSet<Path>;
#[derive(Clone)]
struct Hit {
    places: Places,
    terms: usize,
    score: u16,
}

fn cost(order: Order, a: Path, b: Path) -> usize {
    usize::from(match order {
        Order::Flat => 0,
        Order::Prefix => 3 - shared_depth(a, b),
        Order::Tree => steps(a, b),
        Order::Overlap => {
            let query = modes_of(a.slots()[0]);
            let overlap = modes_of(b.slots()[0])
                .iter()
                .filter(|m| query.contains(m))
                .count();
            3 - overlap as u8
        }
        Order::Nearest | Order::Joint => distance(a, b),
    })
}

type SortKey = (Reverse<usize>, bool, usize, Reverse<u16>);

fn keys(order: Order, focus: &Places, pool: &[Hit]) -> Vec<SortKey> {
    let usable = !focus.is_empty() && pool.iter().all(|h| !h.places.is_empty());
    pool.iter()
        .map(|h| {
            let exact = !focus.is_disjoint(&h.places);
            let distances = focus.iter().map(|&q| {
                h.places
                    .iter()
                    .map(|&p| cost(order, q, p))
                    .min()
                    .unwrap_or_default()
            });
            let gap = if !usable {
                0
            } else if matches!(order, Order::Joint) {
                distances.sum()
            } else {
                distances.min().unwrap_or_default()
            };
            (Reverse(h.terms), !exact, gap, Reverse(h.score))
        })
        .collect()
}

// Recency is the final tie break. Every arm sees exactly the same order.
fn rank(keys: &[SortKey], recent: &[usize]) -> Vec<usize> {
    let mut ranked = recent.to_vec();
    ranked.sort_by_key(|&i| keys[i]);
    ranked
}

fn shuffle(state: &mut u64, order: &mut [usize]) {
    for i in (1..order.len()).rev() {
        *state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        order.swap(i, ((*state >> 32) as usize) % (i + 1));
    }
}

// All orders are also enumerated as a check on recency sampling.
fn advance(v: &mut [usize]) -> bool {
    let Some(i) = (0..v.len() - 1).rev().find(|&i| v[i] < v[i + 1]) else {
        return false;
    };
    let j = (i + 1..v.len())
        .rev()
        .find(|&j| v[i] < v[j])
        .expect("successor");
    v.swap(i, j);
    v[i + 1..].reverse();
    true
}

#[derive(Default, Clone, Copy)]
struct Counts {
    first: usize,
    complete: usize,
    gained: usize,
    lost: usize,
    unanswerable: usize,
}

fn observe(
    targets: &[usize],
    variants: &[Vec<SortKey>; 6],
    recent: &[usize],
    stats: &mut [Counts; 6],
) {
    let mut baseline = false;
    for (index, (tally, method)) in stats.iter_mut().zip(variants).enumerate() {
        let ranked = rank(method, recent);
        // Read labels only after ranking. All cited members must fit.
        if targets.is_empty() {
            tally.unanswerable += 1;
            continue;
        }
        let supported = targets.iter().all(|i| ranked[..LIMIT].contains(i));
        if index == 0 {
            baseline = supported;
        }
        tally.first += usize::from(targets.contains(&ranked[0]));
        tally.complete += usize::from(supported);
        tally.gained += usize::from(!baseline && supported);
        tally.lost += usize::from(baseline && !supported);
    }
}

fn panel_signals(task: &Task, open: &Open) -> (Places, Vec<Hit>) {
    let mut projection = Projection::new(&Key::new(&[27; 32]).expect("synthetic key"), SCOPE);
    let ids: Vec<_> = (0..task.pool.len()).map(id).collect();
    // A neutral common lexical tier isolates placement. Neither the
    // question nor the rationale supplies a category or grade to the index.
    for (i, record) in ids.iter().enumerate() {
        projection
            .add(record, Seq(i as u64 + 1), Kind::Turn, &task.question)
            .expect("posting");
    }
    let hits = projection.hits(&task.question);
    let full = pneuma_recall::terms(&task.question)
        .into_iter()
        .collect::<BTreeSet<_>>()
        .len();
    assert!(full > 0);
    assert_eq!(hits.len(), ids.len());
    let read = |s: &String| check(s, open, true, true).expect("checked synthetic subject");
    let pool = task
        .pool
        .iter()
        .enumerate()
        .map(|(i, name)| {
            assert_eq!(hits[&ids[i]], full);
            Hit {
                terms: full,
                score: 80,
                places: [read(name)].into(),
            }
        })
        .collect();
    (task.focus.iter().map(read).collect(), pool)
}

#[test]
fn independent_questions_and_every_recency_order() {
    let panel = tasks();
    let open = wide();
    assert_eq!(panel.len(), 32);
    let mut names = BTreeSet::new();
    let mut seed = 9404;
    let mut sizes = [0; 3];
    for (k, task) in panel.iter().enumerate() {
        assert!(names.insert(&task.question));
        assert!(!task.why.trim().is_empty());
        let n = task.pool.len();
        assert!((8..=9).contains(&n));
        assert!(task.targets.iter().all(|&i| i < n));
        assert_eq!(
            task.targets.iter().collect::<BTreeSet<_>>().len(),
            task.targets.len()
        );
        sizes[task.targets.len()] += 1;
        let (focus, pool) = panel_signals(task, &open);
        assert!(!focus.is_empty());
        let variants = ORDERS.map(|o| keys(o, &focus, &pool));
        let initial: Vec<_> = (0..n).collect();
        // The runtime focus is the union of placements on full term hits.
        // On this neutral tier everyone nominates themselves.
        let inferred = pool.iter().flat_map(|h| h.places.iter().copied()).collect();
        for supplied in [&Places::new(), &inferred] {
            for o in [Order::Flat, Order::Nearest] {
                assert_eq!(rank(&keys(o, supplied, &pool), &initial), initial);
            }
        }
        for exhaustive in [false, true] {
            let mut recent = initial.clone();
            let mut stats = [Counts::default(); 6];
            let mut count = 0;
            loop {
                if !exhaustive {
                    shuffle(&mut seed, &mut recent);
                }
                observe(&task.targets, &variants, &recent, &mut stats);
                count += 1;
                if if exhaustive {
                    !advance(&mut recent)
                } else {
                    count == SHUFFLES
                } {
                    break;
                }
            }
            assert_eq!(
                count,
                if exhaustive {
                    (1..=n).product::<usize>()
                } else {
                    SHUFFLES
                }
            );
            for ((method, s), ordering) in ORDERS.iter().zip(stats).zip(&variants) {
                if exhaustive && !task.targets.is_empty() {
                    let (a, b) = wording::chance(ordering, &initial, &task.targets);
                    assert_eq!(s.complete * b, count * a);
                }
                assert_eq!(s.complete + s.lost, stats[0].complete + s.gained);
                assert_eq!(
                    s.unanswerable,
                    if task.targets.is_empty() { count } else { 0 }
                );
                eprintln!(
                    "SUBJECT,{},{method:?},{},{},{},{},{},{},{}",
                    k + 1,
                    task.targets.len(),
                    count,
                    s.first,
                    s.complete,
                    s.gained,
                    s.lost,
                    s.unanswerable
                );
            }
        }
    }
    assert_eq!(sizes, [6, 19, 7]);
}

fn row(places: &[&str], open: &Open) -> Hit {
    Hit {
        terms: 2,
        score: 80,
        places: places
            .iter()
            .filter_map(|s| check(s, open, true, true))
            .collect(),
    }
}

#[test]
fn geometry_cannot_open_places_or_overrule_terms() {
    let open = wide();
    let installed = Open::none();
    #[expect(
        clippy::disallowed_methods,
        reason = "Test refusal of a synthetic child when its parent is closed"
    )]
    let missing = Open::parse(["b1-s1-s1"]).expect("closed parent");
    assert!(check("b0", &open, true, true).is_none());
    assert!(check("b12", &installed, true, true).is_none());
    assert!(check("b1-s1-s1", &missing, true, true).is_none());
    for (c, a) in [(false, false), (true, false), (false, true)] {
        assert!(check("b12", &open, c, a).is_none());
    }
    let focus = row(&["b1-s1", "b12"], &open).places;
    let mut pool = vec![
        row(&["b5"], &open),
        row(&["b2", "b1-s1-s1"], &open),
        row(&["b12"], &open),
    ];
    pool[2].terms = 1;
    let order = |p: &[Hit]| rank(&keys(Order::Nearest, &focus, p), &[0, 1, 2]);
    assert_eq!(order(&pool), [1, 0, 2]);
    pool[1] = row(&["b1-s1-s1"], &missing);
    assert_eq!(order(&pool), [0, 1, 2]);
    // Every distinct pair of single modes has the same distance.
    let singles: Vec<_> = (1..=6)
        .map(|b| row(&[&format!("b{b}")], &installed))
        .collect();
    for hit in &singles {
        let input: Vec<_> = (0..6).collect();
        assert_eq!(
            rank(&keys(Order::Flat, &hit.places, &singles), &input),
            rank(&keys(Order::Nearest, &hit.places, &singles), &input)
        );
    }
}

#[test]
fn every_cross_category_target_is_tried_without_conditioning_on_nearness() {
    let open = wide();
    let catalog: Vec<_> = (1..=26).map(|b| row(&[&format!("b{b}")], &open)).collect();
    let mut total = [0; 7];
    let mut visible = [[0; 7]; 6];
    let mut seed = 9405;
    for (q, hit) in catalog.iter().enumerate() {
        let methods = ORDERS.map(|o| keys(o, &hit.places, &catalog));
        let mut input: Vec<_> = (0..26).collect();
        let gap = |i: usize| usize::from(grid(q as u8 + 1, i as u8 + 1));
        for _ in 0..SHUFFLES {
            shuffle(&mut seed, &mut input);
            for i in 0..26 {
                total[gap(i)] += 1;
            }
            for (variant, bins) in methods.iter().zip(&mut visible) {
                let ordered = rank(variant, &input);
                assert_eq!(ordered[0], q);
                for &i in &ordered[..LIMIT] {
                    bins[gap(i)] += 1;
                }
            }
        }
    }
    for bins in visible {
        assert_eq!(bins.iter().sum::<usize>(), 26 * LIMIT * SHUFFLES);
    }
    assert!(visible[4][1] > visible[0][1]);
    assert!(visible[4][6] < visible[0][6]);
    eprintln!(
        "balanced: total={total:?} flat={:?} overlap={:?} cube={:?}",
        visible[0], visible[3], visible[4]
    );
}

// The original rare panel carries only exact terms and recency. Both
// are already in decreasing order. The cube must leave the order alone.
pub(in crate::foundation) fn check_unfocused(counts: impl Iterator<Item = usize>) {
    let pool: Vec<_> = counts
        .map(|terms| Hit {
            places: Places::new(),
            terms,
            score: 0,
        })
        .collect();
    let recent: Vec<_> = (0..pool.len()).collect();
    assert_eq!(
        rank(&keys(Order::Nearest, &Places::new(), &pool), &recent),
        recent
    );
}

mod automatic;
mod wording;
