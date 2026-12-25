//! E60-T07. An independent finite test of siblings under one visual
//! foundation. Class identity here has no lattice position or storage code.
use std::collections::{BTreeMap, BTreeSet};

// The dimension in each component library is the property constrained.
// The same text clause can state more than one atomic requirement.
// For example, the same button clause fixes text colour to navy and
// the leading inset to twelve pixels. Classify the obligations separately.
type Citation = (&'static str, &'static str); // parent document, clause
type Atom = (Citation, &'static str); // citation, property
type Members = BTreeSet<Atom>;
type Group = (&'static str, Members);
const PROPERTIES: &str = "
text-colour background-colour border-colour focus-colour selection-colour
caret-colour icon-fill icon-stroke font-family font-weight font-size font-style
line-height letter-spacing word-spacing text-indent underline-offset
underline-weight text-shadow text-alignment word-wrap text-overflow line-limit
text-transform width height min-width min-height max-width max-height
aspect-ratio box-sizing margin-top margin-bottom margin-start margin-end
padding-top padding-bottom row-gap column-gap border-top-width border-end-width
border-bottom-width border-start-width radius-top-start radius-top-end
radius-bottom-start radius-bottom-end outline-width outline-offset stroke-width
stroke-pattern layer-order surface-opacity shadow-offset-x shadow-offset-y
shadow-blur shadow-spread image-fit image-position icon-size pointer-shape
badge-offset
padding-start padding-end";

// A separate inventory is the coverage oracle, even after a class is lost.
fn inventory(parent: &'static str) -> Members {
    PROPERTIES
        .split_ascii_whitespace()
        .flat_map(|property| {
            ["button", "banner"].map(move |component| ((parent, component), property))
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Revision {
    Combined,
    Split,
}

fn siblings(scope: &Members, revision: Revision) -> Vec<Group> {
    let mut groups = BTreeMap::<_, Members>::new();
    for atom in scope {
        let label = match (revision, atom.1) {
            (Revision::Combined, "padding-start" | "padding-end") => "inline-padding",
            _ => atom.1,
        };
        groups.entry(label).or_default().insert(*atom);
    }
    groups.into_iter().collect()
}

#[derive(Debug, PartialEq, Eq)]
enum Problem {
    Foreign,
    Empty,
    Duplicate,
    Refinement,
    Overlap,
    Gap(Members),
}

fn check(scope: &Members, siblings: &[Group]) -> Result<(), Problem> {
    let mut seen = Members::new();
    for (i, (label, members)) in siblings.iter().enumerate() {
        if members.is_empty() {
            return Err(Problem::Empty);
        }
        if !members.is_subset(scope) {
            return Err(Problem::Foreign);
        }
        for (name, prior) in &siblings[..i] {
            if name == label || prior == members {
                return Err(Problem::Duplicate);
            }
            if prior.is_subset(members) || members.is_subset(prior) {
                return Err(Problem::Refinement);
            }
            if !prior.is_disjoint(members) {
                return Err(Problem::Overlap);
            }
        }
        seen.extend(members);
    }
    let missing: Members = scope.difference(&seen).copied().collect();
    missing
        .is_empty()
        .then_some(())
        .ok_or(Problem::Gap(missing))
}

#[test]
fn one_visual_foundation_covers_64_siblings_and_keeps_shared_citations() {
    let scope = inventory("harbour");
    let groups = siblings(&scope, Revision::Combined);
    assert_eq!((scope.len(), groups.len()), (130, 64));
    assert_eq!(check(&scope, &groups), Ok(()));
    let colour = (("harbour", "button"), "text-colour");
    let spacing = (("harbour", "button"), "padding-start");
    assert_eq!(colour.0, spacing.0);
    assert_ne!(colour, spacing);
    assert!(!groups
        .iter()
        .any(|(_, m)| m.contains(&colour) && m.contains(&spacing)));
    let elsewhere = inventory("orchard");
    assert_eq!(check(&elsewhere, &groups), Err(Problem::Foreign));
    let local = siblings(&elsewhere, Revision::Combined);
    assert_eq!(check(&elsewhere, &local), Ok(()));
}

#[test]
fn alias_refinement_cross_cut_and_gap_cannot_enter_as_siblings() {
    let scope = inventory("harbour");
    let groups = siblings(&scope, Revision::Combined);
    let propose = |candidate| {
        let mut trial = groups.clone();
        trial.push(candidate);
        check(&scope, &trial)
    };
    let map: BTreeMap<_, _> = groups.iter().cloned().collect();
    let padding = map["inline-padding"].clone();
    assert_eq!(
        propose(("horizontal-inset", padding.clone())),
        Err(Problem::Duplicate)
    );
    let start = padding
        .iter()
        .filter(|a| a.1 == "padding-start")
        .copied()
        .collect();
    assert_eq!(propose(("padding-start", start)), Err(Problem::Refinement));
    let doc = ("harbour", "button");
    let pair = Members::from([(doc, "padding-start"), (doc, "text-colour")]);
    assert_eq!(propose(("button-style", pair)), Err(Problem::Overlap));
    let mut broken = groups;
    broken.retain(|(name, _)| *name != "inline-padding");
    assert_eq!(check(&scope, &broken), Err(Problem::Gap(padding)));
}

#[test]
fn splitting_a_sibling_replaces_its_parent_without_reclassifying_other_properties() {
    let scope = inventory("harbour");
    let before = siblings(&scope, Revision::Combined);
    let after = siblings(&scope, Revision::Split);
    assert_eq!(after.len(), 65);
    assert_eq!(check(&scope, &after), Ok(()));
    let old: BTreeMap<_, _> = before.iter().cloned().collect();
    let new: BTreeMap<_, _> = after.iter().cloned().collect();
    assert!(!new.contains_key("inline-padding"));
    let replaced = &old["inline-padding"];
    let split = ["padding-start", "padding-end"].map(|k| (k, new[k].clone()));
    assert_eq!(check(replaced, &split), Ok(()));
    for (name, members) in old {
        if name != "inline-padding" {
            assert_eq!(new[name], members);
        }
    }
    assert_eq!(siblings(&scope, Revision::Split), after);
    assert_eq!(siblings(&scope, Revision::Combined), before);
}
