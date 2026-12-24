//! E59-T04. Use the generator's actual reply bytes on both E47 seeds
//! and both horizons. The E59-T03 moves give a nonempty dated sample.
#![allow(clippy::unwrap_used)]

#[path = "../../lasting-facts/tests/harness/mod.rs"]
mod world;

use pneuma_assistant_eval::{generate_axes, Params};
use pneuma_lasting_facts::axes::{At, Axes, Columns, Query, Snapshot, Tree};
use pneuma_lasting_facts::derived::PREDICATES;
use world::{chat, Texts, World};

#[test]
fn each_dated_eval_fact_matches_the_scan_in_all_three_layouts() {
    // Every supported statement contains its entry's literal middle,
    // even after a date or retraction lead. This can overselect, never
    // admit a source. E52 reads the selected turns from the vault.
    let middles: Vec<_> = PREDICATES
        .entries
        .iter()
        .flat_map(|p| p.wordings)
        .map(|w| {
            w.strip_prefix("{subject}")
                .unwrap()
                .strip_suffix("{value}.")
                .unwrap()
        })
        .collect();
    let mut examined = 0;
    let mut checked = 0;
    for seed in [47, 1] {
        for periods in [92, 276] {
            let params = Params {
                seed,
                periods,
                ..Params::default()
            };
            let script = generate_axes(&params);
            let mut w = World::new();
            let mut starts = Vec::new();
            for turn in script.of("turn") {
                let reply = turn.str("reply");
                if !turn.str("id").starts_with("xt") {
                    examined += 1;
                    // E52-T07 found no eligible hook fact in the base
                    // scripts. If a reply can now state one, include its
                    // full witness history before extending the comparison.
                    if turn.str("path") == "hook" {
                        assert!(
                            !middles.iter().any(|m| reply.contains(m)),
                            "new candidate {reply}"
                        );
                    }
                    continue;
                }
                assert_eq!(turn.str("path"), "hook");
                let day = turn.int("period").unwrap() * 4;
                assert!(middles.iter().any(|m| reply.contains(m)));
                w.events(chat(turn.str("id"), turn.str("text"), reply));
                starts.push((day, w.reply(reply)));
            }
            let v = w.vault();
            let snapshot =
                Snapshot::read(v.facts(), &w.state, &Texts(v), v, v.term_key(), &[]).unwrap();
            for (day, record) in starts {
                let rows = snapshot.on(day).unwrap();
                let axes = Axes::new(&rows);
                let columns = Columns::new(&rows);
                let tree = Tree::new(&rows);
                let (id, row) = rows
                    .all()
                    .iter()
                    .enumerate()
                    .find(|(_, row)| row.claim.fact.rests_on.iter().any(|c| c.record == record))
                    .expect("the source must hold at its own start day");
                assert_eq!(row.claim.from, Some(day));
                for mask in 0..16 {
                    let q = Query {
                        place: (mask & 1 != 0).then_some(At::Under(row.places[0])),
                        subject: (mask & 2 != 0).then_some(row.subject..=row.subject),
                        predicate: (mask & 4 != 0).then_some(row.predicate..=row.predicate),
                        day: (mask & 8 != 0).then_some(day..=day),
                    };
                    let expected = rows.filter(&q);
                    assert!(expected.contains(&id));
                    assert_eq!(axes.find(&q), expected);
                    assert_eq!(columns.find(&q), expected);
                    assert_eq!(tree.find(&q), expected);
                }
                checked += 1;
            }
        }
    }
    assert_eq!((examined, checked), (4416, 102));
}
