//! Test a proposed grouping against complete nearest order. No change to
//! placements, openings, support checks, or competing evidence.
use super::super::super::mode_point;
use super::*;

fn shell(block: u8) -> usize {
    let mut point = mode_point(block);
    if point.iter().filter(|&&x| x == 0).count() != 1 {
        return 0;
    }
    // Complete the pair to the unique corner with positive product.
    let missing = point.iter().position(|&x| x == 0).expect("pair");
    point[missing] = point.iter().filter(|&&x| x != 0).product();
    assert_eq!(point.iter().product::<i8>(), 1);
    1 + 2 * usize::from(point[0] < 0) + usize::from(point[1] < 0)
}

#[derive(Copy, Clone, Debug)]
enum Plan {
    Fixed,
    BestGroup,
    BestRoot,
    TermOnly,
}

fn search(
    pool: &[Hit],
    focus: &Places,
    recent: &[usize],
    plan: Plan,
) -> (Vec<usize>, usize, usize) {
    if pool.iter().any(|h| h.places.len() != 1) {
        let mut result = rank(&keys(Order::Nearest, focus, pool), recent);
        result.truncate(LIMIT);
        return (result, pool.len(), 1);
    }
    let mut groups = BTreeMap::new();
    for (tie, &i) in recent.iter().enumerate() {
        let h = &pool[i];
        let root = h.places.first().expect("checked").slots()[0];
        let group = match plan {
            Plan::Fixed | Plan::BestGroup => shell(root),
            Plan::BestRoot => usize::from(root),
            Plan::TermOnly => h.terms,
        };
        let (maximum, entries) = groups.entry(group).or_insert((0, Vec::new()));
        *maximum = (*maximum).max(h.terms);
        entries.push((tie, i));
    }
    let mut groups: Vec<_> = groups.into_values().collect();
    if !matches!(plan, Plan::Fixed) {
        groups.sort_by_key(|g| Reverse(g.0));
    }
    let mut kept = Vec::<(SortKey, usize, usize)>::new();
    let mut checked = 0;
    let mut opened = 0;
    for (upper, entries) in groups {
        // Equal counts can win on placement, distance, score or recency.
        if kept.len() == LIMIT
            && kept
                .last()
                .is_some_and(|(key, _, _)| Reverse(upper) > key.0)
        {
            continue;
        }
        checked += entries.len();
        opened += 1;
        for (tie, i) in entries {
            let key = keys(Order::Nearest, focus, std::slice::from_ref(&pool[i]))[0];
            kept.push((key, tie, i));
        }
        kept.sort_unstable();
        kept.truncate(LIMIT);
    }
    (kept.into_iter().map(|v| v.2).collect(), checked, opened)
}

const PLANS: [Plan; 4] = [Plan::Fixed, Plan::BestGroup, Plan::BestRoot, Plan::TermOnly];

// Stress the term cutoff on a ranking whose primary score is different.
// The safe version requires its own per-record cue score before pruning.
fn shortlist(
    read: &Proposal,
    recent: &[usize],
    roles: &[SortKey],
    cue_bound: bool,
) -> (Vec<usize>, usize) {
    let mut scores: Vec<_> = read
        .items
        .iter()
        .zip(&read.matches)
        .map(|(h, signal)| if cue_bound { signal.score } else { h.terms })
        .collect();
    let boundary = if scores.len() < LIMIT {
        0
    } else {
        *scores.select_nth_unstable_by(LIMIT - 1, |a, b| b.cmp(a)).1
    };
    let active: Vec<_> = recent
        .iter()
        .copied()
        .filter(|&i| {
            let score = if cue_bound {
                read.matches[i].score
            } else {
                read.items[i].terms
            };
            score >= boundary
        })
        .collect();
    let mut result = rank(roles, &active);
    result.truncate(LIMIT);
    (result, active.len())
}

pub(super) fn verify(name: &str, questions: &[String], panel: &[Task]) {
    let corpus = corpus(panel, &wide());
    let mut seed = 9411;
    let mut total = 0;
    let mut cue_work = 0;
    let mut unsafe_orders = 0;
    let mut unsafe_queries = 0;
    let mut work = [(0, 0); 4];
    for question in questions {
        let read = corpus.suggest(question);
        let pool = &read.items;
        let focus = &read.suggested;
        let all = keys(Order::Nearest, focus, pool);
        let methods = read.variants(&Places::new());
        let roles = &methods[4];
        let before = unsafe_orders;
        let mut recent: Vec<_> = (0..pool.len()).collect();
        for _ in 0..SHUFFLES {
            shuffle(&mut seed, &mut recent);
            let mut reference = rank(&all, &recent);
            reference.truncate(LIMIT);
            total += pool.len();
            let mut goal = rank(roles, &recent);
            goal.truncate(LIMIT);
            let (safe, n) = shortlist(&read, &recent, roles, true);
            assert_eq!(safe, goal);
            cue_work += n;
            unsafe_orders += usize::from(shortlist(&read, &recent, roles, false).0 != goal);
            for (plan, stats) in PLANS.into_iter().zip(&mut work) {
                let (result, checked, opened) = search(pool, focus, &recent, plan);
                assert_eq!(result, reference, "{plan:?} {name}");
                stats.0 += checked;
                stats.1 += opened;
            }
        }
        unsafe_queries += usize::from(unsafe_orders != before);
    }
    eprintln!("CUTOFF,{name},{total},{cue_work},{unsafe_orders},{unsafe_queries}");
    for (plan, (checked, opened)) in PLANS.into_iter().zip(work) {
        eprintln!("WORK,{name},{plan:?},{total},{checked},{opened}");
    }
}

#[test]
fn grouping_never_drops_ties_or_unknowns() {
    let mut sizes = [0; 5];
    for k in 0..=26 {
        sizes[shell(k)] += 1;
    }
    assert_eq!(sizes, [15, 3, 3, 3, 3]);
    let mut pool: Vec<_> = (1..=26)
        .map(|k| Hit {
            places: [Path::new(k, 0, 0).expect("block")].into_iter().collect(),
            terms: 1,
            score: 80,
        })
        .collect();
    let recent: Vec<_> = (0..pool.len()).rev().collect();
    let focus = pool[0].places.clone();
    for state in 0..3 {
        if state == 1 {
            pool[0].terms = 0;
            pool[0].places.insert(Path::new(2, 0, 0).expect("block"));
        } else if state == 2 {
            pool[0].places.clear();
        }
        for plan in PLANS {
            let (actual, work, _) = search(&pool, &focus, &recent, plan);
            assert_eq!(work, pool.len());
            assert_eq!(
                actual,
                rank(&keys(Order::Nearest, &focus, &pool), &recent)[..LIMIT]
            );
        }
    }
}
