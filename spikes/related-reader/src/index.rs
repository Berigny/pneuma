//! A disposable subject directory. The caller supplies an already resolved,
//! scope-bound projection. All numbers below are fixture offsets, roles or
//! log positions. There are no stored lattice codes in this experiment.

use std::collections::BTreeMap;
use std::mem::size_of;

pub const FANOUT: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cut {
    pub project: u32,
    pub head: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Key {
    pub subject: u32,
    pub role: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Citation {
    pub source: u32,
    pub statement: u32,
}

#[derive(Clone, Copy)]
pub struct Change<T> {
    pub at: Cut,
    pub key: Key,
    // None invalidates the previous entry. This includes a withdrawal,
    // unresolved conflict or loss of eligibility in the input projection.
    pub checked: Option<T>,
}

pub type Fact = Change<Citation>;

// A route only offers another subject for the same role. The origin and
// destination cannot exchange proof. A reset closes precisely that route.
#[derive(Clone, Copy)]
pub struct Route {
    pub change: Change<()>,
    pub destination: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Related {
    pub subject: u32,
    pub citation: Citation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ResultSet {
    pub answer: Option<Citation>,
    pub related: [Option<Related>; FANOUT],
}

impl ResultSet {
    pub fn label(&self) -> &'static str {
        if self.answer.is_some() {
            "checked answer"
        } else if self.related[0].is_some() {
            "related material only"
        } else {
            "no match"
        }
    }
}

#[derive(Default)]
struct Revision<T> {
    position: u32,
    value: Option<T>,
}

impl<T: Eq + Copy> Revision<T> {
    fn add(&mut self, change: &Change<T>) {
        if change.at.head > self.position {
            self.position = change.at.head;
            self.value = change.checked;
        } else if change.at.head == self.position && self.value != change.checked {
            // A tie remains withheld even if a duplicate arrives later.
            self.value = None;
        }
    }
}

fn visible(cut: Cut, at: Cut, key: Key) -> bool {
    at.project == cut.project && at.head > 0 && at.head <= cut.head && key.role < 8
}

fn latest<T: Copy + Eq, K: Ord>(key: K, change: &Change<T>, map: &mut BTreeMap<K, Revision<T>>) {
    map.entry(key)
        .or_insert(Revision {
            position: 0,
            value: None,
        })
        .add(change);
}

pub struct Directory {
    cut: Cut,
    entries: Box<[(Key, ResultSet)]>,
}

impl Directory {
    pub fn build(cut: Cut, facts: &[Fact], routes: &[Route]) -> Self {
        let mut sources = BTreeMap::new();
        let mut permissions = BTreeMap::new();
        for f in facts {
            if visible(cut, f.at, f.key) {
                latest(f.key, f, &mut sources);
            }
        }
        for link in routes {
            let c = &link.change;
            if visible(cut, c.at, c.key) && c.key.subject != link.destination {
                latest((c.key, link.destination), c, &mut permissions);
            }
        }
        let mut out = BTreeMap::<Key, ResultSet>::new();
        for (&key, r) in &sources {
            if let Some(hit) = r.value {
                out.entry(key).or_default().answer = Some(hit);
            }
        }
        // One hop only. Resolve targets and remove closed routes before
        // applying the cap. Destination order is deterministic.
        for ((key, subject), r) in permissions {
            if r.value.is_none() {
                continue;
            }
            let peer = Key { subject, ..key };
            if let Some(citation) = sources.get(&peer).and_then(|row| row.value) {
                let row = out.entry(key).or_default();
                if let Some(slot) = row.related.iter_mut().find(|slot| slot.is_none()) {
                    *slot = Some(Related { subject, citation });
                }
            }
        }
        Self {
            cut,
            entries: out.into_iter().collect::<Vec<_>>().into_boxed_slice(),
        }
    }

    // The cut comes from the trusted current projection in this spike.
    // None means stale or invalid input. A valid empty search is distinct.
    pub fn get(&self, cut: Cut, key: Key) -> Option<ResultSet> {
        if cut != self.cut || key.role >= 8 {
            return None;
        }
        Some(
            self.entries
                .binary_search_by_key(&key, |e| e.0)
                .map(|n| self.entries[n].1)
                .unwrap_or_default(),
        )
    }

    pub fn bytes(&self) -> usize {
        size_of::<Self>() + std::mem::size_of_val(self.entries.as_ref())
    }
    pub fn slots(&self) -> usize {
        self.entries.len()
    }
}

// A direct reference over the same projected observations, without the
// directory, its joins or its order of insertion.
pub fn scan(cut: Cut, key: Key, facts: &[Fact], routes: &[Route]) -> ResultSet {
    fn checked(cut: Cut, key: Key, facts: &[Fact]) -> Option<Citation> {
        let mut current = None;
        let mut max = 0;
        for f in facts.iter().filter(|f| {
            f.key == key && f.at.project == cut.project && f.at.head <= cut.head && f.at.head > 0
        }) {
            if f.at.head > max {
                max = f.at.head;
                current = f.checked;
            } else if f.at.head == max && f.checked != current {
                current = None;
            }
        }
        current
    }
    assert!(key.role < 8);
    let mut row = ResultSet {
        answer: checked(cut, key, facts),
        ..Default::default()
    };
    let mut targets = Vec::new();
    for r in routes {
        let c = &r.change;
        if c.key == key
            && c.at.project == cut.project
            && c.at.head <= cut.head
            && c.at.head != 0
            && r.destination != key.subject
        {
            targets.push((r.destination, c.at.head, c.checked.is_some()));
        }
    }
    targets.sort_unstable_by_key(|&(id, when, ok)| (id, std::cmp::Reverse(when), ok));
    targets.dedup_by_key(|t| t.0);
    let hits = targets
        .into_iter()
        .filter(|t| t.2)
        .filter_map(|(subject, _, _)| {
            let citation = checked(cut, Key { subject, ..key }, facts)?;
            Some(Related { subject, citation })
        });
    for (slot, hit) in row.related.iter_mut().zip(hits) {
        *slot = Some(hit);
    }
    row
}
