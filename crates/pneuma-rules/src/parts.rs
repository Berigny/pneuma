//! The parts of a set and the removal of one (`docs/contracts/reason.md`,
//! section 7): the seam through which a test shows that every rule,
//! overturn condition, conflict and outranking pair changes some outcome
//! (design section 9, "Lesson from DSS").

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::fmt;
use std::str::FromStr;

use crate::set::RuleSet;

/// A removable part of a set.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum PartId {
    /// `rule:<id>`.
    Rule(String),
    /// `overturn:<id>`.
    Overturn(String),
    /// `conflict:<id>`.
    Conflict(String),
    /// `outranks:<higher>><lower>`.
    Outranks {
        /// The rule that outranks.
        higher: String,
        /// The rule it outranks.
        lower: String,
    },
}

impl fmt::Display for PartId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PartId::Rule(id) => write!(f, "rule:{id}"),
            PartId::Overturn(id) => write!(f, "overturn:{id}"),
            PartId::Conflict(id) => write!(f, "conflict:{id}"),
            PartId::Outranks { higher, lower } => write!(f, "outranks:{higher}>{lower}"),
        }
    }
}

impl Ord for PartId {
    /// By the part as written, as the contract sorts parts.
    fn cmp(&self, other: &PartId) -> Ordering {
        self.to_string().cmp(&other.to_string())
    }
}

impl PartialOrd for PartId {
    fn partial_cmp(&self, other: &PartId) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// A part name that names no kind of part.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "not-a-part: a part is rule:<id>, overturn:<id>, conflict:<id> or outranks:<higher>><lower>"
)]
pub struct NotAPart;

impl FromStr for PartId {
    type Err = NotAPart;

    fn from_str(text: &str) -> Result<PartId, NotAPart> {
        let (kind, name) = text.split_once(':').ok_or(NotAPart)?;
        Ok(match kind {
            "rule" => PartId::Rule(name.to_string()),
            "overturn" => PartId::Overturn(name.to_string()),
            "conflict" => PartId::Conflict(name.to_string()),
            "outranks" => {
                let (higher, lower) = name.split_once('>').ok_or(NotAPart)?;
                PartId::Outranks {
                    higher: higher.to_string(),
                    lower: lower.to_string(),
                }
            }
            _ => return Err(NotAPart),
        })
    }
}

impl RuleSet {
    /// Every removable part, each once, sorted as written.
    pub fn parts(&self) -> Vec<PartId> {
        let mut out: BTreeSet<PartId> = BTreeSet::new();
        out.extend(self.rules.iter().map(|r| PartId::Rule(r.id.clone())));
        out.extend(
            self.overturns
                .iter()
                .map(|o| PartId::Overturn(o.id.clone())),
        );
        out.extend(
            self.conflicts
                .iter()
                .map(|c| PartId::Conflict(c.id.clone())),
        );
        out.extend(self.outranks.iter().map(|p| PartId::Outranks {
            higher: p.higher.clone(),
            lower: p.lower.clone(),
        }));
        out.into_iter().collect()
    }

    /// The set less every entry with that name. Removing a rule also removes
    /// the outranking pairs naming it and drops it from every overturn
    /// condition's targets; an overturn condition left with no target goes
    /// too, so a removal never leaves an `unknown-rule` finding behind.
    pub fn without(&self, part: &PartId) -> RuleSet {
        let mut rs = self.clone();
        match part {
            PartId::Rule(id) => {
                rs.rules.retain(|r| &r.id != id);
                for o in &mut rs.overturns {
                    o.targets.remove(id);
                }
                rs.overturns.retain(|o| !o.targets.is_empty());
                rs.outranks.retain(|p| &p.higher != id && &p.lower != id);
            }
            PartId::Overturn(id) => rs.overturns.retain(|o| &o.id != id),
            PartId::Conflict(id) => rs.conflicts.retain(|c| &c.id != id),
            PartId::Outranks { higher, lower } => rs
                .outranks
                .retain(|p| &p.higher != higher || &p.lower != lower),
        }
        rs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_read_back_from_their_names() {
        for text in ["rule:r1", "overturn:o1", "conflict:xy", "outranks:a-b>c"] {
            assert_eq!(
                text.parse::<PartId>().map(|p| p.to_string()),
                Ok(text.to_string())
            );
        }
        for bad in ["r1", "predicate:p", "outranks:ab", "rule"] {
            assert_eq!(bad.parse::<PartId>(), Err(NotAPart));
        }
    }

    #[test]
    fn removing_a_pair_keeps_the_pairs_that_share_a_side() {
        let rs = crate::parse_toml(
            "id = \"pneuma-rules-parts/0\"\n\
             engine = \"pneuma-reason/0\"\n\
             limits = { max_facts = 1, max_candidates = 1, max_held = 1 }\n\
             outranks = [{ higher = \"a\", lower = \"b\" }, { higher = \"a\", lower = \"c\" },\n\
               { higher = \"c\", lower = \"b\" }]\n",
        )
        .unwrap();
        let less = rs.without(&"outranks:a>b".parse().unwrap());
        let names: Vec<String> = less.parts().iter().map(PartId::to_string).collect();
        assert_eq!(names, ["outranks:a>c", "outranks:c>b"]);
    }

    #[test]
    fn parts_sort_as_written() {
        // As strings, "a-b>c" comes before "a>z" ('-' is below '>'), though
        // "a" comes before "a-b".
        let mut parts: Vec<PartId> = ["outranks:a>z", "outranks:a-b>c", "rule:a", "conflict:z"]
            .into_iter()
            .map(|t| t.parse().unwrap())
            .collect();
        parts.sort();
        let names: Vec<String> = parts.iter().map(PartId::to_string).collect();
        assert_eq!(
            names,
            ["conflict:z", "outranks:a-b>c", "outranks:a>z", "rule:a"]
        );
    }
}
