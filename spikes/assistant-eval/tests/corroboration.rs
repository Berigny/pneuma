//! E60-T03. A controlled comparison on short synthetic histories.
//! The exact candidate list comes from the shipped reader. The annotations
//! and witnesses belong to this experiment alone. They are replay inputs.
#![allow(clippy::unwrap_used)]

#[path = "corroboration/scripts.rs"]
mod scripts;
#[path = "../../lasting-facts/tests/harness/mod.rs"]
mod world;

use pneuma_capture::{ActKind, Flag, HookEvent};
use pneuma_grade::Grade;
use pneuma_lasting_facts::{
    axes::Subject,
    derived::{Span, PREDICATES},
};
use std::collections::{BTreeMap, BTreeSet};
use world::{chat, session, World, ELSEWHERE, HERE};

const POLICY: &str = "fact-sources/0";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Channel {
    Reply,
    Prompt,
    Paste,
    Transcript,
    Document,
    Relayed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Standing {
    Live,
    Tainted,
    Erased,
    Withdrawn,
}

/// One independently supplied item. seq is its arrival, distinct from
/// valid time. All fields are synthetic except the actual captured text.
#[derive(Clone, Debug)]
struct Item {
    seq: u32,
    origin: u32,
    binding: u32,
    channel: Channel,
    project: &'static str,
    text: String,
    grade: Grade,
    standing: Standing,
}

impl Item {
    fn sound(&self, cut: u32) -> bool {
        self.seq <= cut
            && self.project == HERE
            && self.standing == Standing::Live
            && !matches!(self.grade, Grade::Collapsed | Grade::Disputed)
    }
}

#[derive(Clone, Debug)]
struct Claim {
    person: Person,
    predicate: &'static str,
    value: &'static str,
    start: u32,
    end: u32,
    source: Item,
    span: Span,
    witness: Option<Item>,
    proposed: bool,
    replaces: Option<usize>,
}

impl Claim {
    fn assertion(&self) -> String {
        let rule = PREDICATES.entry(self.predicate).unwrap();
        rule.wordings[0]
            .replace("{subject}", self.person.name)
            .replace("{value}", self.value)
    }

    // The citation covers the entire input. A matching substring inside a
    // quotation, hypothetical, relay or longer statement cannot confirm it.
    fn support(&self, cut: u32) -> Option<Grade> {
        let original = &self.source;
        if !original.sound(cut)
            || original.text != self.assertion()
            || Span::of(&original.text, 0..original.text.len()).as_ref() != Some(&self.span)
        {
            return None;
        }
        let mut grade = original.grade;
        match original.channel {
            Channel::Reply => {}
            Channel::Prompt | Channel::Paste => {
                let copy = self.witness.as_ref()?;
                let channel = if original.channel == Channel::Prompt {
                    Channel::Transcript
                } else {
                    Channel::Document
                };
                if !copy.sound(cut)
                    || copy.binding != original.binding
                    || copy.origin == original.origin
                    || copy.channel != channel
                    || copy.text != original.text
                {
                    return None;
                }
                grade = grade.min(copy.grade);
            }
            _ => return None,
        }
        Some(if self.proposed {
            grade.min(Grade::Thin)
        } else {
            grade
        })
    }
}

#[derive(Clone, Copy, Debug)]
struct Person {
    name: &'static str,
    id: u32,
}

impl Person {
    fn key(self, world: &World) -> Subject {
        Subject::of(world.vault().term_key(), &format!("{HERE}/{}", self.id))
    }
}

#[derive(Clone, Debug)]
struct Alias {
    mention: Person,
    target: Person,
    start: u32,
    end: u32,
    event: Item,
    original: Item,
}

impl Alias {
    fn holds(&self, q: &Question) -> bool {
        let stated = format!(
            "{} names {} from {} until {}.",
            self.mention.id, self.target.id, self.start, self.end
        );
        self.start <= q.day
            && q.day < self.end
            && self.event.sound(q.cut)
            && self.original.sound(q.cut)
            && self.event.channel == Channel::Reply
            && self.original.channel == Channel::Document
            && self.event.binding == self.original.binding
            && self.event.origin != self.original.origin
            && self.event.text == stated
            && self.original.text == stated
    }
}

#[derive(Clone, Debug)]
struct Question {
    people: Vec<Person>,
    predicate: &'static str,
    day: u32,
    cut: u32,
    words: String,
}

#[derive(Clone, Debug)]
struct Script {
    claims: Vec<Claim>,
    aliases: Vec<Alias>,
    q: Question,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
enum Arm {
    Window,
    Exact,
    Name,
    Relationship,
    Dated,
    Independent,
}
use Arm::*;
const ARMS: [Arm; 6] = [Window, Exact, Name, Relationship, Dated, Independent];

// Each response cites positions in this script, never the answer key.
type Answer = Vec<usize>;

fn read(s: &Script) -> [Answer; 6] {
    let mut w = World::new();
    let mut ids = BTreeMap::new();
    let mut window = vec![];
    for (i, c) in s.claims.iter().enumerate() {
        let a = &c.source;
        if a.seq > s.q.cut {
            continue;
        }
        let session_id = format!("s{i}");
        let envelope = format!("{} receipt{i}", a.text);
        w.events_in(a.project, chat(&session_id, "record", &envelope));
        let record = w.reply(&envelope);
        match a.standing {
            Standing::Withdrawn => w.act(&record, ActKind::Withdraw).unwrap(),
            Standing::Erased => w.erase(&record),
            Standing::Tainted => {
                w.events(vec![HookEvent::TurnFlagged(Flag {
                    session: session(&session_id),
                    record: record.clone(),
                })]);
            }
            Standing::Live => {}
        }
        if a.project == HERE && !matches!(a.standing, Standing::Erased | Standing::Withdrawn) {
            window.push(i);
        }
        ids.insert(record, i);
    }
    // The recent window holds the last 20 local statements. Each script
    // fits. There is no query term filtering in this arm.
    window.reverse();
    window.truncate(20);
    let exact: Answer = w.shipped(&s.q.words).iter().map(|id| ids[id]).collect();
    let filter = |arm| decide(&w, s, &exact, arm);
    [
        window,
        exact.clone(),
        filter(Name),
        filter(Relationship),
        filter(Dated),
        filter(Independent),
    ]
}

fn decide(w: &World, s: &Script, exact: &[usize], arm: Arm) -> Answer {
    let q = &s.q;
    let mut result = Vec::new();
    for person in &q.people {
        let mut subject = person.key(w);
        if arm >= Dated {
            let targets: BTreeSet<_> = s
                .aliases
                .iter()
                .filter(|a| a.mention.key(w) == subject && a.holds(q))
                .map(|a| a.target.key(w))
                .collect();
            match targets.len() {
                0 => {}
                1 => subject = *targets.first().unwrap(),
                _ => return vec![],
            }
        }
        // A stale or conflicting value can be outside the matched list.
        // It may veto a hit but can never appear as an extra candidate.
        let eligible = |row: &Claim| {
            row.source.seq <= q.cut
                && row.person.key(w) == subject
                && row.predicate == q.predicate
                && row.start <= q.day
                && q.day < row.end
                && row.support(q.cut).is_some()
        };
        let mut live = BTreeSet::new();
        if arm >= Dated {
            let mut values = BTreeSet::new();
            for (i, row) in s.claims.iter().enumerate() {
                if eligible(row)
                    && !s.claims.iter().any(|r| {
                        eligible(r) && r.replaces == Some(i) && r.source.seq > row.source.seq
                    })
                {
                    live.insert(i);
                    values.insert(row.value);
                }
            }
            if values.len() != 1 {
                return vec![];
            }
        }
        let hits: Answer = exact
            .iter()
            .copied()
            .filter(|&i| {
                let c = &s.claims[i];
                if arm == Name {
                    return c.person.name == person.name;
                }
                if c.predicate != q.predicate {
                    return false;
                }
                if arm == Relationship {
                    return c.person.name == person.name;
                }
                live.contains(&i)
            })
            .collect();
        if hits.is_empty() {
            return vec![];
        }
        if arm >= Dated {
            let first = &s.claims[hits[0]];
            if arm == Independent
                && !hits
                    .iter()
                    .any(|&i| s.claims[i].source.origin != first.source.origin)
            {
                return vec![];
            }
        }
        result.extend(hits);
    }
    result.sort_unstable();
    result.dedup();
    result
}

#[derive(Default, Debug, Clone, Eq, PartialEq)]
struct Counts {
    hits: usize,
    false_answers: usize,
    prevented: usize,
    introduced: usize,
    lost: usize,
    gained: usize,
    stale: usize,
    closed: usize,
    incomplete: usize,
}

fn hit(a: &[usize], wanted: &[usize]) -> bool {
    !wanted.is_empty() && wanted.iter().all(|i| a.contains(i))
}

fn score(
    perturb: bool,
    people: &[(&'static str, &'static str, &'static str)],
    start: u32,
) -> [Counts; 6] {
    let mut rows: [Counts; 6] = Default::default();
    let mut probes = BTreeSet::new();
    for (i, &names) in people.iter().enumerate() {
        let scripts = scripts::probes(names, start + (i as u32) * 10);
        assert_eq!(scripts.len(), 52);
        for mut p in scripts {
            if perturb {
                if i == 0 {
                    p.stale.push(p.input.claims.len());
                }
                scripts::perturb(&mut p.input, i);
            }
            let control = p.wanted.is_empty();
            assert!(probes.insert((names.0, p.family, control)));
            let answers = read(&p.input);
            let exact = &answers[1];
            for ((arm, a), c) in ARMS.into_iter().zip(&answers).zip(&mut rows) {
                let correct = hit(a, &p.wanted);
                let originally = hit(exact, &p.wanted);
                c.hits += usize::from(correct);
                c.false_answers += usize::from(control && !a.is_empty());
                c.prevented += usize::from(control && !exact.is_empty() && a.is_empty());
                c.introduced += usize::from(control && exact.is_empty() && !a.is_empty());
                c.lost += usize::from(originally && !correct);
                c.gained += usize::from(!originally && correct);
                c.stale += usize::from(a.iter().any(|i| p.stale.contains(i)));
                c.closed += usize::from(a.iter().any(|i| p.closed.contains(i)));
                c.incomplete += usize::from(!control && !correct && !a.is_empty());
                if arm == Dated && !perturb {
                    assert_eq!(correct, !control, "{} / {}", names.0, p.family);
                    assert_eq!(a.is_empty(), control, "{} / {}", names.0, p.family);
                }
                if arm >= Dated {
                    assert!(!a
                        .iter()
                        .any(|i| p.stale.contains(i) || p.closed.contains(i)));
                }
            }
        }
    }
    assert_eq!(probes.len(), people.len() * 52);
    for c in &rows {
        assert_eq!(c.hits + c.lost, rows[1].hits + c.gained);
        assert_eq!(
            c.false_answers + c.prevented,
            rows[1].false_answers + c.introduced
        );
    }
    rows
}

// Columns are hits, false responses, prevented, introduced, lost,
// gained, stale, blocked disclosures and incomplete responses.
fn check(rows: [Counts; 6], expected: [[usize; 9]; 6]) {
    for ((arm, c), want) in ARMS.into_iter().zip(rows).zip(expected) {
        assert_eq!(
            [
                c.hits,
                c.false_answers,
                c.prevented,
                c.introduced,
                c.lost,
                c.gained,
                c.stale,
                c.closed,
                c.incomplete
            ],
            want,
            "{POLICY} {arm:?}"
        );
    }
}

#[test]
fn compare_all_six_readers_on_disjoint_people_and_paired_controls() {
    let development = score(false, &[("Miro", "Kira", "Miron")], 10);
    let held = score(
        false,
        &[
            ("Ruva", "Lior", "Ruvan"),
            ("Tave", "Nilo", "Taven"),
            ("Zeli", "Cora", "Zelin"),
        ],
        200,
    );
    let expected = [
        [26, 21, 0, 0, 0, 0, 2, 1, 0],
        [26, 21, 0, 0, 0, 0, 2, 1, 0],
        [22, 15, 6, 0, 4, 0, 2, 1, 0],
        [22, 14, 7, 0, 4, 0, 2, 1, 0],
        [26, 0, 21, 0, 0, 0, 0, 0, 0],
        [1, 0, 21, 0, 25, 0, 0, 0, 0],
    ];
    check(development, expected);
    check(held, expected.map(|row| row.map(|n| 3 * n)));
}

#[test]
fn a_copy_must_be_independent_supported_and_bound_to_the_same_assertion() {
    for p in scripts::probes(("Testa", "Testb", "Testc"), 1000) {
        if !matches!(p.family, "paste" | "prompt") || p.wanted.is_empty() {
            continue;
        }
        let claim = &p.input.claims[0];
        assert_eq!(claim.support(5), Some(Grade::Established));
        let mut thin = claim.clone();
        thin.witness.as_mut().unwrap().grade = Grade::Thin;
        assert_eq!(thin.support(5), Some(Grade::Thin));
        let mut proposal = claim.clone();
        proposal.proposed = true;
        assert_eq!(proposal.support(5), Some(Grade::Thin));
        for which in 0..9 {
            let mut changed = claim.clone();
            let copy = changed.witness.as_mut().unwrap();
            match which {
                0 => copy.origin = changed.source.origin,
                1 => copy.binding += 1,
                2 => copy.text.push('!'),
                3 => copy.project = ELSEWHERE,
                4 => copy.seq = 6,
                5 => copy.grade = Grade::Disputed,
                6 => changed.span.end -= 1,
                7 => copy.channel = Channel::Paste,
                _ => changed.source.grade = Grade::Collapsed,
            }
            assert_eq!(changed.support(5), None);
        }
        for state in [Standing::Tainted, Standing::Erased, Standing::Withdrawn] {
            let mut changed = claim.clone();
            changed.source.standing = state;
            assert_eq!(changed.support(5), None);
            changed = claim.clone();
            changed.witness.as_mut().unwrap().standing = state;
            assert_eq!(changed.support(5), None);
        }
    }
}

#[test]
fn replay_checks_cut_alias_reversal_and_independent_origins() {
    let cases = scripts::probes(("Amar", "Suli", "Amara"), 100);
    let case = |family| {
        cases
            .iter()
            .find(|p| p.family == family && !p.wanted.is_empty())
            .unwrap()
            .input
            .clone()
    };
    let mut change = case("correction");
    let replay = read(&change);
    assert_eq!(replay[4], [1]);
    assert_eq!(replay, read(&change));
    change.q.cut = 3;
    assert_eq!(read(&change)[4], [0]);
    change.claims.pop();
    assert_eq!(read(&change)[4], [0]);
    let mut alias = case("expired-alias");
    assert_eq!(read(&alias)[4], [0]);
    alias.aliases[0].event.standing = Standing::Withdrawn;
    assert!(read(&alias)[4].is_empty());
    let mut duplicate = case("agreement");
    duplicate.claims[1].source.origin = duplicate.claims[0].source.origin;
    assert!(read(&duplicate)[5].is_empty());
}

#[test]
fn an_unmatched_conflict_can_block_an_exact_hit_but_cannot_add_one() {
    let probes = scripts::probes(("Etris", "Imer", "Etriss"), 720);
    let mut s = probes
        .iter()
        .find(|p| p.family == "correction" && p.wanted.is_empty())
        .unwrap()
        .input
        .clone();
    s.q.words = "Bay".into();
    let answers = read(&s);
    assert_eq!(answers[1], [0]);
    assert!(answers[4].is_empty());
    s.claims[1].source.seq = 6;
    assert_eq!(read(&s)[4], [0]);
}

#[test]
fn fixed_readers_on_new_histories_include_a_lexical_gap_and_stale_distractors() {
    let rows = score(
        true,
        &[
            ("Savi", "Haro", "Savin"),
            ("Fera", "Cavi", "Feran"),
            ("Umi", "Koto", "Umin"),
        ],
        300,
    );
    check(
        rows,
        [
            [78, 73, 0, 21, 0, 26, 56, 3, 0],
            [52, 52, 0, 0, 0, 0, 54, 2, 0],
            [44, 50, 2, 0, 8, 0, 53, 2, 8],
            [44, 48, 4, 0, 8, 0, 51, 2, 8],
            [52, 0, 52, 0, 0, 0, 0, 0, 0],
            [2, 0, 52, 0, 50, 0, 0, 0, 0],
        ],
    );
}

#[test]
fn an_external_witness_is_a_replay_input_never_an_automatic_promotion() {
    let mut q = scripts::probes(("Riin", "Azor", "Riina"), 4000)
        .into_iter()
        .find(|p| p.family == "prompt" && !p.wanted.is_empty())
        .unwrap()
        .input;
    let prompt = &mut q.claims[0];
    let text = prompt.source.text.clone();
    let chat = world::mid_chat(&text, "recorded");
    let mut capture = World::graded(chat.clone());
    prompt.source.grade = capture.grade(&text).grade;
    assert_eq!(prompt.support(q.q.cut), None);
    assert!(capture.copied(&text));
    prompt.source.grade = capture.grade(&text).grade;
    assert_eq!(prompt.support(q.q.cut), Some(Grade::Established));
    let mut replay = World::graded(chat);
    assert_eq!(replay.grade(&text).grade, Grade::Collapsed);
    assert!(replay.copied(&text));
    assert_eq!(replay.grade(&text), capture.grade(&text));
}
