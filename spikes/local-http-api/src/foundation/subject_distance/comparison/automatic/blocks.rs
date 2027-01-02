//! Test-only early bounds. Precompute postings for blocks of records at
//! the same checked place. No term identifies a place. Candidate eligibility
//! still comes from the application projection on this immutable corpus.
use super::*;
use std::collections::BinaryHeap;
use std::time::Instant;

mod lookup;

const WIDTH: usize = 32;
type Prefix = (Reverse<usize>, bool, usize);
type Ranked = (SortKey, usize, usize);

struct Block {
    place: Option<Path>,
    rows: Vec<usize>,
}

struct Index<'a> {
    corpus: &'a Corpus,
    blocks: Vec<Block>,
    location: Vec<(usize, usize)>,
    masks: BTreeMap<&'a str, Vec<(usize, u32)>>,
}

#[derive(Default)]
struct Active {
    candidates: u32,
    contributions: Vec<(u32, usize)>,
    maximum: usize,
    exact: bool,
    distance: usize,
}

struct Request {
    active: Vec<Active>,
    terms: Vec<u16>,
    focus: Places,
    hits: usize,
}

fn bits(mut mask: u32) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        if mask == 0 {
            return None;
        }
        let n = mask.trailing_zeros() as usize;
        mask &= mask - 1;
        Some(n)
    })
}

impl<'a> Index<'a> {
    fn build(corpus: &'a Corpus) -> Self {
        let mut by_path = BTreeMap::<_, Vec<usize>>::new();
        for (row, &path) in corpus.paths.iter().enumerate() {
            by_path.entry(path).or_default().push(row);
        }
        let mut location = vec![(0, 0); corpus.paths.len()];
        let mut blocks = Vec::new();
        let mut masks = BTreeMap::<&str, Vec<(usize, u32)>>::new();
        for (place, group) in by_path {
            for rows in group.chunks(WIDTH) {
                let b = blocks.len();
                let mut local = BTreeMap::<&str, u32>::new();
                for (j, &row) in rows.iter().enumerate() {
                    location[row] = (b, j);
                    for term in &corpus.words[row] {
                        *local.entry(term).or_default() |= 1 << j;
                    }
                }
                for (term, mask) in local {
                    masks.entry(term).or_default().push((b, mask));
                }
                blocks.push(Block {
                    place,
                    rows: rows.to_vec(),
                });
            }
        }
        Self {
            corpus,
            blocks,
            location,
            masks,
        }
    }

    fn prepare(&self, text: &str) -> Request {
        self.prepare_via(text, lookup::Route::Map).0
    }

    fn prepare_via(&self, text: &str, route: lookup::Route<'_>) -> (Request, u128) {
        let start = Instant::now();
        let mut active: Vec<_> = self.blocks.iter().map(|_| Active::default()).collect();
        let mut terms = vec![0; self.location.len()];
        let mut complete = true;
        let mut count = 0;
        route.visit(self.corpus, text, |row, n| {
            let (b, j) = self.location[row];
            active[b].candidates |= 1 << j;
            complete &= self.blocks[b].place.is_some();
            terms[row] = u16::try_from(n).expect("short synthetic query");
            count += 1;
        });
        let elapsed = start.elapsed().as_nanos();
        let request = tokens(
            text.trim_end_matches(['?', ' '])
                .rsplit(['.', '!', '?', ';'])
                .next()
                .unwrap_or(text),
        );
        let mut votes = [BTreeMap::<Path, (usize, usize)>::new(), BTreeMap::new()];
        for word in tokens(text) {
            let Some(posting) = self.masks.get(word.as_str()) else {
                continue;
            };
            let frequency = self.corpus.frequency[&word];
            let size = self.location.len();
            if word.chars().count() < 3 || 5 * frequency > size {
                continue;
            }
            let weight = 1 + (size / frequency).ilog2() as usize;
            let flag = usize::from(request.contains(&word));
            let score = (2 + flag) * weight;
            let mut seen = Places::new();
            for &(b, mask) in posting {
                let block = &mut active[b];
                let overlap = block.candidates & mask;
                if overlap == 0 {
                    continue;
                }
                // Sum the union of available positive contributions. They
                // need not co-occur on a single row, hence an upper bound.
                block.maximum += score;
                block.contributions.push((overlap, score));
                if let Some(p) = self.blocks[b].place {
                    if seen.insert(p) {
                        let entry = votes[flag].entry(p).or_default();
                        entry.0 += 1;
                        entry.1 += weight;
                    }
                }
            }
        }
        let mut focus = Places::new();
        for field in votes {
            let mut valid: Vec<_> = field
                .into_iter()
                .filter_map(|(p, (n, w))| (n >= 2).then_some((w, p)))
                .collect();
            valid.sort_unstable();
            if let Some(&(best, p)) = valid.last() {
                if valid.len() == 1 || valid[valid.len() - 2].0 < best {
                    focus.insert(p);
                }
            }
        }
        for (b, group) in active.iter_mut().zip(&self.blocks) {
            if let Some(p) = group.place {
                b.exact = focus.contains(&p);
                if complete {
                    b.distance = focus
                        .iter()
                        .map(|&other| cost(Order::Nearest, p, other))
                        .min()
                        .unwrap_or_default();
                }
            }
        }
        (
            Request {
                active,
                terms,
                focus,
                hits: count,
            },
            elapsed,
        )
    }
}

#[derive(Clone, Copy, Debug)]
enum Method {
    All,
    Score,
    Distance,
}

const METHODS: [Method; 3] = [Method::All, Method::Score, Method::Distance];

fn prefix(a: &Active, method: Method) -> Prefix {
    match method {
        Method::Distance => (Reverse(a.maximum), !a.exact, a.distance),
        _ => (Reverse(a.maximum), false, 0),
    }
}

fn search(
    idx: &Index<'_>,
    request: &Request,
    recent: &[usize],
    method: Method,
) -> (Vec<usize>, usize) {
    let mut order: Vec<_> = request
        .active
        .iter()
        .enumerate()
        .filter(|(_, a)| a.candidates != 0)
        .collect();
    if !matches!(method, Method::All) {
        order.sort_by_key(|(_, a)| prefix(a, method));
    }
    let mut best = BinaryHeap::<Ranked>::new();
    let mut scored = 0;
    for (b, a) in order {
        if !matches!(method, Method::All) && best.len() == LIMIT {
            let (key, _, _) = best.peek().expect("six retained");
            // Strict comparison. Equal prefixes can win on raw matches
            // or recency. Later groups have no better optimistic key.
            if prefix(a, method) > (key.0, key.1, key.2) {
                break;
            }
        }
        let mut scores = [0; WIDTH];
        for &(mask, weight) in &a.contributions {
            for bit in bits(mask) {
                scores[bit] += weight;
            }
        }
        for bit in bits(a.candidates) {
            let row = idx.blocks[b].rows[bit];
            let key = (
                Reverse(scores[bit]),
                !a.exact,
                a.distance,
                Reverse(request.terms[row]),
            );
            let entry = (key, recent[row], row);
            if best.len() < LIMIT {
                best.push(entry);
            } else if let Some(mut worst) = best.peek_mut() {
                if entry < *worst {
                    *worst = entry;
                }
            }
            scored += 1;
        }
    }
    (
        best.into_sorted_vec().into_iter().map(|x| x.2).collect(),
        scored,
    )
}

fn exercise(corpus: &Corpus, questions: &[String], permutations: usize) {
    let build = Instant::now();
    let idx = Index::build(corpus);
    let build_us = build.elapsed().as_micros();
    let mut seed = 21417;
    let mut prep = Vec::new();
    let mut timing = [Vec::new(), Vec::new(), Vec::new()];
    let mut work = [0usize; 3];
    let mut count = 0;
    let mut wins = 0;
    // No targets or task placements are present in the search arguments.
    for q in questions {
        let read = corpus.suggest(q);
        let expected = &read.variants(&Places::new())[5];
        let mut recent: Vec<_> = (0..read.items.len()).collect();
        let mut tie = vec![0; corpus.paths.len()];
        let now = Instant::now();
        let request = idx.prepare(q);
        prep.push(now.elapsed().as_nanos());
        assert_eq!(request.focus, read.suggested);
        assert_eq!(request.hits, read.items.len());
        for k in 0..permutations {
            shuffle(&mut seed, &mut recent);
            for (r, &i) in recent.iter().enumerate() {
                tie[read.offsets[i]] = r;
            }
            let reference: Vec<_> = rank(expected, &recent)
                .into_iter()
                .take(LIMIT)
                .map(|i| read.offsets[i])
                .collect();
            let mut costs = [0; 3];
            for j in 0..3 {
                // Rotate execution order on every permutation.
                let m = (j + k) % 3;
                let now = Instant::now();
                let (rows, n) = search(&idx, &request, &tie, METHODS[m]);
                timing[m].push(now.elapsed().as_nanos());
                assert_eq!(rows, reference, "{:?}", METHODS[m]);
                costs[m] = n;
                work[m] += n;
            }
            assert_eq!(costs[0], read.items.len());
            assert!(costs[1] <= costs[0] && costs[2] <= costs[1]);
            wins += usize::from(costs[2] < costs[1]);
            count += 1;
        }
    }
    prep.sort_unstable();
    let sizes = idx.masks.values().map(Vec::len).sum::<usize>();
    eprintln!(
        "PREP,{},{},{},{},{},{},{},{}",
        corpus.paths.len(),
        idx.blocks.len(),
        sizes,
        build_us,
        count,
        wins,
        prep[prep.len() / 2],
        prep[prep.len() * 95 / 100]
    );
    for ((method, n), mut ns) in METHODS.into_iter().zip(work).zip(timing) {
        ns.sort_unstable();
        eprintln!(
            "BLOCKS,{},{method:?},{n},{},{}",
            corpus.paths.len(),
            ns[ns.len() / 2],
            ns[ns.len() * 95 / 100]
        );
    }
}

#[test]
fn score_and_cubical_bounds_match_exhaustive_reads() {
    let panel = tasks();
    let mut questions: Vec<_> = panel.iter().map(|t| t.question.clone()).collect();
    for (_, wording) in rewrites() {
        questions.extend(wording);
    }
    let open = wide();
    exercise(&corpus(&panel, &open), &questions, SHUFFLES);
    // A repetition stress test, not independent new tasks or scale evidence.
    // Separate rows retain distinct identities and recency.
    let templates: Vec<_> = panel
        .iter()
        .flat_map(|task| {
            wording::inventory(task)
                .into_iter()
                .zip(task.pool.iter().cloned())
        })
        .collect();
    let longer = Corpus::new((0..32).flat_map(|_| templates.iter().cloned()), &open);
    exercise(&longer, &questions, 8);
}

#[test]
fn empty_unknown_refined_and_cutoff_ties_are_exact() {
    let rows = (0..99).map(|i| {
        (
            "one two three four".to_owned(),
            ["b1", "b2", "b15", "unknown"][i % 4].to_owned(),
        )
    });
    let mut corpus = Corpus::new(rows, &Open::none());
    corpus.paths[0] = Path::new(1, 1, 2);
    assert!(corpus.paths.iter().any(Option::is_none));
    let idx = Index::build(&corpus);
    let tie: Vec<_> = (0..99).rev().collect();
    for method in METHODS {
        assert_eq!(
            search(&idx, &idx.prepare("absent"), &tie, method),
            (vec![], 0)
        );
        // Every primary key ties and no focus is inferred. Late rows win.
        assert_eq!(
            search(&idx, &idx.prepare("one"), &tie, method),
            ((93..99).rev().collect(), 99)
        );
    }
}
