//! Overlap bands (contract section 5): design 8's starting bands as
//! whole-count comparisons, every band that holds. They are facts for the
//! phase 2 distinctness rule set, which decides what to suggest from them.

/// The records a parent or a sibling covers, and how many of them the
/// candidate covers too: |X| and |C ∩ X| (section 5.1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Cover {
    pub size: u64,
    pub shared_with_c: u64,
}

/// A band that holds (section 5.3). A sibling is named by its index in the
/// list [`bands`] reads. The order is the result's: the table's, then
/// sibling order (section 5.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Band {
    /// C covers 4/5 or more of the parent.
    SameAsParent,
    /// 4/5 or more of C lies in the sibling, and C covers 4/5 or more of it.
    SameAs(usize),
    /// 4/5 or more of C lies in the sibling, but C covers less than 4/5 of
    /// it.
    RefinementOf(usize),
    /// C and every sibling share 1/5 or less of the smaller of the two.
    Exclusive,
}

impl Band {
    /// The band's name, as the vectors and the contract's table write it.
    pub fn name(self) -> &'static str {
        match self {
            Band::SameAsParent => "same-as-parent",
            Band::SameAs(_) => "same-as",
            Band::RefinementOf(_) => "refinement-of",
            Band::Exclusive => "exclusive",
        }
    }

    /// The sibling the band names, by its index.
    pub fn sibling(self) -> Option<usize> {
        match self {
            Band::SameAs(i) | Band::RefinementOf(i) => Some(i),
            Band::SameAsParent | Band::Exclusive => None,
        }
    }
}

/// The parts of section 5 that [`bands_without`] can leave out
/// (section 5.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BandRule {
    /// C covering 4/5 or more of the parent gives [`Band::SameAsParent`].
    SameAsParent,
    /// [`Band::SameAs`] for a sibling.
    SameAs,
    /// [`Band::RefinementOf`] for a sibling.
    RefinementOf,
    /// [`Band::Exclusive`].
    Exclusive,
    /// 4/5 or more of an empty set is never reached.
    NoShareOfNothing,
    /// An empty candidate holds no band.
    EmptyCandidate,
}

impl BandRule {
    /// The six, in the order of the contract's table.
    pub const ALL: [BandRule; 6] = [
        BandRule::SameAsParent,
        BandRule::SameAs,
        BandRule::RefinementOf,
        BandRule::Exclusive,
        BandRule::NoShareOfNothing,
        BandRule::EmptyCandidate,
    ];

    /// The rule's name, as the vectors and the Ablation table write it.
    pub fn name(self) -> &'static str {
        match self {
            BandRule::SameAsParent => "same-as-parent",
            BandRule::SameAs => "same-as",
            BandRule::RefinementOf => "refinement-of",
            BandRule::Exclusive => "exclusive",
            BandRule::NoShareOfNothing => "no-share-of-nothing",
            BandRule::EmptyCandidate => "empty-candidate",
        }
    }
}

/// Counts no sets can have (section 5.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
pub enum BandError {
    /// A cover shares more records with C than it holds.
    #[error("shared-above-size")]
    SharedAboveSize,
    /// A cover shares more records with C than C holds.
    #[error("shared-above-candidate")]
    SharedAboveCandidate,
}

impl BandError {
    /// The two, in the order of the contract's table, which is also the
    /// order in which they are checked.
    pub const ALL: [BandError; 2] = [BandError::SharedAboveSize, BandError::SharedAboveCandidate];

    /// The stable code.
    pub fn code(self) -> &'static str {
        match self {
            BandError::SharedAboveSize => "shared-above-size",
            BandError::SharedAboveCandidate => "shared-above-candidate",
        }
    }
}

/// Design 8's "4/5 or more", as a numerator and a denominator. The
/// starting bands are uncalibrated; phase 2 calibrates them (reading 30).
const MOST: (u128, u128) = (4, 5);
/// Design 8's "1/5 or less".
const FEW: (u128, u128) = (1, 5);

/// Every band that holds (section 5), for a candidate covering `c` records
/// beside its parent and its siblings, in the table's order, then sibling
/// order. Counts no sets can have are refused: `shared-above-size` before
/// `shared-above-candidate`, whichever cover gives them, so the refusal
/// never depends on sibling order.
pub fn bands(c: u64, parent: Cover, siblings: &[Cover]) -> Result<Vec<Band>, BandError> {
    bands_with(c, parent, siblings, None)
}

/// [`bands`] with one band rule left out (section 5.6).
pub fn bands_without(
    c: u64,
    parent: Cover,
    siblings: &[Cover],
    rule: BandRule,
) -> Result<Vec<Band>, BandError> {
    bands_with(c, parent, siblings, Some(rule))
}

fn bands_with(
    c: u64,
    parent: Cover,
    siblings: &[Cover],
    without: Option<BandRule>,
) -> Result<Vec<Band>, BandError> {
    let on = |rule| without != Some(rule);
    let covers = || std::iter::once(&parent).chain(siblings);
    if covers().any(|x| x.shared_with_c > x.size) {
        return Err(BandError::SharedAboveSize);
    }
    if covers().any(|x| x.shared_with_c > c) {
        return Err(BandError::SharedAboveCandidate);
    }
    if c == 0 && on(BandRule::EmptyCandidate) {
        return Ok(Vec::new());
    }
    // 4/5 or more of a set of `size` records lies in a set holding `shared`
    // of them (section 5.2). The products are u128, so none overflows.
    let lies_in = |size: u64, shared: u64| {
        (size > 0 || !on(BandRule::NoShareOfNothing))
            && MOST.1 * u128::from(shared) >= MOST.0 * u128::from(size)
    };
    // C and a sibling share 1/5 or less of the smaller of the two.
    let apart =
        |x: &Cover| FEW.1 * u128::from(x.shared_with_c) <= FEW.0 * u128::from(c.min(x.size));
    let mut out = Vec::new();
    if on(BandRule::SameAsParent) && lies_in(parent.size, parent.shared_with_c) {
        out.push(Band::SameAsParent);
    }
    for (i, x) in siblings.iter().enumerate() {
        let c_in_x = lies_in(c, x.shared_with_c);
        let x_in_c = lies_in(x.size, x.shared_with_c);
        if on(BandRule::SameAs) && c_in_x && x_in_c {
            out.push(Band::SameAs(i));
        }
        if on(BandRule::RefinementOf) && c_in_x && !x_in_c {
            out.push(Band::RefinementOf(i));
        }
    }
    if on(BandRule::Exclusive) && siblings.iter().all(apart) {
        out.push(Band::Exclusive);
    }
    // Band's order is the table's, then sibling order.
    out.sort_unstable();
    Ok(out)
}
