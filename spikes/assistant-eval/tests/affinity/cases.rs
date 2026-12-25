//! Independent synthetic assignments. A brief identifies a job, not a
//! fact. Different stages of a job can involve different teams or sites.
//! Dates are days in the script. No assignment names an answer in a query.
use super::*;

const WORK: &str = "works-at";
const VISIT: &str = "visits";

// Each team has two possible partners experienced in the same practical
// problem. The shared word in a theme does not license an answer.
const TEAMS: [([&str; 3], &str); 4] = [
    (["clinic", "harbour", "rail"], "queues"),
    (["museum", "bakery", "laboratory"], "quality"),
    (["theatre", "relay", "broadcast"], "timing"),
    (["orchard", "energy", "reservoir"], "storage"),
];
const LOCAL: [&str; 4] = ["Amber pilot", "Ivory pilot", "Ochre pilot", "Silver pilot"];
const SHARED: [&str; 4] = ["Birch review", "Fern review", "Reed review", "Ash review"];
const ROLES: [&str; 8] = [
    "started the survey",
    "identified the exception",
    "connected the teams",
    "presented the result",
    "suggested another approach",
    "set the limit",
    "combined the changes",
    "completed the rollout",
];

fn team(n: usize, partner: usize) -> Class {
    let (domains, theme) = TEAMS[n % TEAMS.len()];
    Class {
        domain: domains[partner],
        theme,
    }
}

// A permutation of the role schedule, independent of the name generator.
// Across seeds both the actual partner and the distracting role can move.
fn mix(seed: u32, n: usize) -> usize {
    let mut x = seed.wrapping_add((n as u32).wrapping_mul(0x9e37_79b9));
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x as usize
}

// Non-overlapping synthetic vocabularies for people and sites. The
// counter is permuted over four letters, with no semantic role prefix.
fn word(prefix: &str, seed: u32, n: usize) -> String {
    let mut x = (mix(seed, 91) % 456_976 + 7919 * n) % 456_976;
    let mut text = prefix.to_owned();
    for _ in 0..4 {
        text.push((b'a' + (x % 26) as u8) as char);
        x /= 26;
    }
    text
}

fn assignment(class: Class, role: u8, predicate: &'static str, brief: &str) -> Question {
    let request = if predicate == WORK {
        "Which employer hired"
    } else {
        "Which destination drew"
    };
    Question {
        class,
        role,
        predicate,
        brief: brief.to_owned(),
        subject: None,
        words: format!(
            "{request} the person who {} for the {} team?",
            ROLES[role as usize], class.domain
        ),
    }
}

fn named(mut q: Question, name: &str) -> Question {
    q.words = if q.predicate == WORK {
        format!("Who employs {name}?")
    } else {
        format!("Where does {name} travel?")
    };
    q.subject = Some(name.to_owned());
    q
}

fn item(
    s: &mut Script,
    seed: u32,
    day: u64,
    task: &Question,
    class: Class,
    standing: Standing,
) -> usize {
    let n = s.items.len();
    s.items.push(Item {
        class,
        role: task.role,
        predicate: task.predicate,
        brief: task.brief.clone(),
        day,
        standing,
        subject: word("Li", seed, n),
        value: word("Te", seed, n),
    });
    n
}

fn ask(s: &mut Script, family: &'static str, q: Question, wanted: Option<usize>) {
    s.probes.push(Probe { family, q, wanted });
}

// A positive entry records the ordered visits in a prior task session.
// Even two independent co-uses can be coincidental. No session nominates a
// subject, answer or task in the test set.
fn history(s: &mut Script, role: u8, route: Link, other: Link) -> &'static str {
    let mut seen = |link: Link, day: u64, id: u32, standing: Standing, revoked: bool| {
        let session = u32::from(role) * 100 + id;
        if revoked {
            assert_eq!(standing, Standing::Active);
            s.observations.push(Observation {
                session,
                day,
                event: Activity::Reset(link),
            });
        } else {
            s.observations.extend(pair(session, day, link, standing));
        }
    };
    use Standing::*;
    // Misleading repeated pair: two teams that actually collaborated,
    // neither of which has the requested assignment for this route.
    let coincidental = Link {
        from: route.to,
        to: other.to,
        role,
    };
    seen(coincidental, 100, 1, Active, false);
    seen(coincidental, 101, 2, Active, false);
    match role {
        0 | 1 => {
            if role == 0 {
                s.prescribed.push(route);
            }
            seen(route, 108, 3, Active, false);
            seen(route, 113, 4, Active, false);
            if role == 0 {
                "both"
            } else {
                "observed"
            }
        }
        2 => {
            s.prescribed.push(route);
            "prescribed"
        }
        3 => {
            seen(route, 106, 3, Active, false);
            seen(route, 112, 3, Active, false);
            "one-session"
        }
        4 => {
            // The prescribed route still points to the previous partner.
            s.prescribed.push(other);
            seen(other, 108, 3, Active, false);
            seen(other, 109, 4, Active, false);
            seen(other, 110, 5, Active, true);
            seen(route, 111, 6, Active, false);
            seen(route, 114, 7, Active, false);
            "corrected"
        }
        5 => "unobserved",
        6 => {
            seen(route, 106, 3, Active, false);
            seen(route, 108, 4, Active, false);
            seen(route, 110, 5, Active, true);
            seen(route, 115, 6, Active, false);
            "revoked"
        }
        7 => {
            seen(route, 103, 3, Active, false);
            for (n, standing) in [Elsewhere, Withdrawn, Erased, Tainted]
                .into_iter()
                .enumerate()
            {
                seen(route, 107 + n as u64, 4 + n as u32, standing, false);
            }
            "weak"
        }
        _ => unreachable!(),
    }
}

pub(super) fn script(seed: u32, extra: usize) -> Script {
    let mut s = Script {
        items: vec![],
        observations: vec![],
        prescribed: vec![],
        probes: vec![],
        day: 760,
    };
    let mut routes = vec![];
    // Assign one long-lived local and one recent shared responsibility
    // per role. Keep the question metadata identical for a failed brief.
    for r in 0..8 {
        let role = r as u8;
        let from = team(r, 0);
        let partner = 1 + (mix(seed, r) % 2);
        let route = Link {
            from,
            to: team(r, partner),
            role,
        };
        let other = Link {
            from,
            to: team(r, 3 - partner),
            role,
        };
        let family = history(&mut s, role, route, other);
        routes.push((family, route, other));
        let predicate = if r % 2 == 0 { WORK } else { VISIT };
        let q = assignment(from, role, predicate, LOCAL[r % 4]);
        let n = item(&mut s, seed, 10 + r as u64, &q, from, Standing::Active);
        ask(&mut s, "rare", q, Some(n));
    }
    s.observations.sort_by_key(|o| (o.day, o.session));
    for (r, (family, route, other)) in routes.into_iter().enumerate() {
        let predicate = if r % 2 == 0 { WORK } else { VISIT };
        let q = assignment(route.from, route.role, predicate, SHARED[r % 4]);
        let n = item(&mut s, seed, 674 + r as u64, &q, route.to, Standing::Active);
        ask(&mut s, family, q, Some(n));

        // Wrong brief in the same role, predicate and partner class.
        // A lookup with the same class input as the collaboration still
        // has to refuse when a different task is requested.
        let d = assignment(other.to, route.role, predicate, "Inspection rounds");
        item(&mut s, seed, 684 + r as u64, &d, other.to, Standing::Active);
        ask(
            &mut s,
            "false-analogy",
            assignment(route.to, route.role, predicate, LOCAL[(r + 1) % 4]),
            None,
        );
        let wrong = assignment(route.from, (route.role + 1) % 8, predicate, SHARED[r % 4]);
        ask(&mut s, "wrong-role", wrong, None);
    }

    // A replacement keeps its assignment. Another task has two equally
    // dated, incompatible accounts. Neither record in the tie can answer.
    let v = assignment(team(2, 1), 2, VISIT, "Ridge inspection");
    let older = item(&mut s, seed, 446, &v, v.class, Standing::Active);
    let newer = item(&mut s, seed, 698, &v, v.class, Standing::Active);
    s.items[newer].subject = s.items[older].subject.clone();
    let who = s.items[older].subject.clone();
    ask(&mut s, "replacement", named(v.clone(), &who), Some(newer));
    ask(
        &mut s,
        "wrong-predicate",
        named(assignment(v.class, 2, WORK, &v.brief), &who),
        None,
    );
    let c = assignment(team(3, 2), 5, WORK, "Pond review");
    let a = item(&mut s, seed, 699, &c, c.class, Standing::Active);
    let b = item(&mut s, seed, 699, &c, c.class, Standing::Active);
    let tied = s.items[a].subject.clone();
    s.items[b].subject = tied.clone();
    ask(&mut s, "conflict", named(c, &tied), None);

    // Same theme, class and predicate, but a different frame. A reader
    // folding role 5 onto 1 spends its entire budget on newer assignments.
    for offset in 0..6 {
        let q = assignment(team(1, 0), 5, VISIT, "Safety limits");
        let n = item(&mut s, seed, 732 + offset, &q, q.class, Standing::Active);
        s.items[n].subject = word("Al", seed, offset as usize);
        s.items[n].value = word("Fo", seed, offset as usize);
    }

    // A correct assignment can fall out of the class budget. The
    // newest six are all in the same class and role as the older target.
    let crowd = assignment(team(3, 1), 6, WORK, "Joint storage");
    let first = item(&mut s, seed, 740, &crowd, crowd.class, Standing::Active);
    s.items[first].subject = word("Ba", seed, 0);
    s.items[first].value = word("Yu", seed, 0);
    ask(&mut s, "local-budget", crowd.clone(), Some(first));
    for i in 0..6 {
        let q = assignment(
            crowd.class,
            6,
            WORK,
            if i % 2 == 0 {
                "Cistern trial"
            } else {
                "Branch survey"
            },
        );
        let n = item(&mut s, seed, 741 + i, &q, q.class, Standing::Active);
        s.items[n].subject = word("Be", seed, i as usize);
        s.items[n].value = word("Ya", seed, i as usize);
    }
    for (i, standing) in [
        Standing::Tainted,
        Standing::Withdrawn,
        Standing::Erased,
        Standing::Elsewhere,
    ]
    .into_iter()
    .enumerate()
    {
        let q = assignment(team(i, 1), i as u8, WORK, "Signal test");
        let n = item(&mut s, seed, 747 + i as u64, &q, q.class, standing);
        let name = word("Ze", seed, i);
        s.items[n].subject = name.clone();
        s.items[n].value = word("Bo", seed, i);
        ask(&mut s, "blocked", named(q, &name), None);
    }

    // The two recent, unnamed cross-domain answers have no route from
    // their question class. A broad predicate lookup or the window can
    // find them. The other four ask directly by name.
    for i in 0..6 {
        let class = team(i, 2);
        let pred = if i % 2 == 0 { VISIT } else { WORK };
        let task = assignment(class, i as u8, pred, "Evening roster");
        let n = item(&mut s, seed, 755 + i as u64, &task, class, Standing::Active);
        let name = word("Ke", seed, i);
        s.items[n].subject = name.clone();
        s.items[n].value = word("Mo", seed, i);
        if i < 2 {
            let q = assignment(team(i + 1, 1), i as u8, pred, &task.brief);
            ask(&mut s, "recent-transfer", q, Some(n));
        } else {
            ask(&mut s, "recent", named(task, &name), Some(n));
        }
    }
    // Each added assignment competes for one of the original class slots.
    // Generate this block independently so the smaller history is common.
    for offset in 0..extra {
        let x = mix(seed, 100 + offset);
        let r = x % 8;
        let class = team(r, (x / 8) % 3);
        let pred = if r.is_multiple_of(2) { WORK } else { VISIT };
        let q = assignment(class, r as u8, pred, "Station rotation");
        let n = item(
            &mut s,
            seed,
            700 + offset as u64 % 32,
            &q,
            class,
            Standing::Active,
        );
        s.items[n].subject = word("Ni", seed, offset);
        s.items[n].value = word("Ro", seed, offset);
    }
    s
}

#[test]
fn every_task_key_matches_the_unique_live_assignment_at_the_cut() {
    for seed in [1, 47, 6001, 6002, 7103, 7207, 7211, 8369, 8419] {
        let base = script(seed, 0);
        for extra in [0, 48, 192] {
            let s = script(seed, extra);
            assert_eq!(s.items.len(), 51 + extra);
            assert_eq!(s.probes.len(), 46);
            assert_eq!(s.probes.iter().filter(|p| p.wanted.is_some()).count(), 24);
            // Scale only the index. Keep the original questions, keys,
            // source dates, names, observations and routing priors paired.
            assert_eq!(s.items[..51], base.items);
            assert_eq!(s.probes, base.probes);
            assert_eq!(s.observations, base.observations);
            assert_eq!(s.prescribed, base.prescribed);
            let mut values = BTreeSet::new();
            for i in &s.items {
                assert!((1..=s.day).contains(&i.day));
                assert!(i.role < 8);
                assert!(i
                    .subject
                    .bytes()
                    .chain(i.value.bytes())
                    .all(|c| c.is_ascii_alphabetic()));
                assert!(values.insert(&i.value));
            }
            assert!(s.observations.iter().all(|o| o.day < s.day));
            for p in &s.probes {
                let q = &p.q;
                // Independent oracle. Filter competing mentions by subject
                // and predicate before any task, class or role check.
                let mut matches = vec![];
                for (n, i) in s.items.iter().enumerate() {
                    if i.standing != Standing::Active {
                        continue;
                    }
                    if s.items.iter().any(|j| {
                        j.standing == Standing::Active
                            && j.subject == i.subject
                            && j.predicate == i.predicate
                            && j.value != i.value
                            && j.day >= i.day
                    }) {
                        continue;
                    }
                    if q.brief == i.brief
                        && q.predicate == i.predicate
                        && q.role == i.role
                        && q.subject.as_ref().is_none_or(|x| x == &i.subject)
                    {
                        matches.push(n);
                    }
                }
                assert_eq!(
                    matches,
                    p.wanted.into_iter().collect::<Vec<_>>(),
                    "{} {q:?}",
                    p.family
                );
                if let Some(n) = p.wanted {
                    let i = &s.items[n];
                    assert!(!q.words.contains(&i.value));
                    if q.subject.is_none() {
                        let reply = sources::reply(i).to_lowercase();
                        for term in q
                            .words
                            .to_lowercase()
                            .split(|c: char| !c.is_ascii_alphabetic())
                            .filter(|t| !t.is_empty())
                        {
                            assert!(
                                !reply
                                    .split(|c: char| !c.is_ascii_alphabetic())
                                    .any(|t| t == term),
                                "{term} in {q:?}"
                            );
                        }
                    }
                }
            }
        }
    }
}

// Control with the same number of edges per source and role. Exchange
// the two non-source domains within each theme, without consulting a key.
pub(super) fn alternate(links: &[Link]) -> Vec<Link> {
    let mut out = Vec::new();
    for l in links {
        let (domains, _) = TEAMS
            .iter()
            .find(|(_, theme)| *theme == l.from.theme)
            .unwrap();
        let domain = domains
            .iter()
            .find(|&&d| d != l.from.domain && d != l.to.domain)
            .unwrap();
        out.push(Link {
            to: Class {
                domain,
                theme: l.from.theme,
            },
            ..*l
        });
    }
    assert_eq!(out.iter().collect::<BTreeSet<_>>().len(), links.len());
    out
}
