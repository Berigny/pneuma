//! Exact integer distances as candidate-ordering controls only.
//! A shortest path here never gives permission to take a walk.
use super::{mode_point, modes_of, steps, Path};

pub(super) fn grid(a: u8, b: u8) -> u8 {
    mode_point(a)
        .into_iter()
        .zip(mode_point(b))
        .map(|(x, y)| x.abs_diff(y))
        .sum()
}

fn mask(block: u8) -> u8 {
    modes_of(block)
        .iter()
        .fold(0, |set, m| set | (1 << (m.block() - 1)))
}

// The core has coordinates, but there is no place or refinement under it.
pub(super) fn distance(a: Path, b: Path) -> u8 {
    let (x, y) = (a.slots()[0], b.slots()[0]);
    if x == y {
        steps(a, b)
    } else {
        a.length() - 1 + grid(x, y) + b.length() - 1
    }
}

#[test]
fn every_block_pair_square_and_median() {
    let mut gaps = [0u32; 7];
    let mut violations = 0;
    let mut absent = 0;
    let mut at_core = 0;
    for a in 0..=26 {
        for b in 0..=26 {
            assert_eq!(u32::from(grid(a, b)), (mask(a) ^ mask(b)).count_ones());
            if a != 0 && a < b {
                gaps[usize::from(grid(a, b))] += 1;
                for c in b + 1..=26 {
                    for d in c + 1..=26 {
                        let mut sums = [
                            grid(a, b) + grid(c, d),
                            grid(a, c) + grid(b, d),
                            grid(a, d) + grid(b, c),
                        ];
                        sums.sort_unstable();
                        violations += usize::from(sums[2] > sums[1]);
                    }
                }
            }
            for c in 0..=26 {
                let mut point = [0; 3];
                for (i, coordinate) in point.iter_mut().enumerate() {
                    let mut axis = [a, b, c].map(|block| mode_point(block)[i]);
                    axis.sort_unstable();
                    *coordinate = axis[1];
                }
                let centre = (0..=26).find(|&n| mode_point(n) == point).expect("median");
                let cost = |v| grid(v, a) + grid(v, b) + grid(v, c);
                assert!((0..=26).all(|n| n == centre || cost(n) > cost(centre)));
                absent += usize::from(![a, b, c].contains(&centre));
                at_core += usize::from(centre == 0);
            }
        }
    }
    eprintln!(
        "cube: gaps={gaps:?} four-point={violations} median-outside={absent} median-core={at_core}"
    );
    assert_eq!(gaps, [0, 48, 87, 96, 66, 24, 4]);
    assert_eq!(violations, 6915);
    // For this integer metric the squared diagonals sum to eight.
    // The four squared sides sum to four. A continuous Euclidean cube
    // and the grid with unit steps have different geometry.
    let [a, b, c, d] = [1, 15, 20, 12];
    assert_eq!([grid(a, b), grid(b, c), grid(c, d), grid(d, a)], [1; 4]);
    assert_eq!([grid(a, c), grid(b, d)], [2; 2]);
}

#[test]
fn attached_paths_match_independent_costs_and_satisfy_triangles() {
    let all = Path::all();
    let mut pairs = 0;
    let mut across = 0;
    let mut max = 0;
    for (i, &a) in all.iter().enumerate() {
        assert_eq!(distance(a, a), 0);
        let x = a.slots();
        for &b in &all[..i] {
            let y = b.slots();
            let gap = distance(a, b);
            let independent = if x[0] == y[0] {
                // Read shared depth through the integer encoding.
                a.length() + b.length() - 2 * super::shared_depth_by_z(a, b)
            } else {
                across += 1;
                let refinements = [x[1], x[2], y[1], y[2]]
                    .into_iter()
                    .filter(|&s| s != 0)
                    .count();
                ((mask(x[0]) ^ mask(y[0])).count_ones() as usize + refinements) as u8
            };
            assert_eq!(gap, independent);
            assert!(gap > 0);
            max = max.max(gap);
            pairs += 1;
        }
    }
    assert_eq!((pairs, across, max), (167_033_503, 160_617_925, 10));
    // Any three paths can be renamed under each parent to use at most
    // three distinct child indices. Include three separate siblings.
    let reps: Vec<_> = all
        .into_iter()
        .filter(|p| {
            let [_, i, j] = p.slots();
            i <= 3 && j <= 3
        })
        .collect();
    assert_eq!(reps.len(), 338);
    let costs: Vec<Vec<_>> = reps
        .iter()
        .map(|&a| reps.iter().map(|&b| distance(a, b)).collect())
        .collect();
    for (i, row) in costs.iter().enumerate() {
        for (j, &ij) in row.iter().enumerate() {
            assert_eq!(ij, costs[j][i]);
            assert!(row.iter().zip(&costs[j]).all(|(&ik, &jk)| ik <= ij + jk));
        }
    }
}
