//! Test-only comparisons over synthetic places and source identities.
mod comparison;
pub(super) use comparison::check_unfocused;
mod cubical;

use super::{checked_subject, Projection, SCOPE};
use pneuma_depth::{shared_depth, shared_depth_by_z, steps, Path, PATHS};
use pneuma_lattice::{lattice_routes, modes_of, route_outward, Category, Place};
use pneuma_profile::{Kind, RecordId, Seq};
use pneuma_vault::Key;
use pneuma_walks::Open;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::hint::black_box;
use std::mem::size_of;
use std::time::Instant;

const PER_BLOCK: usize = 703;
const PER_KIND: usize = 27;

fn dense(path: Path) -> usize {
    let [block, kind, child] = path.slots().map(usize::from);
    (block - 1) * PER_BLOCK
        + if kind == 0 {
            0
        } else {
            1 + (kind - 1) * PER_KIND + child
        }
}

fn inverse(index: usize) -> Option<Path> {
    if index >= PATHS {
        return None;
    }
    let block = (index / PER_BLOCK + 1) as i64;
    let inside = index % PER_BLOCK;
    if inside == 0 {
        Path::new(block, 0, 0)
    } else {
        let below = inside - 1;
        Path::new(
            block,
            (below / PER_KIND + 1) as i64,
            (below % PER_KIND) as i64,
        )
    }
}

#[test]
fn dense_paths_round_trip_and_keep_native_ranges() {
    let paths = Path::all();
    assert_eq!(paths.len(), 18_278);
    let numbers: Vec<_> = paths.iter().map(|path| path.number()).collect();
    let mut codes = BTreeSet::new();
    for (i, &path) in paths.iter().enumerate() {
        let slots = path.slots();
        let category =
            Category::from_slots(&slots[..usize::from(path.length())]).expect("category");
        assert_eq!(Path::of_place(Place::new(category).expect("place")), path);
        assert_eq!(dense(path), i);
        assert_eq!(inverse(i), Some(path));
        assert!(codes.insert(path.z()));
        let z = i64::from(path.z());
        assert_eq!(Path::new(z % 29, z / 29 % 29, z / (29 * 29)), Some(path));
        let number = i64::from(path.number());
        assert_eq!(
            Path::new(number / (29 * 29), number / 29 % 29, number % 29),
            Some(path)
        );
        let range = path.range();
        let after = numbers.partition_point(|n| n <= range.end());
        let span = [PER_BLOCK, PER_KIND, 1][usize::from(path.length() - 1)];
        assert_eq!((range.start(), after), (&numbers[i], i + span));
        assert_eq!(steps(path, path), 0);
        for parent in category
            .lineage()
            .take(usize::from(path.length() - 1))
            .filter_map(Place::new)
        {
            let parent = Path::of_place(parent);
            assert_eq!(shared_depth(parent, path), parent.length());
            assert_eq!(shared_depth_by_z(parent, path), parent.length());
            assert_eq!(steps(parent, path), path.length() - parent.length());
        }
    }
    assert!(numbers.windows(2).all(|pair| pair[0] < pair[1]));
    assert_eq!((numbers[0], numbers[PATHS - 1]), (841, 22_646));
    assert_eq!(
        usize::from(numbers[PATHS - 1] - numbers[0]) + 1 - PATHS,
        3528
    );
    assert_eq!(inverse(PATHS), None);
    assert_eq!(inverse(usize::MAX), None);
    let mut invalid = 0;
    for x in -1..=27 {
        for y in -1..=27 {
            for z in -1..=27 {
                let expected = (1..=26).contains(&x)
                    && (0..=26).contains(&y)
                    && (0..=26).contains(&z)
                    && (y != 0 || z == 0);
                let actual = Path::new(x, y, z);
                assert_eq!(actual.is_some(), expected, "{x}, {y}, {z}");
                if let Some(path) = actual {
                    assert_eq!(paths[dense(path)], path);
                } else {
                    invalid += 1;
                }
            }
        }
    }
    assert_eq!(invalid, 6111);
    for n in [i64::MIN, i64::MAX] {
        assert_eq!(Path::new(n, 0, 0), None);
        assert_eq!(Path::new(1, n, 0), None);
        assert_eq!(Path::new(1, 1, n), None);
    }
}

#[test]
fn dense_offset_lookup_measures_only_the_synthetic_array() {
    let paths = Path::all();
    let numbers: Vec<_> = paths.iter().map(|path| path.number()).collect();
    let slots = |path: Path| usize::from(path.number() - numbers[0]);
    let dense_rows: Vec<_> = paths.iter().copied().map(Some).collect();
    let mut sparse_rows = vec![None; slots(paths[PATHS - 1]) + 1];
    for &path in &paths {
        sparse_rows[slots(path)] = Some(path);
    }
    let queries: Vec<_> = (0..PATHS).map(|i| paths[(i * 7919) % PATHS]).collect();
    for &path in &queries {
        assert_eq!(dense_rows[dense(path)], sparse_rows[slots(path)]);
    }
    let lookups = 64 * queries.len();
    let mut timings = Vec::new();
    for kind in ["dense", "sparse", "binary"] {
        let start = Instant::now();
        for _ in 0..64 {
            for &path in &queries {
                let path = black_box(path);
                let value = match kind {
                    "dense" => dense_rows[dense(path)],
                    "sparse" => sparse_rows[slots(path)],
                    _ => dense_rows[numbers.binary_search(&path.number()).expect("known path")],
                };
                black_box(value);
            }
        }
        timings.push((kind, start.elapsed().as_micros()));
    }
    eprintln!(
        "subject distance lookup: {lookups} lookups per arm; element bytes dense={} sparse={}; microseconds {timings:?}",
        dense_rows.len() * size_of::<Option<Path>>(),
        sparse_rows.len() * size_of::<Option<Path>>(),
    );
}

fn mode_point(block: u8) -> [i8; 3] {
    let mut point = [0; 3];
    for mode in modes_of(block) {
        let i = mode.block() - 1;
        point[usize::from(i % 3)] += if i < 3 { 1 } else { -1 };
    }
    point
}

#[test]
fn mode_geometry_has_fifty_four_links_and_misses_twenty_native_routes() {
    let points: Vec<_> = (0..=26).map(mode_point).collect();
    assert_eq!(points.iter().copied().collect::<BTreeSet<_>>().len(), 27);
    let mut unit = BTreeSet::new();
    let mut native = BTreeSet::new();
    for a in 0..=26 {
        for b in 0..=26 {
            let [left, right] = [a, b].map(|n| Category::block(n).expect("block"));
            if route_outward(left, right) {
                native.insert([a, b]);
            }
            let gap = points[usize::from(a)]
                .into_iter()
                .zip(points[usize::from(b)])
                .map(|(x, y)| x.abs_diff(y))
                .sum::<u8>();
            if gap == 1 && modes_of(a).len() < modes_of(b).len() {
                unit.insert([a, b]);
            }
        }
    }
    assert_eq!(native, lattice_routes().into_iter().collect());
    assert_eq!(native.len(), 74);
    assert_eq!(unit.len(), 54);
    assert!(unit.is_subset(&native));
    assert_eq!(
        native.difference(&unit).copied().collect::<Vec<_>>(),
        (7..=26).map(|block| [0, block]).collect::<Vec<_>>()
    );
    let mode = Category::block(1).expect("mode");
    let trio = Category::block(19).expect("trio");
    assert!(!route_outward(mode, trio));
    assert!(!route_outward(trio, mode));
    assert!(!route_outward(
        mode,
        mode.kind(1).expect("kind").kind(1).expect("child")
    ));
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Slot {
    Badge,
    Holder,
    Other,
}

struct Row {
    text: &'static str,
    address: &'static str,
    slot: Slot,
    value: &'static str,
    eligible: bool,
    constraint: bool,
    adaptation: bool,
}

fn sample(address: &'static str, slot: Slot, value: &'static str) -> Row {
    Row {
        text: "badge finish",
        address,
        slot,
        value,
        eligible: true,
        constraint: true,
        adaptation: true,
    }
}

fn id(n: usize) -> RecordId {
    RecordId::parse(&format!("sha256:{n:064x}")).expect("fixture")
}

// The input is already in exact order. Preserve ties, including recency,
// and never fabricate focus from a query word or scoring label.
pub(super) fn order_by_overlap<T>(
    ranked: &mut [T],
    focus: Option<Place>,
    fields: impl Fn(&T) -> (usize, Option<Place>),
) {
    let Some(focus) = focus else {
        return;
    };
    let query_modes = modes_of(focus.category().top_block());
    ranked.sort_by_key(|item| {
        let (count, place) = fields(item);
        let overlap = place.map_or(0, |p| {
            modes_of(p.category().top_block())
                .iter()
                .filter(|m| query_modes.contains(m))
                .count()
        });
        Reverse((count, place == Some(focus), overlap))
    });
}

fn projected_orders(
    rows: &[Row],
    query: &str,
    focus: Option<Place>,
    open: &Open,
) -> [Vec<usize>; 2] {
    let mut projection = Projection::new(&Key::new(&[27; 32]).expect("fixture key"), SCOPE);
    let mut positions = BTreeMap::new();
    for (index, row) in rows.iter().enumerate() {
        // This fixture pins upstream source admission before any simulated body opening.
        if !row.eligible {
            continue;
        }
        let record = id(index);
        projection
            .add(&record, Seq(index as u64 + 1), Kind::Turn, row.text)
            .expect("exact postings");
        positions.insert(record, index);
    }
    let mut candidates: Vec<_> = projection
        .hits(query)
        .into_iter()
        .map(|(record, count)| {
            let index = positions[record];
            let row = &rows[index];
            assert!(row.eligible);
            let place = Place::parse(row.address).expect("fixture place");
            let checked = checked_subject(place, 2, row.constraint, row.adaptation, open);
            let same = checked && focus == Some(place);
            (index, count, same, checked.then_some(place))
        })
        .collect();
    candidates.sort_by_key(|&(index, count, same, _)| Reverse((count, same, index)));
    let baseline: Vec<_> = candidates.iter().map(|row| row.0).collect();
    order_by_overlap(&mut candidates, focus, |&(_, count, _, place)| {
        (count, place)
    });
    let shadow: Vec<_> = candidates.iter().map(|row| row.0).collect();
    assert_eq!(
        baseline.iter().collect::<BTreeSet<_>>(),
        shadow.iter().collect()
    );
    [baseline, shadow]
}

fn supported(rows: &[Row], required: Slot, negated: bool) -> Option<usize> {
    let mut matches = rows
        .iter()
        .enumerate()
        .filter(|(_, row)| row.eligible && row.slot == required);
    let (index, _) = matches.next()?;
    (!negated && matches.next().is_none()).then_some(index)
}

#[test]
#[expect(clippy::disallowed_methods, reason = "Synthetic opening controls only")]
fn mode_overlap_shadow_retains_the_eligible_set_but_changes_top_six_citations() {
    let text = Place::parse("b1").expect("mode");
    let open = Open::parse(["b15", "b1-s1-s2"]).expect("fixture openings");
    assert!(checked_subject(text, 2, true, true, &open));
    let fillers = |address| {
        (0..7)
            .map(|_| sample(address, Slot::Other, "unrelated"))
            .collect::<Vec<_>>()
    };
    let mut benefit = fillers("b2");
    benefit.insert(0, sample("b15", Slot::Holder, "blue"));
    let mut loss = fillers("b15");
    loss.push(sample("b2", Slot::Badge, "red"));
    let closed = Row {
        address: "b1-s1-s2",
        ..sample("b2", Slot::Other, "closed ancestor")
    };
    let missing_half = Row {
        adaptation: false,
        ..sample("b15", Slot::Other, "missing pass")
    };
    let forbidden = Row {
        eligible: false,
        ..sample("b1", Slot::Badge, "removed source")
    };
    let valid = sample("b1", Slot::Badge, "green");
    let controls = vec![valid, closed, missing_half, forbidden];
    let conflict = vec![
        sample("b15", Slot::Holder, "blue"),
        sample("b2", Slot::Holder, "amber"),
    ];
    let cases = [
        ("role gain", &benefit, "badge finish", Slot::Holder, false),
        ("role loss", &loss, "badge finish", Slot::Badge, false),
        (
            "closed ancestor",
            &controls,
            "badge finish",
            Slot::Badge,
            false,
        ),
        (
            "missing terms",
            &benefit,
            "wearer shade",
            Slot::Holder,
            false,
        ),
        ("conflict", &conflict, "badge finish", Slot::Holder, false),
        ("negation", &loss, "badge finish not", Slot::Badge, true),
        (
            "unrelated subject",
            &controls,
            "badge finish",
            Slot::Holder,
            false,
        ),
    ];

    let mut first = [0; 2];
    let mut six = [0; 2];
    let mut answers = [0; 2];
    let mut silence = [0; 2];
    let mut missed = [0; 2];
    let mut same_citations = 0;
    for (name, rows, wording, slot, negated) in cases {
        let complete = supported(rows, slot, negated);
        let orders = projected_orders(rows, wording, Some(text), &open);
        let no_focus = projected_orders(rows, wording, None, &open);
        assert_eq!(no_focus[0], no_focus[1], "{name}");
        let mut citations = [None; 2];
        for (arm, order) in orders.iter().enumerate() {
            assert!(order.iter().all(|&i| rows[i].eligible));
            first[arm] += usize::from(complete.is_some() && order.first().copied() == complete);
            let citation = complete.filter(|id| order.iter().take(6).any(|row| row == id));
            six[arm] += usize::from(citation.is_some());
            answers[arm] += usize::from(citation.is_some_and(|id| !rows[id].value.is_empty()));
            silence[arm] += usize::from(complete.is_none() && citation.is_none());
            missed[arm] += usize::from(complete.is_some() && citation.is_none());
            citations[arm] = citation;
        }
        if name == "closed ancestor" {
            assert!(!checked_subject(
                Place::parse("b1-s1-s2").expect("child"),
                2,
                true,
                true,
                &open
            ));
            assert_eq!(orders, [vec![0, 2, 1], vec![0, 2, 1]]);
        }
        same_citations += usize::from(citations[0] == citations[1]);
        eprintln!("subject distance case {name}: citations {citations:?}");
    }
    assert_eq!(
        (first, six, answers, silence, missed),
        ([2, 2], [2, 2], [2, 2], [3, 3], [2, 2])
    );
    assert_eq!(same_citations, 5);
    eprintln!("subject distance shadow: first={first:?} six={six:?} answers={answers:?} appropriate_silence={silence:?} missed={missed:?} equal_citations={same_citations}/7");
}
