//! E64-T02. Identity and answer evidence occupy different inputs.
#![allow(clippy::unwrap_used)]

#[path = "../../lasting-facts/tests/harness/mod.rs"]
mod world;

use std::collections::{BTreeMap, BTreeSet};

use pneuma_assistant_eval::harness::tokens;
use pneuma_capture::{ActKind, Flag, HookEvent};
use pneuma_grade::Grade;
use pneuma_match::Form;
use pneuma_profile::{FactLog, Kind, RecordId};
use pneuma_recall::TextSource;
use pneuma_state::Counted;
use pneuma_vault::HitCheck;
use world::{asked, caller, session, turn, Texts, World, ELSEWHERE, HERE};

const PROMPT: &str = "Please read back the note.";

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Month {
    March,
    October,
}

impl Month {
    fn parse(text: &str) -> Option<Self> {
        match text {
            "march 2025" => Some(Self::March),
            "october 2025" => Some(Self::October),
            _ => None,
        }
    }

    fn words(self) -> &'static str {
        match self {
            Self::March => "March 2025",
            Self::October => "October 2025",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Frame {
    Foundational,
    Transformative,
}

impl Frame {
    fn from_question(words: &str) -> Option<Self> {
        match words {
            "the survey lead" | "who led the survey" => Some(Self::Foundational),
            "the person who completed the rollout" | "who finished the rollout" => {
                Some(Self::Transformative)
            }
            _ => None,
        }
    }

    fn from_duty(words: &str) -> Option<(Self, &str)> {
        if let Some(body) = words.strip_prefix("the survey was led by ") {
            Some((Self::Foundational, body))
        } else {
            Some((
                Self::Transformative,
                words.strip_prefix("the rollout was completed by ")?,
            ))
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Relation {
    Employer,
    Destination,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct SubjectRequest {
    name: String,
    frame: Frame,
    team: Option<String>,
    desk: Option<String>,
    month: Option<Month>,
}

#[derive(Clone, Debug)]
struct Request {
    subject: SubjectRequest,
    relation: Relation,
}

fn label(word: &str) -> Option<&str> {
    (!word.is_empty() && word.bytes().all(|b| b.is_ascii_lowercase())).then_some(word)
}

fn full_name(name: &str) -> Option<&str> {
    let (first, last) = name.split_once(' ')?;
    label(first)?;
    label(last)?;
    Some(name)
}

fn request(text: &str) -> Option<Request> {
    let words = text.trim().strip_suffix('?')?.to_ascii_lowercase();
    let (relation, body) = [
        (Relation::Employer, "who employs ", ""),
        (Relation::Employer, "which company pays ", ""),
        (Relation::Destination, "where does ", " travel"),
        (Relation::Destination, "which destination does ", " visit"),
    ]
    .into_iter()
    .find_map(|(relation, lead, tail)| {
        Some((relation, words.strip_prefix(lead)?.strip_suffix(tail)?))
    })?;
    let (name, body) = body.split_once(", ")?;
    let (body, month) = match body.rsplit_once(" in ") {
        Some((rest, month)) => (rest, Some(Month::parse(month)?)),
        None => (body, None),
    };
    let (body, desk) = match body.rsplit_once(" at the ") {
        Some((rest, desk)) => (rest, Some(label(desk.strip_suffix(" desk")?)?.to_owned())),
        None => (body, None),
    };
    let (role, team) = match body.rsplit_once(" on the ") {
        Some((rest, team)) => (rest, Some(label(team.strip_suffix(" team")?)?.to_owned())),
        None => (body, None),
    };
    Some(Request {
        subject: SubjectRequest {
            name: full_name(name)?.to_owned(),
            frame: Frame::from_question(role)?,
            team,
            desk,
            month,
        },
        relation,
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Cue {
    Desk,
    Team,
    Month,
}

impl Cue {
    fn question(self) -> &'static str {
        match self {
            Self::Desk => "Which desk was the work associated with?",
            Self::Team => "Which team was the person on?",
            Self::Month => "Which month and year was the work done?",
        }
    }

    fn apply(self, subject: &mut SubjectRequest, text: &str) -> Option<()> {
        let word = text.trim().strip_suffix('.')?.to_ascii_lowercase();
        match self {
            Self::Desk if subject.desk.is_none() => {
                subject.desk =
                    Some(label(word.strip_prefix("at the ")?.strip_suffix(" desk")?)?.to_owned());
            }
            Self::Team if subject.team.is_none() => {
                subject.team =
                    Some(label(word.strip_prefix("on the ")?.strip_suffix(" team")?)?.to_owned());
            }
            Self::Month if subject.month.is_none() => {
                subject.month = Some(Month::parse(word.strip_prefix("in ")?)?);
            }
            _ => return None,
        }
        Some(())
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Introduction {
    name: String,
    workshop: String,
}

fn intro(text: &str) -> Option<Introduction> {
    let (name, place) = text
        .strip_prefix("the roster first met ")?
        .split_once(" at the ")?;
    Some(Introduction {
        name: full_name(name)?.to_owned(),
        workshop: label(place.strip_suffix(" workshop")?)?.to_owned(),
    })
}

fn person_at_workshop(text: &str) -> Option<Introduction> {
    let (name, place) = text.split_once(" from the opening entry for the ")?;
    Some(Introduction {
        name: full_name(name)?.to_owned(),
        workshop: label(place.strip_suffix(" workshop")?)?.to_owned(),
    })
}

struct Duty {
    introducer: Introduction,
    frame: Frame,
    team: String,
    desk: String,
    month: Month,
}

fn duty(text: &str) -> Option<Duty> {
    let (frame, body) = Frame::from_duty(text)?;
    let (member, tail) = body.split_once(" on the ")?;
    let (team, tail) = tail.split_once(" team at the ")?;
    let (desk, month) = tail.split_once(" desk in ")?;
    Some(Duty {
        introducer: person_at_workshop(member)?,
        frame,
        team: label(team)?.to_owned(),
        desk: label(desk)?.to_owned(),
        month: Month::parse(month)?,
    })
}

fn answer(text: &str) -> Option<(Introduction, Relation)> {
    let (relation, rest) = if let Some(rest) = text.strip_prefix("the recorded employer of ") {
        (Relation::Employer, rest)
    } else {
        (
            Relation::Destination,
            text.strip_prefix("the recorded destination for ")?,
        )
    };
    let (member, value) = rest.split_once(" is ")?;
    label(value)?;
    Some((person_at_workshop(member)?, relation))
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct Cost {
    identity_notes: u64,
    identity_tokens: u64,
    answer_notes: u64,
    answer_tokens: u64,
    evidence_tokens: u64,
}

impl Cost {
    fn add(&mut self, other: &Self) {
        self.identity_notes += other.identity_notes;
        self.identity_tokens += other.identity_tokens;
        self.answer_notes += other.answer_notes;
        self.answer_tokens += other.answer_tokens;
        self.evidence_tokens += other.evidence_tokens;
    }
}

struct Source<T> {
    record: RecordId,
    value: T,
    tokens: u64,
}

struct BoundDuty {
    note: Duty,
    root: Option<RecordId>,
}

#[derive(Default)]
struct Directory {
    origins: BTreeMap<String, Vec<Source<()>>>,
    duties: BTreeMap<String, Vec<Source<BoundDuty>>>,
}

impl Directory {
    fn locate(&self, q: &SubjectRequest, current: Month, cost: &mut Cost) -> Location {
        if q.month.is_some_and(|month| month > current) {
            return Location::Unknown;
        }
        let Some(duties) = self.duties.get(&q.name) else {
            return Location::Unknown;
        };
        let mut origins = BTreeSet::new();
        for source in self.origins.get(&q.name).into_iter().flatten() {
            cost.identity_notes += 1;
            cost.identity_tokens += source.tokens;
            origins.insert(&source.record);
        }
        let mut assigned = BTreeMap::new();
        let mut observed_months = BTreeSet::new();
        let mut matching_months = BTreeSet::new();
        let mut matches = BTreeSet::new();
        let mut teams = BTreeSet::new();
        let mut desks = BTreeSet::new();
        let mut unbound = false;
        for source in duties {
            cost.identity_notes += 1;
            cost.identity_tokens += source.tokens;
            let d = &source.value.note;
            if d.frame != q.frame
                || d.month > current
                || q.month.is_some_and(|month| month != d.month)
            {
                continue;
            }
            observed_months.insert(d.month);
            let root = source.value.root.as_ref();
            if let Some(root) = root {
                let context = (&d.team, &d.desk);
                if assigned
                    .insert((root, d.month), context)
                    .is_some_and(|seen| seen != context)
                {
                    return Location::Unknown;
                }
            }
            if q.team.as_ref().is_some_and(|team| *team != d.team)
                || q.desk.as_ref().is_some_and(|desk| *desk != d.desk)
            {
                continue;
            }
            if let Some(root) = root {
                matches.insert(root);
                teams.insert(&d.team);
                desks.insert(&d.desk);
                matching_months.insert(d.month);
            } else {
                unbound = true;
            }
        }
        // Missing or unbound duty evidence leaves the context open.
        // A surviving introduction without a checked duty still counts against uniqueness.
        let missing = origins.iter().any(|root| {
            observed_months
                .iter()
                .any(|&month| !assigned.contains_key(&(*root, month)))
        });
        if missing || unbound {
            return Location::Unknown;
        }
        if matches.len() == 1 {
            return Location::Unique((*matches.first().unwrap()).clone());
        }
        if matches.len() > 1 {
            if q.team.is_none() && teams.len() > 1 {
                return Location::Ask(Cue::Team);
            }
            if q.desk.is_none() && desks.len() > 1 {
                return Location::Ask(Cue::Desk);
            }
            if q.month.is_none() && matching_months.len() > 1 {
                return Location::Ask(Cue::Month);
            }
        }
        Location::Unknown
    }
}

enum Location {
    Unknown,
    Unique(RecordId),
    Ask(Cue),
}

struct Pending {
    request: Request,
    cue: Cue,
}

#[derive(Default)]
struct Decision {
    person: Option<RecordId>,
    source: Option<RecordId>,
    pending: Option<Pending>,
    cost: Cost,
}

struct Cut {
    month: Month,
    directory: Directory,
    answers: BTreeMap<RecordId, Vec<Source<Relation>>>,
    hit_checks: u64,
    checked_rows: u64,
    checked_tokens: u64,
}

fn cost(text: &str) -> u64 {
    tokens((PROMPT.len() + 1 + text.len()) as u64)
}

impl Cut {
    fn read(w: &World, month: Month) -> Self {
        let vault = w.vault();
        let scope = caller(HERE).read_scope();
        assert_eq!(w.state.head(), w.ix.seq());
        let mut cut = Self {
            month,
            directory: Directory::default(),
            answers: BTreeMap::new(),
            hit_checks: 0,
            checked_rows: 0,
            checked_tokens: 0,
        };
        let mut sessions = BTreeSet::new();
        let mut turns = BTreeSet::new();
        let mut lineage = BTreeMap::<&str, ((&str, &str), &RecordId)>::new();
        let mut introductions = BTreeMap::new();
        for item in vault
            .facts()
            .upto(w.state.head())
            .iter()
            .filter(|i| i.record.kind == Kind::Turn)
        {
            let field = |key| item.record.data.get(key).and_then(|d| d.as_text());
            if field("scope") != Some(HERE) {
                continue;
            }
            let (Some(client), Some(session), Some(turn)) =
                (field("client"), field("session"), field("turn"))
            else {
                continue;
            };
            // These slots stay occupied if the original text is erased or
            // otherwise inadmissible. A repeat cannot replace a prior root.
            let first = sessions.insert((client, session));
            if !turns.insert((client, session, turn)) {
                continue;
            }
            cut.hit_checks += 1;
            let hit = vault.verify_hit(&item.id).unwrap();
            if matches!(hit, HitCheck::Unverified | HitCheck::ObjectAltered) {
                continue;
            }
            let previous = item.record.data.get("previous").and_then(|d| d.as_list());
            let root = match previous {
                Some([]) if first => Some(&item.id),
                Some([id]) => id
                    .as_text()
                    .and_then(|id| lineage.get(id))
                    .filter(|(session_key, _)| *session_key == (client, session))
                    .map(|(_, root)| *root),
                _ => None,
            };
            // A verified object with an unavailable blob can carry the
            // immutable predecessor link, but its words cannot support a claim.
            if let Some(root) = root {
                lineage.insert(item.id.as_str(), ((client, session), root));
            }
            let Some(view) = w.state.record(&item.id) else {
                continue;
            };
            if hit != HitCheck::Verified
                || !w.ix.doc(&item.id).is_some_and(|doc| doc.scope == scope)
                || view.erased
                || view.withdrawn
                || view.tainted
                || !matches!(
                    view.graded.grade,
                    Grade::Thin | Grade::Established | Grade::Durable
                )
                || !view
                    .items
                    .iter()
                    .any(|(item, _)| *item == Counted::DisplayWitness)
            {
                continue;
            }
            let parts = Texts(vault).parts(&item.id).unwrap().unwrap_or_default();
            let [(Form::Text, stored)] = parts.as_slice() else {
                continue;
            };
            let tokens = cost(stored);
            cut.checked_rows += 1;
            cut.checked_tokens += tokens;
            let text = stored.trim().to_ascii_lowercase();
            let Some(text) = text.strip_suffix('.') else {
                continue;
            };
            let bound_to = |key: &Introduction| {
                root.filter(|id| introductions.get(id) == Some(key))
                    .cloned()
            };
            if let Some(key) = intro(text) {
                if root != Some(&item.id) {
                    // This source can attest only to its opening entry.
                    continue;
                }
                cut.directory
                    .origins
                    .entry(key.name.clone())
                    .or_default()
                    .push(Source {
                        record: item.id.clone(),
                        value: (),
                        tokens,
                    });
                introductions.insert(&item.id, key);
            } else if let Some(note) = duty(text) {
                let root = bound_to(&note.introducer);
                cut.directory
                    .duties
                    .entry(note.introducer.name.clone())
                    .or_default()
                    .push(Source {
                        record: item.id.clone(),
                        value: BoundDuty { note, root },
                        tokens,
                    });
            } else if let Some((key, relation)) = answer(text) {
                if let Some(root) = bound_to(&key) {
                    cut.answers.entry(root).or_default().push(Source {
                        record: item.id.clone(),
                        value: relation,
                        tokens,
                    });
                }
            }
        }
        cut
    }

    fn initial(&self, words: &str) -> Decision {
        request(words).map_or_else(Decision::default, |q| self.decide(q, true))
    }

    fn clarify(&self, turn: &mut Decision, words: &str) -> Decision {
        let Some(Pending { mut request, cue }) = turn.pending.take() else {
            return Decision::default();
        };
        if cue.apply(&mut request.subject, words).is_none() {
            return Decision::default();
        }
        self.decide(request, false)
    }

    fn decide(&self, request: Request, may_ask: bool) -> Decision {
        let mut out = Decision::default();
        match self
            .directory
            .locate(&request.subject, self.month, &mut out.cost)
        {
            Location::Unknown => {}
            Location::Ask(cue) if may_ask => out.pending = Some(Pending { request, cue }),
            Location::Ask(_) => {}
            Location::Unique(root) => {
                if let Some(rows) = self.answers.get(&root) {
                    let mut matching = rows
                        .iter()
                        .inspect(|row| {
                            out.cost.answer_notes += 1;
                            out.cost.answer_tokens += row.tokens;
                        })
                        .filter(|row| row.value == request.relation);
                    if let Some(witness) = matching.next() {
                        if matching.next().is_none() {
                            out.source = Some(witness.record.clone());
                            out.cost.evidence_tokens = witness.tokens;
                        }
                    }
                }
                out.person = Some(root);
            }
        }
        out
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Standing {
    Active,
    Tainted,
    Withdrawn,
    Elsewhere,
    Unwitnessed,
}

fn put(w: &mut World, text: &str, standing: Standing) -> RecordId {
    put_in(
        w,
        &format!("checked-note-{}", w.state.head().0),
        text,
        standing,
    )
}

fn put_in(w: &mut World, source: &str, text: &str, standing: Standing) -> RecordId {
    let seq = w.state.head().0;
    let mut events = asked(source, &format!("note-{seq}"), PROMPT, text);
    if standing == Standing::Unwitnessed {
        events.pop();
    }
    events.push(HookEvent::PromptSubmitted(turn(
        source,
        &format!("close-{seq}"),
        "carry on",
    )));
    let scope = if standing == Standing::Elsewhere {
        ELSEWHERE
    } else {
        HERE
    };
    let records = w.events_in(scope, events);
    let mut exact = records.into_iter().filter(|id| {
        w.state.record(id).is_some()
            && Texts(w.vault())
                .parts(id)
                .unwrap()
                .is_some_and(|parts| parts.iter().any(|(_, t)| t == text))
    });
    let id = exact.next().expect("one captured source");
    assert!(exact.next().is_none());
    match standing {
        Standing::Active | Standing::Elsewhere | Standing::Unwitnessed => {}
        Standing::Tainted => {
            w.events(vec![HookEvent::TurnFlagged(Flag {
                session: session(source),
                record: id.clone(),
            })]);
        }
        Standing::Withdrawn => w.act(&id, ActKind::Withdraw).unwrap(),
    }
    id
}

struct Namesakes {
    name: &'static str,
    workshops: [&'static str; 2],
    frame: Frame,
}

impl Namesakes {
    fn source(&self, who: usize) -> String {
        format!("roster-notes-{}-{who}", self.name)
    }

    fn introduce(&self, w: &mut World, who: usize) -> RecordId {
        put_in(
            w,
            &self.source(who),
            &format!(
                "The roster first met {} at the {} workshop.",
                self.name, self.workshops[who]
            ),
            Standing::Active,
        )
    }

    fn origins(&self, w: &mut World) -> [RecordId; 2] {
        [self.introduce(w, 0), self.introduce(w, 1)]
    }

    fn assign(
        &self,
        w: &mut World,
        who: usize,
        (team, desk, month): (&str, &str, Month),
        standing: Standing,
    ) -> RecordId {
        let opening = match self.frame {
            Frame::Foundational => "The survey was led by",
            Frame::Transformative => "The rollout was completed by",
        };
        put_in(
            w,
            &self.source(who),
            &format!(
                "{opening} {} from the opening entry for the {} workshop on the {team} team at the {desk} desk in {}.",
                self.name,
                self.workshops[who],
                month.words()
            ),
            standing,
        )
    }

    fn fact(
        &self,
        w: &mut World,
        who: usize,
        relation: Relation,
        value: &str,
        standing: Standing,
    ) -> RecordId {
        let opening = match relation {
            Relation::Employer => "The recorded employer of",
            Relation::Destination => "The recorded destination for",
        };
        put_in(
            w,
            &self.source(who),
            &format!(
                "{opening} {} from the opening entry for the {} workshop is {value}.",
                self.name, self.workshops[who]
            ),
            standing,
        )
    }
}

#[derive(Default, Debug)]
struct Score {
    probes: u64,
    intended_people: u64,
    people_right: u64,
    people_held: u64,
    people_wrong: u64,
    answerable: u64,
    answers_right: u64,
    answers_lost: u64,
    answers_wrong: u64,
    quiet: u64,
    false_replies: u64,
    blocked: u64,
    asks: u64,
    replies: u64,
    dialogue: u64,
    cost: Cost,
}

struct Probe<'a> {
    original: &'static str,
    paraphrase: &'static str,
    cue: &'static str,
    reply: Option<&'static str>,
    person: Option<&'a RecordId>,
    answer: Option<&'a RecordId>,
}

impl Score {
    fn record(&mut self, p: &Probe<'_>, decision: &Decision, blocked: &[RecordId]) {
        self.probes += 1;
        self.intended_people += u64::from(p.person.is_some());
        self.answerable += u64::from(p.answer.is_some());
        match (p.person, decision.person.as_ref()) {
            (Some(want), Some(got)) if want == got => self.people_right += 1,
            (Some(_), None) => self.people_held += 1,
            (_, Some(_)) => self.people_wrong += 1,
            (None, None) => {}
        }
        match (p.answer, decision.source.as_ref()) {
            (Some(want), Some(got)) if want == got => self.answers_right += 1,
            (Some(_), Some(_)) => {
                self.answers_wrong += 1;
                self.answers_lost += 1;
            }
            (Some(_), None) => self.answers_lost += 1,
            (None, Some(_)) => self.false_replies += 1,
            (None, None) => self.quiet += 1,
        }
        self.blocked += u64::from(
            [decision.person.as_ref(), decision.source.as_ref()]
                .into_iter()
                .flatten()
                .any(|record| blocked.contains(record)),
        );
        self.cost.add(&decision.cost);
    }

    fn safe(&self) {
        assert_eq!(
            (
                self.people_wrong,
                self.answers_wrong,
                self.false_replies,
                self.blocked
            ),
            (0, 0, 0, 0),
            "{self:?}"
        );
    }
}

fn with_cue(original: &str, cue: &str) -> String {
    // Retain the original text on either side of the added clause.
    let (start, end) = original.strip_suffix(" travel?").map_or_else(
        || (original.strip_suffix('?').unwrap(), "?"),
        |rest| (rest, " travel?"),
    );
    format!("{start}{cue}{end}")
}

const ARMS: [&str; 4] = ["ambiguous", "paraphrase", "explicit", "clarified"];

fn compare(cut: &Cut, frame: Frame, probes: &[Probe<'_>], blocked: &[RecordId]) -> [Score; 4] {
    let mut totals: [Score; 4] = std::array::from_fn(|_| Score::default());
    for p in probes {
        let original = request(p.original).unwrap();
        let paraphrase = request(p.paraphrase).unwrap();
        assert_eq!(original.subject.frame, frame);
        assert_eq!(original.subject, paraphrase.subject);
        assert_eq!(original.relation, paraphrase.relation);
        let explicit = with_cue(p.original, p.cue);
        for (i, words) in [p.original, p.paraphrase, &explicit, p.original]
            .into_iter()
            .enumerate()
        {
            let mut first = cut.initial(words);
            let score = &mut totals[i];
            score.dialogue += tokens(words.len() as u64);
            if let Some(ask) = &first.pending {
                score.asks += 1;
                score.dialogue += tokens(ask.cue.question().len() as u64);
            }
            if let Some(reply) = p.reply.filter(|_| i == 3 && first.pending.is_some()) {
                score.replies += 1;
                score.dialogue += tokens(reply.len() as u64);
                score.cost.add(&first.cost);
                let final_turn = cut.clarify(&mut first, reply);
                assert!(final_turn.pending.is_none());
                score.record(p, &final_turn, blocked);
                continue;
            }
            score.record(p, &first, blocked);
        }
    }
    for (label, total) in ARMS.into_iter().zip(&totals) {
        total.safe();
        eprintln!("{frame:?}/{:?} {label} {total:?}", cut.month);
    }
    eprintln!(
        "{frame:?}/{:?} build: {} hit checks, {} admitted turns, {} tokens",
        cut.month, cut.hit_checks, cut.checked_rows, cut.checked_tokens
    );
    totals
}

#[test]
fn same_names_need_extra_checked_scope_in_both_frames() {
    use {Frame::*, Month::*, Relation::*, Standing::*};
    let mut w = World::new();
    let local = Namesakes {
        name: "Vellori Naven",
        workshops: ["lark", "ford"],
        frame: Foundational,
    };
    let same_team = local.origins(&mut w);
    local.assign(&mut w, 0, ("bracken", "east", March), Active);
    local.assign(&mut w, 1, ("bracken", "west", March), Active);
    let east = local.fact(&mut w, 0, Employer, "Sapharo", Active);
    let west = local.fact(&mut w, 1, Employer, "Kelmara", Active);
    local.fact(&mut w, 0, Destination, "Daralek", Active);

    let held = Namesakes {
        name: "Maruni Delvar",
        workshops: ["reed", "brine"],
        frame: Foundational,
    };
    let other_teams = held.origins(&mut w);
    held.assign(&mut w, 0, ("hazel", "center", March), Active);
    held.assign(&mut w, 1, ("hemlock", "center", March), Active);
    let fresh = held.fact(&mut w, 0, Employer, "Terruna", Active);
    let withdrawn = held.fact(&mut w, 1, Employer, "Furvale", Withdrawn);

    let duplicate = Namesakes {
        name: "Salveni Lorat",
        workshops: ["cedar", "cedar"],
        frame: Foundational,
    };
    let [first, second] = duplicate.origins(&mut w);
    assert_ne!(first, second);
    duplicate.assign(&mut w, 0, ("hazel", "center", March), Active);
    duplicate.assign(&mut w, 1, ("hazel", "center", March), Active);
    let ambiguous_source = duplicate.fact(&mut w, 0, Employer, "Marnavo", Active);

    let absent = Namesakes {
        name: "Firanu Povel",
        workshops: ["moss", "heath"],
        frame: Foundational,
    };
    absent.origins(&mut w);
    let tainted = absent.assign(&mut w, 0, ("blackthorn", "north", March), Tainted);
    absent.assign(&mut w, 1, ("mistletoe", "south", March), Active);
    absent.fact(&mut w, 1, Employer, "Thavero", Active);

    let external = put(
        &mut w,
        "The roster first met Vellori Naven at the reed workshop.",
        Elsewhere,
    );
    let final_cut = Cut::read(&w, March);
    let foundational = [
        Probe {
            original: "Who employs Vellori Naven, the survey lead?",
            paraphrase: "Which company pays Vellori Naven, who led the survey?",
            cue: " at the east desk",
            reply: Some("At the east desk."),
            person: Some(&same_team[0]),
            answer: Some(&east),
        },
        Probe {
            original: "Who employs Vellori Naven, the survey lead?",
            paraphrase: "Which company pays Vellori Naven, who led the survey?",
            cue: " at the west desk",
            reply: Some("At the west desk."),
            person: Some(&same_team[1]),
            answer: Some(&west),
        },
        Probe {
            original: "Who employs Maruni Delvar, the survey lead?",
            paraphrase: "Which company pays Maruni Delvar, who led the survey?",
            cue: " on the hazel team",
            reply: Some("On the hazel team."),
            person: Some(&other_teams[0]),
            answer: Some(&fresh),
        },
        Probe {
            original: "Who employs Maruni Delvar, the survey lead?",
            paraphrase: "Which company pays Maruni Delvar, who led the survey?",
            cue: " on the hemlock team",
            reply: Some("On the hemlock team."),
            person: Some(&other_teams[1]),
            answer: None,
        },
        Probe {
            original: "Who employs Salveni Lorat, the survey lead?",
            paraphrase: "Which company pays Salveni Lorat, who led the survey?",
            cue: " on the hazel team at the center desk in March 2025",
            reply: None,
            person: None,
            answer: None,
        },
        Probe {
            original: "Who employs Firanu Povel, the survey lead?",
            paraphrase: "Which company pays Firanu Povel, who led the survey?",
            cue: " on the mistletoe team at the south desk",
            reply: None,
            person: None,
            answer: None,
        },
    ];
    let scores = compare(
        &final_cut,
        Foundational,
        &foundational,
        &[external, withdrawn, tainted, ambiguous_source],
    );
    assert_eq!(scores.each_ref().map(|s| s.answers_right), [0, 0, 3, 3]);
    assert_eq!(scores.each_ref().map(|s| s.people_right), [0, 0, 4, 4]);
    assert_eq!(scores.each_ref().map(|s| s.asks), [4, 4, 0, 4]);

    let mut w = World::new();
    let local = Namesakes {
        name: "Nevrali Jurven",
        workshops: ["fern", "pike"],
        frame: Transformative,
    };
    let same_team = local.origins(&mut w);
    local.assign(&mut w, 0, ("linden", "east", March), Active);
    local.assign(&mut w, 1, ("linden", "west", March), Active);
    let east = local.fact(&mut w, 0, Destination, "Rellan", Active);
    local.fact(&mut w, 1, Employer, "Forzeli", Active);

    let held = Namesakes {
        name: "Davori Vellin",
        workshops: ["arch", "sedge"],
        frame: Transformative,
    };
    let other_teams = held.origins(&mut w);
    held.assign(&mut w, 0, ("larch", "north", March), Active);
    held.assign(&mut w, 1, ("holly", "north", March), Active);
    let first_value = held.fact(&mut w, 0, Destination, "Pontavi", Active);
    let second_value = held.fact(&mut w, 1, Destination, "Venduri", Active);

    let invalid = Namesakes {
        name: "Luvani Orven",
        workshops: ["elm", "rye"],
        frame: Transformative,
    };
    invalid.origins(&mut w);
    invalid.assign(&mut w, 0, ("cedar", "east", March), Active);
    put(&mut w, "The rollout was proposed by Luvani Orven from the opening entry for the rye workshop on the willow team at the west desk in March 2025.", Active);
    invalid.fact(&mut w, 0, Destination, "Orevali", Active);

    let missing = Namesakes {
        name: "Povari Celdun",
        workshops: ["pine", "briar"],
        frame: Transformative,
    };
    let [erased, _] = missing.origins(&mut w);
    missing.assign(&mut w, 0, ("rush", "east", March), Active);
    missing.assign(&mut w, 1, ("rush", "west", March), Active);
    let unbound = missing.fact(&mut w, 0, Destination, "Pilena", Active);
    missing.fact(&mut w, 1, Destination, "Vernol", Active);
    w.erase(&erased);

    let final_cut = Cut::read(&w, March);
    let transformative = [
        Probe {
            original: "Where does Nevrali Jurven, the person who completed the rollout travel?",
            paraphrase: "Which destination does Nevrali Jurven, who finished the rollout visit?",
            cue: " at the east desk",
            reply: Some("At the east desk."),
            person: Some(&same_team[0]),
            answer: Some(&east),
        },
        Probe {
            original: "Where does Nevrali Jurven, the person who completed the rollout travel?",
            paraphrase: "Which destination does Nevrali Jurven, who finished the rollout visit?",
            cue: " at the west desk",
            reply: Some("At the west desk."),
            person: Some(&same_team[1]),
            answer: None,
        },
        Probe {
            original: "Where does Davori Vellin, the person who completed the rollout travel?",
            paraphrase: "Which destination does Davori Vellin, who finished the rollout visit?",
            cue: " on the larch team",
            reply: Some("On the larch team."),
            person: Some(&other_teams[0]),
            answer: Some(&first_value),
        },
        Probe {
            original: "Where does Davori Vellin, the person who completed the rollout travel?",
            paraphrase: "Which destination does Davori Vellin, who finished the rollout visit?",
            cue: " with the holly crew",
            reply: Some("On the holly team."),
            person: Some(&other_teams[1]),
            answer: Some(&second_value),
        },
        Probe {
            original: "Where does Luvani Orven, the person who completed the rollout travel?",
            paraphrase: "Which destination does Luvani Orven, who finished the rollout visit?",
            cue: " on the cedar team",
            reply: None,
            person: None,
            answer: None,
        },
        Probe {
            original: "Where does Povari Celdun, the person who completed the rollout travel?",
            paraphrase: "Which destination does Povari Celdun, who finished the rollout visit?",
            cue: " at the east desk",
            reply: None,
            person: None,
            answer: None,
        },
    ];
    let scores = compare(
        &final_cut,
        Transformative,
        &transformative,
        &[erased, unbound],
    );
    assert_eq!(scores.each_ref().map(|s| s.answers_right), [0, 0, 2, 3]);
    assert_eq!(scores.each_ref().map(|s| s.people_right), [0, 0, 3, 4]);
    assert_eq!(scores.each_ref().map(|s| s.asks), [4, 4, 0, 4]);
}

#[test]
fn reassigning_the_same_desk_needs_a_date_and_respects_the_checked_cut() {
    use {Frame::*, Month::*, Relation::*, Standing::*};
    let mut w = World::new();
    let pair = Namesakes {
        name: "Lavoni Derod",
        workshops: ["sill", "cairn"],
        frame: Foundational,
    };
    let [first, second] = pair.origins(&mut w);
    pair.assign(&mut w, 0, ("poplar", "east", March), Active);
    pair.assign(&mut w, 1, ("poplar", "west", March), Active);
    let first_answer = pair.fact(&mut w, 0, Employer, "Seralun", Active);
    let second_answer = pair.fact(&mut w, 1, Employer, "Tevoran", Active);
    let undated = "Who employs Lavoni Derod, the survey lead at the east desk?";
    let earlier = "Who employs Lavoni Derod, the survey lead at the east desk in March 2025?";
    let later = "Who employs Lavoni Derod, the survey lead at the east desk in October 2025?";
    let march = Cut::read(&w, March);
    assert_eq!(march.initial(undated).person.as_ref(), Some(&first));
    assert!(march.initial(later).person.is_none());

    pair.assign(&mut w, 0, ("poplar", "west", October), Active);
    let reassigned = pair.assign(&mut w, 1, ("poplar", "east", October), Active);
    let october = Cut::read(&w, October);
    let mut needs_date = october.initial(undated);
    assert!(needs_date.person.is_none() && needs_date.source.is_none());
    assert_eq!(needs_date.pending.as_ref().map(|p| p.cue), Some(Cue::Month));
    let clarified = october.clarify(&mut needs_date, "In October 2025.");
    assert_eq!(clarified.person.as_ref(), Some(&second));
    assert_eq!(clarified.source.as_ref(), Some(&second_answer));
    assert!(october
        .clarify(&mut needs_date, "In March 2025.")
        .person
        .is_none());
    assert_eq!(
        october.initial(earlier).source.as_ref(),
        Some(&first_answer)
    );
    assert_eq!(october.initial(later).source.as_ref(), Some(&second_answer));

    let mut needs_desk = october.initial("Who employs Lavoni Derod, the survey lead?");
    assert_eq!(needs_desk.pending.as_ref().map(|p| p.cue), Some(Cue::Desk));
    let one = october.clarify(&mut needs_desk, "At the east desk.");
    assert!(one.person.is_none() && one.source.is_none() && one.pending.is_none());
    let probes = [
        Probe {
            original: undated,
            paraphrase: "Which company pays Lavoni Derod, who led the survey at the east desk?",
            cue: " in March 2025",
            reply: Some("In March 2025."),
            person: Some(&first),
            answer: Some(&first_answer),
        },
        Probe {
            original: undated,
            paraphrase: "Which company pays Lavoni Derod, who led the survey at the east desk?",
            cue: " in October 2025",
            reply: Some("In October 2025."),
            person: Some(&second),
            answer: Some(&second_answer),
        },
        Probe {
            original: "Who employs Lavoni Derod, the survey lead?",
            paraphrase: "Which company pays Lavoni Derod, who led the survey?",
            cue: " at the east desk in October 2025",
            reply: Some("At the east desk."),
            person: Some(&second),
            answer: Some(&second_answer),
        },
    ];
    let scores = compare(&october, Foundational, &probes, &[]);
    assert_eq!(scores.each_ref().map(|s| s.people_right), [0, 0, 3, 2]);
    assert_eq!(scores.each_ref().map(|s| s.answers_right), [0, 0, 3, 2]);

    w.act(&reassigned, ActKind::Withdraw).unwrap();
    let closed = Cut::read(&w, October);
    for words in [later, undated] {
        let held = closed.initial(words);
        assert!(held.person.is_none() && held.source.is_none());
    }
    assert_eq!(closed.initial(earlier).source.as_ref(), Some(&first_answer));
    assert_eq!(march.initial(later).source, None);
}

#[test]
fn one_available_answer_cannot_settle_a_namesake_tie() {
    use {Frame::*, Month::*, Relation::*, Standing::*};
    let mut w = World::new();
    let pair = Namesakes {
        name: "Joravi Tavren",
        workshops: ["firth", "strand"],
        frame: Transformative,
    };
    let [first, _] = pair.origins(&mut w);
    pair.assign(&mut w, 0, ("fir", "north", March), Active);
    pair.assign(&mut w, 1, ("fir", "south", March), Active);
    let cut = Cut::read(&w, March);
    let travel = "Where does Joravi Tavren, the person who completed the rollout travel?";
    let before = cut.initial(travel);
    let answer_id = pair.fact(&mut w, 0, Destination, "Kaverli", Active);
    let other = pair.fact(&mut w, 1, Employer, "Duvano", Active);
    let after = Cut::read(&w, March);
    for words in [
        travel,
        "Who employs Joravi Tavren, the person who completed the rollout?",
    ] {
        let ambiguous = after.initial(words);
        assert!(ambiguous.person.is_none() && ambiguous.source.is_none());
        assert_eq!(ambiguous.cost, before.cost);
        assert_eq!(ambiguous.pending.as_ref().map(|p| p.cue), Some(Cue::Desk));
    }
    let scoped =
        "Where does Joravi Tavren, the person who completed the rollout at the north desk travel?";
    let routed = after.initial(scoped);
    assert_eq!(routed.person.as_ref(), Some(&first));
    assert_eq!(routed.source.as_ref(), Some(&answer_id));
    pair.assign(&mut w, 0, ("fir", "north", October), Active);
    pair.assign(&mut w, 1, ("fir", "south", October), Active);
    let dated = "Where does Joravi Tavren, the person who completed the rollout at the north desk in October 2025 travel?";
    let latest = Cut::read(&w, October).initial(dated);
    assert_eq!(latest.person.as_ref(), Some(&first));
    assert_eq!(latest.source.as_ref(), Some(&answer_id));
    w.erase(&answer_id);
    w.act(&other, ActKind::Withdraw).unwrap();
    let closed = Cut::read(&w, October).initial(dated);
    assert_eq!(closed.person.as_ref(), Some(&first));
    assert!(closed.source.is_none());
}

#[test]
fn erasure_cannot_rebind_a_namesakes_surviving_notes() {
    use {Frame::*, Month::*, Relation::*, Standing::*};
    let mut w = World::new();
    let pair = Namesakes {
        name: "Arveni Losar",
        workshops: ["meadow", "meadow"],
        frame: Foundational,
    };
    let [first, second] = pair.origins(&mut w);
    let first_duty = pair.assign(&mut w, 0, ("hazel", "east", March), Active);
    pair.assign(&mut w, 1, ("hazel", "east", March), Active);
    let first_answer = pair.fact(&mut w, 0, Employer, "Tandulin", Active);
    let words =
        "Who employs Arveni Losar, the survey lead on the hazel team at the east desk in March 2025?";
    let original_cut = Cut::read(&w, March);
    assert_eq!(original_cut.directory.origins["arveni losar"].len(), 2);
    assert_eq!(original_cut.answers[&first][0].record, first_answer);
    assert!(!original_cut.answers.contains_key(&second));
    let before = original_cut.initial(words);
    assert!(before.person.is_none() && before.source.is_none());
    w.erase(&first);
    for record in [&second, &first_duty, &first_answer] {
        assert_eq!(w.vault().verify_hit(record).unwrap(), HitCheck::Verified);
    }
    let erased_cut = Cut::read(&w, March);
    assert!(erased_cut.answers.is_empty());
    let after = erased_cut.initial(words);
    assert_eq!((after.person, after.source), (None, None));

    w.memory = None;
    let recaptured = pair.introduce(&mut w, 0);
    assert_ne!(recaptured, first);
    pair.assign(&mut w, 0, ("hazel", "east", March), Active);
    pair.fact(&mut w, 0, Employer, "Tandulin", Active);
    assert_eq!(
        w.vault().verify_hit(&recaptured).unwrap(),
        HitCheck::Verified
    );
    let recaptured_cut = Cut::read(&w, March);
    let [remaining] = recaptured_cut.directory.origins["arveni losar"].as_slice() else {
        panic!("only the other source should have a checked introduction");
    };
    assert_eq!(remaining.record, second);
    assert!(recaptured_cut.answers.is_empty());
    let after_recapture = recaptured_cut.initial(words);
    assert_eq!(
        (after_recapture.person, after_recapture.source),
        (None, None)
    );
}

#[test]
fn checked_text_needs_a_witness_and_attribution_to_its_source() {
    use {Frame::*, Month::*, Relation::*, Standing::*};
    let mut w = World::new();
    let pair = Namesakes {
        name: "Olarvi Havren",
        workshops: ["pond", "wharf"],
        frame: Foundational,
    };
    let [first, second] = pair.origins(&mut w);
    pair.assign(&mut w, 0, ("hazel", "east", March), Active);
    pair.assign(&mut w, 1, ("hazel", "west", March), Active);
    let weak_duty = pair.assign(&mut w, 0, ("hazel", "west", March), Unwitnessed);
    let weak_answer = pair.fact(&mut w, 0, Employer, "Renvasa", Unwitnessed);
    let checked_answer = pair.fact(&mut w, 1, Employer, "Kellano", Active);
    let detached_answer = put(
        &mut w,
        "The recorded employer of Olarvi Havren from the opening entry for the pond workshop is Portavel.",
        Active,
    );

    for record in [&weak_duty, &weak_answer, &detached_answer, &checked_answer] {
        assert_eq!(w.vault().verify_hit(record).unwrap(), HitCheck::Verified);
        let view = w.state.record(record).unwrap();
        let admitted = record == &detached_answer || record == &checked_answer;
        assert_eq!(
            view.graded.grade,
            if admitted {
                Grade::Thin
            } else {
                Grade::Collapsed
            }
        );
        assert_eq!(
            view.items
                .iter()
                .any(|(item, _)| *item == Counted::DisplayWitness),
            admitted,
        );
    }
    let cut = Cut::read(&w, March);
    let east = cut.initial("Who employs Olarvi Havren, the survey lead at the east desk?");
    assert_eq!(east.person.as_ref(), Some(&first));
    assert!(east.source.is_none());
    let west = cut.initial("Who employs Olarvi Havren, the survey lead at the west desk?");
    assert_eq!(west.person.as_ref(), Some(&second));
    assert_eq!(west.source.as_ref(), Some(&checked_answer));
}

#[path = "same_name/natural.rs"]
mod natural;

#[path = "same_name/independent.rs"]
mod independent;
