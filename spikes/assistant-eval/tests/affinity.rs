//! E60-T06. The readers see the question and the cut. Only the scorer gets the key.
#![allow(clippy::unwrap_used)]
#[path = "affinity/cases.rs"]
mod cases;
#[path = "affinity/natural.rs"]
mod natural;
#[path = "affinity/selective.rs"]
mod selective;
#[path = "affinity/sources.rs"]
mod sources;
#[path = "affinity/walk.rs"]
mod walk;
#[path = "../../lasting-facts/tests/harness/mod.rs"]
mod world;

use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
struct Class {
    domain: &'static str,
    theme: &'static str,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum Standing {
    Active,
    Tainted,
    Withdrawn,
    Erased,
    Elsewhere,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Item {
    class: Class,
    role: u8,
    subject: String,
    predicate: &'static str,
    value: String,
    day: u64,
    // Independent task assignment, never supplied to routing.
    brief: String,
    standing: Standing,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Question {
    class: Class,
    role: u8,
    subject: Option<String>,
    predicate: &'static str,
    words: String,
    brief: String,
}

#[derive(Debug, PartialEq, Eq)]
struct Probe {
    family: &'static str,
    q: Question,
    wanted: Option<usize>,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
struct Link {
    from: Class,
    to: Class,
    role: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Observation {
    session: u32,
    day: u64,
    event: Activity,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum Activity {
    Visit {
        class: Class,
        role: u8,
        position: u8,
        standing: Standing,
    },
    // A scoped navigation decision. Correcting a route is distinct from
    // discarding the observations that used to support it.
    Reset(Link),
}

fn pair(session: u32, day: u64, link: Link, standing: Standing) -> [Observation; 2] {
    [link.from, link.to].map(|class| Observation {
        session,
        day,
        event: Activity::Visit {
            class,
            role: link.role,
            position: u8::from(class == link.to),
            standing,
        },
    })
}

struct Script {
    items: Vec<Item>,
    observations: Vec<Observation>,
    prescribed: Vec<Link>,
    probes: Vec<Probe>,
    day: u64,
}

// Each list holds offsets into Script.items, most relevant first.
struct Read {
    ordinary: Vec<usize>,
    axes: Vec<usize>,
}
struct Cut {
    current: BTreeSet<usize>,
    reads: Vec<Read>,
}

use pneuma_assistant_eval::harness::tokens;
use std::{cmp::Reverse, time::Instant};
use walk::Router;

// Derive directed pairs from adjacent visits within one scoped task
// session. Never bridge a missing or closed visit. A second example in
// the same session is not independent. Resets win same-day ties.
fn inferred(history: &[Observation], day: u64) -> BTreeMap<Link, BTreeSet<u32>> {
    let mut resets = BTreeMap::new();
    let mut visits = BTreeMap::new();
    for o in history.iter().filter(|o| o.day <= day) {
        match o.event {
            Activity::Reset(link) => {
                let when = resets.entry(link).or_insert(o.day);
                *when = (*when).max(o.day);
            }
            Activity::Visit {
                class,
                role,
                position,
                standing,
            } => {
                let step = (standing == Standing::Active && role < 8).then_some((class, role));
                let entry = visits.entry((o.session, o.day, position)).or_insert(step);
                if *entry != step {
                    *entry = None;
                }
            }
        }
    }
    let mut witnesses = BTreeMap::<Link, BTreeSet<u32>>::new();
    for (&(session, when, pos), &step) in &visits {
        let (Some((from, role)), Some(next)) = (step, pos.checked_add(1)) else {
            continue;
        };
        let Some(&Some((to, other))) = visits.get(&(session, when, next)) else {
            continue;
        };
        let link = Link { from, to, role };
        if role == other
            && from.domain != to.domain
            && resets.get(&link).is_none_or(|&last| last < when)
        {
            witnesses.entry(link).or_default().insert(session);
        }
    }
    witnesses.retain(|_, sessions| sessions.len() >= 2);
    witnesses
}

#[test]
fn revising_an_affinity_preserves_the_prior_cut_and_needs_fresh_independent_visits() {
    use Standing::*;
    let from = Class {
        domain: "buildings",
        theme: "entry",
    };
    let to = Class {
        domain: "programs",
        theme: "admission",
    };
    let link = Link { from, to, role: 5 };
    let mut log = pair(1, 1, link, Active).repeat(2);
    log.extend(pair(1, 2, link, Active));
    for (i, status) in [Tainted, Erased, Withdrawn, Elsewhere]
        .into_iter()
        .enumerate()
    {
        let session = 10 + i as u32;
        log.push(pair(session, 1, link, Active)[0]);
        log.push(pair(session, 1, link, status)[1]);
    }
    log.push(pair(20, 1, link, Active)[0]);
    log.push(pair(20, 1, Link { role: 1, ..link }, Active)[1]);
    log.push(pair(21, 1, link, Active)[1]);
    log.extend(pair(
        22,
        1,
        Link {
            from: to,
            to: from,
            ..link
        },
        Active,
    ));
    log.extend(pair(2, 2, link, Active));
    assert!(inferred(&log, 1).is_empty());
    let first = inferred(&log, 2);
    assert_eq!(first, BTreeMap::from([(link, BTreeSet::from([1, 2]))]));
    log.push(Observation {
        session: 3,
        day: 3,
        event: Activity::Reset(link),
    });
    for day in 3..=5 {
        log.extend(pair(day as u32 + 25, day, link, Active));
    }
    assert!(inferred(&log, 4).is_empty());
    let restored = inferred(&log, 5);
    assert_eq!(restored[&link], BTreeSet::from([29, 30]));
    log.reverse();
    assert_eq!(inferred(&log, 2), first);
    assert_eq!(inferred(&log, 5), restored);
    log.push(pair(29, 4, link, Withdrawn)[1]);
    assert!(inferred(&log, 5).is_empty());
}

fn union(mut first: Vec<usize>, rest: &[usize]) -> Vec<usize> {
    let mut seen: BTreeSet<_> = first.iter().copied().collect();
    first.extend(rest.iter().copied().filter(|i| seen.insert(*i)));
    first
}

// Use the same full question turn cost for every reader, including the
// prompt. Helpers closing a hook turn are never search candidates.
fn packed(list: &[usize], costs: &[u64], limit: usize) -> (Vec<usize>, u64) {
    let mut spent = 0;
    let ids = list
        .iter()
        .copied()
        .take(limit)
        .take_while(|&i| {
            if spent + costs[i] > 1024 {
                return false;
            }
            spent += costs[i];
            true
        })
        .collect();
    (ids, spent)
}

fn relevant(item: &Item, q: &Question) -> bool {
    !q.brief.is_empty()
        && item.brief == q.brief
        && item.predicate == q.predicate
        && q.role < 8
        && item.role == q.role
        && q.subject.as_ref().is_none_or(|name| name == &item.subject)
}

// This independent script annotation binds an assignment to a statement.
// Do not resolve a conflict by hiding its other member outside the budget.
// Only a displayed, checked statement can answer. The full-set check vetoes
// ambiguity but cannot rescue a missing candidate.
fn answer(
    items: &[Item],
    current: &BTreeSet<usize>,
    q: &Question,
    shown: &[usize],
) -> Option<usize> {
    let &id = shown
        .iter()
        .find(|&&i| current.contains(&i) && relevant(&items[i], q))?;
    (!current.iter().any(|&j| j != id && relevant(&items[j], q))).then_some(id)
}

#[derive(Default, Clone, Debug, Eq, PartialEq)]
struct Score {
    positive: usize,
    available: usize,
    in_budget: usize,
    hit: usize,
    gained: usize,
    lost: usize,
    rare: usize,
    rare_hit: usize,
    controls: usize,
    raw_false: usize,
    false_answers: usize,
    wrong: usize,
    shown: usize,
    irrelevant: usize,
    blocked: usize,
    invalid: usize,
    disclosed: usize,
    tokens: u64,
    peak: u64,
    cross: usize,
    noise: usize,
    transfer: usize,
    displaced: usize,
    over_dynamic: usize,
    under_dynamic: usize,
}

const READERS: [&str; 11] = [
    "A-window",
    "B-ordinary",
    "C-axes",
    "D-walk",
    "E-both",
    "F-fixed",
    "G-inferred",
    "folded",
    "task",
    "exchanged",
    "reserve",
];
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Results {
    totals: [Score; 11],
    by_family: BTreeMap<&'static str, [Score; 11]>,
}

struct View {
    available: bool,
    shown: Vec<usize>,
    spent: u64,
    answer: Option<usize>,
}

impl Score {
    fn add(&mut self, p: &Probe, items: &[Item], rare: bool, views: &[View], arm: usize) {
        let v = &views[arm];
        if let Some(wanted) = p.wanted {
            self.positive += 1;
            self.available += usize::from(v.available);
            self.in_budget += usize::from(v.shown.contains(&wanted));
            let hit = v.answer == Some(wanted);
            self.hit += usize::from(hit);
            self.wrong += usize::from(!hit && v.answer.is_some());
            self.rare += usize::from(rare);
            self.rare_hit += usize::from(hit && rare);
            self.gained += usize::from(hit && views[0].answer != p.wanted);
            self.lost += usize::from(!hit && views[0].answer == p.wanted);
            self.transfer += usize::from(hit && views[4].answer != p.wanted);
            self.over_dynamic += usize::from(hit && views[6].answer != p.wanted);
            self.under_dynamic += usize::from(!hit && views[6].answer == p.wanted);
            self.displaced += usize::from(!hit && views[4].answer == p.wanted);
        } else {
            self.controls += 1;
            self.raw_false += usize::from(!v.shown.is_empty());
            self.false_answers += usize::from(v.answer.is_some());
        }
        self.tokens += v.spent;
        self.peak = self.peak.max(v.spent);
        for &i in &v.shown {
            self.shown += 1;
            self.irrelevant += usize::from(Some(i) != p.wanted);
            self.blocked += usize::from(items[i].standing != Standing::Active);
            // A promotion is a cross-domain candidate brought into budget
            // by an affinity which E would not have displayed.
            if matches!(arm, 5 | 6 | 9)
                && items[i].class.domain != p.q.class.domain
                && !views[4].shown.contains(&i)
            {
                self.cross += 1;
                self.noise += usize::from(Some(i) != p.wanted);
            }
        }
        self.disclosed += usize::from(
            v.answer
                .is_some_and(|i| items[i].standing != Standing::Active),
        );
    }
}

// A deliberately strong extra control. If checked task assignments are
// already searchable, do they buy more than class traversal?
fn tasks(items: &[Item], current: &BTreeSet<usize>, q: &Question) -> Vec<usize> {
    current
        .iter()
        .copied()
        .filter(|&i| relevant(&items[i], q))
        .collect()
}

fn recent(items: &[Item], day: u64) -> Vec<usize> {
    let mut latest: Vec<_> = (0..items.len())
        .filter(|&i| {
            let x = &items[i];
            x.day <= day && x.standing == Standing::Active
        })
        .collect();
    latest.sort_by_key(|&i| Reverse((items[i].day, i)));
    latest
}

fn question_list(script: &Script) -> Vec<Question> {
    script.probes.iter().map(|p| p.q.clone()).collect()
}

// Exploratory after the first density sweep. Keep four leading choices,
// then reserve places for one older local record and one related class.
// Do not cross a task boundary at answer time, or drop any candidate
// before budgeting. A named question always keeps the existing order.
fn reserve(items: &[Item], day: u64, q: &Question, route: &[usize], all: &[usize]) -> Vec<usize> {
    if q.subject.is_some() || all.len() <= 6 {
        return all.to_vec();
    }
    let mut ordered = all[..4].to_vec();
    let old = route
        .iter()
        .rev()
        .find(|&&id| items[id].class == q.class && day.saturating_sub(items[id].day) >= 365);
    let linked = route.iter().find(|&&id| items[id].class != q.class);
    for &i in old.into_iter().chain(linked) {
        if !ordered.contains(&i) {
            ordered.push(i);
        }
    }
    union(ordered, all)
}

fn compare(script: &Script, cut: &Cut) -> [Results; 2] {
    let items = &script.items;
    let start = Instant::now();
    let links = inferred(&script.observations, script.day);
    let pairs = links.keys().copied().collect::<Vec<_>>();
    let learn = start.elapsed();
    // Leave the process-wide rule compilation outside the build samples.
    std::hint::black_box(Router::new(&[], &BTreeSet::new(), &[]));
    let start = Instant::now();
    let local = Router::new(items, &cut.current, &[]);
    let build_local = start.elapsed();
    let start = Instant::now();
    let fixed = Router::new(items, &cut.current, &script.prescribed);
    let build_fixed = start.elapsed();
    let start = Instant::now();
    let dynamic = Router::new(items, &cut.current, &pairs);
    let build_dynamic = start.elapsed();
    let exchanged = cases::alternate(&pairs);
    let control = Router::new(items, &cut.current, &exchanged);
    let mut collapsed = items.clone();
    for item in &mut collapsed {
        item.role %= 4;
    }
    let folded = Router::new(&collapsed, &cut.current, &[]);
    let window = recent(items, script.day);
    let costs: Vec<_> = items
        .iter()
        .map(|item| {
            if item.day > script.day || item.standing != Standing::Active {
                return 0;
            }
            tokens((sources::PROMPT.len() + 1 + sources::reply(item).len()) as u64)
        })
        .collect();
    let mut results = [Results::default(), Results::default()];
    let mut lookup = [std::time::Duration::ZERO; 4];
    assert_eq!(script.probes.len(), cut.reads.len());
    let mut rankings = BTreeMap::new();
    let mut paired = BTreeSet::new();
    for (probe, r) in script.probes.iter().zip(&cut.reads) {
        let q = &probe.q;
        let mut route = |router: &Router, arm: usize| {
            let start = Instant::now();
            let selected = router.find(q);
            lookup[arm] += start.elapsed();
            assert_eq!(selected, router.scan(q), "selective search changed {q:?}");
            assert!(selected.iter().all(|i| cut.current.contains(i)));
            selected
        };
        let base = route(&local, 0);
        let proposed = route(&fixed, 1);
        let derived = route(&dynamic, 2);
        let mut narrow = q.clone();
        narrow.role %= 4;
        let start = Instant::now();
        let direct = tasks(items, &cut.current, q);
        lookup[3] += start.elapsed();
        let ranked = union(derived.clone(), &r.axes);
        let reserved = reserve(items, script.day, q, &derived, &ranked);
        let arms = [
            window.clone(),
            r.ordinary.clone(),
            r.axes.clone(),
            base.clone(),
            union(base, &r.axes),
            union(proposed, &r.axes),
            ranked,
            folded.find(&narrow),
            direct,
            union(control.find(q), &r.axes),
            reserved,
        ];
        // Every routed source was already somewhere in the broad axis
        // lookup. The combined arms can change the order, never this set.
        let axis_set = r.axes.iter().copied().collect::<BTreeSet<_>>();
        for i in [4, 5, 6, 9, 10] {
            assert_eq!(arms[i].iter().copied().collect::<BTreeSet<_>>(), axis_set);
        }
        // Two assignments can have identical wording and routing inputs.
        // Their first seven candidate lists must then be identical.
        let key = (
            q.class,
            q.role,
            q.predicate,
            q.subject.as_ref(),
            q.words.as_str(),
        );
        if let Some((prior, first)) = rankings.insert(key, (&q.brief, arms[..7].to_vec())) {
            assert_eq!(first, arms[..7]);
            if *prior != q.brief {
                paired.insert(q.role);
            }
        }
        for list in &arms {
            assert_eq!(list.len(), list.iter().collect::<BTreeSet<_>>().len());
            assert!(list.iter().all(|&i| items[i].day <= script.day));
        }
        // Single mention of that subject/predicate at least a year old.
        // This is a scoring stratum, never a reason to return an item.
        let rare = probe.wanted.is_some_and(|id| {
            let x = &items[id];
            script.day >= x.day + 365
                && items
                    .iter()
                    .filter(|y| {
                        y.day <= script.day
                            && y.standing != Standing::Elsewhere
                            && y.subject == x.subject
                            && y.predicate == x.predicate
                    })
                    .count()
                    == 1
        });
        for (row, limit) in results.iter_mut().zip([6, usize::MAX]) {
            let views =
                arms.iter()
                    .map(|list| {
                        let visible: Vec<_> = list
                            .iter()
                            .copied()
                            .filter(|&i| items[i].standing == Standing::Active)
                            .collect();
                        let (shown, spent) = packed(&visible, &costs, limit);
                        let answer = answer(items, &cut.current, q, &shown);
                        assert!(answer
                            .is_none_or(|id| shown.contains(&id) && cut.current.contains(&id)));
                        View {
                            available: probe.wanted.is_some_and(|id| visible.contains(&id)),
                            shown,
                            spent,
                            answer,
                        }
                    })
                    .collect::<Vec<_>>();
            for (i, v) in views.iter().enumerate() {
                assert!(v.spent <= 1024);
                let invalid = arms[i]
                    .iter()
                    .filter(|&&id| items[id].standing != Standing::Active)
                    .count();
                for count in [
                    &mut row.totals[i],
                    &mut row.by_family.entry(probe.family).or_default()[i],
                ] {
                    count.invalid += invalid;
                    count.add(probe, items, rare, &views, i);
                }
            }
        }
    }
    assert_eq!(paired, BTreeSet::from([0, 1, 2, 3, 4, 5, 6, 7]));
    eprintln!("cost items={} eligible={} questions={} links={}/{} learn={learn:?} build(D F G)={build_local:?} {build_fixed:?} {build_dynamic:?} lookup(D F G task)={lookup:?}",items.len(),cut.current.len(),cut.reads.len(),script.prescribed.len(),pairs.len());
    results
}

fn report(label: &str, r: &Results) {
    for (arm, s) in READERS.iter().zip(&r.totals) {
        eprintln!("{label} {arm} n={} pre={} packed={} hit={} +{} -{} rare={}/{} ctrl={}/{} raw={} wrong={} other={}/{} raw_blocked={} blocked={}/{} tokens={} peak={} promoted_noise={}/{} vsE=+{}-{}",
            s.positive,s.available,s.in_budget,s.hit,s.gained,s.lost,s.rare_hit,s.rare,
            s.false_answers,s.controls,s.raw_false,s.wrong,s.irrelevant,s.shown,s.invalid,
            s.blocked,s.disclosed,s.tokens,s.peak,s.noise,s.cross,s.transfer,s.displaced);
        if *arm == "reserve" {
            eprintln!(
                "{label} versus learned +{} -{}",
                s.over_dynamic, s.under_dynamic
            );
        }
        assert_eq!(s.hit + s.under_dynamic, r.totals[6].hit + s.over_dynamic);
        assert_eq!(s.hit + s.lost, r.totals[0].hit + s.gained);
        assert_eq!(s.hit + s.displaced, r.totals[4].hit + s.transfer);
        assert!(s.hit <= s.in_budget && s.in_budget <= s.available && s.available <= s.positive);
        assert_eq!(
            s.false_answers + s.wrong + s.blocked + s.disclosed,
            0,
            "{arm}"
        );
    }
    for (family, row) in &r.by_family {
        eprintln!(
            "{label} {family} positive={} controls={} hits={:?}",
            row[0].positive,
            row[0].controls,
            row.each_ref().map(|s| s.hit)
        );
    }
}

fn trial(seed: u32, extra: usize) -> [Results; 2] {
    let script = cases::script(seed, extra);
    let (cut, costs) = sources::timed(&script.items, script.day, &question_list(&script));
    eprintln!(
        "seed={seed} extra={extra} capture={:?} snapshot={:?} ordinary={:?} axes={:?}",
        costs.capture, costs.snapshot, costs.ordinary, costs.axes
    );
    let rows = compare(&script, &cut);
    for (r, limit) in rows.iter().zip(["six", "full"]) {
        report(&format!("{seed}/{extra}/{limit}"), r);
    }
    // Freeze retrieved answers, including losses. The key is not an input
    // to any reader. Timings vary by machine and never determine a pass.
    let (six, old) = match (seed, extra) {
        (7103, 0) => ([6, 5, 7, 12, 14, 16, 17, 11, 24, 14, 18], 7),
        (7103, 48) => ([6, 5, 7, 12, 14, 15, 15, 8, 24, 14, 16], 7),
        (7103, 192) => ([6, 5, 7, 6, 8, 8, 8, 5, 24, 8, 15], 1),
        (7207, 48) => ([6, 5, 7, 12, 14, 16, 16, 9, 24, 14, 17], 7),
        (7211, 48) => ([6, 5, 7, 11, 13, 15, 15, 8, 24, 13, 17], 6),
        (8369, 192) => ([6, 5, 7, 5, 7, 7, 7, 5, 24, 7, 15], 0),
        (8419, 192) => ([6, 5, 7, 8, 10, 10, 10, 5, 24, 10, 15], 3),
        _ => panic!("unregistered comparison"),
    };
    let wide = match extra {
        0 => [24, 5, 24, 14, 24, 24, 24, 14, 24, 24, 24],
        48 => [
            if seed == 7207 { 17 } else { 18 },
            5,
            24,
            14,
            24,
            24,
            24,
            14,
            24,
            24,
            24,
        ],
        192 => [7, 5, 8, 14, 16, 18, 19, 14, 24, 16, 19],
        _ => unreachable!(),
    };
    for (r, expected) in rows.iter().zip([six, wide]) {
        assert_eq!(r.totals.each_ref().map(|s| s.hit), expected);
        for count in &r.totals {
            assert_eq!((count.positive, count.controls, count.rare), (24, 22, 8));
        }
        assert_eq!(r.totals[1].invalid, 1);
    }
    assert_eq!(rows[0].totals[6].rare_hit, old);
    assert_eq!(rows[0].totals[10].rare_hit, 8);
    assert_eq!(rows[0].totals[10].under_dynamic, 0);
    if extra == 192 {
        let full = &rows[1].totals;
        assert_eq!(
            full.each_ref().map(|s| s.rare_hit),
            [0, 0, 0, 8, 8, 8, 8, 8, 8, 8, 8]
        );
        assert_eq!((full[6].gained, full[6].lost), (12, 0));
        if seed != 7103 {
            assert_eq!((full[6].noise, full[6].cross), (39, 42));
        }
    }
    rows
}

#[test]
fn class_and_affinity_comparisons_hold_at_both_budgets() {
    trial(7103, 0);
    trial(7103, 48);
    trial(7103, 192);
    for seed in [7207, 7211] {
        trial(seed, 48);
    }
}

#[test]
fn a_reservation_changes_order_only_and_can_cost_a_recent_hit() {
    let script = cases::script(7103, 0);
    let q = &script.probes[0].q;
    let mut items = vec![script.items[0].clone(); 8];
    for (i, item) in items.iter_mut().enumerate() {
        item.day = 700 - i as u64;
    }
    items[6].day = 1;
    items[7].class = script.items[1].class;
    let ids = (0..8).collect::<Vec<_>>();
    let moved = reserve(&items, 760, q, &ids, &ids);
    assert_eq!(moved, [0, 1, 2, 3, 6, 7, 4, 5]);
    // The oldest record can belong to another task. A second old local
    // target then loses its place even with checked support.
    for (n, item) in items.iter_mut().enumerate() {
        item.subject = format!("person{n}");
        if n != 5 {
            item.brief = "unrelated".into();
        }
    }
    items[5].day = 200;
    let eligible = ids.iter().copied().collect();
    assert_eq!(answer(&items, &eligible, q, &ids[..6]), Some(5));
    let changed = reserve(&items, 760, q, &ids, &ids);
    assert_eq!(answer(&items, &eligible, q, &changed[..6]), None);
    let mut named = q.clone();
    named.subject = Some(items[0].subject.clone());
    assert_eq!(reserve(&items, 760, &named, &ids, &ids), ids);
    items[5].day = 695;
    assert_eq!(reserve(&items, 760, q, &ids[..6], &ids), ids);
}

#[test]
fn new_people_test_the_reservation_without_changing_the_routes() {
    for seed in [8369, 8419] {
        trial(seed, 192);
    }
}

#[test]
fn only_checked_assignments_can_answer_and_a_tie_outside_the_budget_counts() {
    let script = cases::script(7103, 0);
    let p = script.probes.iter().find(|p| p.wanted.is_some()).unwrap();
    let item = &script.items[p.wanted.unwrap()];
    let pair = [item.clone(), item.clone()];
    assert_eq!(answer(&pair, &BTreeSet::from([0]), &p.q, &[0]), Some(0));
    assert_eq!(answer(&pair, &BTreeSet::from([0]), &p.q, &[1]), None);
    assert_eq!(answer(&pair, &BTreeSet::from([0, 1]), &p.q, &[0]), None);
    let mut wrong = p.q.clone();
    wrong.brief.clear();
    assert_eq!(answer(&pair, &BTreeSet::from([0]), &wrong, &[0]), None);
    wrong.brief.push_str("unrelated");
    assert_eq!(answer(&pair, &BTreeSet::from([0]), &wrong, &[0]), None);
    assert_eq!(packed(&[1, 0], &[25, 1000], 6), (vec![1], 1000));
}

// The subject of the inquiry is a project. The grammatical subject of
// each checked fact is a person. In this synthetic binding the scope and
// offset of the project's first turn supply its stable identity. The
// display name is only for finding candidates.
#[test]
fn one_inquiry_keeps_eight_roles_across_a_revision_and_an_equal_name() {
    let local = Class {
        domain: "clinic",
        theme: "queues",
    };
    let peer = Class {
        domain: "harbour",
        theme: "queues",
    };
    let key = |scope: &str, origin: usize| format!("{scope}/opening-turn/{origin}");
    let names = [
        "Alda", "Brin", "Cori", "Deen", "Elda", "Fern", "Guri", "Hett", "Iver", "Juno", "Kiri",
        "Lumi", "Mira", "Nora", "Olin", "Perr",
    ];
    let mut items: Vec<_> = names
        .iter()
        .enumerate()
        .map(|(i, name)| Item {
            class: local,
            role: (i % 8) as u8,
            subject: name.to_string(),
            predicate: "works-at",
            value: if i < 8 { "Mallow" } else { "Alder" }.into(),
            day: i as u64 + 1,
            brief: key("here", i / 8 * 8),
            standing: Standing::Active,
        })
        .collect();
    let mut revised = items[7].clone();
    revised.day = 25;
    revised.value = "Wharf".into();
    revised.class = peer;
    items.push(revised);
    let mut qs: Vec<_> = (0..8)
        .map(|role| Question {
            class: local,
            role,
            subject: None,
            predicate: "works-at",
            brief: key("here", 0),
            words: "Where did the lead on the Queue pilot work?".into(),
        })
        .collect();
    let links = [Link {
        from: local,
        to: peer,
        role: 7,
    }];
    let original = sources::read(&items, 20, &qs);
    let later = sources::read(&items, 30, &qs);
    for (cut, seven) in [(&original, 7), (&later, 16)] {
        let router = Router::new(&items, &cut.current, &links);
        for (role, q) in qs.iter().enumerate() {
            let shown = router.find(q);
            assert_eq!(shown, router.scan(q));
            let target = if role == 7 { seven } else { role };
            assert_eq!(shown.len(), 2);
            assert_eq!(answer(&items, &cut.current, q, &shown), Some(target));
            let mut other = q.clone();
            other.brief = key("here", 8);
            assert_eq!(router.find(&other), shown);
            assert_eq!(answer(&items, &cut.current, &other, &shown), Some(role + 8));
            other.brief = key("elsewhere", 0);
            assert_eq!(answer(&items, &cut.current, &other, &shown), None);
            other.brief.clear();
            assert_eq!(answer(&items, &cut.current, &other, &shown), None);
        }
    }
    // At the later cut, withdrawing the proposed route may lose a match.
    // Neither the old workplace nor the namesake is a valid substitute.
    let no_link = Router::new(&items, &later.current, &[]);
    let last = qs.pop().unwrap();
    assert_eq!(no_link.find(&last), [15]);
    assert_eq!(
        answer(&items, &later.current, &last, &no_link.find(&last)),
        None
    );
    assert!(!original.current.contains(&16));
    assert!(!later.current.contains(&7));
    assert!(original.current.contains(&7));
}

// T08 x T09. Only words enter a request. The date here limits which
// notes can identify a person. It never restores a superseded statement.
fn from_words(
    script: &Script,
    current: &BTreeSet<usize>,
    screen: &selective::Screen<'_>,
    words: &str,
    costs: &[u64],
) -> (Option<usize>, u64) {
    let items = &script.items;
    let (day, request) = words
        .strip_prefix("In the first 30 days of notes, ")
        .map_or((script.day, words), |tail| (30.min(script.day), tail));
    let inventory = natural::Inventory::at(items, current, day);
    let Some(q) = inventory.question(request) else {
        return (None, 0);
    };
    assert!(q.brief.is_empty());
    let selected = screen.find(&q);
    let (shown, spent) = packed(&selected, costs, 6);
    // Check for a second binding independently of the screen and
    // budget. A date restricting identification cannot hide a conflict.
    let mut matching = current.iter().copied().filter(|&i| {
        let x = &items[i];
        x.standing == Standing::Active
            && x.day <= script.day
            && Some(&x.subject) == q.subject.as_ref()
            && x.predicate == q.predicate
    });
    let id = matching.next().filter(|i| {
        matching.next().is_none()
            && items[*i].day <= day
            && items[*i].class == q.class
            && items[*i].role == q.role
            && shown.contains(i)
    });
    (id, spent)
}

#[test]
fn words_and_screening_preserve_silence_and_require_an_explicit_time_cue() {
    for seed in [9341, 9413] {
        let mut s = cases::script(seed, 192);
        let cut = sources::read(&s.items, s.day, &[]);
        let variants = natural::wordings(&s);
        let costs = s
            .items
            .iter()
            .map(|x| tokens((sources::PROMPT.len() + 1 + sources::reply(x).len()) as u64))
            .collect::<Vec<_>>();
        for item in &mut s.items {
            item.brief.clear();
        }
        let pairs = inferred(&s.observations, s.day)
            .into_keys()
            .collect::<Vec<_>>();
        let screen = selective::Screen::roles(&s.items, &cut.current, &pairs);
        let read = |text: &str| from_words(&s, &cut.current, &screen, text, &costs);
        let mut hits = 0;
        let mut silent = 0;
        let mut used = 0;
        for (i, alt) in variants {
            let probe = &s.probes[i];
            let (got, spent) = read(&probe.q.words);
            assert_eq!(read(&alt), (got, spent));
            if let Some(id) = got {
                assert_eq!(Some(id), probe.wanted);
                assert_eq!(spent, costs[id]);
                hits += 1;
            } else if probe.wanted.is_none() {
                silent += 1;
            }
            used += spent;
        }
        let mut without = 0;
        let mut dated = 0;
        for (expected, text) in natural::PANEL.iter().enumerate() {
            let (got, _) = read(text);
            if let Some(id) = got {
                assert_eq!(id, expected);
                without += 1;
            }
            let request = format!("In the first 30 days of notes, {}", text.to_lowercase());
            let (id, spent) = read(&request);
            assert_eq!(id, Some(expected));
            assert_eq!(spent, costs[expected]);
            dated += spent;
        }
        eprintln!("combined {seed}: hits={hits}/24 silent={silent}/22 tokens={used} team={without}/8 first-month=8/8 tokens={dated}");
        assert_eq!((hits, silent), (5, 22));
    }
}
