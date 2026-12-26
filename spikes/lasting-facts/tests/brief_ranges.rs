//! E59-T06. A union of ranges changes where E52-T05 gets project
//! candidates. The same budget, checks, diagnostics and bytes apply.

#![allow(clippy::unwrap_used)]
#![allow(
    clippy::duplicate_mod,
    reason = "the original vectors keep their fixture module"
)]

// Compile the original vectors against this test-only adapter. Their
// fixture source and assertions stay exactly as E52-T05 wrote them.
extern crate pneuma_lasting_facts as actual_lasting_facts;
extern crate self as pneuma_lasting_facts;

pub use actual_lasting_facts::{axes, derived, prompt_pairs};

pub mod brief {
    pub use crate::actual_lasting_facts::brief::*;
    use pneuma_recall::RecallError;
    use pneuma_vault::Key;

    pub fn assemble(
        asked: &Asked,
        shares: &Shares,
        given: &Given<'_>,
        from: &Reads<'_>,
    ) -> Result<WorkingSet, RecallError> {
        let plain = crate::actual_lasting_facts::brief::assemble(asked, shares, given, from);
        let rows = crate::rows(given.project);
        // The vectors supply no question, so the subject key cannot
        // affect which project candidates the ranges select.
        let key = Key::new(&[0x5e; 32]).unwrap();
        let ranged = ProjectRanges::new(&rows, &key, &asked.scope, from).and_then(|project| {
            assemble_ranges(
                asked,
                shares,
                &RangedGiven {
                    conflicts: given.conflicts,
                    lasting: given.lasting,
                    hits: given.hits,
                    project: &project,
                    questions: &[],
                },
                from,
            )
            .map(|(set, _)| set)
        });
        assert_eq!(ranged, plain);
        if let (Ok(a), Ok(b)) = (&ranged, &plain) {
            assert_eq!(a.text(), b.text());
        }
        ranged
    }
}

#[path = "brief.rs"]
mod list_vectors;

mod harness;

use actual_lasting_facts::axes::{At, Path, Predicate, Query, Subject};
use actual_lasting_facts::brief::{
    assemble, assemble_ranges, Asked, Conflict, Given, ProjectRanges, QuestionRange, RangeFact,
    RangeReads, RangedGiven, Reads, Shares, WorkingSet, SHARES,
};
use actual_lasting_facts::derived::{derive, Accepted, Sources, PREDICATES};
use pneuma_capture::{ActKind, Flag, HookEvent};
use pneuma_match::Form;
use pneuma_profile::{Period, RecordId};
use pneuma_recall::{Hit, RecallError, TextSource};
use pneuma_vault::content_hash;

use harness::{caller, chat, session, Texts, World, ELSEWHERE, HERE};

const NOW: Period = Period(5198);

fn fact(w: &World, text: &str) -> Accepted {
    let sources = Sources {
        standing: &w.state,
        texts: &Texts(w.vault()),
        verify: w.vault(),
    };
    let mut facts = derive(&w.reply(text), &PREDICATES, &sources).unwrap();
    assert_eq!(facts.len(), 1);
    facts.remove(0)
}

fn asked(budget: u64) -> Asked {
    Asked {
        scope: caller(HERE).read_scope(),
        now: NOW,
        budget,
    }
}

fn rows(facts: &[Accepted]) -> Vec<RangeFact<'_>> {
    facts
        .iter()
        .map(|accepted| RangeFact {
            accepted,
            from: None,
            project: true,
        })
        .collect()
}

fn compare(
    w: &World,
    ask: &Asked,
    shares: &Shares,
    lists: &Given<'_>,
    from: &Reads<'_>,
    candidates: &[RangeFact<'_>],
    questions: &[QuestionRange<'_>],
) -> (WorkingSet, RangeReads) {
    let project = ProjectRanges::new(candidates, w.vault().term_key(), &ask.scope, from).unwrap();
    let (range, work) = assemble_ranges(
        ask,
        shares,
        &RangedGiven {
            conflicts: lists.conflicts,
            lasting: lists.lasting,
            hits: lists.hits,
            project: &project,
            questions,
        },
        from,
    )
    .unwrap();
    let flat = assemble(ask, shares, lists, from).unwrap();
    assert_eq!(range, flat);
    assert_eq!(range.text(), flat.text());
    assert_eq!(work.rows, lists.project.len());
    (range, work)
}

#[test]
fn ranges_keep_the_list_output_across_budgets_shares_and_age() {
    let says = [
        "Robin lives in Cove.",
        "Robin lives in Elm.",
        "Wren was born in Nar Harbour.",
        "Wren works at Elm Yard.",
        "Lark visits Dell.",
        "Lark visits Dell. Another sentence.",
    ];
    let mut w = World::new();
    for (i, text) in says.into_iter().enumerate() {
        w.events(chat(&format!("c{i}"), "earlier words", text));
    }
    let facts: Vec<_> = says.into_iter().map(|s| fact(&w, s)).collect();
    let conflicts = [Conflict {
        sides: vec![facts[1].clone(), facts[0].clone()],
    }];
    let lasting = [facts[2].clone()];
    let project = [
        facts[3].clone(),
        facts[4].clone(),
        facts[2].clone(),
        facts[0].clone(),
        facts[5].clone(),
        facts[4].clone(),
    ];
    let id = w.reply(says[4]);
    let hits = [
        Hit {
            record: id.clone(),
            why: Vec::new(),
        },
        Hit {
            record: id,
            why: Vec::new(),
        },
    ];
    let lists = Given {
        conflicts: &conflicts,
        lasting: &lasting,
        project: &project,
        hits: &hits,
    };
    let texts = Texts(w.vault());
    let from = Reads {
        state: &w.state,
        index: &w.ix,
        texts: &texts,
        verify: w.vault(),
        list: &PREDICATES,
    };
    let candidates = rows(&project);
    for budget in [0, 7, 90, 184, 1024, u64::MAX] {
        for age in [-1, 0, 1, 21] {
            let q = Asked {
                now: Period(NOW.0 + age),
                ..asked(budget)
            };
            for share in [
                SHARES,
                Shares {
                    version: "test-shares/0",
                    parts: [0; 4],
                },
            ] {
                let (s, reads) = compare(&w, &q, &share, &lists, &from, &candidates, &[]);
                assert!(s.spent() <= budget);
                assert_eq!(reads.searches, 26);
            }
        }
    }
    let empty = Given {
        conflicts: &[],
        lasting: &[],
        project: &[],
        hits: &[],
    };
    compare(&w, &asked(1024), &SHARES, &empty, &from, &[], &[]);
}

#[test]
fn overlaps_union_the_whole_regions_and_keep_ordinary_facts() {
    let says = [
        "Robin lives in Cove.",
        "Robin visits Dell.",
        "Wren lives in Elm.",
        "Wren visits Dell.",
        "Lark works at Ridge.",
        "Wren visits Cove.",
    ];
    let mut w = World::new();
    for (i, text) in says.into_iter().enumerate() {
        w.events(chat(&format!("q{i}"), "earlier words", text));
    }
    let facts: Vec<_> = says.into_iter().map(|s| fact(&w, s)).collect();
    let texts = Texts(w.vault());
    let from = Reads {
        state: &w.state,
        index: &w.ix,
        texts: &texts,
        verify: w.vault(),
        list: &PREDICATES,
    };
    let key = w.vault().term_key();
    let candidates: Vec<_> = facts
        .iter()
        .enumerate()
        .map(|(i, accepted)| RangeFact {
            accepted,
            from: [Some(3), Some(3), Some(3), None, Some(3), Some(9)][i],
            project: i == 4,
        })
        .collect();
    let place = from
        .state
        .record(&facts[0].cited[0].record)
        .unwrap()
        .place
        .as_ref()
        .unwrap();
    let path = Path::of_place(pneuma_lattice::Place::parse(&place.place).unwrap());
    let parent = Path::new(i64::from(path.slots()[0]), 0, 0).unwrap();
    let topic = |subject, predicate| {
        let subject = Subject::of(key, subject);
        let predicate = Predicate::of(predicate).unwrap();
        Query {
            subject: Some(subject..=subject),
            predicate: Some(predicate..=predicate),
            day: Some(0..=8),
            place: Some(At::Under(parent)),
        }
    };
    let robin = topic("Robin", "lives-in");
    let wren = topic("Wren", "visits");
    let exact = Query {
        place: Some(At::Exactly(path)),
        ..robin.clone()
    };
    let ordinary = Given {
        conflicts: &[],
        lasting: &[],
        project: &facts[4..5],
        hits: &[],
    };
    compare(
        &w,
        &asked(1024),
        &SHARES,
        &ordinary,
        &from,
        &candidates,
        &[],
    );
    let expected = [facts[0].clone(), facts[3].clone(), facts[4].clone()];
    let full = Given {
        project: &expected,
        ..ordinary
    };
    let ask = |range, include_undated| QuestionRange::Axes {
        range,
        include_undated,
    };
    let repeated = [
        ask(&robin, false),
        ask(&wren, true),
        ask(&exact, false),
        ask(&robin, false),
    ];
    let (s, multiple) = compare(
        &w,
        &asked(1024),
        &SHARES,
        &full,
        &from,
        &candidates,
        &repeated,
    );
    assert_eq!(s.placed.len(), 3);
    assert!(s.left_out.is_empty());
    let (_, once) = compare(
        &w,
        &asked(1024),
        &SHARES,
        &full,
        &from,
        &candidates,
        &[ask(&robin, false), ask(&wren, true)],
    );
    assert!(multiple.postings > once.postings);
    assert_eq!(multiple.rows, once.rows);
}

struct Missing<'a>(Texts<'a>, &'a RecordId);

impl TextSource for Missing<'_> {
    fn parts(&self, id: &RecordId) -> Result<Option<Vec<(Form, String)>>, RecallError> {
        if id == self.1 {
            Ok(None)
        } else {
            self.0.parts(id)
        }
    }
}

#[test]
fn stale_candidates_and_missing_evidence_are_rechecked() {
    let mut w = World::new();
    for (chat_id, text) in [
        ("a", "Robin lives in Cove."),
        ("b", "Wren works at Elm Yard."),
        ("c", "Lark visits Dell."),
    ] {
        w.events(chat(chat_id, "earlier words", text));
    }
    let a = fact(&w, "Robin lives in Cove.");
    let b = fact(&w, "Wren works at Elm Yard.");
    let c = fact(&w, "Lark visits Dell.");
    let mut unknown = c.clone();
    unknown.fact.rests_on[0].record = RecordId::parse(&content_hash(b"unwritten")).unwrap();
    w.events(vec![HookEvent::TurnFlagged(Flag {
        session: session("a"),
        record: a.cited[0].record.clone(),
    })]);
    w.act(&c.cited[0].record, ActKind::Withdraw).unwrap();
    let missing = b.cited[0].record.clone();
    let texts = Missing(Texts(w.vault()), &missing);
    let from = Reads {
        state: &w.state,
        index: &w.ix,
        texts: &texts,
        verify: w.vault(),
        list: &PREDICATES,
    };
    let project = [a, b, c, unknown];
    let lists = Given {
        conflicts: &[],
        lasting: &[],
        project: &project,
        hits: &[],
    };
    let (s, _) = compare(
        &w,
        &asked(1024),
        &SHARES,
        &lists,
        &from,
        &rows(&project),
        &[],
    );
    assert!(s.placed.is_empty());
    for why in ["tainted", "no-text", "withdrawn", "unknown-record"] {
        assert!(
            s.left_out.iter().any(|left| left.why.contains(&why)),
            "{why}"
        );
    }
}

#[test]
fn an_open_conflict_survives_a_range_that_names_only_one_side() {
    let mut w = World::of(chat("a", "earlier words", "Robin lives in Cove."));
    w.events(chat("b", "earlier words", "Robin lives in Elm."));
    w.events_in(ELSEWHERE, chat("c", "other scope", "Robin lives in Dell."));
    let a = fact(&w, "Robin lives in Cove.");
    let b = fact(&w, "Robin lives in Elm.");
    let away = fact(&w, "Robin lives in Dell.");
    let conflicts = [Conflict {
        sides: vec![a.clone(), b],
    }];
    let texts = Texts(w.vault());
    let from = Reads {
        state: &w.state,
        index: &w.ix,
        texts: &texts,
        verify: w.vault(),
        list: &PREDICATES,
    };
    let candidates = [
        RangeFact {
            accepted: &a,
            from: Some(3),
            project: false,
        },
        RangeFact {
            accepted: &away,
            from: Some(3),
            project: false,
        },
    ];
    let query = Query {
        day: Some(3..=3),
        ..Query::default()
    };
    let lists = Given {
        conflicts: &conflicts,
        lasting: &[],
        project: std::slice::from_ref(&a),
        hits: &[],
    };
    let q = asked(1024);
    let (s, _) = compare(
        &w,
        &q,
        &SHARES,
        &lists,
        &from,
        &candidates,
        &[QuestionRange::Axes {
            range: &query,
            include_undated: false,
        }],
    );
    assert_eq!(s.placed.len(), 1);
    assert_eq!(s.placed[0].records().len(), 2);
    assert_eq!(s.left_out[0].why, ["in-conflict"]);
    assert!(!s.text().contains(&away.fact.id()));
    let index = ProjectRanges::new(&candidates, w.vault().term_key(), &q.scope, &from).unwrap();
    let other_fold = w.state.clone();
    let wrong_head = Reads {
        state: &other_fold,
        ..from
    };
    let given = RangedGiven {
        conflicts: &[],
        lasting: &[],
        hits: &[],
        project: &index,
        questions: &[],
    };
    assert_eq!(
        assemble_ranges(&q, &SHARES, &given, &wrong_head),
        Err(RecallError::NotInStep)
    );
}

#[test]
fn a_revised_closed_question_uses_only_its_exact_predicate() {
    use actual_lasting_facts::derived::{Entry, Predicates};
    let list = Predicates {
        version: "lasting-facts-predicates/1",
        entries: &[
            Entry {
                name: "diet",
                wordings: &["Noted: {subject} diet is {value}."],
            },
            Entry {
                name: "employer",
                wordings: &["Noted: {subject} employer is {value}."],
            },
        ],
    };
    let diet = "Noted: your diet is vegan.";
    let employer = "Noted: your employer is Elm Yard.";
    let mut w = World::of(chat("first", "earlier words", diet));
    w.events(chat("next", "earlier words", employer));
    let texts = Texts(w.vault());
    let sources = Sources {
        standing: &w.state,
        texts: &texts,
        verify: w.vault(),
    };
    let diet = derive(&w.reply(diet), &list, &sources).unwrap().remove(0);
    let employer = derive(&w.reply(employer), &list, &sources)
        .unwrap()
        .remove(0);
    let from = Reads {
        state: &w.state,
        index: &w.ix,
        texts: &texts,
        verify: w.vault(),
        list: &list,
    };
    let candidates = [
        RangeFact {
            accepted: &diet,
            from: None,
            project: false,
        },
        RangeFact {
            accepted: &employer,
            from: None,
            project: false,
        },
    ];
    let old_query = Query::default();
    let lists = Given {
        conflicts: &[],
        lasting: &[],
        project: std::slice::from_ref(&diet),
        hits: &[],
    };
    let (s, _) = compare(
        &w,
        &asked(1024),
        &SHARES,
        &lists,
        &from,
        &candidates,
        &[
            QuestionRange::Axes {
                range: &old_query,
                include_undated: false,
            },
            QuestionRange::Predicate("diet"),
            QuestionRange::Predicate("die"),
        ],
    );
    assert_eq!(s.placed.len(), 1);
    assert_eq!(s.placed[0].key, diet.fact.id());
}
