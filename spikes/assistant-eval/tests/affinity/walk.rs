//! Class routing only. Each run is scoped to one question and one
//! alternative. The output is an offset to inspect, never an answer.
use super::{Class, Item, Link, Question, Standing};
use pneuma_rules::{self as rules, Atom, Compiled, Fate, RuleKind, WhyNot};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

// The same declaration generates the rule text and the per-pass map.
// Checked inputs describe the lookup alone.
// The sole inferred input is that an affinity suggests looking elsewhere.
struct Step {
    from: &'static str,
    to: &'static str,
    reads: &'static [&'static str],
    rules: &'static [Rule],
}

struct Rule {
    id: &'static str,
    head: &'static str,
    body: &'static [&'static str],
    // None = fixed, Some = default with its own checked exception.
    exception: Option<&'static str>,
}

const PASSES: [Step; 4] = [
    Step {
        from: "0",
        to: "1",
        reads: &[],
        rules: &[
            Rule {
                id: "check-kind",
                head: "kind_fits",
                body: &["predicate_matches", "role_matches"],
                exception: None,
            },
            Rule {
                id: "distinguish",
                head: "distinct",
                body: &["kind_fits", "subject_filter_checked"],
                exception: Some("wrong_subject"),
            },
        ],
    },
    Step {
        from: "2",
        to: "3",
        reads: &["distinct", "proposed_link"],
        rules: &[
            Rule {
                id: "local",
                head: "related",
                body: &["distinct", "same_class", "at_cut"],
                exception: Some("source_blocked"),
            },
            Rule {
                id: "expand",
                head: "related",
                body: &["distinct", "proposed_link", "at_cut"],
                exception: Some("link_revoked"),
            },
            Rule {
                id: "retain",
                head: "inspect",
                body: &["related"],
                exception: Some("source_blocked"),
            },
        ],
    },
    Step {
        from: "4",
        to: "5",
        reads: &["inspect"],
        rules: &[Rule {
            id: "vary",
            head: "regulated",
            body: &["inspect", "transition_goal", "variation_available"],
            exception: Some("variation_excluded"),
        }],
    },
    Step {
        from: "6",
        to: "7",
        reads: &["regulated"],
        rules: &[
            Rule {
                id: "couple",
                head: "inspect_transition",
                body: &["regulated", "locus_matches"],
                exception: Some("context_changed"),
            },
            Rule {
                id: "check-operation",
                head: "observed_transition",
                body: &["inspect_transition", "operation_observed"],
                exception: None,
            },
        ],
    },
];

fn model() -> &'static Compiled {
    static SET: OnceLock<Compiled> = OnceLock::new();
    SET.get_or_init(build)
}

fn build() -> Compiled {
    let mut text = String::from(
        r#"id = "pneuma-rules-class-search/0"
engine = "pneuma-reason/0"
[limits]
max_facts = 32
max_held = 32
max_candidates = 32
"#,
    );
    let mut producers = BTreeMap::new();
    let mut inputs = BTreeSet::new();
    let mut labels = BTreeSet::new();
    for (i, step) in PASSES.iter().enumerate() {
        for r in step.rules {
            assert!(labels.insert(r.id));
            if let Some(previous) = producers.insert(r.head, i) {
                assert_eq!(previous, i)
            }
            inputs.extend(r.body.iter().copied());
            inputs.extend(r.exception);
        }
    }
    for name in &inputs {
        if producers.contains_key(name) {
            continue;
        }
        let origin = if *name == "proposed_link" {
            "inferred"
        } else {
            "checked"
        };
        text += &format!("[[predicate]]\nname = \"{name}\"\nargs = []\norigin = \"{origin}\"\n");
    }
    for name in producers.keys() {
        text += &format!("[[predicate]]\nname = \"{name}\"\nargs = []\norigin = \"derived\"\n");
    }
    for (i, step) in PASSES.iter().enumerate() {
        let mut reads = BTreeSet::new();
        for r in step.rules {
            for premise in r.body.iter().chain(r.exception.iter()) {
                if let Some(&producer) = producers.get(premise) {
                    assert!(producer <= i, "later premise in {}", r.id);
                    if producer < i {
                        reads.insert(*premise);
                    }
                } else if *premise == "proposed_link" {
                    reads.insert(*premise);
                }
            }
            let kind = if r.exception.is_some() {
                "default"
            } else {
                "fixed"
            };
            let body = r
                .body
                .iter()
                .map(|name| format!("[\"{name}\"]"))
                .collect::<Vec<_>>()
                .join(",");
            text += &format!(
                "[[rule]]\nid = \"{}\"\nkind = \"{kind}\"\nhead = [\"{}\"]\nbody = [{body}]\n",
                r.id, r.head
            );
            if let Some(ex) = r.exception {
                text += &format!(
                    "[[overturn]]\nid = \"stop-{}\"\ntargets = [\"{}\"]\nbody = [[\"{ex}\"]]\n",
                    r.id, r.id
                );
            }
        }
        assert_eq!(reads, step.reads.iter().copied().collect());
    }
    let set = rules::parse_toml(&text).unwrap();
    assert_eq!(rules::check(&set), vec![]);
    rules::compile(set).unwrap()
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Pass {
    path: [&'static str; 4],
    // O. Missing premises are rule-specific, even if a different
    // alternative reached the same conclusion.
    checked: BTreeSet<String>,
    inferred: BTreeSet<String>,
    derived: BTreeSet<String>,
    missing: BTreeMap<String, Vec<Atom>>,
    // Held fixed-rule heads can still depend on an earlier default.
    fixed: BTreeSet<String>,
    // X. Empty means no applicable adaptation. Include each candidate's
    // instantiated premises, rule id, fate and any defeating rule ids.
    adaptations: Vec<rules::Candidate>,
}

#[derive(Debug, PartialEq, Eq)]
struct Walk {
    passes: Vec<Pass>,
    inspect: bool,
    observed: bool,
}

fn walk(premises: &[&str]) -> Walk {
    let set = model();
    let mut given = set.facts();
    for p in premises {
        given.insert(Atom::new([*p])).unwrap();
    }
    let run = rules::run(&given).unwrap();
    let held = run.held();
    let transition = premises.contains(&"transition_goal");
    let mut passes = Vec::new();
    for step in PASSES.iter().take(if transition { 4 } else { 2 }) {
        let mut pass = Pass {
            path: [step.from, "O", "X", step.to],
            ..Default::default()
        };
        for r in step.rules {
            for premise in r.body.iter().copied().chain(r.exception) {
                let atom = Atom::new([premise]);
                if held.contains(&atom) {
                    pass.derived.insert(premise.into());
                } else if run.facts().contains(&atom) {
                    if premise == "proposed_link" {
                        pass.inferred.insert(premise.into());
                    } else {
                        pass.checked.insert(premise.into());
                    }
                }
            }
            if let WhyNot::Missing { atoms } = run.why_not(r.id, &Atom::new([r.head])) {
                pass.missing.insert(r.id.into(), atoms);
            }
            for candidate in run
                .trace()
                .stages
                .iter()
                .flat_map(|s| &s.candidates)
                .filter(|c| c.rule == r.id)
            {
                if candidate.kind == RuleKind::Default {
                    pass.adaptations.push(candidate.clone());
                } else if candidate.fate == Fate::Held {
                    pass.fixed.insert(r.head.into());
                }
            }
        }
        passes.push(pass);
    }
    let goal = if transition {
        "inspect_transition"
    } else {
        "inspect"
    };
    Walk {
        passes,
        inspect: held.contains(&Atom::new([goal])),
        observed: held.contains(&Atom::new(["observed_transition"])),
    }
}

// The directory proves predicate, role, current membership and applicability
// of a particular class edge. Only three binary inputs remain at a visit.
// The engine runs once per distinct shape, never once per record. No item
// text, day, offset, class name or source id is part of these shared traces.
fn routes() -> &'static [Walk; 8] {
    static TABLE: OnceLock<[Walk; 8]> = OnceLock::new();
    TABLE.get_or_init(|| {
        std::array::from_fn(|shape| {
            let mut premises = vec![
                "role_matches",
                "predicate_matches",
                "subject_filter_checked",
                "at_cut",
            ];
            if shape & 1 != 0 {
                premises.push("wrong_subject");
            }
            premises.push(if shape & 2 != 0 {
                "proposed_link"
            } else {
                "same_class"
            });
            // Here an S2 role has an exact posting for the requested
            // operation at the selected destination. This only locates
            // a possible variation. Evidence of operation is separate.
            if shape & 4 != 0 {
                premises.extend(["transition_goal", "variation_available", "locus_matches"]);
            }
            walk(&premises)
        })
    })
}

pub(super) struct Router<'a> {
    items: &'a [Item],
    current: &'a BTreeSet<usize>,
    links: &'a [Link],
    // Alternatives are additive. One excluded item or route can never
    // stand for every other subject or class in the posting.
    partners: BTreeMap<(Class, u8), BTreeSet<Class>>,
    postings: BTreeMap<(Class, u8, &'static str), Vec<usize>>,
    table: &'static [Walk; 8],
}

impl<'a> Router<'a> {
    pub(super) fn new(items: &'a [Item], current: &'a BTreeSet<usize>, links: &'a [Link]) -> Self {
        let mut partners = BTreeMap::<_, BTreeSet<_>>::new();
        for l in links {
            if l.from != l.to {
                partners.entry((l.from, l.role)).or_default().insert(l.to);
            }
        }
        let mut postings = BTreeMap::<_, Vec<_>>::new();
        for &offset in current {
            let r = &items[offset];
            if r.standing == Standing::Active && r.role <= 7 {
                postings
                    .entry((r.class, r.role, r.predicate))
                    .or_default()
                    .push(offset);
            }
        }
        Self {
            items,
            current,
            links,
            partners,
            postings,
            table: routes(),
        }
    }

    pub(super) fn find(&self, q: &Question) -> Vec<usize> {
        let mut found = Vec::new();
        let others = self
            .partners
            .get(&(q.class, q.role))
            .into_iter()
            .flatten()
            .copied();
        for class in std::iter::once(q.class).chain(others) {
            let Some(ids) = self.postings.get(&(class, q.role, q.predicate)) else {
                continue;
            };
            let base = 4 * usize::from(q.role >= 4) + 2 * usize::from(class != q.class);
            for &id in ids {
                let mismatch = q
                    .subject
                    .as_ref()
                    .is_some_and(|s| s != &self.items[id].subject);
                let trace = &self.table[base + usize::from(mismatch)];
                if trace.inspect {
                    found.push(id);
                }
            }
        }
        found.sort_unstable_by_key(|&i| {
            (
                self.items[i].class != q.class,
                Reverse(self.items[i].day),
                Reverse(i),
            )
        });
        found
    }

    // Independent oracle, including a direct inspection of each link,
    // without the directory, pass cache or ranking key used in find.
    pub(super) fn scan(&self, q: &Question) -> Vec<usize> {
        let mut found = Vec::new();
        for (i, r) in self.items.iter().enumerate() {
            if self.current.contains(&i)
                && r.standing == Standing::Active
                && r.role <= 7
                && r.role == q.role
                && r.predicate == q.predicate
                && q.subject.as_ref().is_none_or(|s| *s == r.subject)
                && (r.class == q.class
                    || self.links.contains(&Link {
                        from: q.class,
                        to: r.class,
                        role: q.role,
                    }))
            {
                found.push(i)
            }
        }
        found.sort_unstable_by(|&i, &j| {
            let a = &self.items[i];
            let b = &self.items[j];
            (b.class == q.class, b.day, j).cmp(&(a.class == q.class, a.day, i))
        });
        found
    }
}

#[test]
fn walk_derives_each_constraint_and_adaptation_at_both_frames() {
    let mut p = vec![
        "predicate_matches",
        "role_matches",
        "subject_filter_checked",
        "at_cut",
        "proposed_link",
    ];
    let base = walk(&p);
    let path = |w: &Walk| {
        w.passes
            .iter()
            .flat_map(|pass| pass.path)
            .collect::<Vec<_>>()
    };
    assert_eq!(path(&base), ["0", "O", "X", "1", "2", "O", "X", "3"]);
    assert!(base.inspect);
    p.extend(["transition_goal", "variation_available", "locus_matches"]);
    let full = walk(&p);
    assert_eq!(
        path(&full),
        ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]
    );
    assert!(full.passes[0].fixed.contains("kind_fits"));
    assert!(full.passes[1].checked.contains("at_cut"));
    assert!(full.passes[1].inferred.contains("proposed_link"));
    assert!(!full.passes[1].checked.contains("proposed_link"));
    assert!(full.passes[2].derived.contains("inspect"));
    assert!(full.passes[3].derived.contains("regulated"));
    assert!(full.inspect && !full.observed);
    assert_eq!(
        full.passes[3].missing["check-operation"],
        [Atom::new(["operation_observed"])]
    );
    // An explicit observed event is never supplied by the router.
    let mut observed = p.clone();
    observed.push("operation_observed");
    assert!(walk(&observed).observed);
    assert!(routes().iter().all(|trace| !trace.observed));
    for (i, (required, rule, exception)) in [
        ("subject_filter_checked", "distinguish", "wrong_subject"),
        ("at_cut", "expand", "link_revoked"),
        ("variation_available", "vary", "variation_excluded"),
        ("locus_matches", "couple", "context_changed"),
    ]
    .into_iter()
    .enumerate()
    {
        let mut changed = p.clone();
        changed.push(exception);
        let blocked = walk(&changed);
        assert!(!blocked.inspect);
        let candidate = blocked.passes[i]
            .adaptations
            .iter()
            .find(|c| c.rule == rule)
            .unwrap();
        assert_eq!(candidate.fate, Fate::Overturned);
        assert_eq!(candidate.by, [format!("stop-{rule}")]);
        let unknown = walk(
            &p.iter()
                .copied()
                .filter(|s| *s != required)
                .collect::<Vec<_>>(),
        );
        assert!(!unknown.inspect);
        assert!(unknown.passes[i].missing[rule].contains(&Atom::new([required])));
        assert!(unknown.passes[i].adaptations.is_empty());
        assert!(full.passes[i]
            .adaptations
            .iter()
            .any(|c| c.rule == rule && c.fate == Fate::Held));
    }
    assert_eq!(walk(&p), full);
}

#[test]
fn an_overturned_link_leaves_a_checked_local_alternative_available() {
    let mut p = vec![
        "predicate_matches",
        "role_matches",
        "subject_filter_checked",
        "at_cut",
        "proposed_link",
        "link_revoked",
    ];
    assert!(!walk(&p).inspect);
    p.push("same_class");
    let both = walk(&p);
    assert!(both.inspect);
    let fates: BTreeMap<_, _> = both.passes[1]
        .adaptations
        .iter()
        .map(|c| (c.rule.as_str(), c.fate))
        .collect();
    assert_eq!(fates["local"], Fate::Held);
    assert_eq!(fates["expand"], Fate::Overturned);
    p.push("source_blocked");
    assert!(!walk(&p).inspect);
}

#[test]
fn selective_walk_keeps_live_alternatives_through_narrowing_and_widening() {
    let a = Class {
        domain: "kit",
        theme: "test",
    };
    let b = Class {
        domain: "field",
        theme: "test",
    };
    let c = Class {
        domain: "study",
        theme: "test",
    };
    let item = |class, role, day, subject: &str| Item {
        class,
        role,
        day,
        subject: subject.into(),
        predicate: "checked",
        value: String::new(),
        standing: Standing::Active,
        brief: String::new(),
    };
    for role in 0..8 {
        let mut items = vec![
            item(a, role, 5, "other"),
            item(a, role, 2, "x"),
            item(a, role, 2, "x"),
            item(b, role, 10, "x"),
            item(b, role, 11, "x"),
            item(c, role, 12, "x"),
            item(a, (role + 1) % 8, 20, "x"),
            item(a, role, 99, "x"),
            item(a, role, 98, "x"),
        ];
        items[7].standing = Standing::Withdrawn;
        let current = (0..8).collect();
        let edge = Link {
            from: a,
            to: b,
            role,
        };
        let links = [
            edge,
            edge,
            Link {
                from: b,
                to: c,
                role,
            },
            Link {
                from: c,
                to: a,
                role,
            },
            Link {
                from: a,
                to: c,
                role: (role + 1) % 8,
            },
        ];
        let router = Router::new(&items, &current, &links);
        let mut q = Question {
            class: a,
            role,
            subject: None,
            predicate: "checked",
            words: String::new(),
            brief: String::new(),
        };
        assert_eq!(router.find(&q), [0, 2, 1, 4, 3]);
        q.subject = Some("x".into());
        assert_eq!(router.find(&q), [2, 1, 4, 3]);
        assert_eq!(Router::new(&items, &current, &[]).find(&q), [2, 1]);
        for class in [a, b, c] {
            q.class = class;
            for subject in [None, Some("x".into()), Some("absent".into())] {
                q.subject = subject;
                for predicate in ["checked", "other"] {
                    q.predicate = predicate;
                    assert_eq!(router.find(&q), router.scan(&q));
                }
            }
        }
    }
}
