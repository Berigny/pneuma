use super::*;
use std::time::Instant;

fn id(n: u64) -> RecordId {
    RecordId::parse(&format!("sha256:{n:064x}")).expect("fixture")
}

fn empty() -> Projection {
    Projection::new(&Key::new(&[27; 32]).expect("fixture"), SCOPE)
}

#[test]
fn projection_never_merges_scopes_or_duplicate_sources() {
    let mut reader = empty();
    reader
        .add(&id(1), Seq(1), Kind::Turn, "Café Blue")
        .expect("turn");
    reader
        .add(&id(2), Seq(2), Kind::Prompt, "BLUE")
        .expect("prompt");
    assert!(reader
        .add(&id(1), Seq(3), Kind::Turn, "Blue green")
        .is_err());
    assert_eq!(
        reader
            .ranked("blue blue CAFÉ")
            .expect("verified projection"),
        [&id(1), &id(2)]
    );
    assert!(reader.hits("green blu").is_empty());
    reader.scope.scope = "other".into();
    assert!(reader.hits("blue").is_empty());
}

#[test]
#[cfg(feature = "trial-lookup")]
fn identity_and_tie_order_survive_refused_insertion() {
    let mut reader = empty();
    for n in [3, 1, 2] {
        reader
            .add(&id(n), Seq(42), Kind::Turn, "glow")
            .expect("distinct");
        assert!(reader.add(&id(n), Seq(43), Kind::Turn, "other").is_err());
    }
    assert_eq!(
        reader.ranked("glow").expect("ties"),
        [&id(1), &id(2), &id(3)]
    );
    reader.bindings.as_mut().expect("rows").swap(1, 2);
    assert!(reader.ranked("glow").is_err());
}

#[test]
#[cfg(feature = "trial-lookup")]
fn wrong_log_positions_fail_closed_across_read_modes() {
    use crate::verified_use::{in_vault, seed};
    let dir = tempfile::TempDir::new().expect("fixture");
    let source = seed(&dir);
    in_vault(&dir, |c| {
        let mut rows = Cache::default();
        let mut map = Cache::reference();
        for (bound, search) in [(true, true), (true, false), (false, false), (true, true)] {
            for query in ["", "southern", "southern gate", "unrelated"] {
                let read = |cache: &mut Cache| {
                    let request = RecallRequest {
                        query: query.into(),
                        limit: 6,
                    };
                    let result = cache
                        .read(c, request, bound, search)
                        .expect("matching read");
                    serde_json::to_vec(&result).expect("bytes")
                };
                assert_eq!(read(&mut map), read(&mut rows));
            }
        }
        let lookup = |cache: &mut Cache| {
            let req = RecallRequest {
                query: "southern".into(),
                limit: 6,
            };
            cache.read(c, req, true, true)
        };
        assert!(lookup(&mut rows)
            .expect("present")
            .records
            .iter()
            .any(|r| r.id == source.as_str()));
        for bad_row in [false, true] {
            let binding = rows
                .saved
                .as_mut()
                .expect("warm")
                .2
                .bindings
                .as_mut()
                .expect("bindings")
                .iter_mut()
                .find(|row| row.id == source)
                .expect("bound");
            if bad_row {
                binding.log_row = Some(usize::MAX);
            } else {
                binding.seq = Seq(u64::MAX);
            }
            assert!(matches!(lookup(&mut rows), Err(BridgeError::TrialCut)));
            rows = Cache::default();
            lookup(&mut rows).expect("rebuild");
        }
    });
}

#[test]
#[ignore = "Use the hash-checked synthetic replay driver"]
fn panel() {
    let mut reader = empty();
    let mut turns = BTreeMap::new();
    let mut n = 0;
    let path = std::env::var("PNEUMA_SYNTHETIC_PANEL").expect("panel path");
    for line in std::fs::read_to_string(path).expect("panel").lines() {
        let (kind, tag, text): (String, String, String) =
            serde_json::from_str(line).expect("event");
        match kind.as_str() {
            "start" => {
                reader = empty();
                turns.clear();
                n = 0;
            }
            "text" | "reply" => {
                n += 1;
                let source = if kind == "text" {
                    Kind::Prompt
                } else {
                    Kind::Turn
                };
                reader.add(&id(n), Seq(n), source, &text).expect("unique");
                turns.insert(id(n), tag);
            }
            "probe" => {
                let rows = reader.ranked(&text).expect("verified projection");
                let selected: Vec<_> = rows.iter().take(6).map(|rid| &turns[*rid]).collect();
                // Compare inverse posting size without introducing a
                // corpus-specific list of ignored words or a grade change.
                let mut weights = BTreeMap::<&RecordId, u64>::new();
                for term in pneuma_recall::terms(&text)
                    .into_iter()
                    .collect::<BTreeSet<_>>()
                {
                    let posting = reader.hits(&term);
                    let weight = 1_000_000 / (1 + posting.len() as u64);
                    for rid in posting.keys() {
                        *weights.entry(*rid).or_default() += weight;
                    }
                }
                // The frozen scripts carry no attested places. Treat this
                // as the no-focus control for the mode-overlap experiment.
                let hits = reader.hits(&text);
                super::subject_distance::check_unfocused(rows.iter().map(|id| hits[id]));
                let mut shadow = rows.clone();
                super::subject_distance::order_by_overlap(&mut shadow, None, |_| (0, None));
                assert_eq!(shadow, rows);
                let overlap: Vec<_> = shadow.iter().take(6).map(|rid| &turns[*rid]).collect();
                let mut weighted = rows;
                weighted.sort_by_key(|rid| std::cmp::Reverse(weights[rid]));
                let rare: Vec<_> = weighted.iter().take(6).map(|rid| &turns[*rid]).collect();
                eprintln!("selection {}", json!([tag, selected, rare, overlap]));
            }
            _ => panic!("unknown script event"),
        }
    }
}

#[test]
#[ignore = "Synthetic application projection only, not the full scale job"]
fn scale() {
    for size in [8000_u64, 50000] {
        let start = Instant::now();
        let mut reader = empty();
        for n in 1..=size {
            reader
                .add(
                    &id(n),
                    Seq(n),
                    Kind::Turn,
                    &format!(
                        "Decision about fixture{n} for group{} with a shared review",
                        n % 100
                    ),
                )
                .expect("record");
        }
        let build = start.elapsed().as_millis();
        for mode in ["exact", "group", "shared"] {
            let mut times = Vec::new();
            for q in 0..200 {
                let n = 1 + (q * 7919) % size;
                let (word, expected) = match mode {
                    "exact" => (format!("fixture{n}"), 1),
                    "group" => (format!("group{}", n % 100), size / 100),
                    _ => ("shared".to_string(), size),
                };
                let before = Instant::now();
                let rows = reader.ranked(&word).expect("verified projection");
                times.push(before.elapsed().as_micros());
                assert_eq!(rows.len() as u64, expected);
                if mode == "exact" {
                    assert_eq!(rows[0], &id(n));
                }
            }
            times.sort_unstable();
            eprintln!(
                "projection rows={size} build_ms={build} mode={mode} p95_us={}",
                times[189]
            );
        }
    }
}

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "Synthetic opening and missing parent controls only. Runtime uses Open::none."
)]
fn closed_parent_or_missing_half_cannot_supply_subject_affinity() {
    let child = Place::parse("b1-s1-s2").expect("nested");
    let all = Open::new(child.category().lineage());
    assert!(checked_subject(child, 2, true, true, &all));
    assert!(!checked_subject(
        child,
        2,
        true,
        true,
        &Open::new([child.category()])
    ));
    assert!(!checked_subject(child, 2, false, true, &all));
    assert!(!checked_subject(child, 2, true, false, &all));
}
