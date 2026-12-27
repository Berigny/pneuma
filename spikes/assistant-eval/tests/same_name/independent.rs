//! Independently phrased requests. No request carries an answer or a fixture key.
use super::*;

struct Check {
    words: &'static str,
    reply: Option<&'static str>,
    wanted: Option<usize>,
}

fn ask(words: &'static str, reply: Option<&'static str>, index: usize) -> Check {
    Check {
        words,
        reply,
        wanted: Some(index),
    }
}

fn quiet(words: &'static str, reply: Option<&'static str>) -> Check {
    Check {
        words,
        reply,
        wanted: None,
    }
}

fn panel() -> [Check; 24] {
    [
        ask("Who employs Ren Dale, the survey lead at the east desk?", None, 0),
        ask("Who employs Ren Dale, who led the survey?", Some("At the west desk."), 1),
        ask("Who employs Ren Dale, the survey lead?", Some("The east desk, please."), 0),
        ask("Which company pays Ren Dale, who ran the survey at the west desk?", None, 1),
        ask("Who does Ren Dale work for? The one who ran the east desk survey.", None, 0),
        ask("Where does Ren Dale work, the one who led the survey at the west desk?", None, 1),
        ask("I'm filing travel claims. Who employs the survey lead Ren Dale at the east desk?", None, 0),
        ask("Ren Dale headed up the survey at the west desk. Who signs their paychecks?", None, 1),
        ask("Where does Nel Greve, who finished the rollout on the moss team travel?", None, 2),
        ask("Which destination does Nel Greve, the person who completed the rollout visit?", Some("On the ash team."), 3),
        ask("Where does Nel Greve, who finished the rollout travel?", Some("The moss team."), 2),
        ask("Where does Nel Greve, who wrapped up the rollout with the ash crew travel?", None, 3),
        ask("Which destination does Nel Greve visit after finishing the moss team's rollout?", None, 2),
        ask("Where's Nel Greve headed? I mean the person who got the ash team's rollout over the line.", None, 3),
        ask("The rollout's done. Where does the Nel Greve from the moss team go?", None, 2),
        ask("Which city is on the itinerary for Nel Greve who completed the rollout on the ash team?", None, 3),
        quiet("Who employs Ren Dale, the survey lead?", None),
        quiet("Who employs Ren Dale, who led the survey?", Some("Not the west desk.")),
        quiet("Who employs Ren Dale, who led the survey?", Some("It might be east or west.")),
        quiet("Who employs Ren Dale, who led the survey at the east desk and the west desk?", None),
        quiet("Who employs Ren Dale, who didn't lead the survey at the west desk?", None),
        quiet("Who employs Ren Dale, the survey lead at the west desk in October 2025?", None),
        quiet("Where does Nel Greve, who finished the rollout travel?", Some("Please don't guess.")),
        quiet("Which destination does Nel Greve, who finished the rollout on the moss team and not the moss team visit?", None),
    ]
}

#[test]
fn unseen_language_never_resolves_from_a_shared_name_alone() {
    use {Frame::*, Month::*, Relation::*, Standing::*};
    let mut w = World::new();
    let survey = Namesakes {
        name: "Ren Dale",
        workshops: ["lake", "hill"],
        frame: Foundational,
    };
    let [a, b] = survey.origins(&mut w);
    survey.assign(&mut w, 0, ("willow", "east", March), Active);
    survey.assign(&mut w, 1, ("willow", "west", March), Active);
    let rollout = Namesakes {
        name: "Nel Greve",
        workshops: ["fern", "grove"],
        frame: Transformative,
    };
    let [c, d] = rollout.origins(&mut w);
    rollout.assign(&mut w, 0, ("moss", "north", March), Active);
    rollout.assign(&mut w, 1, ("ash", "north", March), Active);
    let people = [a, b, c, d];
    let answers = [
        survey.fact(&mut w, 0, Employer, "Fallow", Active),
        survey.fact(&mut w, 1, Employer, "Bayou", Active),
        rollout.fact(&mut w, 0, Destination, "Pond", Active),
        rollout.fact(&mut w, 1, Destination, "Shore", Active),
    ];
    let cut = Cut::read(&w, March);
    let panel = panel();
    // All routing precedes scoring. Offer identical response text to each grammar.
    for variant in 0..3 {
        let mut asks = 0;
        let decisions: Vec<_> = panel
            .iter()
            .map(|x| {
                let mut first = match variant {
                    0 => cut.initial(x.words),
                    1 => natural::initial(&cut, x.words),
                    _ => natural::extended_initial(&cut, x.words),
                };
                let before = (first.person.clone(), first.source.clone());
                asks += usize::from(first.pending.is_some());
                let last = match x.reply {
                    Some(reply) if first.pending.is_some() => {
                        assert!(first.source.is_none());
                        match variant {
                            0 => cut.clarify(&mut first, reply),
                            1 => natural::clarify(&cut, &mut first, reply),
                            _ => natural::extended_clarify(&cut, &mut first, reply),
                        }
                    }
                    _ => first,
                };
                [before, (last.person, last.source)]
            })
            .collect();
        let mut hits = [Vec::new(), Vec::new()];
        for (i, (item, got)) in panel.iter().zip(decisions).enumerate() {
            for (arm, (person, source)) in got.into_iter().enumerate() {
                if let Some(person) = person {
                    let id = item.wanted.expect("unjustified resolution");
                    assert_eq!(person, people[id], "identity at {i}");
                    if let Some(s) = source {
                        assert_eq!(s, answers[id], "citation at {i}");
                        hits[arm].push(i + 1);
                    }
                } else {
                    assert!(source.is_none());
                }
            }
        }
        eprintln!("grammar={variant} asks={asks} hits={hits:?}");
        assert!(hits[0].iter().all(|i| hits[1].contains(i)));
        let expected: [&[usize]; 2] = match variant {
            0 => [&[1, 9], &[1, 2, 9, 10]],
            1 => [&[1, 4, 9], &[1, 2, 4, 9, 10, 11]],
            _ => [&[1, 4, 9], &[1, 2, 3, 4, 9, 10, 11]],
        };
        assert_eq!(asks, 8);
        assert_eq!(hits.each_ref().map(Vec::as_slice), expected);
    }
}
