//! E60-T08. Only the scorer can see the scripted assignment and the key.
//! This finite vocabulary is for synthetic questions, not a free-text parser.
use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
struct Entry {
    id: usize,
    person: String,
    class: Class,
    position: u8,
    relation: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Inventory {
    entries: Vec<Entry>,
    names: BTreeMap<String, BTreeSet<String>>,
}

fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

fn one<T>(mut xs: impl Iterator<Item = T>) -> Option<T> {
    let x = xs.next()?;
    xs.next().is_none().then_some(x)
}

// A small grammar keeps the scope of each action explicit. Check both
// halves, so e.g. starting a launch cannot count as starting a survey.
fn position(phrase: &[&str]) -> Option<u8> {
    let (verb, noun) = match phrase.strip_prefix(&["person", "who"]).unwrap_or(phrase) {
        [v, "the" | "an" | "another" | "between" | "for", n] | [v, "of", "the", n] => (*v, *n),
        _ => return None,
    };
    Some(match (verb, noun) {
        ("started" | "originated" | "initiator", "survey") => 0,
        ("identified" | "spotted", "exception" | "anomaly") => 1,
        ("connected" | "liaison", "teams" | "groups") => 2,
        ("presented" | "presenter", "result" | "findings") => 3,
        ("suggested" | "proposed", "approach" | "alternative") => 4,
        ("set" | "chose", "limit" | "ceiling") => 5,
        ("combined", "changes" | "proposals") | ("lead", "integration") => 6,
        ("completed" | "finished", "rollout" | "launch") => 7,
        _ => return None,
    })
}

impl Inventory {
    // Current comes from the verified scope and date resolution. No version
    // may enter via the complement of that set, even as an alias.
    pub(super) fn at(items: &[Item], current: &BTreeSet<usize>, day: u64) -> Self {
        let mut entries = Vec::new();
        let mut names = BTreeMap::<String, BTreeSet<String>>::new();
        for &id in current {
            let item = &items[id];
            if item.day > day || item.standing != Standing::Active || item.role >= 8 {
                continue;
            }
            names
                .entry(item.subject.to_lowercase())
                .or_default()
                .insert(item.subject.clone());
            entries.push(Entry {
                id,
                person: item.subject.clone(),
                class: item.class,
                position: item.role,
                relation: item.predicate,
            });
        }
        Self { entries, names }
    }

    // Test-only explicit, checked bindings for names in this directory.
    // A collision keeps both bindings. No spelling similarity or guessing.
    fn alias(&mut self, alias: &str, person: &str) {
        if self.entries.iter().any(|e| e.person == person) {
            self.names
                .entry(alias.to_lowercase())
                .or_default()
                .insert(person.to_owned());
        }
    }

    fn named(&self, name: &str, relation: &str) -> Option<&Entry> {
        let person = one(self.names.get(name)?.iter())?;
        one(self
            .entries
            .iter()
            .filter(|e| e.person == *person && e.relation == relation))
    }

    fn route(&self, text: &str, assume_local: bool) -> Option<&Entry> {
        let tokens = words(text);
        let parts = tokens.iter().map(String::as_str).collect::<Vec<_>>();
        let (relation, description) = match parts.as_slice() {
            ["who", "employs", x] | ["which", "company", "employs", x] => {
                return self.named(x, "works-at")
            }
            ["where", "does", x, "travel"] | ["which", "places", "does", x, "frequent"] => {
                return self.named(x, "visits")
            }
            ["which", "employer", "hired", "the", rest @ ..]
            | ["which", "company", "employs", "the", rest @ ..]
            | ["whose", "payroll", "includes", "the", rest @ ..] => ("works-at", rest),
            ["which", "destination", "drew", "the", rest @ ..]
            | ["where", "does", "the", rest @ .., "travel"] => ("visits", rest),
            _ => return None,
        };
        // Work done FOR a team need not belong to its members. Require
        // uniqueness across possible partners unless membership is stated.
        let (domain, pos, member) = match description {
            [team, "team", "member", "who", action @ ..] => (*team, position(action)?, true),
            [action @ .., "for", "the", team, "team"] => (*team, position(action)?, false),
            _ => return None,
        };
        // The absence of a fact about a second person cannot identify
        // the first. Multiple facts about one person still count once.
        let candidates = self.entries.iter().filter(|e| {
            e.position == pos && (!(member || assume_local) || e.class.domain == domain)
        });
        let mut people = candidates.clone().map(|e| &e.person);
        let person = people.next()?;
        if people.any(|other| other != person) {
            return None;
        }
        one(candidates.filter(|e| e.class.domain == domain && e.relation == relation))
    }

    pub(super) fn identify(&self, text: &str) -> Option<usize> {
        self.route(text, false).map(|e| e.id)
    }

    pub(super) fn question(&self, text: &str) -> Option<Question> {
        let e = self.route(text, false)?;
        Some(Question {
            class: e.class,
            role: e.position,
            subject: Some(e.person.clone()),
            predicate: e.relation,
            words: text.to_owned(),
            brief: String::new(),
        })
    }
}

// This test writer only receives the original sentence. Never turn an
// undisclosed job, source name or desired result into a new question cue.
fn paraphrase(original: &str) -> String {
    if let Some(name) = original.strip_prefix("Who employs ") {
        return format!("Which company employs {name}");
    }
    if let Some(name) = original
        .strip_prefix("Where does ")
        .and_then(|s| s.strip_suffix(" travel?"))
    {
        return format!("Which places does {name} frequent?");
    }
    let (prefix, tail) = original.split_once(" the person who ").unwrap();
    let (action, team) = tail.split_once(" for the ").unwrap();
    let phrase = match action {
        "started the survey" => "initiator of the survey",
        "identified the exception" => "person who spotted the anomaly",
        "connected the teams" => "liaison between groups",
        "presented the result" => "presenter of the findings",
        "suggested another approach" => "person who proposed an alternative",
        "set the limit" => "person who chose the ceiling",
        "combined the changes" => "lead for integration",
        "completed the rollout" => "person who finished the launch",
        _ => panic!("unfamiliar question"),
    };
    let team = team.strip_suffix('?').unwrap();
    match prefix {
        "Which employer hired" => format!("Whose payroll includes the {phrase} for the {team}?"),
        "Which destination drew" => format!("Where does the {phrase} for the {team} travel?"),
        _ => panic!("unfamiliar relation"),
    }
}

pub(super) fn wordings(script: &Script) -> Vec<(usize, String)> {
    script
        .probes
        .iter()
        .enumerate()
        .map(|(n, p)| (n, paraphrase(&p.q.words)))
        .collect()
}

// Independently phrased requests for local members. No shared task
// labels. The order of the script is used in the assertions only.
pub(super) const PANEL: [&str; 8] = [
    "Which employer hired the clinic team member who originated the survey?",
    "Where does the museum team member who spotted the anomaly travel?",
    "Which company employs the theatre team member who connected the groups?",
    "Which destination drew the orchard team member who presented the findings?",
    "Whose payroll includes the clinic team member who proposed an alternative?",
    "Where does the museum team member who chose the ceiling travel?",
    "Which company employs the theatre team member who combined the proposals?",
    "Which destination drew the orchard team member who finished the launch?",
];

// The directory offers a candidate only. Check its exact name and relation
// against every current source before returning anything. No task key here.
fn checked(
    sources: &[Item],
    current: &BTreeSet<usize>,
    day: u64,
    route: Option<&Entry>,
) -> Option<usize> {
    let e = route?;
    one(current.iter().copied().filter(|&id| {
        let row = &sources[id];
        row.standing == Standing::Active
            && row.day <= day
            && row.subject == e.person
            && row.predicate == e.relation
    }))
    .filter(|&id| id == e.id)
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Counts {
    right: usize,
    wrong: usize,
    unresolved: usize,
    quiet: usize,
    false_reply: usize,
}

impl Counts {
    fn record<T: Eq>(&mut self, wanted: Option<T>, got: Option<T>) {
        match (wanted, got) {
            (Some(a), Some(b)) if a == b => self.right += 1,
            (Some(_), Some(_)) => self.wrong += 1,
            (Some(_), None) => self.unresolved += 1,
            (None, None) => self.quiet += 1,
            (None, Some(_)) => self.false_reply += 1,
        }
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Comparison {
    identified: Counts,
    answered: Counts,
    gained: usize,
    lost: usize,
}

#[test]
fn compare_words_with_assignments_on_the_same_checked_histories() {
    for (seed, extra) in [(7103, 0), (7207, 48), (7211, 48)] {
        let s = cases::script(seed, extra);
        let cut = sources::read(&s.items, s.day, &[]);
        let inv = Inventory::at(&s.items, &cut.current, s.day);
        let mut members = Counts::default();
        for (expected, text) in PANEL.iter().enumerate() {
            let id = checked(&s.items, &cut.current, s.day, inv.route(text, false));
            members.record(Some(expected), id);
        }
        assert_eq!(members.wrong, 0);
        assert_eq!(
            members.right,
            match seed {
                7103 => 7,
                7207 => 2,
                7211 => 1,
                _ => unreachable!(),
            }
        );
        eprintln!("{seed} members {members:?}");
        let original = s
            .probes
            .iter()
            .enumerate()
            .map(|(i, p)| (i, p.q.words.clone()))
            .collect::<Vec<_>>();
        let alternate = wordings(&s);
        assert!(alternate.iter().all(|(i, text)| *text != original[*i].1));
        let mut supplied = Counts::default();
        let mut baseline = Vec::new();
        let mut groups = BTreeMap::<&str, BTreeSet<Option<usize>>>::new();
        for p in &s.probes {
            groups.entry(&p.q.words).or_default().insert(p.wanted);
            let shown = tasks(&s.items, &cut.current, &p.q);
            let a = answer(&s.items, &cut.current, &p.q, &shown);
            assert_eq!(a, p.wanted);
            supplied.record(p.wanted, a);
            baseline.push(a);
        }
        assert_eq!(groups.values().filter(|g| g.len() > 1).count(), 8);
        assert_eq!((supplied.right, supplied.quiet), (24, 22));
        for assume_local in [false, true] {
            let measure = |panel: &[(usize, String)]| {
                let mut score = Comparison::default();
                for (i, text) in panel {
                    let route = inv.route(text, assume_local);
                    let got = checked(&s.items, &cut.current, s.day, route);
                    // The scorer alone knows which assignment was intended.
                    let p = &s.probes[*i];
                    let baseline = baseline[*i];
                    score.identified.record(
                        p.wanted.map(|id| s.items[id].subject.as_str()),
                        route.map(|e| e.person.as_str()),
                    );
                    score.answered.record(p.wanted, got);
                    if p.wanted.is_some() {
                        score.gained += usize::from(got == p.wanted && baseline != p.wanted);
                        score.lost += usize::from(got != p.wanted && baseline == p.wanted);
                    }
                }
                score
            };
            let score = measure(&original);
            eprintln!("{seed} extra={extra} assume_local={assume_local}: {score:?}");
            assert_eq!(score, measure(&alternate));
            assert_eq!(score.identified, score.answered);
            if assume_local {
                let expected = match seed {
                    7103 => (12, 7, 4),
                    7207 => (7, 2, 0),
                    7211 => (6, 1, 2),
                    _ => unreachable!(),
                };
                assert_eq!(
                    (
                        score.answered.right,
                        score.answered.wrong,
                        score.answered.false_reply
                    ),
                    expected
                );
            } else {
                assert_eq!(
                    (
                        score.identified.right,
                        score.answered.right,
                        score.answered.quiet
                    ),
                    (5, 5, 22)
                );
                assert_eq!((score.gained, score.lost), (0, 19));
                assert_eq!(
                    (score.identified.wrong, score.identified.unresolved),
                    (0, 19)
                );
            }
        }
    }
}

#[test]
fn resolve_both_frames_only_when_the_words_narrow_the_scope() {
    let s = cases::script(8369, 48);
    let cut = sources::read(&s.items, 30, &[]);
    let inv = Inventory::at(&s.items, &cut.current, 30);
    assert_eq!(inv.entries.len(), 8);
    let all = (0..s.items.len()).collect::<BTreeSet<_>>();
    assert_eq!(Inventory::at(&s.items, &all, 30), inv);
    for row in s.items.iter().filter(|r| r.day > 30) {
        assert!(!inv.names.contains_key(&row.subject.to_lowercase()));
    }

    for (expected, text) in PANEL.iter().enumerate() {
        let q = inv.question(text).unwrap();
        assert!(q.brief.is_empty());
        assert_eq!(q.subject.as_ref(), Some(&s.items[expected].subject));
        assert_eq!(inv.identify(text), Some(expected));
        assert_eq!(
            checked(&s.items, &cut.current, 30, inv.route(text, false)),
            Some(expected)
        );
    }
    // Beyond the grammar, count these two missed paraphrases as losses.
    for text in [
        "Who pays the clinic staffer who kicked off the survey?",
        "Where does the orchard colleague who wrapped up the rollout go?",
    ] {
        assert_eq!(inv.identify(text), None);
    }
    for text in [
        "Which company employs the team member who started the survey?",
        "Which company employs the clinic team member?",
        "Which company employs the clinic or theatre team member who started the survey?",
        "Which company employs the clinic team member who did not start the survey?",
        "Which company employs the clinic team member who started the survey and proposed an alternative?",
        "Which company employs the bakery team member who started the survey?",
        "Which company employs the museum team member who chose the ceiling?",

        "Which company employs the clinic team member who started the launch?",
        "Which company employs the clinic team member who started the survey last year?",
        "Which company employs the clinic team member who started the survey for another team?",
    ]{
        assert!(inv.question(text).is_none(),"{text}");
    }
}

#[test]
fn names_aliases_collisions_and_out_of_scope_rows() {
    let mut s = cases::script(8419, 0);
    let cut = sources::read(&s.items, s.day, &[]);
    let base = Inventory::at(&s.items, &cut.current, s.day);
    let mut inv = base.clone();
    inv.alias("Finch", &s.items[0].subject);
    inv.alias("Fynch", &s.items[2].subject);
    assert_eq!(inv.identify("Who employs FINCH?"), Some(0));
    assert_eq!(inv.identify("Who employs Fynch?"), Some(2));
    assert_eq!(inv.identify("Who employs Finche?"), None);
    assert_eq!(inv.identify("Who employs Fin?"), None);
    assert_eq!(inv.identify("Who employs Finch or Fynch?"), None);
    inv.alias(&s.items[0].subject, &s.items[2].subject);
    assert_eq!(
        inv.identify(&format!("Who employs {}?", s.items[0].subject)),
        None
    );
    inv.alias("finch", &s.items[2].subject);
    assert_eq!(inv.identify("Who employs Finch?"), None);
    for row in s.items.iter().filter(|r| r.standing != Standing::Active) {
        inv.alias("Hidden", &row.subject);
        assert!(!inv.names.contains_key(&row.subject.to_lowercase()));
    }
    assert!(!inv.names.contains_key("hidden"));
    // A valid name cannot rescue a mismatched or stale candidate.
    let outdated = Entry {
        id: usize::MAX,
        ..base.entries[0].clone()
    };
    assert_eq!(
        checked(&s.items, &cut.current, s.day, Some(&outdated)),
        None
    );
    let before = wordings(&s);
    for p in &mut s.probes {
        p.family = "unknown";
        p.q.brief.clear();
        p.q.role = 99;
        p.q.predicate = "unknown";
        p.q.subject = None;
        p.q.class = Class {
            domain: "unknown",
            theme: "unknown",
        };
        p.wanted = None;
    }
    assert_eq!(before, wordings(&s));
    for item in &mut s.items {
        item.brief.clear();
        item.value.clear();
    }
    assert_eq!(Inventory::at(&s.items, &cut.current, s.day), base);
}

#[test]
fn missing_employer_evidence_cannot_resolve_two_survey_initiators() {
    let mut al = cases::script(7103, 0).items[0].clone();
    al.subject = "Al".into();
    al.value = "Orchid".into();
    let mut bo = al.clone();
    bo.subject = "Bo".into();
    bo.predicate = "visits";
    bo.value = "Valley".into();
    let items = [al, bo];
    let cut = sources::read(&items, 30, &[]);
    let inv = Inventory::at(&items, &cut.current, 30);
    assert_eq!(inv.identify("Who employs Al?"), Some(0));
    assert_eq!(inv.identify("Where does Bo travel?"), Some(1));
    for text in [
        PANEL[0],
        "Where does the clinic team member who originated the survey travel?",
        "Which employer hired the person who started the survey for the clinic team?",
    ] {
        assert_eq!(inv.identify(text), None, "{text}");
        assert!(inv.question(text).is_none());
        assert!(inv.route(text, true).is_none());
    }
    // Two records about one person must still count as one identity.
    let mut same = items;
    same[1].subject = "Al".into();
    let cut = sources::read(&same, 30, &[]);
    let inv = Inventory::at(&same, &cut.current, 30);
    assert_eq!(inv.identify(PANEL[0]), Some(0));
    assert_eq!(
        inv.identify("Where does the clinic team member who originated the survey travel?"),
        Some(1)
    );
}
