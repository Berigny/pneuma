//! Independent development comparison. Scope and exact postings come from
//! the same immutable read projection on every path.
use super::super::super::super::RecordId;
use super::*;
use std::hint::black_box;

#[derive(Clone, Copy)]
pub(super) enum Route<'a> {
    Map,
    Visit,
    Ordinal(&'a [&'a RecordId]),
}

impl Route<'_> {
    pub(super) fn visit(self, corpus: &Corpus, text: &str, mut emit: impl FnMut(usize, usize)) {
        let projection = &corpus.projection;
        match self {
            Route::Map => {
                for (id, count) in projection.hits(text) {
                    emit(corpus.where_is[id], count);
                }
            }
            Route::Visit => {
                projection
                    .index
                    .visit_matches(&projection.scope, text, |_, id, count| {
                        emit(corpus.where_is[id], count);
                    })
            }
            Route::Ordinal(ids) => {
                projection
                    .index
                    .visit_matches(&projection.scope, text, |row, id, count| {
                        // Verify the binding even in the timed run. A handle alone
                        // neither names a record outside this read nor authorises it.
                        assert_eq!(ids[row], id);
                        emit(row, count);
                    })
            }
        }
    }
}

fn ordered_ids(corpus: &Corpus) -> Vec<&RecordId> {
    let mut ids = vec![None; corpus.where_is.len()];
    for (id, &row) in &corpus.where_is {
        assert!(ids[row].replace(id).is_none());
    }
    ids.into_iter()
        .map(|id| id.expect("unique bound row"))
        .collect()
}

#[derive(Default)]
struct Sample {
    lookup: Vec<u128>,
    rest: Vec<u128>,
    through_rank: Vec<u128>,
}

fn percentiles(values: &mut [u128]) -> (u128, u128) {
    values.sort_unstable();
    (values[values.len() / 2], values[values.len() * 95 / 100])
}

fn compare_lookup(index: &Index<'_>, questions: &[String], panel: &str, repeats: usize) {
    let started = Instant::now();
    let ids = ordered_ids(index.corpus);
    let binding_us = started.elapsed().as_micros();
    let routes = [Route::Map, Route::Visit, Route::Ordinal(&ids)];
    let mut results = [Sample::default(), Sample::default(), Sample::default()];
    let mut tie: Vec<_> = (0..ids.len()).collect();
    let mut seed = 9356;
    let mut total_hits = 0;
    for (q, text) in questions.iter().enumerate() {
        let reference = index.prepare(text);
        total_hits += reference.hits;
        for run in 0..repeats {
            shuffle(&mut seed, &mut tie);
            let goal = search(index, &reference, &tie, Method::Score);
            for offset in 0..3 {
                let m = (offset + run + q) % 3;
                let start = Instant::now();
                let (request, collect) = index.prepare_via(black_box(text), routes[m]);
                let prepare = start.elapsed().as_nanos();
                let ranked = search(index, &request, &tie, Method::Score);
                let total = start.elapsed().as_nanos();
                let stats = &mut results[m];
                stats.lookup.push(collect);
                stats.rest.push(prepare.saturating_sub(collect));
                stats.through_rank.push(total);
                assert_eq!(reference.hits, request.hits);
                assert_eq!(reference.terms, request.terms);
                assert_eq!(reference.focus, request.focus);
                assert_eq!(goal, ranked);
            }
        }
    }
    for (name, mut stats) in ["map", "visit", "ordinal"].into_iter().zip(results) {
        let samples = stats.lookup.len();
        let (a, b) = percentiles(&mut stats.lookup);
        let (c, d) = percentiles(&mut stats.rest);
        let (e, f) = percentiles(&mut stats.through_rank);
        eprintln!(
            "LOOKUP,{},{panel},{name},{samples},{total_hits},{binding_us},{a},{b},{c},{d},{e},{f}",
            ids.len()
        );
    }
}

#[test]
fn sparse_and_dense_neighbours_preserve_record_counts() {
    // 256 rows put the sparse upper limit at four posting members.
    let rows = (0..256).map(|i| {
        let extra = match i {
            0 => "red blue",
            1 => "red",
            2 => "blue",
            3 => "green",
            _ => "",
        };
        (format!("group {extra}"), "b1".to_owned())
    });
    let corpus = Corpus::new(rows, &Open::none());
    let idx = Index::build(&corpus);
    let queries = [
        "green red",
        "blue red red",
        "green blue red",
        "group red",
        "green",
        "absent",
    ]
    .map(str::to_owned);
    compare_lookup(&idx, &queries, "boundary", 3);
}

#[test]
#[ignore = "Opt-in synthetic lookup timings through 50,000 records"]
fn same_counts_focus_and_order_at_each_size() {
    let tasks = tasks();
    let mut questions: Vec<_> = tasks.iter().map(|t| t.question.clone()).collect();
    for (_, variants) in rewrites() {
        questions.extend(variants);
    }
    let inputs: Vec<_> = tasks
        .iter()
        .flat_map(|t| {
            wording::inventory(t)
                .into_iter()
                .zip(t.pool.iter().cloned())
        })
        .collect();
    let open = wide();
    for (n, repeats) in [(258, 9), (8256, 4), (50000, 2)] {
        let now = Instant::now();
        let corpus = Corpus::new(
            (0..n).map(|i| {
                let (mut body, p) = inputs[i % inputs.len()].clone();
                if n == 50000 {
                    body.push_str(&format!(" batchtoken{i}"));
                }
                (body, p)
            }),
            &open,
        );
        let built = now.elapsed().as_micros();
        let idx = Index::build(&corpus);
        eprintln!("SETUP,{n},{built},{}", now.elapsed().as_micros() - built);
        compare_lookup(&idx, &questions, "panel", repeats);
        let absent = vec!["".to_owned(), "unseenwordxyz".to_owned()];
        compare_lookup(&idx, &absent, "empty", 16);
        if n == 50000 {
            let rare: Vec<_> = (0..16)
                .map(|n| format!("batchtoken{n} batchtoken{n}"))
                .collect();
            compare_lookup(&idx, &rare, "single", 8);
            let sparse: Vec<_> = (0..16)
                .map(|n| format!("batchtoken{n} batchtoken{} batchtoken{n}", n + 1024))
                .collect();
            compare_lookup(&idx, &sparse, "sparse", 8);
        }
    }
}

#[test]
fn immutable_scope_replay_and_duplicate_terms() {
    use pneuma_recall::{Doc, ReadIndex, Scope};
    let key = Key::new(&[19; 32]).expect("test key");
    let a = Scope {
        client: "one".into(),
        scope: "common".into(),
    };
    let b = Scope {
        client: "two".into(),
        scope: "common".into(),
    };
    let c = Scope {
        client: "one".into(),
        scope: "elsewhere".into(),
    };
    let make = |order: [usize; 4]| {
        let mut idx = ReadIndex::new(&key);
        for i in order {
            let doc = Doc {
                seq: Seq(100 - i as u64),
                kind: Kind::Turn,
                scope: [a.clone(), b.clone(), a.clone(), c.clone()][i].clone(),
                path: None,
            };
            assert!(idx.insert(
                &id(i),
                doc.clone(),
                ["é Echo echo", "Echo", "a b", "Echo a"][i]
            ));
            assert!(!idx.insert(&id(i), doc, "replacement"));
        }
        idx
    };
    for order in [[3, 1, 2, 0], [0, 1, 2, 3]] {
        let idx = make(order);
        for scope in [&a, &b, &c] {
            for query in [
                "",
                "ECHO echo",
                "a b",
                "É",
                "e\u{301}",
                "Echo a b",
                "replacement",
            ] {
                let mut actual = BTreeMap::new();
                idx.visit_matches(scope, query, |slot, record, n| {
                    assert_eq!(&id(order[slot]), record);
                    assert!(actual.insert(record.clone(), n).is_none());
                });
                let expected: BTreeMap<_, _> = idx
                    .matches(scope, query)
                    .into_iter()
                    .map(|(k, n)| (k.clone(), n))
                    .collect();
                assert_eq!(actual, expected);
            }
        }
    }
}
