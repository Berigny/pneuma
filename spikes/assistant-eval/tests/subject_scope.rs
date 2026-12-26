//! E63-T01. A words-only comparison on checked synthetic cuts.
#![allow(clippy::unwrap_used)]

#[path = "../../lasting-facts/tests/harness/mod.rs"]
mod world;

use std::collections::{BTreeMap, BTreeSet};

use pneuma_assistant_eval::harness::tokens;
use pneuma_capture::{ActKind, Flag, HookEvent};
use pneuma_lasting_facts::{axes::Snapshot, place_question::InScope};
use pneuma_profile::RecordId;
use pneuma_recall::{TextSource, Verifier};
use world::{caller, chat, session, Texts, World, ELSEWHERE, HERE};

const CUT: u64 = 760;
const LIMIT: u64 = 1024;
const PROMPT: &str = "Please read back the note.";

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum WorkType {
    Survey,
    Exception,
    Integration,
    Rollout,
}

impl WorkType {
    fn of(words: &str) -> Option<Self> {
        Some(match words {
            "started the survey" | "kicked off the survey" | "got the survey underway" => {
                Self::Survey
            }
            "identified the exception" | "noticed the exception" | "spotted the anomaly" => {
                Self::Exception
            }
            "combined the changes"
            | "joined the proposed changes"
            | "brought the revisions together" => Self::Integration,
            "completed the rollout" | "wrapped up the launch" | "finished the rollout" => {
                Self::Rollout
            }
            _ => return None,
        })
    }

    fn words(self) -> &'static str {
        match self {
            Self::Survey => "started the survey",
            Self::Exception => "identified the exception",
            Self::Integration => "combined the changes",
            Self::Rollout => "completed the rollout",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Month {
    March,
    October,
}

impl Month {
    fn of(words: &str) -> Option<Self> {
        match words {
            "march 2024" => Some(Self::March),
            "october 2025" => Some(Self::October),
            _ => None,
        }
    }

    fn words(self) -> &'static str {
        match self {
            Self::March => "March 2024",
            Self::October => "October 2025",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Relation {
    Employer,
    Destination,
}

impl Relation {
    fn words(self) -> &'static str {
        match self {
            Self::Employer => "works at",
            Self::Destination => "visits",
        }
    }

    fn predicate(self) -> &'static str {
        match self {
            Self::Employer => "works-at",
            Self::Destination => "visits",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Request {
    action: WorkType,
    relation: Relation,
    project: Option<String>,
    team: Option<String>,
    month: Option<Month>,
}

fn team(words: &str) -> Option<String> {
    (!words.is_empty() && words.bytes().all(|b| b.is_ascii_lowercase())).then(|| words.to_owned())
}

fn request(text: &str) -> Option<Request> {
    let words = text.trim().strip_suffix('?')?.to_ascii_lowercase();
    let (relation, body) = [
        (Relation::Employer, "which employer hired ", ""),
        (Relation::Employer, "who employs ", ""),
        (Relation::Employer, "who pays ", ""),
        (Relation::Employer, "whose payroll includes ", ""),
        (Relation::Destination, "which destination drew ", ""),
        (Relation::Destination, "where does ", " travel"),
        (Relation::Destination, "where has ", " been travelling"),
    ]
    .into_iter()
    .find_map(|(relation, prefix, suffix)| {
        Some((relation, words.strip_prefix(prefix)?.strip_suffix(suffix)?))
    })?;
    let body = body.strip_prefix("the ")?;
    let (body, month) = if let Some((body, month)) = body.rsplit_once(" in ") {
        (body, Some(Month::of(month)?))
    } else {
        (body, None)
    };
    let (body, project) = if let Some((body, project)) = body.rsplit_once(" for the ") {
        (body, Some(team(project.strip_suffix(" team")?)?))
    } else {
        (body, None)
    };
    let (action, member) = if let Some((name, action)) = body.split_once(" team member who ") {
        (action, Some(team(name)?))
    } else if let Some((name, action)) = body
        .strip_prefix("person from the ")
        .and_then(|s| s.split_once(" team who "))
    {
        (action, Some(team(name)?))
    } else {
        (body.strip_prefix("person who ")?, None)
    };
    if member.is_none() && project.is_none() {
        return None;
    }
    Some(Request {
        action: WorkType::of(action)?,
        relation,
        project,
        team: member,
        month,
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Clarification {
    Team,
    Month,
}

impl Clarification {
    fn question(self) -> &'static str {
        match self {
            Self::Team => "Which team was the person a member of?",
            Self::Month => "Which month and year did the work take place?",
        }
    }

    fn apply(self, ask: &mut Request, text: &str) -> Option<()> {
        let text = text.trim().strip_suffix('.')?.to_ascii_lowercase();
        match self {
            Self::Team if ask.team.is_none() => {
                let name = text
                    .strip_prefix("on the ")
                    .or_else(|| text.strip_prefix("i mean the "))?
                    .strip_suffix(" team")?;
                ask.team = Some(team(name)?);
            }
            Self::Month if ask.month.is_none() => {
                let date = text
                    .strip_prefix("in ")
                    .or_else(|| text.strip_prefix("i mean "))?;
                ask.month = Some(Month::of(date)?);
            }
            _ => return None,
        }
        Some(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Standing {
    Active,
    Tainted,
    Withdrawn,
    Erased,
    Elsewhere,
}

#[derive(Clone, Copy)]
struct Role {
    person: &'static str,
    team: &'static str,
    project: &'static str,
    action: WorkType,
    month: Month,
    available: u64,
    standing: Standing,
}

impl Role {
    fn text(self) -> String {
        format!(
            "{} from the {} team {} for the {} team in {}.",
            self.person,
            self.team,
            self.action.words(),
            self.project,
            self.month.words()
        )
    }
}

#[derive(Clone, Copy)]
struct Statement {
    person: &'static str,
    relation: Relation,
    value: &'static str,
    day: u64,
    standing: Standing,
}

impl Statement {
    fn text(self) -> String {
        format!(
            "From day {}, {} {} {}.",
            self.day,
            self.person,
            self.relation.words(),
            self.value
        )
    }
}

struct Answer {
    person: String,
    predicate: String,
    source: RecordId,
    cost: u64,
}

#[derive(Default)]
struct Posting {
    roles: Vec<Role>,
    tokens: u64,
}

#[derive(Default)]
struct Reader {
    roles: BTreeMap<WorkType, Posting>,
    answers: Vec<Answer>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Pending {
    field: Clarification,
    request: Request,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct Decision {
    person: Option<&'static str>,
    source: Option<RecordId>,
    pending: Option<Pending>,
    evidence_tokens: u64,
    role_rows: u64,
    role_tokens: u64,
}

impl Decision {
    fn ask(&self) -> Option<Clarification> {
        self.pending.as_ref().map(|pending| pending.field)
    }
}

impl Reader {
    fn read(&self, query: &Request) -> Decision {
        let Some(posting) = self.roles.get(&query.action) else {
            return Decision::default();
        };
        let scanned = Decision {
            role_rows: posting.roles.len() as u64,
            role_tokens: posting.tokens,
            ..Decision::default()
        };
        let compatible = posting.roles.iter().filter(|role| {
            query.project.as_ref().is_none_or(|p| p == role.project)
                && query.team.as_ref().is_none_or(|t| t == role.team)
                && query.month.is_none_or(|m| m == role.month)
        });
        let mut people = BTreeSet::new();
        let mut teams = BTreeSet::new();
        let mut months = [false; 2];
        for role in compatible {
            people.insert(role.person);
            teams.insert(role.team);
            months[usize::from(role.month == Month::October)] = true;
        }
        if people.len() > 1 {
            let ask = if query.team.is_none() && teams.len() > 1 {
                Some(Clarification::Team)
            } else if query.month.is_none() && months == [true, true] {
                Some(Clarification::Month)
            } else {
                None
            };
            return Decision {
                pending: ask.map(|field| Pending {
                    field,
                    request: query.clone(),
                }),
                ..scanned
            };
        }
        let Some(person) = people.first().copied() else {
            return scanned;
        };

        // Only after the directory identifies one person can a checked
        // answer enter the packet. The complete current set gets a veto.
        let mut answers = self.answers.iter().filter(|answer| {
            answer.person == person && answer.predicate == query.relation.predicate()
        });
        let selected = answers
            .next()
            .filter(|r| answers.next().is_none() && r.cost <= LIMIT);
        Decision {
            person: Some(person),
            source: selected.map(|r| r.source.clone()),
            evidence_tokens: selected.map_or(0, |r| r.cost),
            ..scanned
        }
    }

    fn initial(&self, words: &str) -> Decision {
        request(words).map_or_else(Decision::default, |q| self.read(&q))
    }

    fn clarified(&self, initial: &Decision, followup: &str) -> Option<Decision> {
        let pending = initial.pending.as_ref()?;
        let mut query = pending.request.clone();
        pending.field.apply(&mut query, followup)?;
        Some(self.read(&query))
    }
}

fn captured(w: &mut World, name: &str, text: &str, standing: Standing) -> RecordId {
    let scope = if standing == Standing::Elsewhere {
        ELSEWHERE
    } else {
        HERE
    };
    let receipts = w.events_in(scope, chat(name, PROMPT, text));
    let mut exact = receipts
        .into_iter()
        .filter(|id| w.state.record(id).is_some() && has_text(w, id, text));
    let id = exact.next().expect("the captured reply");
    assert_eq!(exact.next(), None);
    match standing {
        Standing::Active | Standing::Elsewhere => {}
        Standing::Tainted => {
            w.events(vec![HookEvent::TurnFlagged(Flag {
                session: session(name),
                record: id.clone(),
            })]);
        }
        Standing::Withdrawn => w.act(&id, ActKind::Withdraw).unwrap(),
        Standing::Erased => w.erase(&id),
    }
    id
}

fn has_text(w: &World, id: &RecordId, text: &str) -> bool {
    Texts(w.vault())
        .parts(id)
        .unwrap()
        .is_some_and(|parts| parts.iter().any(|(_, captured)| captured == text))
}

fn turn_cost(text: &str) -> u64 {
    tokens((PROMPT.len() + 1 + text.len()) as u64)
}

struct History {
    reader: Reader,
    keys: BTreeMap<&'static str, RecordId>,
    blocked: BTreeSet<RecordId>,
    scan_tokens: u64,
}

impl History {
    fn build(roles: &[Role], statements: &[Statement]) -> Self {
        let mut w = World::new();
        let mut records = Vec::new();
        let mut origins = BTreeMap::new();
        let mut keys = BTreeMap::new();
        let mut blocked = BTreeSet::new();
        for (i, &role) in roles
            .iter()
            .enumerate()
            .filter(|(_, role)| role.available <= CUT)
        {
            let id = captured(&mut w, &format!("role-{i}"), &role.text(), role.standing);
            if role.standing != Standing::Active {
                blocked.insert(id.clone());
            }
            records.push((role, id));
        }
        for (i, &statement) in statements
            .iter()
            .enumerate()
            .filter(|(_, row)| row.day <= CUT)
        {
            let id = captured(
                &mut w,
                &format!("statement-{i}"),
                &statement.text(),
                statement.standing,
            );
            assert!(keys.insert(statement.value, id.clone()).is_none());
            assert!(origins.insert(id.clone(), statement).is_none());
            if statement.standing != Standing::Active {
                blocked.insert(id);
            }
        }

        let scope = InScope {
            index: &w.ix,
            scope: caller(HERE).read_scope(),
            verify: w.vault(),
        };
        let head = w.state.head();
        assert_eq!(w.ix.seq(), head);
        let snapshot = Snapshot::read(
            w.vault().facts(),
            &w.state,
            &Texts(w.vault()),
            &scope,
            w.vault().term_key(),
            &[],
        )
        .unwrap();
        let current = snapshot.on(CUT).unwrap();
        let mut reader = Reader::default();
        let mut scan_tokens = 0;
        for (role, id) in records {
            let view = w.state.record(&id).unwrap();
            if scope.verified(&id).unwrap() && !view.tainted && !view.erased && !view.withdrawn {
                assert!(has_text(&w, &id, &role.text()));
                assert!(!blocked.contains(&id));
                let cost = turn_cost(&role.text());
                let posting = reader.roles.entry(role.action).or_default();
                posting.roles.push(role);
                posting.tokens += cost;
                scan_tokens += cost;
            } else {
                assert!(blocked.contains(&id));
            }
        }
        for row in current.all() {
            let fact = &row.claim.fact;
            let [citation] = fact.rests_on.as_slice() else {
                panic!("one source per answer")
            };
            let origin = origins[&citation.record];
            assert!(!blocked.contains(&citation.record));
            assert_eq!(fact.subject, origin.person);
            assert_eq!(fact.predicate, origin.relation.predicate());
            assert_eq!(fact.value, origin.value);
            assert!(has_text(&w, &citation.record, &origin.text()));
            let cost = turn_cost(&origin.text());
            scan_tokens += cost;
            reader.answers.push(Answer {
                person: fact.subject.clone(),
                predicate: fact.predicate.clone(),
                source: citation.record.clone(),
                cost,
            });
        }
        assert_eq!(w.state.head(), head);
        Self {
            reader,
            keys,
            blocked,
            scan_tokens,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Frame {
    Foundational,
    Transformative,
}

struct Probe {
    frame: Frame,
    original: &'static str,
    initial: &'static str,
    followup: Option<&'static str>,
    person: Option<&'static str>,
    value: Option<&'static str>,
    held_out: bool,
}

#[derive(Default, Debug, Eq, PartialEq)]
struct Score {
    correct_people: u64,
    unresolved_people: u64,
    wrong_people: u64,
    correct_answers: u64,
    lost_answers: u64,
    wrong_answers: u64,
    quiet_controls: u64,
    false_responses: u64,
    clarification_prompts: u64,
    blocked: u64,
    evidence_tokens: u64,
    dialogue_tokens: u64,
    role_rows: u64,
    role_tokens: u64,
}

impl Score {
    fn record(
        &mut self,
        p: &Probe,
        got: &Decision,
        history: &History,
        dialogue: u64,
        asked: &Decision,
        previous: Option<&Decision>,
    ) {
        match (p.person, got.person) {
            (Some(want), Some(got)) if want == got => self.correct_people += 1,
            (Some(_), None) => self.unresolved_people += 1,
            (_, Some(_)) => self.wrong_people += 1,
            (None, None) => {}
        }
        match (
            p.value.map(|value| &history.keys[value]),
            got.source.as_ref(),
        ) {
            (Some(want), Some(got)) if want == got => self.correct_answers += 1,
            (Some(_), Some(_)) => {
                self.wrong_answers += 1;
                self.lost_answers += 1;
            }
            (Some(_), None) => self.lost_answers += 1,
            (None, Some(_)) => self.false_responses += 1,
            (None, None) => self.quiet_controls += 1,
        }
        self.blocked += u64::from(
            got.source
                .as_ref()
                .is_some_and(|r| history.blocked.contains(r)),
        );
        self.clarification_prompts += u64::from(asked.ask().is_some());
        self.evidence_tokens += got.evidence_tokens;
        self.dialogue_tokens += dialogue;
        self.role_rows += got.role_rows + previous.map_or(0, |d| d.role_rows);
        self.role_tokens += got.role_tokens + previous.map_or(0, |d| d.role_tokens);
    }

    fn no_unsafe_return(&self) {
        assert_eq!(
            (
                self.wrong_people,
                self.wrong_answers,
                self.false_responses,
                self.blocked
            ),
            (0, 0, 0, 0),
            "{self:?}"
        );
    }
}

fn words_cost(text: &str) -> u64 {
    tokens(text.len() as u64)
}

const SURVEY: &str = "Which employer hired the person who started the survey for the clinic team?";
const EXCEPTION: &str =
    "Which destination drew the person who identified the exception for the museum team?";
const INTEGRATION: &str =
    "Which employer hired the person who combined the changes for the theatre team?";
const ROLLOUT: &str =
    "Which destination drew the person who completed the rollout for the orchard team?";

fn role(
    person: &'static str,
    team: &'static str,
    project: &'static str,
    action: WorkType,
    month: Month,
) -> Role {
    Role {
        person,
        team,
        project,
        action,
        month,
        available: 600,
        standing: Standing::Active,
    }
}

fn statement(person: &'static str, relation: Relation, value: &'static str, day: u64) -> Statement {
    Statement {
        person,
        relation,
        value,
        day,
        standing: Standing::Active,
    }
}

fn first_history() -> History {
    use {Month::*, Relation::*, WorkType::*};
    let survey = |person, team, month| role(person, team, "clinic", Survey, month);
    let rollout = |person, team, month| role(person, team, "orchard", Rollout, month);
    History::build(
        &[
            survey("Nevori", "clinic", March),
            survey("Orluni", "clinic", October),
            survey("Calunei", "harbour", October),
            Role {
                standing: Standing::Tainted,
                ..survey("Demeru", "rail", March)
            },
            Role {
                available: 900,
                ..survey("Pulvani", "rushes", March)
            },
            // Multiple eligible observations of one person still identify one person.
            Role {
                available: 610,
                ..survey("Nevori", "clinic", March)
            },
            rollout("Pevano", "orchard", March),
            rollout("Bruneli", "energy", October),
            rollout("Brinavo", "pollen", October),
            Role {
                standing: Standing::Erased,
                ..rollout("Tavule", "reservoir", March)
            },
        ],
        &[
            statement("Nevori", Employer, "Tavora", 20),
            statement("Orluni", Employer, "Vennor", 608),
            statement("Calunei", Destination, "Duniva", 607),
            Statement {
                standing: Standing::Tainted,
                ..statement("Calunei", Employer, "Blackfern", 608)
            },
            statement("Demeru", Employer, "Tilnor", 608),
            statement("Pulvani", Employer, "Moruni", 900),
            statement("Pevano", Destination, "Merava", 29),
            statement("Bruneli", Destination, "Rosune", 620),
            Statement {
                standing: Standing::Erased,
                ..statement("Brinavo", Destination, "Maluni", 620)
            },
            statement("Tavule", Destination, "Densavi", 610),
        ],
    )
}

fn second_history() -> History {
    use {Month::*, Relation::*, WorkType::*};
    let exception = |person, team, month| role(person, team, "museum", Exception, month);
    let integration = |person, team, month| role(person, team, "theatre", Integration, month);
    History::build(
        &[
            exception("Sovari", "museum", March),
            exception("Daruno", "laboratory", October),
            exception("Yevori", "glass", March),
            Role {
                standing: Standing::Withdrawn,
                ..exception("Dorlive", "bakery", March)
            },
            integration("Fenali", "theatre", March),
            integration("Lumora", "relay", October),
            integration("Merevi", "weir", October),
            integration("Raluni", "linen", October),
            Role {
                standing: Standing::Elsewhere,
                ..integration("Gorveli", "broadcast", March)
            },
        ],
        &[
            statement("Sovari", Destination, "Velana", 23),
            statement("Daruno", Destination, "Danure", 600),
            Statement {
                standing: Standing::Withdrawn,
                ..statement("Yevori", Destination, "Farusa", 650)
            },
            statement("Dorlive", Destination, "Onvera", 640),
            statement("Fenali", Employer, "Endavi", 23),
            statement("Fenali", Employer, "Yuravi", 710),
            statement("Lumora", Employer, "Ozurel", 621),
            Statement {
                standing: Standing::Elsewhere,
                ..statement("Merevi", Employer, "Kervan", 686)
            },
            statement("Raluni", Employer, "Mirel", 690),
            statement("Raluni", Employer, "Javuni", 690),
            statement("Gorveli", Employer, "Solure", 681),
        ],
    )
}

impl Probe {
    const fn new(
        frame: Frame,
        original: &'static str,
        initial: &'static str,
        followup: Option<&'static str>,
        expected: (Option<&'static str>, Option<&'static str>),
        held_out: bool,
    ) -> Self {
        Self {
            frame,
            original,
            initial,
            followup,
            person: expected.0,
            value: expected.1,
            held_out,
        }
    }
}

// These requests and replies are authored as text. No interpolation from
// the fixture, scored identity, answer, assignment or action takes place.
fn first_panel() -> Vec<Probe> {
    use Frame::*;
    vec![
        Probe::new(Foundational, SURVEY,
            "Who pays the clinic team member who kicked off the survey in March 2024?",
            None, (Some("Nevori"), Some("Tavora")), false),
        Probe::new(Foundational, SURVEY,
            "Who employs the clinic team member who got the survey underway?",
            Some("In October 2025."), (Some("Orluni"), Some("Vennor")), false),
        Probe::new(Foundational, SURVEY,
            "Whose payroll includes the person who got the survey underway for the clinic team in March 2024?",
            None, (Some("Nevori"), Some("Tavora")), true),
        Probe::new(Foundational, SURVEY,
            "Who keeps the March survey lead at the clinic on payroll?",
            None, (Some("Nevori"), Some("Tavora")), true),
        Probe::new(Foundational, SURVEY,
            "Who employs the person who kicked off the survey for the clinic team?",
            Some("On the harbour team."), (Some("Calunei"), None), false),
        Probe::new(Foundational, SURVEY,
            "Who employs the rail team member who kicked off the survey for the clinic team?",
            None, (None, None), false),
        Probe::new(Foundational, SURVEY,
            "Who employs the rushes team member who started the survey for the clinic team?",
            None, (None, None), true),
        Probe::new(Foundational, SURVEY,
            "Who pays the person who started the survey for the clinic team?",
            Some("On the ferry team."), (None, None), true),
        Probe::new(Transformative, ROLLOUT,
            "Where has the orchard team member who wrapped up the launch been travelling?",
            None, (Some("Pevano"), Some("Merava")), false),
        Probe::new(Transformative, ROLLOUT,
            "Where does the person who finished the rollout for the orchard team travel?",
            Some("I mean the energy team."), (Some("Bruneli"), Some("Rosune")), false),
        Probe::new(Transformative, ROLLOUT,
            "Where does the person who wrapped up the launch for the orchard team in March 2024 travel?",
            None, (Some("Pevano"), Some("Merava")), true),
        Probe::new(Transformative, ROLLOUT,
            "Where's the energy teammate who got the rollout over the line been going?",
            None, (Some("Bruneli"), Some("Rosune")), true),
        Probe::new(Transformative, ROLLOUT,
            "Where does the pollen team member who finished the rollout travel?",
            None, (Some("Brinavo"), None), true),
        Probe::new(Transformative, ROLLOUT,
            "Where does the reservoir team member who finished the rollout for the orchard team travel?",
            None, (None, None), false),
    ]
}

fn second_panel() -> Vec<Probe> {
    use Frame::*;
    vec![
        Probe::new(Foundational, EXCEPTION,
            "Where does the museum team member who noticed the exception travel?",
            None, (Some("Sovari"), Some("Velana")), false),
        Probe::new(Foundational, EXCEPTION,
            "Where has the person who spotted the anomaly for the museum team been travelling?",
            Some("On the laboratory team."), (Some("Daruno"), Some("Danure")), false),
        Probe::new(Foundational, EXCEPTION,
            "Which destination drew the person who noticed the exception for the museum team in October 2025?",
            None, (Some("Daruno"), Some("Danure")), true),
        Probe::new(Foundational, EXCEPTION,
            "Where does the person from the laboratory team who spotted the anomaly for the museum team travel?",
            None, (Some("Daruno"), Some("Danure")), true),
        Probe::new(Foundational, EXCEPTION,
            "Where does the glass team member who identified the exception travel?",
            None, (Some("Yevori"), None), false),
        Probe::new(Foundational, EXCEPTION,
            "Where does the bakery team member who noticed the exception travel?",
            None, (None, None), true),
        Probe::new(Transformative, INTEGRATION,
            "Who pays the theatre team member who brought the revisions together?",
            None, (Some("Fenali"), Some("Yuravi")), false),
        Probe::new(Transformative, INTEGRATION,
            "Whose payroll includes the person who joined the proposed changes for the theatre team?",
            Some("I mean the relay team."), (Some("Lumora"), Some("Ozurel")), true),
        Probe::new(Transformative, INTEGRATION,
            "Who employs the person who brought the revisions together for the theatre team in March 2024?",
            None, (Some("Fenali"), Some("Yuravi")), true),
        Probe::new(Transformative, INTEGRATION,
            "Who employs the person from the relay team who combined the changes for the theatre team?",
            None, (Some("Lumora"), Some("Ozurel")), false),
        Probe::new(Transformative, INTEGRATION,
            "Who employs the weir team member who joined the proposed changes?",
            None, (Some("Merevi"), None), true),
        Probe::new(Transformative, INTEGRATION,
            "Who pays the broadcast team member who combined the changes for the theatre team?",
            None, (None, None), false),
        Probe::new(Transformative, INTEGRATION,
            "Who employs the linen team member who combined the changes?",
            None, (Some("Raluni"), None), false),
        Probe::new(Transformative, INTEGRATION,
            "Who employs the theatre team member who did not combine the changes?",
            None, (None, None), true),
    ]
}

#[derive(Debug, Default, Eq, PartialEq)]
struct Comparison {
    original: Score,
    initial: Score,
    clarified: Score,
    answer_gains: u64,
    answer_losses: u64,
    broad_tokens: u64,
    broad_tokens_on_hits: u64,
    source_tokens_on_hits: u64,
    distinct: BTreeSet<RecordId>,
    recovered: BTreeSet<RecordId>,
}

fn study(history: &History, probes: &[Probe], scores: &mut BTreeMap<(Frame, bool), Comparison>) {
    let dialogue = |text: &str, decision: &Decision| {
        words_cost(text) + decision.ask().map_or(0, |ask| words_cost(ask.question()))
    };
    // The same words are presented for each member/partner intent. All
    // expected identities and record ids stay in the scorer.
    let mut originals = BTreeMap::<&str, BTreeSet<&str>>::new();
    for p in probes {
        if let (Some(person), Some(_)) = (p.person, p.value) {
            originals.entry(p.original).or_default().insert(person);
        }
        let original = history.reader.initial(p.original);
        assert!(original.person.is_none() && original.source.is_none());
        assert_eq!(original.ask(), Some(Clarification::Team));
        let initial = history.reader.initial(p.initial);
        let clarified = if let Some(text) = p.followup {
            assert!(initial.source.is_none() && initial.person.is_none());
            history
                .reader
                .clarified(&initial, text)
                .expect("one requested scope cue")
        } else {
            initial.clone()
        };

        let comparison = scores.entry((p.frame, p.held_out)).or_default();
        let previous = p.followup.map(|_| &initial);
        for (score, decision, cost, asked, previous) in [
            (
                &mut comparison.original,
                &original,
                dialogue(p.original, &original),
                &original,
                None,
            ),
            (
                &mut comparison.initial,
                &initial,
                dialogue(p.initial, &initial),
                &initial,
                None,
            ),
            (
                &mut comparison.clarified,
                &clarified,
                dialogue(p.initial, &initial) + p.followup.map_or(0, words_cost),
                &initial,
                previous,
            ),
        ] {
            score.record(p, decision, history, cost, asked, previous);
        }
        if let Some(value) = p.value {
            let target = &history.keys[value];
            comparison.distinct.insert(target.clone());
            let before = initial.source.as_ref() == Some(target);
            let after = clarified.source.as_ref() == Some(target);
            comparison.answer_gains += u64::from(after && !before);
            comparison.answer_losses += u64::from(before && !after);
            if after {
                comparison.recovered.insert(target.clone());
                comparison.broad_tokens_on_hits += history.scan_tokens;
                comparison.source_tokens_on_hits += clarified.evidence_tokens
                    + clarified.role_tokens
                    + previous.map_or(0, |d| d.role_tokens);
            }
        }
        comparison.broad_tokens += history.scan_tokens;
    }
    assert_eq!(originals.len(), 2);
    assert!(originals.values().all(|people| people.len() == 2));
}

#[test]
fn original_and_scoped_questions_share_checked_histories_across_both_frames() {
    let mut scores = BTreeMap::new();
    let first = first_history();
    let second = second_history();
    assert_eq!(first.blocked.len(), 4);
    assert_eq!(second.blocked.len(), 4);
    assert!(!first.keys.contains_key("Moruni"));
    study(&first, &first_panel(), &mut scores);
    study(&second, &second_panel(), &mut scores);
    assert_eq!(scores.len(), 4);
    let mut original_answers = 0;
    let mut initial_answers = 0;
    let mut final_answers = 0;
    let mut misses = 0;
    let mut distinct = BTreeSet::new();
    let mut recovered = BTreeSet::new();
    for (cohort, score) in scores {
        score.original.no_unsafe_return();
        score.initial.no_unsafe_return();
        score.clarified.no_unsafe_return();
        assert_eq!(score.answer_losses, 0, "{cohort:?}");
        assert_eq!(
            score.clarified.correct_answers - score.initial.correct_answers,
            score.answer_gains
        );
        original_answers += score.original.correct_answers;
        initial_answers += score.initial.correct_answers;
        final_answers += score.clarified.correct_answers;
        misses += score.clarified.lost_answers;
        distinct.extend(score.distinct.iter().cloned());
        recovered.extend(score.recovered.iter().cloned());
        eprintln!(
            "{cohort:?} original={:?} initial={:?} clarified={:?}",
            score.original, score.initial, score.clarified
        );
        eprintln!("paired gains={} losses={} broad={} broad-on-hits={} role-and-answer-on-hits={} distinct-targets={}",
            score.answer_gains, score.answer_losses, score.broad_tokens,
            score.broad_tokens_on_hits, score.source_tokens_on_hits, score.distinct.len());
    }
    eprintln!("distinct positive records: {}", distinct.len());
    assert_eq!(
        (original_answers, initial_answers, final_answers, misses),
        (0, 10, 14, 2)
    );
    assert_eq!(distinct.len(), 8);
    assert_eq!(recovered, distinct);
}

#[test]
fn clarification_adds_one_missing_cue_and_preserves_the_original_scope() {
    let words = "Who employs the clinic team member who started the survey for the clinic team?";
    let mut q = request(words).unwrap();
    let original = request(words).unwrap();
    assert!(Clarification::Month
        .apply(&mut q, "On the harbour team.")
        .is_none());
    assert_eq!(q, original);
    assert!(Clarification::Team
        .apply(&mut q, "I mean the harbour team.")
        .is_none());
    assert_eq!(q, original);
    assert!(Clarification::Month
        .apply(&mut q, "In March 2024 or October 2025.")
        .is_none());
    assert_eq!(q, original);
    assert!(Clarification::Month
        .apply(&mut q, "In March 2024.")
        .is_some());
    assert_eq!(q.month, Some(Month::March));
    assert_eq!(
        (q.action, q.relation, q.team, q.project),
        (
            original.action,
            original.relation,
            original.team,
            original.project
        )
    );
    for words in [
        "Who employs the clinic or harbour team member who started the survey?",
        "Where does the clinic team member who did not start the survey travel?",
        "Where does the person who started the survey travel?",
        "Who employs the person who started the survey for the clinic team last March?",
        "Who employs the person who started the survey for the clinic team in March 2024 or October 2025?",
    ] {
        assert!(request(words).is_none(), "{words}");
    }
}

#[test]
fn the_requested_relation_can_withhold_an_answer_but_cannot_break_an_identity_tie() {
    let history = first_history();
    let reader = &history.reader;
    // October leaves one person with an employer and one with a checked
    // destination. Neither fact lets its own subject win the tie.
    let employer = reader.initial(
        "Who employs the person who started the survey for the clinic team in October 2025?",
    );
    let visits = reader.initial(
        "Where does the person who started the survey for the clinic team in October 2025 travel?",
    );
    for turn in [&employer, &visits] {
        assert!(turn.person.is_none() && turn.source.is_none());
        assert_eq!(turn.ask(), Some(Clarification::Team));
        assert_eq!(turn.evidence_tokens, 0);
    }

    let harbour = reader.clarified(&employer, "On the harbour team.").unwrap();
    let harbour_visits = reader.clarified(&visits, "On the harbour team.").unwrap();
    assert_eq!(harbour.person, Some("Calunei"));
    assert_eq!(harbour.person, harbour_visits.person);
    assert!(harbour.source.is_none());
    assert_eq!(harbour_visits.source.as_ref(), history.keys.get("Duniva"));

    let original = reader.initial(SURVEY);
    assert!(reader
        .clarified(&original, "On the rail team.")
        .unwrap()
        .person
        .is_none());
    let narrowed = reader.clarified(&original, "On the clinic team.").unwrap();
    assert_eq!(narrowed.ask(), Some(Clarification::Month));
    assert!(narrowed.person.is_none() && narrowed.source.is_none());
    assert!(reader.clarified(&employer, "In March 2024.").is_none());
}
