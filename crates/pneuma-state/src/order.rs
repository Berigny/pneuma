//! The order seam (contract, section 12.3): a fold that hands the decide
//! builders each batch it builds with every list and every object's
//! members in another order, each item at its fixed seq. The order of a
//! batch's lists carries no meaning, so a fold in any order gives the same
//! views, states and due events as the fold in log order; the tests fold
//! every vector log so.

use std::borrow::Cow;

use evidence_core::json::Value;

/// A batch as the order seam hands it to a set: in `order`, or as the fold
/// built it when the seam is off. Each set's call site arranges its own
/// batch, so each can be checked to reach the set (contract, "Mutants").
pub(crate) fn in_order(order: Option<Order>, batch: &Value) -> Cow<'_, Value> {
    match order {
        Some(o) => Cow::Owned(o.arrange(batch)),
        None => Cow::Borrowed(batch),
    }
}

/// An order the seam gives every batch: every list and every object's
/// members, at every depth, reversed or in a seeded order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Order {
    /// Every list and every object's members reversed.
    Reversed,
    /// Every list and every object's members in the order a seeded
    /// shuffle gives, the same for one seed and one batch every time.
    Seeded(u64),
}

impl Order {
    /// The batch in this order. Its items keep their members, seqs
    /// included: only the order of each list and object changes.
    pub fn arrange(self, batch: &Value) -> Value {
        let mut mix = match self {
            Order::Reversed => None,
            Order::Seeded(seed) => Some(Mix(seed)),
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
            let mut t: Vec<char> = evidence_core::canon::canonicalize(v).chars().collect();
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
