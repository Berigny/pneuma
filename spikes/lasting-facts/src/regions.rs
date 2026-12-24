//! E59-T04. A union of constrained regions on a single checked snapshot.
//! A place prefix is a closed ball in the path hierarchy. Neither a word
//! nor a subject is converted to a place. Complete each intersection before
//! taking the union so one subject cannot inherit another's predicate.

use std::collections::BTreeSet;

use crate::axes::{Axes, Query};

impl Axes<'_> {
    /// All offsets come from this one snapshot. The empty union is empty,
    /// while a single unrestricted query selects the full table.
    pub fn find_any(&self, regions: &[Query]) -> Vec<usize> {
        regions
            .iter()
            .flat_map(|q| self.find(q))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }
}
