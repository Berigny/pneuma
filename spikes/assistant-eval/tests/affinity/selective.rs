//! E60-T09. Spend context only on rows that could answer some assignment.
//! The requested assignment is invisible until the full-cut answer check.
use super::*;
use std::time::Duration;

type Key<'a> = (u8, &'static str, Option<&'a str>);

pub(super) struct Screen<'a> {
    items: &'a [Item],
    links: &'a [Link],
    rows: BTreeMap<Key<'a>, BTreeSet<usize>>,
}

impl<'a> Screen<'a> {
    /// A control with no task annotations in the directory.
    pub(super) fn roles(items: &'a [Item], current: &BTreeSet<usize>, links: &'a [Link]) -> Self {
        let mut rows = BTreeMap::<_, BTreeSet<_>>::new();
        for &i in current {
            let x = &items[i];
            if x.standing == Standing::Active && x.role < 8 {
                for subject in [None, Some(x.subject.as_str())] {
                    rows.entry((x.role, x.predicate, subject))
                        .or_default()
                        .insert(i);
                }
            }
        }
        Self { items, links, rows }
    }

    /// Group by the dimensions of the final veto, across *all* classes.
    /// A missing assignment never matches. Two current members of a group
    /// would veto each other for any request that could use them. A named
    /// question can split a group, so we count that case independently.
    pub(super) fn new(items: &'a [Item], current: &BTreeSet<usize>, links: &'a [Link]) -> Self {
        let mut out = Self::roles(items, current, links);
        for ids in out.rows.values_mut() {
            let mut counts = BTreeMap::new();
            for &i in ids.iter() {
                *counts.entry(items[i].brief.as_str()).or_insert(0usize) += 1;
            }
            ids.retain(|&i| {
                let task = items[i].brief.as_str();
                !task.is_empty() && counts[task] == 1
            });
        }
        out
    }

    pub(super) fn find(&self, q: &Question) -> Vec<usize> {
        let Some(ids) = self.rows.get(&(q.role, q.predicate, q.subject.as_deref())) else {
            return vec![];
        };
        // T06's actual walk, including all four passes for roles 4..7.
        // Keep the same dated fallback as G for surviving unlinked rows.
        let routed = Router::new(self.items, ids, self.links).find(q);
        let mut by_day: Vec<_> = ids.iter().copied().collect();
        by_day.sort_unstable_by_key(|&i| Reverse((self.items[i].day, i)));
        union(routed, &by_day)
    }
}

// Independent exhaustive order over every source at the cut, including
// the fallback. Compare both filters to deleting rows from this complete
// order, counting every possible competitor afresh without the directory.
fn scan(
    items: &[Item],
    current: &BTreeSet<usize>,
    links: &[Link],
    q: &Question,
) -> [Vec<usize>; 3] {
    let mut broad: Vec<_> = items
        .iter()
        .enumerate()
        .filter(|(i, x)| {
            current.contains(i)
                && x.standing == Standing::Active
                && x.predicate == q.predicate
                && q.subject.as_ref().is_none_or(|s| s == &x.subject)
        })
        .map(|(i, _)| i)
        .collect();
    broad.sort_unstable_by_key(|&i| {
        let x = &items[i];
        let tier = if x.role != q.role || q.role >= 8 {
            2
        } else if x.class == q.class {
            0
        } else if links.contains(&Link {
            from: q.class,
            to: x.class,
            role: q.role,
        }) {
            1
        } else {
            2
        };
        (tier, Reverse(x.day), Reverse(i))
    });
    let mut roles = broad.clone();
    roles.retain(|&i| q.role < 8 && items[i].role == q.role);
    let unique = roles
        .iter()
        .copied()
        .filter(|&i| {
            let x = &items[i];
            !x.brief.is_empty() && !roles.iter().any(|&j| j != i && items[j].brief == x.brief)
        })
        .collect();
    [broad, roles, unique]
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Counts {
    eligible: usize,
    shown: usize,
    other: usize,
    promoted: usize,
    noise: usize,
    hits: usize,
    gained: usize,
    lost: usize,
    rare: usize,
    wrong: usize,
    false_responses: usize,
    blocked: usize,
    tokens: u64,
}

impl Counts {
    fn record(&mut self, p: &Probe, items: &[Item], v: &View, g: &View, e: &[usize], rare: bool) {
        self.eligible += usize::from(v.available);
        self.tokens += v.spent;
        self.shown += v.shown.len();
        for &id in &v.shown {
            let other = p.wanted != Some(id);
            self.other += usize::from(other);
            self.blocked += usize::from(items[id].standing != Standing::Active);
            if items[id].class.domain != p.q.class.domain && !e.contains(&id) {
                self.promoted += 1;
                self.noise += usize::from(other);
            }
        }
        if let Some(target) = p.wanted {
            let hit = v.answer == Some(target);
            self.hits += usize::from(hit);
            self.gained += usize::from(hit && g.answer != p.wanted);
            self.lost += usize::from(!hit && g.answer == p.wanted);
            self.wrong += usize::from(!hit && v.answer.is_some());
            self.rare += usize::from(hit && rare);
        } else {
            self.false_responses += usize::from(v.answer.is_some());
        }
    }
}

fn measured<T>(time: &mut Duration, op: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let result = op();
    *time += start.elapsed();
    result
}

fn trial(seed: u32, extra: usize) -> ([[Counts; 3]; 2], [Counts; 2]) {
    let script = cases::script(seed, extra);
    let items = &script.items;
    let (cut, costs) = sources::timed(items, script.day, &question_list(&script));
    let current = &cut.current;
    let links: Vec<_> = inferred(&script.observations, script.day)
        .into_keys()
        .collect();
    let local = Router::new(items, current, &[]);
    let mut build = [Duration::ZERO; 3];
    let broad = measured(&mut build[0], || Router::new(items, current, &links));
    let roles = measured(&mut build[1], || Screen::roles(items, current, &links));
    let screen = measured(&mut build[2], || Screen::new(items, current, &links));
    let roles_local = Screen::roles(items, current, &[]);
    let screen_local = Screen::new(items, current, &[]);
    // Sensitivity to the generator. Keep every source text, date and
    // question, but give each added distractor a separate assignment.
    // Capture and axes are unchanged because briefs are annotations only.
    let mut varied = items.clone();
    for (i, x) in varied.iter_mut().enumerate().skip(items.len() - extra) {
        x.brief = format!("independent job {i}");
    }
    let independent = Screen::new(&varied, current, &links);
    let mut changed: [Counts; 2] = Default::default();
    let mut via_links = [[[0usize; 2]; 3]; 2];
    let mut lookup = [Duration::ZERO; 3];
    let mut direct = Duration::ZERO;
    let prices: Vec<_> = items
        .iter()
        .enumerate()
        .map(|(i, x)| {
            if !current.contains(&i) {
                return 0;
            }
            tokens((sources::PROMPT.len() + 1 + sources::reply(x).len()) as u64)
        })
        .collect();
    let mut row: [[Counts; 3]; 2] = Default::default();
    let mut frame_hits = [[[0usize; 3]; 2]; 2];
    let mut positives = [0usize; 2];
    let mut volumes = [[0usize; 3]; 2];
    let mut old = 0;
    assert_eq!(script.probes.len(), cut.reads.len());
    for (p, r) in script.probes.iter().zip(&cut.reads) {
        let q = &p.q;
        let frame = usize::from(q.role >= 4);
        positives[frame] += usize::from(p.wanted.is_some());
        let base = union(local.find(q), &r.axes);
        let lists = [
            measured(&mut lookup[0], || union(broad.find(q), &r.axes)),
            measured(&mut lookup[1], || roles.find(q)),
            measured(&mut lookup[2], || screen.find(q)),
        ];
        let no_links = [base, roles_local.find(q), screen_local.find(q)];
        let alternative = independent.find(q);
        assert_eq!(alternative, scan(&varied, current, &links, q)[2]);
        let reference = measured(&mut direct, || scan(items, current, &links, q));
        assert_eq!(lists, reference, "ordered alternatives {q:?}");
        for (i, ids) in lists.iter().enumerate() {
            volumes[frame][i] += ids.len();
            assert!(ids.iter().all(|id| current.contains(id)
                && items[*id].standing == Standing::Active
                && items[*id].day <= script.day));
        }
        let mut unbound = q.clone();
        unbound.brief.clear();
        unbound.words.clear();
        assert_eq!(screen.find(&unbound), lists[2]);
        assert_eq!(roles.find(&unbound), lists[1]);
        assert_eq!(answer(items, current, &unbound, &lists[2]), None);
        let rare = p.wanted.is_some_and(|i| {
            let x = &items[i];
            script.day >= x.day + 365
                && items
                    .iter()
                    .filter(|y| {
                        y.day <= script.day
                            && y.standing != Standing::Elsewhere
                            && y.predicate == x.predicate
                            && y.subject == x.subject
                    })
                    .count()
                    == 1
        });
        old += usize::from(rare);
        for (b, limit) in [6, usize::MAX].into_iter().enumerate() {
            let (e, _) = packed(&no_links[0], &prices, limit);
            let views = lists.each_ref().map(|ids| {
                let (shown, spent) = packed(ids, &prices, limit);
                let answer = answer(items, current, q, &shown);
                assert!(spent <= 1024 && shown.len() <= limit);
                assert!(answer.is_none_or(|i| current.contains(&i) && shown.contains(&i)));
                View {
                    shown,
                    spent,
                    answer,
                    available: p.wanted.is_some_and(|i| ids.contains(&i)),
                }
            });
            let (shown, spent) = packed(&alternative, &prices, limit);
            let result = answer(&varied, current, q, &shown);
            let disrupted = View {
                available: p.wanted.is_some_and(|id| alternative.contains(&id)),
                shown,
                spent,
                answer: result,
            };
            changed[b].record(p, &varied, &disrupted, &views[0], &e, rare);
            for (i, v) in views.iter().enumerate() {
                let (plain, _) = packed(&no_links[i], &prices, limit);
                for &id in &v.shown {
                    if items[id].class.domain != q.class.domain && !plain.contains(&id) {
                        via_links[b][i][0] += usize::from(Some(id) != p.wanted);
                        via_links[b][i][1] += 1;
                    }
                }
                row[b][i].record(p, items, v, &views[0], &e, rare);
                frame_hits[b][frame][i] += usize::from(v.answer.is_some() && v.answer == p.wanted);
            }
        }
    }
    assert_eq!(
        (positives.iter().sum::<usize>(), old, script.probes.len()),
        (24, 8, 46)
    );
    eprintln!("screen {seed}/{extra} current={} positives={positives:?} volume={volumes:?} hits={frame_hits:?} capture={:?} snapshot={:?} axes={:?} build={build:?} lookup={lookup:?} scan_all_three={direct:?}",current.len(),costs.capture,costs.snapshot,costs.axes);
    for (limit, arms) in ["six", "full"].into_iter().zip(&row) {
        for (name, s) in ["G", "role", "unique"].into_iter().zip(arms) {
            eprintln!("{seed}/{extra}/{limit} {name} {s:?}");
            assert_eq!(
                (s.eligible, s.lost, s.blocked, s.wrong, s.false_responses),
                (24, 0, 0, 0, 0)
            );
            assert_eq!(s.hits, arms[0].hits + s.gained);
            assert!(s.tokens <= arms[0].tokens);
        }
        assert!(arms[2].other < arms[0].other);
    }
    eprintln!("links only {seed}/{extra} noise/total={via_links:?} distinct={changed:?}");
    for s in &changed {
        assert_eq!(
            (s.eligible, s.lost, s.blocked, s.wrong, s.false_responses),
            (24, 0, 0, 0, 0)
        );
    }
    (row, changed)
}

#[test]
fn selective_matches_direct_inspection_before_both_budgets() {
    let mut full = [0_u64; 3];
    let mut tight_cost = [0_u64; 3];
    let mut independent = 0;
    for (seed, extra, six, rare) in [
        (7103, 0, [17, 20, 24], 7),
        (7103, 192, [8, 8, 24], 1),
        (9341, 192, [7, 7, 24], 0),
        (9413, 192, [8, 8, 24], 1),
    ] {
        let ([tight, normal], varied) = trial(seed, extra);
        if seed != 7103 {
            for i in 0..3 {
                full[i] += normal[i].tokens;
                tight_cost[i] += tight[i].tokens;
            }
            independent += varied[0].hits;
        }
        assert_eq!(tight.each_ref().map(|s| s.hits), six);
        assert_eq!(tight.each_ref().map(|s| s.rare), [rare, rare, 8]);
        assert_eq!(
            normal.each_ref().map(|s| s.hits),
            [if extra == 0 { 24 } else { 19 }, 24, 24]
        );
        for row in [tight, normal] {
            assert_eq!((row[2].shown, row[2].other, row[2].tokens), (93, 69, 1059));
        }
    }
    assert_eq!(full, [71600, 16785, 2118]);
    assert_eq!(tight_cost, [4948, 3774, 2118]);
    assert_eq!(independent, 17);
}

#[test]
fn a_cross_class_veto_survives_hidden_rows_and_changes_only_on_a_fresh_cut() {
    let s = cases::script(7103, 0);
    for role in [0, 7] {
        let mut q = s.probes[role].q.clone();
        let first = s.items[role].clone();
        let mut rival = first.clone();
        rival.class = s.items[(role + 1) % 8].class;
        rival.subject = "Alder".into();
        rival.value = "Willow".into();
        rival.day = 20;
        let mut revised = first.clone();
        revised.day = 30;
        revised.value = "Quartz".into();
        let mut unbound = first.clone();
        unbound.subject = "Ash".into();
        unbound.day = 19;
        unbound.brief.clear();
        let items = [first, rival, revised, unbound];
        let before = sources::read(&items, 19, &[q.clone()]);
        let after = sources::read(&items, 20, &[q.clone()]);
        let later = sources::read(&items, 30, &[q.clone()]);
        let show = |c: &Cut, request: &Question| Screen::new(&items, &c.current, &[]).find(request);
        assert_eq!(show(&before, &q), [0]);
        assert_eq!(answer(&items, &before.current, &q, &[0]), Some(0));
        assert_eq!(after.current, BTreeSet::from([0, 1, 3]));
        let visible = Screen::roles(&items, &after.current, &[]).find(&q);
        assert_eq!(visible, [3, 0, 1]);
        // The off-route rival would be below this budget. Its veto stands.
        let (packed, _) = packed(&visible, &[12; 4], 2);
        assert_eq!(packed, [3, 0]);
        assert_eq!(answer(&items, &after.current, &q, &packed), None);
        assert!(show(&after, &q).is_empty());
        q.subject = Some(items[0].subject.clone());
        assert_eq!(show(&after, &q), [0]);
        assert_eq!(show(&later, &q), [2]);
        assert_eq!(answer(&items, &later.current, &q, &[0]), None);
        assert_eq!(answer(&items, &later.current, &q, &[2]), Some(2));
        assert_eq!(show(&before, &q), [0]);
        q.role = 8;
        assert!(show(&later, &q).is_empty());
    }
}

#[test]
fn expired_assignments_cannot_contribute_even_via_a_learned_route() {
    let s = cases::script(7103, 0);
    for r in [0, 7] {
        let mut q = s.probes[r].q.clone();
        let mut person = s.items[r].clone();
        q.class = s.items[(r + 1) % 8].class;
        let links = [Link {
            from: q.class,
            to: person.class,
            role: q.role,
        }];
        person.day = 10;
        let items = [person];
        let live = sources::read(&items, 30, &[]).current;
        // Scripted assignment valid on [10, 30). Rebuild the directory
        // at expiry. An old shortlist has no authority at a later cut.
        let current = |day| {
            live.iter()
                .copied()
                .filter(|&i| (items[i].day..30).contains(&day))
                .collect::<BTreeSet<_>>()
        };
        let early = current(29);
        let late = current(30);
        let old = Screen::new(&items, &early, &links).find(&q);
        assert_eq!(old, [0]);
        assert_eq!(answer(&items, &early, &q, &old), Some(0));
        assert!(Screen::new(&items, &late, &links).find(&q).is_empty());
        assert!(Screen::roles(&items, &late, &links).find(&q).is_empty());
        assert_eq!(answer(&items, &late, &q, &old), None);
    }
}
