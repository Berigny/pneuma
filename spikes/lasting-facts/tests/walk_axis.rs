//! E60-T05. Diagnostic movement vectors have no route into the index.
//! Every posting below comes from a scoped, verified ordinary recall.
#![allow(clippy::unwrap_used)]
mod harness;

use harness::*;
use pneuma_capture::{ActKind, Flag, HookEvent};
use pneuma_grade::{levels, Counts, Level};
use pneuma_lasting_facts::walk_axis::{trace, Mark, Pass, Visit, WalkAxis};
use pneuma_lattice::{Category, Place};
use pneuma_profile::Timestamp;
use pneuma_recall::{recall, Query};
use pneuma_walks::{Half, Open, Verdict, MAX_CITATIONS};

fn counts(constraint: u32, adaptation: u32) -> Counts {
    Counts {
        intact: 6,
        linked: 3,
        constraint,
        adaptation,
    }
}

fn visit(category: Category, pass: Pass, mark: Mark) -> Visit {
    Visit {
        category,
        pass,
        mark,
    }
}

const NOW: Timestamp = Timestamp {
    secs: T0 + 3600,
    nanos: 0,
};

#[test]
fn stops_have_only_earned_halves_and_grade_bands_are_independent() {
    let place = Place::parse("b1").unwrap();
    let open = Open::none();
    let origin = visit(Category::CORE, Pass::FromOrigin, Mark::Origin);
    let o = visit(Category::CORE, Pass::FromOrigin, Mark::Constraint);
    for (constraint, adaptation, missing, prefix) in [
        (0, 0, Half::Constraint, vec![origin]),
        (0, 6, Half::Constraint, vec![origin]),
        (6, 0, Half::Adaptation, vec![origin, o]),
    ] {
        let c = counts(constraint, adaptation);
        let walk = trace(place, 3, c, &open);
        assert_eq!(walk.verdict, Verdict::LawfulStopped { missing });
        assert_eq!(walk.visits, prefix);
        assert_eq!(levels(&c).triple(), [Level::L3, Level::L2, Level::L0]);
    }
    let thin = counts(1, 1);
    let many = counts(3, 3);
    assert_eq!(levels(&thin).constraint_and_adaptation, Level::L1);
    assert_eq!(levels(&many).constraint_and_adaptation, Level::L3);
    assert_eq!(trace(place, 0, thin, &open), trace(place, 0, many, &open));
}

#[test]
fn repeated_citation_passes_and_category_hops_remain_distinct() {
    let place = Place::parse("b12-s3").unwrap();
    let closed = trace(place, 2, counts(1, 1), &Open::none());
    assert!(closed.verdict.is_refused());
    assert!(closed.visits.is_empty());
    // Only this synthetic movement vector opens a kind (place contract §7).
    #[allow(clippy::disallowed_methods)]
    let open = Open::new(place.category().lineage());
    let walk = trace(place, 2, counts(1, 1), &open);
    assert_eq!(walk.verdict, Verdict::Lawful);
    let core = Category::CORE;
    let first = Pass::FromOrigin;
    let a = Pass::FromRelation(1);
    let b = Pass::FromRelation(2);
    let block = Category::block(12).unwrap();
    use Mark::*;
    let mut expected = Vec::new();
    for (cat, pass, marks) in [
        (
            core,
            first,
            vec![Origin, Constraint, Adaptation, Distinction],
        ),
        (core, a, vec![Relation, Constraint, Adaptation, Distinction]),
        (
            core,
            b,
            vec![Relation, Constraint, Adaptation, Manifestation],
        ),
        (
            block,
            first,
            vec![Origin, Constraint, Adaptation, Manifestation],
        ),
        (
            place.category(),
            first,
            vec![Origin, Constraint, Adaptation],
        ),
    ] {
        expected.extend(marks.into_iter().map(|m| visit(cat, pass, m)));
    }
    assert_eq!(walk.visits, expected);
    let capped = trace(place, MAX_CITATIONS, counts(1, 1), &open);
    assert_eq!(capped, trace(place, u32::MAX, counts(1, 1), &open));
    assert_eq!(
        capped.visits.iter().filter(|v| v.mark == Relation).count(),
        16
    );
}

fn read<'a>(w: &'a World, queries: &[Query]) -> WalkAxis<'a> {
    WalkAxis::read(&w.ix, &w.state, w.vault(), &caller(HERE), NOW, queries).unwrap()
}

#[test]
fn exact_scope_is_required_and_repeated_queries_preserve_the_original_replies_and_grades() {
    let mut w = World::of(chat("a", "where", "Juniper grows here."));
    w.events_in(ELSEWHERE, chat("b", "where", "Juniper grows there."));
    let queries = [
        Query::new("juniper"),
        Query::new("juniper"),
        Query::new("unseen"),
    ];
    let before = w.state.clone();
    let expected: Vec<_> = queries
        .iter()
        .map(|q| recall(&w.ix, &w.state, w.vault(), q, &caller(HERE), NOW).unwrap())
        .collect();
    let axis = read(&w, &queries);
    assert_eq!(axis.ordinary(), expected);
    assert_eq!(axis.head(), before.head());
    assert_eq!(axis.candidates().len(), 1);
    let row = &axis.candidates()[0];
    assert_eq!(row.record, w.reply("Juniper grows here."));
    let view = before.record(&row.record).unwrap();
    assert_eq!(row.kind, view.kind);
    assert_eq!(row.grade, view.graded.grade);
    assert_eq!(row.levels, view.levels);
    let scope = caller(HERE).read_scope();
    let mut other_client = scope.clone();
    other_client.client = "other".into();
    for &step in row.visits() {
        assert_eq!(axis.find(&scope, step).candidates, vec![row]);
        assert!(axis.find(&other_client, step).candidates.is_empty());
        assert!(axis
            .find(&caller(ELSEWHERE).read_scope(), step)
            .candidates
            .is_empty());
    }
    let origin = visit(Category::CORE, Pass::FromOrigin, Mark::Origin);
    assert!(axis
        .find(
            &scope,
            Visit {
                pass: Pass::FromRelation(1),
                ..origin
            }
        )
        .candidates
        .is_empty());
    assert!(axis
        .find(
            &scope,
            Visit {
                category: Category::block(26).unwrap(),
                ..origin
            }
        )
        .candidates
        .is_empty());
    assert_eq!(w.state, before);
}

#[test]
fn missing_or_disqualified_evidence_never_produces_a_posting() {
    let queries = [Query::new("juniper")];
    for case in ["failed", "taint", "withdraw", "erase"] {
        let mut w = World::of(chat("a", "where", "Juniper grows here."));
        let id = w.reply("Juniper grows here.");
        assert_eq!(read(&w, &queries).candidates().len(), 1);
        match case {
            "taint" => {
                w.events(vec![HookEvent::TurnFlagged(Flag {
                    session: session("a"),
                    record: id.clone(),
                })]);
            }
            "withdraw" => w.act(&id, ActKind::Withdraw).unwrap(),
            "erase" => w.erase(&id),
            _ => {}
        }
        let checks = if case == "failed" {
            w.checks(&[&id])
        } else {
            w.checks(&[])
        };
        let axis = WalkAxis::read(&w.ix, &w.state, &checks, &caller(HERE), NOW, &queries).unwrap();
        if case == "failed" {
            assert!(checks.of.borrow().contains(&id));
        }
        assert!(axis.candidates().is_empty(), "{case}");
        assert_eq!(axis.size(), (0, 0));
        assert_eq!(
            axis.ordinary()[0],
            recall(&w.ix, &w.state, &checks, &queries[0], &caller(HERE), NOW).unwrap()
        );
    }
}

#[test]
fn scoped_lookup_matches_direct_inspection_on_every_visit_and_empty_control() {
    let mut w = World::new();
    for i in 0..20 {
        w.events(chat(
            &format!("s{i}"),
            "where",
            &format!("Juniper grows in Grove{i}."),
        ));
    }
    let axis = read(&w, &[Query::new("juniper")]);
    assert_eq!(axis.candidates().len(), 20);
    let scope = caller(HERE).read_scope();
    let mut cost = (0, 0, 0, 0);
    let mut occupied = (0, 0);
    for block in 0..=26 {
        for pass in [Pass::FromOrigin, Pass::FromRelation(1)] {
            for mark in [
                Mark::Origin,
                Mark::Distinction,
                Mark::Relation,
                Mark::Manifestation,
                Mark::Constraint,
                Mark::Adaptation,
            ] {
                let step = visit(Category::block(block).unwrap(), pass, mark);
                let plain = axis.scan(&scope, step);
                let indexed = axis.find(&scope, step);
                assert_eq!(indexed.candidates, plain.candidates);
                if !plain.candidates.is_empty() {
                    occupied.0 += plain.comparisons;
                    occupied.1 += indexed.comparisons;
                }
                cost.0 += plain.comparisons;
                cost.1 += indexed.comparisons;
                cost.2 += indexed.postings;
                cost.3 += usize::from(!plain.candidates.is_empty());
            }
        }
    }
    assert_eq!(occupied.0, 560);
    assert_eq!(axis.size(), (7, 140));
    eprintln!("occupied-key scan and lookup comparisons {occupied:?}");
    eprintln!(
        "keys and offsets {:?}, scan checks / lookup checks / postings / occupied keys {:?}",
        axis.size(),
        cost
    );
    assert_eq!(cost.2, axis.size().1);
    assert_eq!(cost.3, axis.size().0);
    assert!(cost.0 > cost.1 + cost.2);
}

// Repeating the first visit and selecting both the core and the terminal
// category must still inspect a record just once per claim.
fn selected(axis: &WalkAxis<'_>) -> Vec<Visit> {
    let origin = visit(Category::CORE, Pass::FromOrigin, Mark::Origin);
    let mut visits = vec![origin, origin];
    for c in axis.candidates() {
        visits.push(*c.visits().last().unwrap());
    }
    visits
}

#[test]
fn only_fully_overturned_groups_skip_deeper_checks_and_unresolved_stays_unresolved() {
    use pneuma_rules::Fate;
    let mut w = World::new();
    for (i, words) in [
        "From day 9, Aster visits Juniper.",
        "From day 10, Basil visits Juniper.",
        "From day 9, Cedar lives in Juniper.",
        "From day 1, Daisy lives in Juniper.",
        "From day 1, Elm leaves Juniper.",
        "From day 1, Elm leaves Ocean.",
        "Fox works at Juniper.",
        "Retracted: Fox works at Juniper.",
        "Juniper appears here.",
    ]
    .iter()
    .enumerate()
    {
        w.events(chat(&format!("c{i}"), "where", words));
    }
    let scope = caller(HERE).read_scope();
    let checks = w.checks(&[]);
    let queries = [Query::new("juniper")];
    let axis = WalkAxis::read(&w.ix, &w.state, &checks, &caller(HERE), NOW, &queries).unwrap();
    let ordinary = axis.ordinary().to_vec();
    assert_eq!(axis.candidates().len(), 8);
    let texts = Texts(w.vault());
    let before = checks.made.get();
    let walk = axis.groups(&texts, 2, &selected(&axis)).unwrap();
    let prepared = checks.made.get() - before;
    let before = checks.made.get();
    let scan = walk.inspect(&scope, axis.head(), 2, false).unwrap();
    let scanned = checks.made.get() - before;
    let before = checks.made.get();
    let narrow = walk.inspect(&scope, axis.head(), 2, true).unwrap();
    let skipped = checks.made.get() - before;
    eprintln!("preparation {:?}; exhaustive {:?}; selective {:?}; verifier calls {prepared}/{scanned}/{skipped}", walk.cost,scan.work,narrow.work);
    assert_eq!((prepared, scanned, skipped), (58, 30, 17));
    assert_eq!(
        (
            walk.cost.scoped_records,
            walk.cost.rule_facts,
            walk.cost.rule_candidates,
            walk.cost.alternatives
        ),
        (18, 11, 7, 8)
    );
    assert_eq!(scan.claims, narrow.claims);
    assert_eq!(scan.unknown, narrow.unknown);
    assert_eq!(scan.work.checked, 8);
    assert_eq!(narrow.work.visited, 5);
    assert_eq!(narrow.work.skipped, 2);
    assert_eq!(narrow.work.checked, 5);
    assert_eq!(narrow.unknown.len(), 2);
    assert_eq!(narrow.claims.len(), 2);
    // A defeated sibling cannot hide Daisy. Elm's rival did not match
    // the recall words, but the same-scope log still leaves it undecided.
    assert!(narrow.claims.values().any(|&f| f == Fate::Held));
    assert!(narrow.claims.values().any(|&f| f == Fate::Undecided));
    assert!(skipped < scanned);
    let before = checks.made.get();
    assert_eq!(walk.inspect(&scope, axis.head(), 2, true).unwrap(), narrow);
    assert_eq!(checks.made.get() - before, skipped);
    assert_eq!(axis.ordinary(), ordinary);
}

#[test]
fn exclusions_cannot_cross_a_scope_head_or_day_and_rebuild_after_withdrawal_or_erasure() {
    use pneuma_lasting_facts::walk_axis::GroupError;
    use pneuma_profile::Seq;
    use pneuma_rules::Fate;
    let scope = caller(HERE).read_scope();
    let elsewhere = caller(ELSEWHERE).read_scope();
    for erase in [true, false] {
        let mut w = World::of(chat("b", "where", "From day 1, Aster visits Juniper."));
        let change = "From day 3, Aster visits Pine.";
        w.events(chat("a", "moving", change));
        w.events_in(
            ELSEWHERE,
            chat("c", "different project", "From day 4, Aster visits Cove."),
        );
        let old = w.state.head();
        let queries = [Query::new("juniper")];
        {
            let axis = read(&w, &queries);
            let texts = Texts(w.vault());
            let walk = axis.groups(&texts, 5, &selected(&axis)).unwrap();
            assert!(matches!(
                walk.inspect(&elsewhere, old, 5, true),
                Err(GroupError::DifferentScope)
            ));
            assert!(matches!(
                walk.inspect(&scope, Seq(old.0 + 1), 5, true),
                Err(GroupError::DifferentHead)
            ));
            assert!(matches!(
                walk.inspect(&scope, old, 2, true),
                Err(GroupError::DifferentDay)
            ));
            let result = walk.inspect(&scope, old, 5, true).unwrap();
            assert_eq!(result.work.skipped, 1);
            assert_eq!(result.work.checked, 0);
            assert_eq!(
                result.claims,
                walk.inspect(&scope, old, 5, false).unwrap().claims
            );
            let past = axis.groups(&texts, 2, &selected(&axis)).unwrap();
            let then = past.inspect(&scope, old, 2, true).unwrap();
            assert_eq!(then.work.skipped, 0);
            assert_eq!(
                then.claims.values().copied().collect::<Vec<_>>(),
                [Fate::Held]
            );
        }
        let id = w.reply(change);
        if erase {
            w.erase(&id)
        } else {
            w.act(&id, ActKind::Withdraw).unwrap();
        }
        let axis = read(&w, &queries);
        let texts = Texts(w.vault());
        let walk = axis.groups(&texts, 5, &selected(&axis)).unwrap();
        assert!(matches!(
            walk.inspect(&scope, old, 5, true),
            Err(GroupError::DifferentHead)
        ));
        let now = walk.inspect(&scope, axis.head(), 5, true).unwrap();
        assert_eq!(now.work.skipped, 0);
        assert_eq!(
            now.claims.values().copied().collect::<Vec<_>>(),
            [Fate::Held]
        );
        assert_eq!(now, walk.inspect(&scope, axis.head(), 5, false).unwrap());
    }
}

#[test]
fn a_checked_overturn_only_covers_its_target_and_never_a_fixed_or_unknown_alternative() {
    use pneuma_lasting_facts::walk_axis::fully_overturned;
    use pneuma_rules::{compile, parse_toml, run, Atom, Fate, RuleKind};
    let set = parse_toml(include_str!("../../subject-walk.toml")).unwrap();
    let rules = compile(set).unwrap();
    let mut facts = rules.facts();
    let id = pneuma_vault::content_hash(b"scripted trial");
    for name in [
        "rerun_progresses_and_completes",
        "change_proposed",
        "override_allowed",
        "stall_observed",
    ] {
        facts.insert(Atom::new([name, id.as_str()])).unwrap();
    }
    let run = run(&facts).unwrap();
    let all: Vec<_> = run
        .trace()
        .stages
        .iter()
        .flat_map(|s| &s.candidates)
        .collect();
    let fixed = all
        .iter()
        .find(|c| c.kind == RuleKind::Fixed && c.fate == Fate::Held)
        .unwrap();
    let beaten = all.iter().find(|c| c.fate == Fate::Overturned).unwrap();
    let no = Some((beaten.rule.as_str(), beaten.fate, beaten.by.as_slice()));
    let yes = Some((fixed.rule.as_str(), fixed.fate, fixed.by.as_slice()));
    assert!(fully_overturned(&rules, [no]));
    assert!(!fully_overturned(&rules, [no, yes]));
    assert!(!fully_overturned(&rules, [no, None]));
    assert!(!fully_overturned(&rules, []));
    assert!(!fully_overturned(
        &rules,
        [Some((
            fixed.rule.as_str(),
            beaten.fate,
            beaten.by.as_slice()
        ))]
    ));
}
