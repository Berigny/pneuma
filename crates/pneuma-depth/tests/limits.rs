//! T18 (spec section 4.3): a path's number orders places and nothing else.
//!
//! The number says which of two paths comes first and which paths lie
//! under a place. The difference of two numbers says nothing: it puts two
//! places that share nothing ahead of a block and a place under it. And
//! counting the 29s in a difference of numbers is not shared depth: that
//! count is z's.

use pneuma_depth::{shared_depth, shared_depth_by_z, steps, times_29_divides, Path};

fn p(x1: i64, x2: i64, x3: i64) -> Path {
    Path::new(x1, x2, x3).expect("a valid path")
}

/// The difference of two paths' numbers, the larger less the smaller.
fn apart(a: Path, b: Path) -> u16 {
    a.number().abs_diff(b.number())
}

#[test]
fn t18_the_difference_of_two_numbers_is_no_distance() {
    let (block, last_under, next_block) = (p(1, 0, 0), p(1, 26, 26), p(2, 0, 0));
    assert_eq!(
        [block, last_under, next_block].map(Path::number),
        [841, 1621, 1682]
    );

    // Related: a block and a place under it. They share the block.
    assert!(block.range().contains(&last_under.number()));
    assert_eq!(shared_depth(block, last_under), 1);
    assert_eq!(steps(block, last_under), 2);
    // Unrelated: the last place of one block and the next block. They
    // share nothing.
    assert!(!next_block.range().contains(&last_under.number()));
    assert!(!last_under.range().contains(&next_block.number()));
    assert_eq!(shared_depth(last_under, next_block), 0);
    assert_eq!(steps(last_under, next_block), 4);

    // The wrong use: by the difference of their numbers the unrelated pair
    // is the nearer, 61 against 780.
    assert_eq!(apart(last_under, next_block), 61);
    assert_eq!(apart(block, last_under), 780);
    assert!(apart(last_under, next_block) < apart(block, last_under));

    // It is so at every one of the 25 places where one block's numbers
    // end and the next block's begin, and a block is never that near to
    // any of its own kinds but the first two.
    let paths = Path::all();
    let across: Vec<(Path, Path)> = paths
        .windows(2)
        .filter(|w| w[0].slots()[0] != w[1].slots()[0])
        .map(|w| (w[0], w[1]))
        .collect();
    assert_eq!(across.len(), 25);
    for &(last, next) in &across {
        assert_eq!(apart(last, next), 61);
        assert_eq!(shared_depth(last, next), 0);
    }
    let x1 = block.slots()[0];
    let nearer = (1..=26)
        .map(|x2| p(i64::from(x1), x2, 0))
        .filter(|&kind| apart(block, kind) <= 61)
        .count();
    assert_eq!(nearer, 2);
}

/// The trailing slots two paths share: x3, then x2, then x1.
fn trailing_slots_shared(a: Path, b: Path) -> u8 {
    let (a, b) = (a.slots(), b.slots());
    a.iter()
        .rev()
        .zip(b.iter().rev())
        .take_while(|(x, y)| x == y)
        .count() as u8
}

#[test]
fn t18_the_29s_in_a_difference_of_numbers_are_not_shared_depth() {
    let by_number =
        |a: Path, b: Path| times_29_divides(i64::from(a.number()) - i64::from(b.number()));

    // Two blocks share nothing, yet 29 divides the difference of their
    // numbers twice: 1,682 − 841 = 29².
    let (a, b) = (p(1, 0, 0), p(2, 0, 0));
    assert_eq!(shared_depth(a, b), 0);
    assert_eq!(shared_depth_by_z(a, b), 0);
    assert_eq!(by_number(a, b), 2);
    // Two kinds of one kind share two slots, yet 29 does not divide the
    // difference of their numbers: 936 − 935 = 1.
    let (a, b) = (p(1, 3, 7), p(1, 3, 8));
    assert_eq!(shared_depth(a, b), 2);
    assert_eq!(shared_depth_by_z(a, b), 2);
    assert_eq!(by_number(a, b), 0);

    // Over every pair of different paths in two blocks, 987,715 pairs: the
    // count from z is the shared depth, always. The count from the number
    // is the trailing slots the two share, and differs from the shared
    // depth for 494,209 of the pairs.
    let two_blocks: Vec<Path> = Path::all()
        .into_iter()
        .filter(|path| path.slots()[0] <= 2)
        .collect();
    assert_eq!(two_blocks.len(), 1406);
    let (mut pairs, mut differ) = (0u32, 0u32);
    for (i, &a) in two_blocks.iter().enumerate() {
        for &b in &two_blocks[i + 1..] {
            let depth = shared_depth(a, b);
            assert_eq!(shared_depth_by_z(a, b), depth, "{a:?} {b:?}");
            assert_eq!(by_number(a, b), trailing_slots_shared(a, b), "{a:?} {b:?}");
            pairs += 1;
            differ += u32::from(by_number(a, b) != depth);
        }
    }
    assert_eq!((pairs, differ), (987_715, 494_209));
}
