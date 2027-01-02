//! Score independently authored synthetic graphs. The graph builder takes
//! only structural inputs. Expected claim sets are kept in the scorer.
use super::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct Panel<'a> {
    #[serde(borrow)]
    erasure: Vec<Case<'a>>,
}

#[derive(Deserialize)]
struct Case<'a> {
    case_id: &'a str,
    #[serde(borrow)]
    claims: Vec<Claim<'a>>,
    #[serde(default)]
    body_sources: Vec<Body<'a>>,
    #[serde(default)]
    unknown_scope_ids: Vec<&'a str>,
    erased_ids: Vec<&'a str>,
    current_before: BTreeSet<&'a str>,
    affected_ids: BTreeSet<&'a str>,
    unrelated_ids: BTreeSet<&'a str>,
    never_return_ids: BTreeSet<&'a str>,
}

#[derive(Deserialize)]
struct Body<'a> {
    id: &'a str,
    source_ids: Vec<&'a str>,
}

#[derive(Deserialize)]
struct Claim<'a> {
    id: &'a str,
    scope_id: &'a str,
    support_ids: Vec<&'a str>,
    supersedes_id: Option<&'a str>,
    #[serde(default)]
    requires_ids: Vec<&'a str>,
    #[serde(default)]
    withheld_by_ids: Vec<&'a str>,
}

fn shadow(
    claims: &[Claim<'static>],
    bodies: &[Body<'static>],
    unknown_scopes: &[Tag],
    erased: &[Tag],
) -> Projection {
    let mut cuts: BTreeSet<_> = erased.iter().copied().collect();
    for body in bodies {
        if cuts.contains(body.id) {
            cuts.extend(body.source_ids.iter().copied());
        }
    }
    let suppressed: BTreeSet<_> = claims.iter().filter_map(|c| c.supersedes_id).collect();
    let mut checks = Checks::new();
    let mut needs = BTreeMap::new();
    for c in claims {
        // A withdrawal cannot be undone by losing the objector's body.
        let state = if unknown_scopes.contains(&c.scope_id) || c.support_ids.is_empty() {
            Check::Unknown
        } else if cuts.contains(c.id) || suppressed.contains(c.id) || !c.withheld_by_ids.is_empty()
        {
            Check::Lost
        } else {
            Check::Live
        };
        checks.insert(c.id, state);
        needs.insert(
            c.id,
            c.support_ids
                .iter()
                .chain(&c.requires_ids)
                .copied()
                .collect::<Vec<_>>(),
        );
    }
    let mut nodes = Vec::new();
    for c in claims {
        nodes.push(Node {
            id: c.id,
            scope: c.scope_id,
            current: !suppressed.contains(c.id),
            needs: &needs[c.id],
        });
    }
    // Only the fixture's explicit source and authority IDs are terminal.
    // An unresolved claim edge must remain unknown.
    for &leaf in needs.values().flatten() {
        if !checks.contains_key(leaf) && leaf.starts_with(['s', 'a']) {
            checks.insert(
                leaf,
                if cuts.contains(leaf) {
                    Check::Lost
                } else {
                    Check::Live
                },
            );
            nodes.push(support(leaf, leaf, &[]));
        }
    }
    Replay::project(&nodes, &checks)
}

#[test]
fn independent_cuts_never_release_a_dependent_or_predecessor() {
    let panel: Panel<'static> = serde_json::from_str(include_str!(
        "../../../../../development/epics/epic-94-foundation-hardening/findings/holdouts.json"
    ))
    .expect("synthetic controls");
    assert_eq!(panel.erasure.len(), 6);
    let mut missed = BTreeSet::new();
    let mut kept = 0;
    for mut case in panel.erasure {
        let run = |rows: &[Claim<'static>]| {
            shadow(
                rows,
                &case.body_sources,
                &case.unknown_scope_ids,
                &case.erased_ids,
            )
        };
        let result = run(&case.claims);
        case.claims.reverse();
        assert_eq!(run(&case.claims), result);
        assert!(result.preserved.is_subset(&case.current_before));
        assert!(result.preserved.is_disjoint(&case.never_return_ids));
        assert!(case.affected_ids.is_subset(&result.affected));
        assert!(result.preserved.is_subset(&case.unrelated_ids));
        for &id in case.unrelated_ids.difference(&result.preserved) {
            missed.insert((case.case_id, id));
        }
        kept += result.preserved.len();
        result.report(case.case_id);
    }
    // A cycle closes the whole scope in this conservative reader. Keep
    // the missed independent claim visible in the comparison.
    assert_eq!(missed, [("e05-ungrounded-cycle", "c16")].into());
    assert_eq!(kept, 5);
}
