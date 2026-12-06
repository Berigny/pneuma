//! R9's routes between categories (spec section 3.2).

use crate::{modes_of, Category, BLOCKS};

/// Whether a route runs from `inner` out to `outer` (R9):
///
/// - the core to every block 1 to 26;
/// - each mode to the four pairs that contain it;
/// - each pair to the two trios that contain both its modes;
/// - each block 1 to 26, and each kind one slot below a block, to its 26
///   kinds.
///
/// Nothing else: no route joins two modes, a mode to a trio, two pairs, a
/// pair to a trio it is not in, the core to a kind, two sibling kinds, or a
/// category to a kind two levels below it. Whether a route may be taken
/// also depends on which categories are open, which is the walk checker's
/// business.
pub fn route_outward(inner: Category, outer: Category) -> bool {
    if !outer.is_lattice() {
        return outer.parent() == Some(inner);
    }
    if !inner.is_lattice() {
        return false;
    }
    let (i, o) = (inner.top_block(), outer.top_block());
    match (i, o) {
        (0, 1..=26) => true,
        (1..=6, 7..=18) => modes_of(o).contains(&modes_of(i)[0]),
        (7..=18, 19..=26) => modes_of(i).iter().all(|m| modes_of(o).contains(m)),
        _ => false,
    }
}

/// Every route between two blocks of the lattice, as `[inner, outer]`, in
/// order of the inner block and then the outer one: 26 from the core, 24
/// from the modes and 24 from the pairs.
pub fn lattice_routes() -> Vec<[u8; 2]> {
    let blocks = || (0..BLOCKS).filter_map(Category::block);
    blocks()
        .flat_map(|i| {
            blocks()
                .filter(move |&o| route_outward(i, o))
                .map(move |o| [i.top_block(), o.top_block()])
        })
        .collect()
}
