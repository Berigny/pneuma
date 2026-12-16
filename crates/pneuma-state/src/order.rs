//! The order seam (contract, section 12.3): a fold that hands the decide
//! builders each batch it builds with every list and every object's
//! members in another order, each item at its fixed seq. The order of a
//! batch's lists carries no meaning, so a fold in any order gives the same
//! views, states and due events as the fold in log order; the tests fold
//! every vector log so.

use std::borrow::Cow;

use pneuma_evidence::json::Value;

/// A batch as the order seam hands it to a set: in `order`, or as the fold
/// built it when the seam is off. Each set's call site arranges its own
/// batch, so each can be checked to reach the set (contract, "Mutants").
pub(crate) fn in_order(order: Option<Order>, batch: &Value) -> Cow<'_, Value> {
    match order {
        Some(o @ (Order::Reversed | Order::Seeded(_))) => Cow::Owned(o.arrange(batch)),
        Some(Order::Every) | None => Cow::Borrowed(batch),
    }
}

/// An order the seam gives every batch: every list and every object's
/// members, at every depth, reversed or in a seeded order; or every list
/// in every order at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Order {
    /// Every list and every object's members reversed.
    Reversed,
    /// Every list and every object's members in the order a seeded
    /// shuffle gives, the same for one seed and one batch every time.
    Seeded(u64),
    /// Every list of each batch, at every depth, in every order at once:
    /// each combination of its lists' orders while there are at most as
    /// many as [`EVERY_UP_TO`] items have orders, else each list alone in
    /// every order up to [`EVERY_UP_TO`] items and [`SEEDED_BEYOND`] seeded
    /// orders beyond, then [`SEEDED_BEYOND`] seeded combinations; in each,
    /// every object's members in a seeded order. The set must decide each
    /// as it decides the batch, or refuse each with the code it refuses
    /// the batch with, or the run fails (foundation 2.5); a refusal is the
    /// batch's as built, detail and all.
    Every,
}

/// The most items the every-order seam runs in every order, and so the
/// most combinations of a batch's lists' orders it runs (8!, 40,320).
pub const EVERY_UP_TO: usize = 8;

/// The seeded orders the every-order seam runs a longer list in, and the
/// seeded combinations past [`EVERY_UP_TO`]'s count.
pub const SEEDED_BEYOND: u64 = 2_000;

/// What `same` does not take among the other orders of `batch`, by the
/// paths of the lists that moved: every combination of its lists' orders
/// up to 8! of them; past that, each list alone in every order up to
/// [`EVERY_UP_TO`] items and [`SEEDED_BEYOND`] seeded orders beyond, then
/// [`SEEDED_BEYOND`] seeded combinations. In each, every object's members
/// are in an order seeded by the run's number. None when it takes them all.
pub(crate) fn first_differing(
    batch: &Value,
    mut same: impl FnMut(&Value) -> bool,
) -> Option<String> {
    let mut lists = Vec::new();
    paths(batch, &mut Vec::new(), &mut lists);
    let mut run = 0u64;
    let mut differs = |orders: &[Vec<usize>]| {
        run += 1;
        let v = in_orders(batch, &lists, orders, Mix(run));
        (!same(&v)).then(|| moved(batch, &lists, orders))
    };
    let cap = factorial(EVERY_UP_TO).unwrap_or(usize::MAX);
    let combinations = lists
        .iter()
        .try_fold(1usize, |acc, (_, n)| acc.checked_mul(factorial(*n)?));
    if let Some(total) = combinations.filter(|t| *t <= cap) {
        // The combinations after the batch's own, as an odometer over each
        // list's orders in lexicographic order: a count, so the loop ends
        // whatever the steps give.
        let mut orders: Vec<Vec<usize>> = lists.iter().map(|(_, n)| (0..*n).collect()).collect();
        return (1..total).find_map(|_| {
            for order in orders.iter_mut().rev() {
                if next_order(order) {
                    break;
                }
            }
            differs(&orders)
        });
    }
    let own: Vec<Vec<usize>> = lists.iter().map(|(_, n)| (0..*n).collect()).collect();
    for (k, (_, n)) in lists.iter().enumerate() {
        let mut orders = own.clone();
        let found = if *n <= EVERY_UP_TO {
            (1..factorial(*n).unwrap_or(1)).find_map(|_| {
                next_order(&mut orders[k]);
                differs(&orders)
            })
        } else {
            (0..SEEDED_BEYOND).find_map(|seed| {
                orders[k] = Mix(seed).permutation(*n);
                differs(&orders)
            })
        };
        if found.is_some() {
            return found;
        }
    }
    (0..SEEDED_BEYOND).find_map(|seed| {
        let mut mix = Mix(seed);
        let orders: Vec<Vec<usize>> = lists.iter().map(|(_, n)| mix.permutation(*n)).collect();
        differs(&orders)
    })
}

/// n!, or none past `usize`.
fn factorial(n: usize) -> Option<usize> {
    (1..=n).try_fold(1usize, |acc, k| acc.checked_mul(k))
}

/// `batch` with each list in its order, the deepest first so that every
/// path still names its list, then every object's members shuffled by
/// `mix`, each moving its members' values with it.
fn in_orders(batch: &Value, lists: &[(Path, usize)], orders: &[Vec<usize>], mut mix: Mix) -> Value {
    let mut v = batch.clone();
    for ((path, _), order) in lists.iter().zip(orders).rev() {
        permute(&mut v, path, order);
    }
    members_mixed(&mut v, &mut mix);
    v
}

/// Every object's members within `v`, at every depth, in an order `mix`
/// gives.
fn members_mixed(v: &mut Value, mix: &mut Mix) {
    match v {
        Value::Array(items) => {
            for item in items {
                members_mixed(item, mix);
            }
        }
        Value::Object(members) => {
            let order = mix.permutation(members.len());
            let old = std::mem::take(members);
            let mut slots: Vec<Option<(String, Value)>> = old.into_iter().map(Some).collect();
            *members = order.iter().filter_map(|&i| slots[i].take()).collect();
            for (_, m) in members.iter_mut() {
                members_mixed(m, mix);
            }
        }
        _ => {}
    }
}

/// The paths of the lists an order moves, joined by commas.
fn moved(batch: &Value, lists: &[(Path, usize)], orders: &[Vec<usize>]) -> String {
    lists
        .iter()
        .zip(orders)
        .filter(|(_, order)| order.iter().enumerate().any(|(i, &j)| i != j))
        .map(|((path, _), _)| shown(batch, path))
        .collect::<Vec<_>>()
        .join(", ")
}

/// A step into a value: a list's item or an object's member, by position.
type Path = Vec<usize>;

/// Each list of two items or more within `v`, at every depth, with its
/// length.
fn paths(v: &Value, at: &mut Path, out: &mut Vec<(Path, usize)>) {
    match v {
        Value::Array(items) => {
            if items.len() > 1 {
                out.push((at.clone(), items.len()));
            }
            for (i, item) in items.iter().enumerate() {
                at.push(i);
                paths(item, at, out);
                at.pop();
            }
        }
        Value::Object(members) => {
            for (i, (_, m)) in members.iter().enumerate() {
                at.push(i);
                paths(m, at, out);
                at.pop();
            }
        }
        _ => {}
    }
}

/// The list at `path` within `v` put in `order`.
fn permute(v: &mut Value, path: &[usize], order: &[usize]) {
    let mut here = v;
    for &i in path {
        here = match here {
            Value::Array(items) => &mut items[i],
            Value::Object(members) => &mut members[i].1,
            _ => return,
        };
    }
    if let Value::Array(items) = here {
        let old = std::mem::take(items);
        *items = order.iter().map(|&i| old[i].clone()).collect();
    }
}

/// The next order of `order` after it in lexicographic order, in place,
/// and true; after the last, the first again, and false.
fn next_order(order: &mut [usize]) -> bool {
    let Some(i) = (1..order.len()).rev().find(|&i| order[i - 1] < order[i]) else {
        order.reverse();
        return false;
    };
    let j = (i..order.len())
        .rev()
        .find(|&j| order[i - 1] < order[j])
        .unwrap_or(i);
    order.swap(i - 1, j);
    order[i..].reverse();
    true
}

/// A path as member names and item positions, `records[0].claims`.
fn shown(v: &Value, path: &[usize]) -> String {
    let mut out = String::new();
    let mut here = v;
    for &i in path {
        match here {
            Value::Array(items) => {
                out.push_str(&format!("[{i}]"));
                here = &items[i];
            }
            Value::Object(members) => {
                if !out.is_empty() {
                    out.push('.');
                }
                out.push_str(&members[i].0);
                here = &members[i].1;
            }
            _ => break,
        }
    }
    out
}

impl Order {
    /// The batch in this order. Its items keep their members, seqs
    /// included: only the order of each list and object changes.
    pub fn arrange(self, batch: &Value) -> Value {
        let mut mix = match self {
            Order::Reversed => None,
            Order::Seeded(seed) => Some(Mix(seed)),
            Order::Every => return batch.clone(),
        };
        arranged(batch, &mut mix)
    }
}

/// A value with every list and every object's members reversed, or, with
/// a mix, shuffled by it, the parent's members before its children's.
fn arranged(v: &Value, mix: &mut Option<Mix>) -> Value {
    match v {
        Value::Array(items) => {
            let order = mix.as_mut().map_or_else(
                || (0..items.len()).rev().collect(),
                |m| m.permutation(items.len()),
            );
            Value::Array(
                order
                    .into_iter()
                    .map(|i| arranged(&items[i], mix))
                    .collect(),
            )
        }
        Value::Object(members) => {
            let order = mix.as_mut().map_or_else(
                || (0..members.len()).rev().collect(),
                |m| m.permutation(members.len()),
            );
            Value::Object(
                order
                    .into_iter()
                    .map(|i| {
                        let (k, m) = &members[i];
                        (k.clone(), arranged(m, mix))
                    })
                    .collect(),
            )
        }
        other => other.clone(),
    }
}

/// A seeded stream of integers (the splitmix64 mixer), integers only.
#[derive(Clone, Copy, Debug)]
struct Mix(u64);

impl Mix {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// The indexes `0..n` in a shuffled order (Fisher and Yates).
    fn permutation(&mut self, n: usize) -> Vec<usize> {
        let mut order: Vec<usize> = (0..n).collect();
        for i in (1..n).rev() {
            let bound = u64::try_from(i + 1).unwrap_or(u64::MAX);
            let j = usize::try_from(self.next() % bound).unwrap_or(0);
            order.swap(i, j);
        }
        order
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn s(t: &str) -> Value {
        Value::String(t.to_string())
    }

    #[test]
    fn the_mixer_is_splitmix64() {
        // The published splitmix64 stream for seed 0.
        let mut m = Mix(0);
        let got: Vec<u64> = (0..3).map(|_| m.next()).collect();
        assert_eq!(
            got,
            [
                0xE220_A839_7B1D_CDAF,
                0x6E78_9E6A_A1B9_65F4,
                0x06C4_5D18_8009_454F
            ]
        );
    }

    #[test]
    fn seeds_give_every_order_of_four_items() {
        let mut seen = BTreeSet::new();
        for seed in 0..200 {
            seen.insert(Mix(seed).permutation(4));
        }
        assert_eq!(seen.len(), 24);
        assert_eq!(Mix(9).permutation(0), Vec::<usize>::new());
        assert_eq!(Mix(9).permutation(1), [0]);
        // One seed, one order (checked against a separate Python run of
        // the same mixer and shuffle).
        assert_eq!(Mix(5).permutation(10), Mix(5).permutation(10));
        assert_eq!(Mix(5).permutation(10), [3, 6, 0, 4, 5, 1, 2, 9, 7, 8]);
    }

    #[test]
    fn every_combination_of_the_lists_orders_is_tried() {
        let batch = Value::Object(vec![
            ("a".to_string(), Value::Array(vec![s("1"), s("2"), s("3")])),
            (
                "b".to_string(),
                Value::Array(vec![Value::Object(vec![
                    ("x".to_string(), s("x")),
                    ("y".to_string(), Value::Array(vec![s("p"), s("q")])),
                ])]),
            ),
        ]);
        // The lists of two items or more, by position: `a` and `b[0].y`,
        // not `b`, which has one item.
        let mut lists = Vec::new();
        paths(&batch, &mut Vec::new(), &mut lists);
        assert_eq!(lists, [(vec![0], 3), (vec![1, 0, 1], 2)]);
        // Every combination but the batch's own, both lists at once: 3!
        // orders of `a` times 2 of `b[0].y`, less one. Objects' members
        // move too, so some run hands `b[0]` with `y` before `x`.
        let mut seen = BTreeSet::new();
        let mut members = BTreeSet::new();
        let mut inner = BTreeSet::new();
        let keys = |m: &[(String, Value)]| m.iter().map(|(k, _)| k.clone()).collect::<String>();
        assert_eq!(
            first_differing(&batch, |v| {
                seen.insert(pneuma_evidence::canon::canonicalize(v));
                if let Value::Object(top) = v {
                    members.insert(keys(top));
                    for (_, list) in top {
                        if let Value::Array(items) = list {
                            for item in items {
                                if let Value::Object(m) = item {
                                    inner.insert(keys(m));
                                }
                            }
                        }
                    }
                }
                true
            }),
            None
        );
        assert_eq!(seen.len(), 11);
        assert!(!seen.contains(&pneuma_evidence::canon::canonicalize(&batch)));
        assert_eq!(members.len(), 2, "{members:?}");
        // The members of an object in a list move as well.
        assert_eq!(inner, BTreeSet::from(["xy".to_string(), "yx".to_string()]));
        // A set that reads `y`'s first item is found at its path, and one
        // that reads both lists' first items with both moved.
        let text = |v: &Value| pneuma_evidence::canon::canonicalize(v);
        assert_eq!(
            first_differing(&batch, |v| text(v).contains(r#""y":["p""#)),
            Some("b[0].y".to_string())
        );
        assert_eq!(
            first_differing(&batch, |v| {
                text(v).contains(r#""y":["p""#) || text(v).contains(r#""a":["1""#)
            }),
            Some("a, b[0].y".to_string())
        );
        // Every order of 8 items; past 8! combinations, each list alone in
        // every order up to 8 items and seeded ones beyond, then seeded
        // combinations.
        let long = |n: usize| Value::Array((0..n).map(|i| s(&i.to_string())).collect());
        let count = |v: &Value| {
            let mut n = 0u64;
            first_differing(v, |_| {
                n += 1;
                true
            });
            n
        };
        assert_eq!(count(&long(EVERY_UP_TO)), 40_319);
        assert_eq!(count(&long(EVERY_UP_TO + 1)), 2 * SEEDED_BEYOND);
        // The outer list of two is a list too.
        let two = Value::Array(vec![long(EVERY_UP_TO), long(4)]);
        assert_eq!(count(&two), 1 + 40_319 + 23 + SEEDED_BEYOND);
        let small = Value::Array(vec![long(4), long(3), long(2)]);
        assert_eq!(count(&small), 6 * 24 * 6 * 2 - 1);
        assert_eq!(count(&s("1")), 0);
        assert_eq!(Order::Every.arrange(&batch), batch);
    }

    #[test]
    fn the_next_order_wraps_after_the_last() {
        let mut order = vec![0, 1, 2];
        let mut all = vec![order.clone()];
        // Bounded, so a step that never wraps fails here rather than filling
        // memory.
        while next_order(&mut order) && all.len() < 100 {
            all.push(order.clone());
        }
        assert_eq!(all.len(), 6);
        assert_eq!(all.last(), Some(&vec![2, 1, 0]));
        assert_eq!(order, [0, 1, 2]);
        let mut one = vec![0];
        assert!(!next_order(&mut one));
        assert_eq!(one, [0]);
    }

    #[test]
    fn every_list_and_object_is_arranged_at_every_depth() {
        let batch = Value::Object(vec![
            ("a".to_string(), Value::Array(vec![s("1"), s("2"), s("3")])),
            (
                "b".to_string(),
                Value::Array(vec![Value::Object(vec![
                    ("x".to_string(), s("x")),
                    ("y".to_string(), Value::Array(vec![s("p"), s("q")])),
                ])]),
            ),
            ("c".to_string(), Value::Bool(true)),
        ]);
        let reversed = Value::Object(vec![
            ("c".to_string(), Value::Bool(true)),
            (
                "b".to_string(),
                Value::Array(vec![Value::Object(vec![
                    ("y".to_string(), Value::Array(vec![s("q"), s("p")])),
                    ("x".to_string(), s("x")),
                ])]),
            ),
            ("a".to_string(), Value::Array(vec![s("3"), s("2"), s("1")])),
        ]);
        assert_eq!(Order::Reversed.arrange(&batch), reversed);
        assert_eq!(Order::Reversed.arrange(&reversed), batch);
        let seeded = Order::Seeded(3).arrange(&batch);
        assert_eq!(seeded, Order::Seeded(3).arrange(&batch));
        // The same members and items, in other orders.
        let sorted = |v: &Value| {
            let mut t: Vec<char> = pneuma_evidence::canon::canonicalize(v).chars().collect();
            t.sort_unstable();
            t
        };
        assert_eq!(sorted(&seeded), sorted(&batch));
        let orders: BTreeSet<String> = (0..16)
            .map(|seed| format!("{:?}", Order::Seeded(seed).arrange(&batch)))
            .collect();
        assert!(orders.len() > 8, "{}", orders.len());
    }
}
