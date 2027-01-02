//! Synthetic retrieval only. Split task context from the request, compare
//! suggested placements, and budget for evidence covering different cues.
//! No facts, releases or placement changes are inferred from these scores.
use super::*;
use pneuma_recall::terms;
use std::collections::BTreeMap;
mod blocks;
mod frames;
mod schedule;
type Words = BTreeSet<String>;

fn normalize(word: &str) -> String {
    if word.len() > 4 && word.ends_with('s') && !word.ends_with("ss") {
        word[..word.len() - 1].into()
    } else {
        word.into()
    }
}
fn tokens(s: &str) -> Words {
    terms(s).iter().map(|w| normalize(w)).collect()
}

struct Corpus {
    projection: Projection,
    where_is: BTreeMap<super::super::RecordId, usize>,
    words: Vec<Words>,
    frequency: BTreeMap<String, usize>,
    paths: Vec<Option<Path>>,
}

impl Corpus {
    fn new(sources: impl Iterator<Item = (String, String)>, open: &Open) -> Self {
        let mut projection = Projection::new(&Key::new(&[33; 32]).expect("key"), SCOPE);
        let mut where_is = BTreeMap::new();
        let mut words = Vec::new();
        let mut frequency = BTreeMap::new();
        let mut paths = Vec::new();
        for (i, (text, place)) in sources.enumerate() {
            let record = id(i);
            projection
                .add(&record, Seq(i as u64 + 1), Kind::Turn, &text)
                .expect("article");
            where_is.insert(record, i);
            let t = tokens(&text);
            for w in &t {
                *frequency.entry(w.clone()).or_default() += 1;
            }
            words.push(t);
            paths.push(frames::placed(&place, open));
        }
        Self {
            projection,
            where_is,
            words,
            frequency,
            paths,
        }
    }

    fn suggest(&self, text: &str) -> Proposal {
        let query = tokens(text);
        let request = tokens(
            text.trim_end_matches(['?', ' '])
                .rsplit(['.', '!', '?', ';'])
                .next()
                .unwrap_or(text),
        );
        let hits = self.projection.hits(text);
        let mut inverse = BTreeMap::new();
        let distinct: Words = terms(text).into_iter().collect();
        for term in &distinct {
            let posting = self.projection.hits(term);
            let weight = 1_000_000 / (1 + posting.len());
            for record in posting.keys() {
                *inverse.entry(self.where_is[record]).or_insert(0) += weight;
            }
        }
        // A cue is only a way of finding a record. Its weight comes
        // from document frequency within this one synthetic scope.
        let cues: Vec<_> = query
            .iter()
            .filter_map(|w| {
                let count = *self.frequency.get(w)?;
                if w.chars().count() < 3 || count * 5 > self.words.len() {
                    return None;
                }
                let weight = 1 + (self.words.len() / count).ilog2() as usize;
                Some((w, weight, request.contains(w)))
            })
            .collect();
        let mut items = Vec::new();
        let mut offsets = Vec::new();
        let mut matches = Vec::new();
        for (record, count) in hits {
            let i = self.where_is[record];
            let places = self.paths[i].into_iter().collect();
            items.push(Hit {
                terms: count,
                score: 80,
                places,
            });
            offsets.push(i);
            let support: Vec<_> = cues
                .iter()
                .enumerate()
                .filter_map(|(j, (w, weight, asked))| {
                    self.words[i].contains(*w).then_some((j, *weight, *asked))
                })
                .collect();
            let score = support
                .iter()
                .map(|(_, w, asked)| w * if *asked { 3 } else { 2 })
                .sum();
            matches.push(Signal {
                support,
                score,
                inverse: inverse[&i],
            });
        }
        let maximum = items.iter().map(|h| h.terms).max().unwrap_or_default();
        let union = |n| {
            items
                .iter()
                .filter(|h| h.terms == n)
                .flat_map(|h| h.places.iter().copied())
                .collect::<Places>()
        };
        let full = union(distinct.len());
        let leading = union(maximum);
        // Consider the task context and the requested property separately.
        // Suppress unsupported or tied proposals. No arithmetic on codes.
        let mut suggested = Places::new();
        for field in [false, true] {
            let mut support = BTreeMap::<Path, BTreeMap<usize, usize>>::new();
            for (item, signal) in items.iter().zip(&matches) {
                for &path in &item.places {
                    for &(j, weight, asked) in &signal.support {
                        if asked == field {
                            support.entry(path).or_default().insert(j, weight);
                        }
                    }
                }
            }
            let candidates: Vec<_> = support
                .iter()
                .filter(|(_, votes)| votes.len() >= 2)
                .map(|(&p, v)| (v.values().sum::<usize>(), p))
                .collect();
            if let Some(&(best, path)) = candidates.iter().max() {
                if candidates.iter().filter(|(n, _)| *n == best).count() == 1 {
                    suggested.insert(path);
                }
            }
        }
        Proposal {
            offsets,
            items,
            matches,
            full,
            leading,
            suggested,
            cues: cues.len(),
        }
    }
}

struct Signal {
    support: Vec<(usize, usize, bool)>,
    score: usize,
    inverse: usize,
}
struct Proposal {
    offsets: Vec<usize>,
    items: Vec<Hit>,
    matches: Vec<Signal>,
    full: Places,
    leading: Places,
    suggested: Places,
    cues: usize,
}

const ARMS: [&str; 9] = [
    "current",
    "leading",
    "inverse",
    "inferred",
    "roles",
    "roles_nearest",
    "cover",
    "cover_nearest",
    "supplied",
];

impl Proposal {
    fn variants(&self, supplied: &Places) -> [Vec<SortKey>; 9] {
        let current = keys(Order::Flat, &self.full, &self.items);
        let leading = keys(Order::Nearest, &self.leading, &self.items);
        let inferred = keys(Order::Nearest, &self.suggested, &self.items);
        let reference = keys(Order::Nearest, supplied, &self.items);
        let inverse = self
            .matches
            .iter()
            .zip(&self.items)
            .map(|(s, h)| {
                (
                    Reverse(s.inverse),
                    false,
                    0,
                    Reverse(u16::try_from(h.terms).expect("bounded query")),
                )
            })
            .collect();
        let roles: Vec<_> = self
            .matches
            .iter()
            .zip(&self.items)
            .map(|(s, h)| {
                (
                    Reverse(s.score),
                    false,
                    0,
                    Reverse(u16::try_from(h.terms).expect("bounded query")),
                )
            })
            .collect();
        let grouped: Vec<_> = roles
            .iter()
            .zip(&inferred)
            .map(|(s, k)| (s.0, k.1, k.2, s.3))
            .collect();
        [
            current,
            leading,
            inverse,
            inferred,
            roles.clone(),
            grouped.clone(),
            roles,
            grouped,
            reference,
        ]
    }

    fn cover(&self, method: &[SortKey], recent: &[usize]) -> Vec<usize> {
        let mut pending = recent.to_vec();
        let mut covered = vec![false; self.cues];
        let mut selected = Vec::new();
        while !pending.is_empty() && selected.len() < LIMIT {
            let best = pending
                .iter()
                .enumerate()
                .min_by_key(|(_, i)| {
                    let i = **i;
                    let fresh: usize = self.matches[i]
                        .support
                        .iter()
                        .filter(|(j, _, _)| !covered[*j])
                        .map(|(_, w, asked)| w * if *asked { 3 } else { 2 })
                        .sum();
                    (Reverse(self.matches[i].score + fresh), method[i])
                })
                .expect("pending")
                .0;
            let i = pending.remove(best);
            for &(j, _, _) in &self.matches[i].support {
                covered[j] = true;
            }
            selected.push(i);
        }
        selected
    }
}

fn corpus(panel: &[Task], open: &Open) -> Corpus {
    Corpus::new(
        panel.iter().flat_map(|task| {
            wording::inventory(task)
                .into_iter()
                .zip(task.pool.iter().cloned())
        }),
        open,
    )
}

fn compare(name: &str, questions: &[String], panel: &[Task]) {
    assert_eq!(questions.len(), panel.len());
    let open = wide();
    schedule::verify(name, questions, panel);
    let subject = corpus(panel, &open);
    let initial = corpus(panel, &Open::none());
    let mut seed = 9411;
    let mut start = 0;
    for (i, (question, task)) in questions.iter().zip(panel).enumerate() {
        let read = subject.suggest(question);
        let restricted = initial.suggest(question);
        assert_eq!(read.offsets, restricted.offsets);
        // Read the scoring labels only after both automatic proposals.
        let targets: Vec<_> = task.targets.iter().map(|n| n + start).collect();
        start += task.pool.len();
        let focus: Places = task
            .focus
            .iter()
            .map(|s| check(s, &open, true, true).expect("label"))
            .collect();
        let known = read.suggested.intersection(&focus).count();
        eprintln!(
            "FOCUS,{name},{},{},{},{},{},{},{}",
            i + 1,
            focus.len(),
            read.suggested.len(),
            known,
            read.leading.len(),
            read.leading.intersection(&focus).count(),
            read.full.len()
        );
        if targets.is_empty() {
            continue;
        }
        let freeze = read.variants(&focus);
        let closed = restricted.variants(&Places::new());
        let mut recent: Vec<_> = (0..read.offsets.len()).collect();
        let mut counts = [(0usize, 0usize); 10];
        for _ in 0..SHUFFLES {
            shuffle(&mut seed, &mut recent);
            for (j, (method, stats)) in freeze
                .iter()
                .chain([&closed[7]])
                .zip(counts.iter_mut())
                .enumerate()
            {
                let order = if j == 6 || j == 7 || j == 9 {
                    read.cover(method, &recent)
                } else {
                    rank(method, &recent)
                };
                let picked: Vec<_> = order.iter().take(LIMIT).map(|&n| read.offsets[n]).collect();
                stats.0 += usize::from(picked.first().is_some_and(|id| targets.contains(id)));
                stats.1 += usize::from(targets.iter().all(|id| picked.contains(id)));
            }
        }
        for (arm, (first, full)) in ARMS.iter().copied().chain(["installed"]).zip(counts) {
            eprintln!(
                "AUTO,{name},{},{arm},{},{first},{full}",
                i + 1,
                targets.len()
            );
        }
    }
}

#[test]
fn original_automatic_comparison() {
    let panel = tasks();
    let questions: Vec<_> = panel.iter().map(|t| t.question.clone()).collect();
    compare("original", &questions, &panel);
}

fn rewrites() -> [(&'static str, Vec<String>); 2] {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Wording {
        plain: String,
        distracted: String,
    }
    let variants:Vec<Wording>=serde_json::from_str(include_str!("../../../../../../development/epics/epic-94-foundation-hardening/findings/06-subject-paraphrases.json")).expect("synthetic questions");
    [
        (
            "plain",
            variants.iter().map(|x| x.plain.clone()).collect::<Vec<_>>(),
        ),
        (
            "distracted",
            variants
                .iter()
                .map(|x| x.distracted.clone())
                .collect::<Vec<_>>(),
        ),
    ]
}

#[test]
fn independently_reworded_queries() {
    let panel = tasks();
    let mut observed = BTreeSet::new();
    for (form, questions) in rewrites() {
        for q in &questions {
            assert!(!q.trim().is_empty() && observed.insert(q.clone()));
        }
        compare(form, &questions, &panel);
    }
}
